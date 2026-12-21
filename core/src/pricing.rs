//! Deterministic quote-line pricing pipeline (PRD §7.1, §7.8).
//!
//! Steps 1–7 are applied in order, with every input and intermediate recorded
//! in a [`PricingBreakdown`]. Money is integer centimes; percentages are basis
//! points; intermediates use checked `i128` math and half-up rounding. The
//! effective margin floor is computed on the final price (margin on price),
//! while step 2 is markup on cost.

use crate::breakdown::{
    ClientAdjustment, ManualDiscount, PricingBreakdown, PricingInput, VolumeTier, VolumeTierMode,
};
use crate::num::{BasisPoints, Centimes, MilliUnits};
use crate::rounding::{div_floor, mul_div_round_half_up, round_to_step};

const BASIS_POINTS_SCALE: i128 = 10_000;
const MILLI_UNITS_PER_UNIT: i128 = 1_000;
const ROUNDING_STEP_50_DA: i64 = 5_000;
const ROUNDING_STEP_100_DA: i64 = 10_000;

/// Typed errors for the pricing pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PricingError {
    /// An input is out of range (negative cost/margin, zero quantity, invalid
    /// discount/rounding step, or an invalid volume-tier band).
    InvalidInput,
    /// A supplied volume tier does not contain the line quantity.
    TierNotApplicable,
    /// An intermediate or result does not fit in `i64`/`i32`.
    Overflow,
}

impl PricingError {
    /// Stable error code for breakdowns and UI messages.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "INVALID_INPUT",
            Self::TierNotApplicable => "TIER_NOT_APPLICABLE",
            Self::Overflow => "OVERFLOW",
        }
    }
}

fn to_i64(value: i128) -> Result<i64, PricingError> {
    i64::try_from(value).map_err(|_| PricingError::Overflow)
}

fn to_i32(value: i128) -> Result<i32, PricingError> {
    i32::try_from(value).map_err(|_| PricingError::Overflow)
}

/// Applies the step-2 markup on cost: `round_half_up(cost × (10000 + bp) / 10000)`.
///
/// # Errors
/// - [`PricingError::InvalidInput`] for a negative cost or margin.
/// - [`PricingError::Overflow`] when the result does not fit in `i64`.
pub fn markup(c_line_c: Centimes, margin_bp: BasisPoints) -> Result<Centimes, PricingError> {
    if c_line_c.raw() < 0 || margin_bp.raw() < 0 {
        return Err(PricingError::InvalidInput);
    }
    let factor = BASIS_POINTS_SCALE
        .checked_add(i128::from(margin_bp.raw()))
        .ok_or(PricingError::Overflow)?;
    let price = mul_div_round_half_up(i128::from(c_line_c.raw()), factor, BASIS_POINTS_SCALE)
        .ok_or(PricingError::Overflow)?;
    Ok(Centimes::new(to_i64(price)?))
}

/// Computes the effective margin on price (PRD §7.8):
/// `floor((P_final − C_line) × 10000 / P_final)`.
///
/// Returns `None` when `p_final_c` is zero, where the margin is undefined.
///
/// # Errors
/// - [`PricingError::InvalidInput`] for a negative price or cost.
/// - [`PricingError::Overflow`] when the result does not fit in `i32`.
pub fn effective_margin_bp(
    p_final_c: Centimes,
    c_line_c: Centimes,
) -> Result<Option<BasisPoints>, PricingError> {
    if p_final_c.raw() < 0 || c_line_c.raw() < 0 {
        return Err(PricingError::InvalidInput);
    }
    if p_final_c.raw() == 0 {
        return Ok(None);
    }
    let numerator = i128::from(p_final_c.raw())
        .checked_sub(i128::from(c_line_c.raw()))
        .ok_or(PricingError::Overflow)?
        .checked_mul(BASIS_POINTS_SCALE)
        .ok_or(PricingError::Overflow)?;
    let margin = div_floor(numerator, i128::from(p_final_c.raw())).ok_or(PricingError::Overflow)?;
    Ok(Some(BasisPoints::new(to_i32(margin)?)))
}

/// Returns `true` when the effective margin is below the floor.
///
/// An undefined margin (zero final price) is below any positive floor.
#[must_use]
pub fn is_below_margin_floor(
    effective_margin_bp: Option<BasisPoints>,
    margin_floor_bp: BasisPoints,
) -> bool {
    match effective_margin_bp {
        Some(margin) => margin.raw() < margin_floor_bp.raw(),
        None => margin_floor_bp.raw() > 0,
    }
}

fn validate_tier(tier: VolumeTier) -> Result<(), PricingError> {
    if tier.from_qty_m.raw() < 0 {
        return Err(PricingError::InvalidInput);
    }
    if let Some(to) = tier.to_qty_m
        && to.raw() <= tier.from_qty_m.raw()
    {
        return Err(PricingError::InvalidInput);
    }
    match tier.mode {
        VolumeTierMode::UnitPrice { unit_price_c } => {
            if unit_price_c.raw() < 0 {
                return Err(PricingError::InvalidInput);
            }
        }
        VolumeTierMode::Margin { margin_bp } => {
            if margin_bp.raw() < 0 {
                return Err(PricingError::InvalidInput);
            }
        }
    }
    Ok(())
}

fn volume_tier_price(
    c_line_c: Centimes,
    qty_m: MilliUnits,
    tier: VolumeTier,
) -> Result<Centimes, PricingError> {
    validate_tier(tier)?;
    if !tier.contains(qty_m) {
        return Err(PricingError::TierNotApplicable);
    }
    match tier.mode {
        VolumeTierMode::UnitPrice { unit_price_c } => {
            let price = mul_div_round_half_up(
                i128::from(unit_price_c.raw()),
                i128::from(qty_m.raw()),
                MILLI_UNITS_PER_UNIT,
            )
            .ok_or(PricingError::Overflow)?;
            Ok(Centimes::new(to_i64(price)?))
        }
        VolumeTierMode::Margin { margin_bp } => markup(c_line_c, margin_bp),
    }
}

fn apply_client_adjustment(
    c_line_c: Centimes,
    p2_c: Centimes,
    adjustment: Option<ClientAdjustment>,
) -> Result<(Option<Centimes>, bool, Centimes), PricingError> {
    let Some(adjustment) = adjustment else {
        return Ok((None, false, p2_c));
    };
    match adjustment {
        ClientAdjustment::Discount { discount_bp } => {
            if !(0..=10_000).contains(&discount_bp.raw()) {
                return Err(PricingError::InvalidInput);
            }
            let price = mul_div_round_half_up(
                i128::from(p2_c.raw()),
                i128::from(10_000 - discount_bp.raw()),
                BASIS_POINTS_SCALE,
            )
            .ok_or(PricingError::Overflow)?;
            let price = Centimes::new(to_i64(price)?);
            Ok((Some(price), price.raw() < p2_c.raw(), price))
        }
        ClientAdjustment::MarginOverride { margin_bp } => {
            if margin_bp.raw() < 0 {
                return Err(PricingError::InvalidInput);
            }
            let candidate = markup(c_line_c, margin_bp)?;
            if candidate.raw() < p2_c.raw() {
                Ok((Some(candidate), true, candidate))
            } else {
                Ok((Some(candidate), false, p2_c))
            }
        }
    }
}

fn apply_manual_discount(
    p3_c: Centimes,
    discount: ManualDiscount,
) -> Result<(bool, Centimes), PricingError> {
    match discount {
        ManualDiscount::None => Ok((false, p3_c)),
        ManualDiscount::Percent { discount_bp } => {
            if !(0..=10_000).contains(&discount_bp.raw()) {
                return Err(PricingError::InvalidInput);
            }
            let price = mul_div_round_half_up(
                i128::from(p3_c.raw()),
                i128::from(10_000 - discount_bp.raw()),
                BASIS_POINTS_SCALE,
            )
            .ok_or(PricingError::Overflow)?;
            let price = Centimes::new(to_i64(price)?);
            Ok((price.raw() < p3_c.raw(), price))
        }
        ManualDiscount::Fixed { amount_c } => {
            if amount_c.raw() < 0 {
                return Err(PricingError::InvalidInput);
            }
            let price = if amount_c.raw() >= p3_c.raw() {
                Centimes::ZERO
            } else {
                Centimes::new(p3_c.raw() - amount_c.raw())
            };
            Ok((price.raw() < p3_c.raw(), price))
        }
    }
}

/// Computes a quote line's price through PRD §7.1 steps 1–7, then applies an
/// optional price override and the §7.8 margin-floor check.
///
/// # Errors
/// - [`PricingError::InvalidInput`] for negative costs/margins, a non-positive
///   quantity, invalid discount bounds, an unsupported rounding step, or an
///   invalid volume-tier band.
/// - [`PricingError::TierNotApplicable`] when the supplied volume tier does not
///   contain `qty_in_pricing_unit`.
/// - [`PricingError::Overflow`] when an intermediate or result overflows.
pub fn calculate_price(input: PricingInput) -> Result<PricingBreakdown, PricingError> {
    if input.materials_cost_c.raw() < 0
        || input.operations_cost_c.raw() < 0
        || input.margin_bp.raw() < 0
        || input.qty_in_pricing_unit.raw() <= 0
        || input.line_min_charge_c.raw() < 0
        || input.margin_floor_bp.raw() < 0
    {
        return Err(PricingError::InvalidInput);
    }
    if let Some(override_c) = input.price_override_c
        && override_c.raw() < 0
    {
        return Err(PricingError::InvalidInput);
    }
    if let Some(step) = input.rounding_step_c {
        let step = step.raw();
        if step != ROUNDING_STEP_50_DA && step != ROUNDING_STEP_100_DA {
            return Err(PricingError::InvalidInput);
        }
    }

    // Step 1: base cost.
    let c_line = input
        .materials_cost_c
        .raw()
        .checked_add(input.operations_cost_c.raw())
        .ok_or(PricingError::Overflow)?;
    let c_line_c = Centimes::new(c_line);

    // Step 2: markup on cost.
    let p1_c = markup(c_line_c, input.margin_bp)?;

    // Step 3: volume tier (the band was resolved by the caller).
    let (volume_tier_price_c, p2_c) = match input.volume_tier {
        Some(tier) => {
            let candidate = volume_tier_price(c_line_c, input.qty_in_pricing_unit, tier)?;
            (Some(candidate), candidate)
        }
        None => (None, p1_c),
    };
    let volume_tier_applied = p2_c.raw() != p1_c.raw();

    // Step 4: client-tier adjustment (lower-only for margin overrides).
    let (client_adjustment_price_c, client_adjustment_applied, p3_c) =
        apply_client_adjustment(c_line_c, p2_c, input.client_adjustment)?;

    // Step 5: manual discount (never below zero).
    let (manual_discount_applied, p4_c) = apply_manual_discount(p3_c, input.manual_discount)?;

    // Step 6: line minimum charge.
    let p5_c = if input.line_min_charge_c.raw() > p4_c.raw() {
        input.line_min_charge_c
    } else {
        p4_c
    };
    let min_charge_applied = p5_c.raw() > p4_c.raw();

    // Step 7: rounding step (optional).
    let p_rounded_c = match input.rounding_step_c {
        Some(step) => {
            let rounded = round_to_step(i128::from(p5_c.raw()), i128::from(step.raw()))
                .ok_or(PricingError::Overflow)?;
            Centimes::new(to_i64(rounded)?)
        }
        None => p5_c,
    };

    // Price override replaces the rounded final price.
    let (price_override_applied, p_final_c) = match input.price_override_c {
        Some(override_c) => (true, override_c),
        None => (false, p_rounded_c),
    };

    // Margin floor: margin on price, not markup on cost.
    let effective_margin_bp = effective_margin_bp(p_final_c, c_line_c)?;
    let below_margin_floor = is_below_margin_floor(effective_margin_bp, input.margin_floor_bp);

    Ok(PricingBreakdown {
        materials_cost_c: input.materials_cost_c,
        operations_cost_c: input.operations_cost_c,
        margin_bp: input.margin_bp,
        qty_in_pricing_unit: input.qty_in_pricing_unit,
        volume_tier: input.volume_tier,
        client_adjustment: input.client_adjustment,
        manual_discount: input.manual_discount,
        line_min_charge_c: input.line_min_charge_c,
        rounding_step_c: input.rounding_step_c,
        price_override_c: input.price_override_c,
        margin_floor_bp: input.margin_floor_bp,
        c_line_c,
        p1_c,
        volume_tier_price_c,
        volume_tier_applied,
        p2_c,
        client_adjustment_price_c,
        client_adjustment_applied,
        p3_c,
        manual_discount_applied,
        p4_c,
        min_charge_applied,
        p5_c,
        p_rounded_c,
        price_override_applied,
        p_final_c,
        effective_margin_bp,
        below_margin_floor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_input() -> PricingInput {
        PricingInput {
            materials_cost_c: Centimes::new(100_000),
            operations_cost_c: Centimes::ZERO,
            margin_bp: BasisPoints::new(3_500),
            qty_in_pricing_unit: MilliUnits::new(2_000),
            volume_tier: None,
            client_adjustment: None,
            manual_discount: ManualDiscount::None,
            line_min_charge_c: Centimes::ZERO,
            rounding_step_c: None,
            price_override_c: None,
            margin_floor_bp: BasisPoints::ZERO,
        }
    }

    fn v1_input() -> PricingInput {
        PricingInput {
            materials_cost_c: Centimes::new(301_000),
            operations_cost_c: Centimes::new(98_000),
            margin_bp: BasisPoints::new(3_500),
            qty_in_pricing_unit: MilliUnits::new(2_000),
            volume_tier: None,
            client_adjustment: None,
            manual_discount: ManualDiscount::Percent {
                discount_bp: BasisPoints::new(500),
            },
            line_min_charge_c: Centimes::new(200_000),
            rounding_step_c: Some(Centimes::new(5_000)),
            price_override_c: None,
            margin_floor_bp: BasisPoints::new(1_500),
        }
    }

    #[test]
    fn v1_golden_pipeline_matches_prd() {
        let result = calculate_price(v1_input()).expect("V1 should calculate");
        assert_eq!(result.materials_cost_c, Centimes::new(301_000));
        assert_eq!(result.operations_cost_c, Centimes::new(98_000));
        assert_eq!(result.c_line_c, Centimes::new(399_000));
        assert_eq!(result.p1_c, Centimes::new(538_650));
        assert_eq!(result.volume_tier_price_c, None);
        assert!(!result.volume_tier_applied);
        assert_eq!(result.p2_c, Centimes::new(538_650));
        assert_eq!(result.client_adjustment_price_c, None);
        assert!(!result.client_adjustment_applied);
        assert_eq!(result.p3_c, Centimes::new(538_650));
        assert!(result.manual_discount_applied);
        assert_eq!(result.p4_c, Centimes::new(511_718));
        assert!(!result.min_charge_applied);
        assert_eq!(result.p5_c, Centimes::new(511_718));
        assert_eq!(result.p_rounded_c, Centimes::new(510_000));
        assert!(!result.price_override_applied);
        assert_eq!(result.p_final_c, Centimes::new(510_000));
        assert_eq!(result.effective_margin_bp, Some(BasisPoints::new(2_176)));
        assert!(!result.below_margin_floor);
        assert_eq!(result.margin_floor_bp, BasisPoints::new(1_500));
    }

    #[test]
    fn v1_pipeline_is_deterministic() {
        let expected = calculate_price(v1_input()).expect("V1 should calculate");
        for _ in 0..1_000 {
            assert_eq!(
                calculate_price(v1_input()).expect("V1 should calculate"),
                expected
            );
        }
    }

    #[test]
    fn markup_matches_prd_and_rounds_half_up() {
        assert_eq!(
            markup(Centimes::new(399_000), BasisPoints::new(3_500)),
            Ok(Centimes::new(538_650))
        );
        // 1 × 15 000 / 10 000 = 1.5 -> 2 (tie away from zero).
        assert_eq!(
            markup(Centimes::new(1), BasisPoints::new(5_000)),
            Ok(Centimes::new(2))
        );
        // 1 × 14 999 / 10 000 = 1.4999 -> 1.
        assert_eq!(
            markup(Centimes::new(1), BasisPoints::new(4_999)),
            Ok(Centimes::new(1))
        );
        assert_eq!(
            markup(Centimes::ZERO, BasisPoints::new(10_000)),
            Ok(Centimes::ZERO)
        );
        assert_eq!(
            markup(Centimes::new(100), BasisPoints::ZERO),
            Ok(Centimes::new(100))
        );
        assert_eq!(
            markup(Centimes::new(-1), BasisPoints::ZERO),
            Err(PricingError::InvalidInput)
        );
        assert_eq!(
            markup(Centimes::new(1), BasisPoints::new(-1)),
            Err(PricingError::InvalidInput)
        );
        assert_eq!(
            markup(Centimes::MAX, BasisPoints::MAX),
            Err(PricingError::Overflow)
        );
    }

    #[test]
    fn volume_tier_unit_price_replaces_p1() {
        let tier = VolumeTier {
            from_qty_m: MilliUnits::new(1_000),
            to_qty_m: Some(MilliUnits::new(3_000)),
            mode: VolumeTierMode::UnitPrice {
                unit_price_c: Centimes::new(50_000),
            },
        };
        let input = PricingInput {
            volume_tier: Some(tier),
            ..base_input()
        };
        let result = calculate_price(input).expect("unit-price tier should calculate");
        assert_eq!(result.p1_c, Centimes::new(135_000));
        assert_eq!(result.volume_tier_price_c, Some(Centimes::new(100_000)));
        assert!(result.volume_tier_applied);
        assert_eq!(result.p2_c, Centimes::new(100_000));

        // Unit price mode replaces P1 even when it raises the price.
        let higher = PricingInput {
            volume_tier: Some(VolumeTier {
                mode: VolumeTierMode::UnitPrice {
                    unit_price_c: Centimes::new(70_000),
                },
                ..tier
            }),
            ..base_input()
        };
        let result = calculate_price(higher).expect("higher unit-price tier should calculate");
        assert_eq!(result.p2_c, Centimes::new(140_000));
        assert!(result.volume_tier_applied);

        // Fractional pricing quantity: 2.5 units × 10 000 c = 25 000 c.
        let fractional = PricingInput {
            qty_in_pricing_unit: MilliUnits::new(2_500),
            volume_tier: Some(VolumeTier {
                from_qty_m: MilliUnits::ZERO,
                to_qty_m: None,
                mode: VolumeTierMode::UnitPrice {
                    unit_price_c: Centimes::new(10_000),
                },
            }),
            ..base_input()
        };
        let result = calculate_price(fractional).expect("fractional tier should calculate");
        assert_eq!(result.p2_c, Centimes::new(25_000));

        // 0.001 unit × 500 c = 0.5 c -> 1 c (half-up).
        let rounded = PricingInput {
            qty_in_pricing_unit: MilliUnits::new(1),
            volume_tier: Some(VolumeTier {
                from_qty_m: MilliUnits::ZERO,
                to_qty_m: None,
                mode: VolumeTierMode::UnitPrice {
                    unit_price_c: Centimes::new(500),
                },
            }),
            ..base_input()
        };
        let result = calculate_price(rounded).expect("rounded tier should calculate");
        assert_eq!(result.p2_c, Centimes::new(1));
    }

    #[test]
    fn volume_tier_band_boundaries_are_inclusive_exclusive() {
        let tier = VolumeTier {
            from_qty_m: MilliUnits::new(1_000),
            to_qty_m: Some(MilliUnits::new(2_000)),
            mode: VolumeTierMode::Margin {
                margin_bp: BasisPoints::new(2_000),
            },
        };
        assert!(tier.contains(MilliUnits::new(1_000)));
        assert!(tier.contains(MilliUnits::new(1_999)));
        assert!(!tier.contains(MilliUnits::new(2_000)));
        assert!(!tier.contains(MilliUnits::new(999)));

        let at_from = PricingInput {
            qty_in_pricing_unit: MilliUnits::new(1_000),
            volume_tier: Some(tier),
            ..base_input()
        };
        assert!(calculate_price(at_from).is_ok());

        let at_to = PricingInput {
            qty_in_pricing_unit: MilliUnits::new(2_000),
            volume_tier: Some(tier),
            ..base_input()
        };
        assert_eq!(calculate_price(at_to), Err(PricingError::TierNotApplicable));
        assert_eq!(
            PricingError::TierNotApplicable.code(),
            "TIER_NOT_APPLICABLE"
        );
    }

    #[test]
    fn volume_tier_margin_recomputes_from_cost() {
        let tier = VolumeTier {
            from_qty_m: MilliUnits::ZERO,
            to_qty_m: None,
            mode: VolumeTierMode::Margin {
                margin_bp: BasisPoints::new(2_000),
            },
        };
        let lower = PricingInput {
            volume_tier: Some(tier),
            ..base_input()
        };
        let result = calculate_price(lower).expect("lower margin tier should calculate");
        assert_eq!(result.p1_c, Centimes::new(135_000));
        assert_eq!(result.volume_tier_price_c, Some(Centimes::new(120_000)));
        assert!(result.volume_tier_applied);
        assert_eq!(result.p2_c, Centimes::new(120_000));

        // A higher tier margin can raise the price (unlike a client override).
        let higher = PricingInput {
            volume_tier: Some(VolumeTier {
                mode: VolumeTierMode::Margin {
                    margin_bp: BasisPoints::new(5_000),
                },
                ..tier
            }),
            ..base_input()
        };
        let result = calculate_price(higher).expect("higher margin tier should calculate");
        assert_eq!(result.p2_c, Centimes::new(150_000));
        assert!(result.volume_tier_applied);

        // Same margin recomputes the same price: no change flag.
        let same = PricingInput {
            volume_tier: Some(VolumeTier {
                mode: VolumeTierMode::Margin {
                    margin_bp: BasisPoints::new(3_500),
                },
                ..tier
            }),
            ..base_input()
        };
        let result = calculate_price(same).expect("same margin tier should calculate");
        assert_eq!(result.volume_tier_price_c, Some(Centimes::new(135_000)));
        assert!(!result.volume_tier_applied);
        assert_eq!(result.p2_c, Centimes::new(135_000));
    }

    #[test]
    fn client_discount_lowers_p2() {
        let discounted = PricingInput {
            client_adjustment: Some(ClientAdjustment::Discount {
                discount_bp: BasisPoints::new(500),
            }),
            ..base_input()
        };
        let result = calculate_price(discounted).expect("client discount should calculate");
        assert_eq!(result.p2_c, Centimes::new(135_000));
        assert_eq!(
            result.client_adjustment_price_c,
            Some(Centimes::new(128_250))
        );
        assert!(result.client_adjustment_applied);
        assert_eq!(result.p3_c, Centimes::new(128_250));

        // Zero discount changes nothing.
        let zero = PricingInput {
            client_adjustment: Some(ClientAdjustment::Discount {
                discount_bp: BasisPoints::ZERO,
            }),
            ..base_input()
        };
        let result = calculate_price(zero).expect("zero client discount should calculate");
        assert_eq!(
            result.client_adjustment_price_c,
            Some(Centimes::new(135_000))
        );
        assert!(!result.client_adjustment_applied);
        assert_eq!(result.p3_c, Centimes::new(135_000));

        // 100 % discount gives a free line.
        let full = PricingInput {
            client_adjustment: Some(ClientAdjustment::Discount {
                discount_bp: BasisPoints::new(10_000),
            }),
            ..base_input()
        };
        let result = calculate_price(full).expect("full client discount should calculate");
        assert_eq!(result.p3_c, Centimes::ZERO);
        assert!(result.client_adjustment_applied);
    }

    #[test]
    fn client_margin_override_never_raises_price() {
        // Lower override: markup(C_line, 2000) = 120 000 < P2 = 135 000.
        let lower = PricingInput {
            client_adjustment: Some(ClientAdjustment::MarginOverride {
                margin_bp: BasisPoints::new(2_000),
            }),
            ..base_input()
        };
        let result = calculate_price(lower).expect("lower override should calculate");
        assert_eq!(
            result.client_adjustment_price_c,
            Some(Centimes::new(120_000))
        );
        assert!(result.client_adjustment_applied);
        assert_eq!(result.p3_c, Centimes::new(120_000));

        // Higher override would raise the price, so P2 is kept.
        let higher = PricingInput {
            client_adjustment: Some(ClientAdjustment::MarginOverride {
                margin_bp: BasisPoints::new(5_000),
            }),
            ..base_input()
        };
        let result = calculate_price(higher).expect("higher override should calculate");
        assert_eq!(
            result.client_adjustment_price_c,
            Some(Centimes::new(150_000))
        );
        assert!(!result.client_adjustment_applied);
        assert_eq!(result.p3_c, Centimes::new(135_000));

        // Equal override is not a change.
        let equal = PricingInput {
            client_adjustment: Some(ClientAdjustment::MarginOverride {
                margin_bp: BasisPoints::new(3_500),
            }),
            ..base_input()
        };
        let result = calculate_price(equal).expect("equal override should calculate");
        assert!(!result.client_adjustment_applied);
        assert_eq!(result.p3_c, Centimes::new(135_000));

        // A volume tier can already be lower than the override; keep the tier.
        let with_tier = PricingInput {
            client_adjustment: Some(ClientAdjustment::MarginOverride {
                margin_bp: BasisPoints::new(2_000),
            }),
            volume_tier: Some(VolumeTier {
                from_qty_m: MilliUnits::ZERO,
                to_qty_m: None,
                mode: VolumeTierMode::UnitPrice {
                    unit_price_c: Centimes::new(50_000),
                },
            }),
            ..base_input()
        };
        let result = calculate_price(with_tier).expect("tier plus override should calculate");
        assert_eq!(result.p2_c, Centimes::new(100_000));
        assert!(!result.client_adjustment_applied);
        assert_eq!(result.p3_c, Centimes::new(100_000));
    }

    #[test]
    fn manual_discount_percent_and_fixed_are_applied() {
        // 5 % of 135 000 = 128 250.
        let percent = PricingInput {
            manual_discount: ManualDiscount::Percent {
                discount_bp: BasisPoints::new(500),
            },
            ..base_input()
        };
        let result = calculate_price(percent).expect("percent discount should calculate");
        assert_eq!(result.p3_c, Centimes::new(135_000));
        assert!(result.manual_discount_applied);
        assert_eq!(result.p4_c, Centimes::new(128_250));

        let zero = PricingInput {
            manual_discount: ManualDiscount::Percent {
                discount_bp: BasisPoints::ZERO,
            },
            ..base_input()
        };
        let result = calculate_price(zero).expect("zero discount should calculate");
        assert!(!result.manual_discount_applied);
        assert_eq!(result.p4_c, Centimes::new(135_000));

        let full = PricingInput {
            manual_discount: ManualDiscount::Percent {
                discount_bp: BasisPoints::new(10_000),
            },
            ..base_input()
        };
        let result = calculate_price(full).expect("full discount should calculate");
        assert!(result.manual_discount_applied);
        assert_eq!(result.p4_c, Centimes::ZERO);

        let fixed = PricingInput {
            manual_discount: ManualDiscount::Fixed {
                amount_c: Centimes::new(35_000),
            },
            ..base_input()
        };
        let result = calculate_price(fixed).expect("fixed discount should calculate");
        assert!(result.manual_discount_applied);
        assert_eq!(result.p4_c, Centimes::new(100_000));

        // Fixed discount never goes below zero.
        let oversized = PricingInput {
            manual_discount: ManualDiscount::Fixed {
                amount_c: Centimes::new(200_000),
            },
            ..base_input()
        };
        let result = calculate_price(oversized).expect("oversized discount should calculate");
        assert!(result.manual_discount_applied);
        assert_eq!(result.p4_c, Centimes::ZERO);

        let no_fixed = PricingInput {
            manual_discount: ManualDiscount::Fixed {
                amount_c: Centimes::ZERO,
            },
            ..base_input()
        };
        let result = calculate_price(no_fixed).expect("zero fixed discount should calculate");
        assert!(!result.manual_discount_applied);
        assert_eq!(result.p4_c, Centimes::new(135_000));
    }

    #[test]
    fn min_charge_then_rounding_matches_prd() {
        // P4 135 000, minimum 200 000 -> P5 200 000; rounding leaves it.
        let raised = PricingInput {
            line_min_charge_c: Centimes::new(200_000),
            rounding_step_c: Some(Centimes::new(5_000)),
            ..base_input()
        };
        let result = calculate_price(raised).expect("min-charge case should calculate");
        assert_eq!(result.p4_c, Centimes::new(135_000));
        assert!(result.min_charge_applied);
        assert_eq!(result.p5_c, Centimes::new(200_000));
        assert_eq!(result.p_rounded_c, Centimes::new(200_000));

        // Minimum below P4 changes nothing.
        let not_raised = PricingInput {
            line_min_charge_c: Centimes::new(100_000),
            rounding_step_c: Some(Centimes::new(5_000)),
            ..base_input()
        };
        let result = calculate_price(not_raised).expect("below-min case should calculate");
        assert!(!result.min_charge_applied);
        assert_eq!(result.p5_c, Centimes::new(135_000));
        assert_eq!(result.p_rounded_c, Centimes::new(135_000));

        // V1 P5 511 718 rounds down to 510 000 at 5 000 and 10 000.
        let v1_5k = calculate_price(v1_input()).expect("V1 should calculate");
        assert_eq!(v1_5k.p5_c, Centimes::new(511_718));
        assert_eq!(v1_5k.p_rounded_c, Centimes::new(510_000));
        let v1_10k = calculate_price(PricingInput {
            rounding_step_c: Some(Centimes::new(10_000)),
            ..v1_input()
        })
        .expect("V1 at 10 000 should calculate");
        assert_eq!(v1_10k.p_rounded_c, Centimes::new(510_000));

        // No rounding keeps P5.
        let unrounded = calculate_price(PricingInput {
            rounding_step_c: None,
            ..v1_input()
        })
        .expect("unrounded V1 should calculate");
        assert_eq!(unrounded.p_rounded_c, Centimes::new(511_718));

        // Half-up tie: P5 2 500 -> 5 000; 2 499 -> 0.
        let tie = calculate_price(PricingInput {
            materials_cost_c: Centimes::ZERO,
            operations_cost_c: Centimes::ZERO,
            margin_bp: BasisPoints::ZERO,
            qty_in_pricing_unit: MilliUnits::new(1_000),
            line_min_charge_c: Centimes::new(2_500),
            rounding_step_c: Some(Centimes::new(5_000)),
            ..base_input()
        })
        .expect("tie case should calculate");
        assert_eq!(tie.p5_c, Centimes::new(2_500));
        assert_eq!(tie.p_rounded_c, Centimes::new(5_000));

        let below_tie = calculate_price(PricingInput {
            materials_cost_c: Centimes::ZERO,
            operations_cost_c: Centimes::ZERO,
            margin_bp: BasisPoints::ZERO,
            qty_in_pricing_unit: MilliUnits::new(1_000),
            line_min_charge_c: Centimes::new(2_499),
            rounding_step_c: Some(Centimes::new(5_000)),
            ..base_input()
        })
        .expect("below-tie case should calculate");
        assert_eq!(below_tie.p5_c, Centimes::new(2_499));
        assert_eq!(below_tie.p_rounded_c, Centimes::ZERO);
    }

    #[test]
    fn override_replaces_final_price_and_floor_is_checked() {
        // V1 P_rounded 510 000, override 400 000 -> 25 bp, below the 1 500 bp floor.
        let result = calculate_price(PricingInput {
            price_override_c: Some(Centimes::new(400_000)),
            ..v1_input()
        })
        .expect("override should calculate");
        assert_eq!(result.p_rounded_c, Centimes::new(510_000));
        assert!(result.price_override_applied);
        assert_eq!(result.p_final_c, Centimes::new(400_000));
        assert_eq!(result.effective_margin_bp, Some(BasisPoints::new(25)));
        assert!(result.below_margin_floor);

        // Override equal to the rounded price is still recorded as applied.
        let equal = calculate_price(PricingInput {
            price_override_c: Some(Centimes::new(510_000)),
            ..v1_input()
        })
        .expect("equal override should calculate");
        assert!(equal.price_override_applied);
        assert_eq!(equal.p_final_c, Centimes::new(510_000));
        assert_eq!(equal.effective_margin_bp, Some(BasisPoints::new(2_176)));
        assert!(!equal.below_margin_floor);

        // Zero override: margin undefined and below a positive floor.
        let zero = calculate_price(PricingInput {
            price_override_c: Some(Centimes::ZERO),
            ..v1_input()
        })
        .expect("zero override should calculate");
        assert_eq!(zero.p_final_c, Centimes::ZERO);
        assert_eq!(zero.effective_margin_bp, None);
        assert!(zero.below_margin_floor);

        // Override below cost gives a negative margin.
        let below_cost = calculate_price(PricingInput {
            price_override_c: Some(Centimes::new(300_000)),
            ..v1_input()
        })
        .expect("below-cost override should calculate");
        assert_eq!(
            below_cost.effective_margin_bp,
            Some(BasisPoints::new(-3_300))
        );
        assert!(below_cost.below_margin_floor);
    }

    #[test]
    fn effective_margin_bp_matches_prd_floor_formula() {
        assert_eq!(
            effective_margin_bp(Centimes::new(510_000), Centimes::new(399_000)),
            Ok(Some(BasisPoints::new(2_176)))
        );
        assert_eq!(
            effective_margin_bp(Centimes::new(400_000), Centimes::new(399_000)),
            Ok(Some(BasisPoints::new(25)))
        );
        assert_eq!(
            effective_margin_bp(Centimes::new(100), Centimes::ZERO),
            Ok(Some(BasisPoints::new(10_000)))
        );
        assert_eq!(
            effective_margin_bp(Centimes::new(100), Centimes::new(100)),
            Ok(Some(BasisPoints::ZERO))
        );
        assert_eq!(
            effective_margin_bp(Centimes::new(100), Centimes::new(150)),
            Ok(Some(BasisPoints::new(-5_000)))
        );
        assert_eq!(
            effective_margin_bp(Centimes::ZERO, Centimes::new(100)),
            Ok(None)
        );
        assert_eq!(
            effective_margin_bp(Centimes::new(-1), Centimes::ZERO),
            Err(PricingError::InvalidInput)
        );
        assert_eq!(
            effective_margin_bp(Centimes::new(1), Centimes::MAX),
            Err(PricingError::Overflow)
        );
    }

    #[test]
    fn margin_floor_comparison_handles_undefined_margin() {
        assert!(!is_below_margin_floor(
            Some(BasisPoints::new(2_176)),
            BasisPoints::new(1_500)
        ));
        assert!(is_below_margin_floor(
            Some(BasisPoints::new(1_200)),
            BasisPoints::new(1_500)
        ));
        assert!(is_below_margin_floor(None, BasisPoints::new(1_500)));
        assert!(!is_below_margin_floor(None, BasisPoints::ZERO));
        assert!(!is_below_margin_floor(
            Some(BasisPoints::ZERO),
            BasisPoints::ZERO
        ));
    }

    #[test]
    fn rounding_is_step_aligned_and_monotonic() {
        let samples = [
            0_i64, 1, 2_499, 2_500, 2_501, 4_999, 5_000, 511_718, 1_000_000,
        ];
        for step in [5_000_i64, 10_000] {
            let mut previous = 0_i64;
            for p5 in samples {
                let result = calculate_price(PricingInput {
                    materials_cost_c: Centimes::ZERO,
                    operations_cost_c: Centimes::ZERO,
                    margin_bp: BasisPoints::ZERO,
                    qty_in_pricing_unit: MilliUnits::new(1_000),
                    line_min_charge_c: Centimes::new(p5),
                    rounding_step_c: Some(Centimes::new(step)),
                    ..base_input()
                })
                .expect("rounding sample should calculate");
                assert_eq!(result.p5_c, Centimes::new(p5));
                assert_eq!(result.p_rounded_c.raw() % step, 0);
                assert!((result.p_rounded_c.raw() - p5).abs() <= step / 2);
                assert!(result.p_rounded_c.raw() >= previous);
                previous = result.p_rounded_c.raw();
            }
        }
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let base = base_input();
        let invalid = [
            PricingInput {
                materials_cost_c: Centimes::new(-1),
                ..base
            },
            PricingInput {
                operations_cost_c: Centimes::new(-1),
                ..base
            },
            PricingInput {
                margin_bp: BasisPoints::new(-1),
                ..base
            },
            PricingInput {
                qty_in_pricing_unit: MilliUnits::ZERO,
                ..base
            },
            PricingInput {
                qty_in_pricing_unit: MilliUnits::new(-1),
                ..base
            },
            PricingInput {
                line_min_charge_c: Centimes::new(-1),
                ..base
            },
            PricingInput {
                margin_floor_bp: BasisPoints::new(-1),
                ..base
            },
            PricingInput {
                price_override_c: Some(Centimes::new(-1)),
                ..base
            },
            PricingInput {
                rounding_step_c: Some(Centimes::ZERO),
                ..base
            },
            PricingInput {
                rounding_step_c: Some(Centimes::new(-5_000)),
                ..base
            },
            PricingInput {
                rounding_step_c: Some(Centimes::new(3_000)),
                ..base
            },
            PricingInput {
                manual_discount: ManualDiscount::Percent {
                    discount_bp: BasisPoints::new(10_001),
                },
                ..base
            },
            PricingInput {
                manual_discount: ManualDiscount::Percent {
                    discount_bp: BasisPoints::new(-1),
                },
                ..base
            },
            PricingInput {
                manual_discount: ManualDiscount::Fixed {
                    amount_c: Centimes::new(-1),
                },
                ..base
            },
            PricingInput {
                client_adjustment: Some(ClientAdjustment::Discount {
                    discount_bp: BasisPoints::new(10_001),
                }),
                ..base
            },
            PricingInput {
                client_adjustment: Some(ClientAdjustment::Discount {
                    discount_bp: BasisPoints::new(-1),
                }),
                ..base
            },
            PricingInput {
                client_adjustment: Some(ClientAdjustment::MarginOverride {
                    margin_bp: BasisPoints::new(-1),
                }),
                ..base
            },
            PricingInput {
                volume_tier: Some(VolumeTier {
                    from_qty_m: MilliUnits::new(-1),
                    to_qty_m: None,
                    mode: VolumeTierMode::Margin {
                        margin_bp: BasisPoints::new(2_000),
                    },
                }),
                ..base
            },
            PricingInput {
                volume_tier: Some(VolumeTier {
                    from_qty_m: MilliUnits::new(1_000),
                    to_qty_m: Some(MilliUnits::new(1_000)),
                    mode: VolumeTierMode::Margin {
                        margin_bp: BasisPoints::new(2_000),
                    },
                }),
                ..base
            },
            PricingInput {
                volume_tier: Some(VolumeTier {
                    from_qty_m: MilliUnits::ZERO,
                    to_qty_m: None,
                    mode: VolumeTierMode::UnitPrice {
                        unit_price_c: Centimes::new(-1),
                    },
                }),
                ..base
            },
            PricingInput {
                volume_tier: Some(VolumeTier {
                    from_qty_m: MilliUnits::ZERO,
                    to_qty_m: None,
                    mode: VolumeTierMode::Margin {
                        margin_bp: BasisPoints::new(-1),
                    },
                }),
                ..base
            },
        ];
        for input in invalid {
            assert_eq!(
                calculate_price(input),
                Err(PricingError::InvalidInput),
                "expected InvalidInput for {input:?}"
            );
        }
        assert_eq!(PricingError::InvalidInput.code(), "INVALID_INPUT");
    }

    #[test]
    fn overflow_is_reported() {
        // Cost sum exceeds i64.
        assert_eq!(
            calculate_price(PricingInput {
                materials_cost_c: Centimes::MAX,
                operations_cost_c: Centimes::new(1),
                ..base_input()
            }),
            Err(PricingError::Overflow)
        );

        // Markup exceeds i64.
        assert_eq!(
            calculate_price(PricingInput {
                materials_cost_c: Centimes::MAX,
                margin_bp: BasisPoints::MAX,
                ..base_input()
            }),
            Err(PricingError::Overflow)
        );

        // Unit-price tier exceeds i64.
        assert_eq!(
            calculate_price(PricingInput {
                qty_in_pricing_unit: MilliUnits::MAX,
                volume_tier: Some(VolumeTier {
                    from_qty_m: MilliUnits::ZERO,
                    to_qty_m: None,
                    mode: VolumeTierMode::UnitPrice {
                        unit_price_c: Centimes::MAX,
                    },
                }),
                ..base_input()
            }),
            Err(PricingError::Overflow)
        );

        assert_eq!(PricingError::Overflow.code(), "OVERFLOW");
    }
}
