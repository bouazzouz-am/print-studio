//! Operation cost calculation and printed-area helpers (PRD §4.1, §7.5).
//!
//! An operation's units are derived from its rule in milli-units of the
//! operation's base unit (`printed_area` in milli-m², `per_piece` in
//! milli-pieces, `perimeter_m`/`length_m` in milli-metres, `hours` in
//! milli-hours, `fixed` as one unit). The cost is
//! `max(round_half_up(units_milli × rate_c / 1000), min_charge_c)`: rates are
//! centimes per whole base unit, so the milli-unit product is divided by 1 000
//! with half-up rounding before the minimum charge is applied. All arithmetic
//! is checked integer math on `i128` intermediates; no floats.

use crate::num::{Centimes, MilliUnits, Millimetres};
use crate::rounding::{div_ceil, mul_div_round_half_up};

const MILLI_UNITS_PER_UNIT: i128 = 1_000;
const MM2_PER_MILLI_M2: i128 = 1_000;
const FIXED_UNITS_MILLI: i64 = 1_000;

/// Units rule for an operation (PRD §7.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitsRule {
    /// Printed area in milli-m²: `ceil(w × h × qty / 1000) × sides`.
    PrintedArea {
        /// Piece width `w`, mm.
        piece_width_mm: Millimetres,
        /// Piece height `h`, mm.
        piece_height_mm: Millimetres,
        /// Number of pieces (positive count).
        qty: i64,
        /// Printed sides (1 single-sided, 2 double-sided; positive).
        sides: i64,
    },
    /// One unit per produced piece.
    PerPiece {
        /// Number of pieces (positive count).
        qty: i64,
    },
    /// Piece perimeter in metres: `2 × (w + h) × qty`, in milli-metres.
    PerimeterM {
        /// Piece width `w`, mm.
        piece_width_mm: Millimetres,
        /// Piece height `h`, mm.
        piece_height_mm: Millimetres,
        /// Number of pieces (positive count).
        qty: i64,
    },
    /// Linear length in metres: `length_mm × qty`, in milli-metres.
    LengthM {
        /// Linear length per piece, mm.
        length_mm: Millimetres,
        /// Number of pieces (positive count).
        qty: i64,
    },
    /// Labour/machine time in milli-hours (for example `1.5 h = 1 500`).
    Hours {
        /// Total hours in milli-hours (positive).
        hours_milli: MilliUnits,
    },
    /// A fixed amount, billed as one unit before the minimum charge.
    Fixed,
}

impl UnitsRule {
    /// Stable rule code matching the PRD `units_rule` values.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::PrintedArea { .. } => "printed_area",
            Self::PerPiece { .. } => "per_piece",
            Self::PerimeterM { .. } => "perimeter_m",
            Self::LengthM { .. } => "length_m",
            Self::Hours { .. } => "hours",
            Self::Fixed => "fixed",
        }
    }
}

/// Typed errors for operation calculations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationError {
    /// An input is out of range (non-positive dimensions/count/sides/hours,
    /// or negative rate/minimum charge).
    InvalidInput,
    /// An intermediate or result does not fit in `i64`/`i128`.
    Overflow,
}

impl OperationError {
    /// Stable error code for breakdowns and UI messages.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "INVALID_INPUT",
            Self::Overflow => "OVERFLOW",
        }
    }
}

/// Inputs for one operation cost calculation (PRD §7.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationInput {
    /// How the operation's units are derived.
    pub rule: UnitsRule,
    /// Rate in centimes per whole base unit (for example centimes per m² or per piece).
    pub rate_c: Centimes,
    /// Minimum charge in centimes (`op_min_charge_c`).
    pub min_charge_c: Centimes,
}

/// Full calculation snapshot for an operation line (stored in the breakdown).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationBreakdown {
    /// Rule and its inputs.
    pub rule: UnitsRule,
    /// Derived units in milli-units of the operation's base unit.
    pub units_milli: MilliUnits,
    /// Rate in centimes per whole base unit.
    pub rate_c: Centimes,
    /// `round_half_up(units_milli × rate_c / 1000)` before the minimum charge.
    pub computed_cost_c: Centimes,
    /// Minimum charge in centimes.
    pub min_charge_c: Centimes,
    /// `true` when the minimum charge raised the computed cost.
    pub min_charge_applied: bool,
    /// Final operation cost: `max(computed_cost_c, min_charge_c)`.
    pub cost_c: Centimes,
}

fn to_i64(value: i128) -> Result<i64, OperationError> {
    i64::try_from(value).map_err(|_| OperationError::Overflow)
}

/// Computes the area in milli-m² per PRD §4.1:
/// `area_milli_m2 = ceil(width_mm × height_mm × qty / 1000)`.
///
/// # Errors
/// - [`OperationError::InvalidInput`] for non-positive width, height or qty.
/// - [`OperationError::Overflow`] when an intermediate or the result overflows.
pub fn area_milli_m2(
    piece_width_mm: Millimetres,
    piece_height_mm: Millimetres,
    qty: i64,
) -> Result<MilliUnits, OperationError> {
    let width = piece_width_mm.raw();
    let height = piece_height_mm.raw();
    if width <= 0 || height <= 0 || qty <= 0 {
        return Err(OperationError::InvalidInput);
    }
    let product = i128::from(width)
        .checked_mul(i128::from(height))
        .ok_or(OperationError::Overflow)?
        .checked_mul(i128::from(qty))
        .ok_or(OperationError::Overflow)?;
    let area = div_ceil(product, MM2_PER_MILLI_M2).ok_or(OperationError::Overflow)?;
    Ok(MilliUnits::new(to_i64(area)?))
}

/// Computes printed area in milli-m² including sides (PRD §7.4–7.5):
/// `ceil(width_mm × height_mm × qty / 1000) × sides`.
///
/// The base area is rounded up first and then multiplied by `sides`, matching
/// "print operation units × 2" for double-sided printing.
///
/// # Errors
/// - [`OperationError::InvalidInput`] for non-positive dimensions, qty or sides.
/// - [`OperationError::Overflow`] when an intermediate or the result overflows.
pub fn printed_area_milli_m2(
    piece_width_mm: Millimetres,
    piece_height_mm: Millimetres,
    qty: i64,
    sides: i64,
) -> Result<MilliUnits, OperationError> {
    if sides <= 0 {
        return Err(OperationError::InvalidInput);
    }
    let area = area_milli_m2(piece_width_mm, piece_height_mm, qty)?;
    let total = i128::from(area.raw())
        .checked_mul(i128::from(sides))
        .ok_or(OperationError::Overflow)?;
    Ok(MilliUnits::new(to_i64(total)?))
}

/// Computes piece perimeter in milli-metres (mm = milli-m):
/// `2 × (width_mm + height_mm) × qty`.
///
/// # Errors
/// - [`OperationError::InvalidInput`] for non-positive dimensions or qty.
/// - [`OperationError::Overflow`] when an intermediate or the result overflows.
pub fn perimeter_milli_m(
    piece_width_mm: Millimetres,
    piece_height_mm: Millimetres,
    qty: i64,
) -> Result<MilliUnits, OperationError> {
    let width = piece_width_mm.raw();
    let height = piece_height_mm.raw();
    if width <= 0 || height <= 0 || qty <= 0 {
        return Err(OperationError::InvalidInput);
    }
    let total = i128::from(width)
        .checked_add(i128::from(height))
        .ok_or(OperationError::Overflow)?
        .checked_mul(2)
        .ok_or(OperationError::Overflow)?
        .checked_mul(i128::from(qty))
        .ok_or(OperationError::Overflow)?;
    Ok(MilliUnits::new(to_i64(total)?))
}

/// Computes linear length in milli-metres (mm = milli-m):
/// `length_mm × qty`.
///
/// # Errors
/// - [`OperationError::InvalidInput`] for non-positive length or qty.
/// - [`OperationError::Overflow`] when the result overflows.
pub fn length_milli_m(length_mm: Millimetres, qty: i64) -> Result<MilliUnits, OperationError> {
    let length = length_mm.raw();
    if length <= 0 || qty <= 0 {
        return Err(OperationError::InvalidInput);
    }
    let total = i128::from(length)
        .checked_mul(i128::from(qty))
        .ok_or(OperationError::Overflow)?;
    Ok(MilliUnits::new(to_i64(total)?))
}

/// Derives operation units in milli-units for the given rule (PRD §7.5).
///
/// # Errors
/// - [`OperationError::InvalidInput`] for non-positive rule inputs.
/// - [`OperationError::Overflow`] when an intermediate or the result overflows.
pub fn operation_units(rule: UnitsRule) -> Result<MilliUnits, OperationError> {
    match rule {
        UnitsRule::PrintedArea {
            piece_width_mm,
            piece_height_mm,
            qty,
            sides,
        } => printed_area_milli_m2(piece_width_mm, piece_height_mm, qty, sides),
        UnitsRule::PerPiece { qty } => {
            if qty <= 0 {
                return Err(OperationError::InvalidInput);
            }
            let units = i128::from(qty)
                .checked_mul(MILLI_UNITS_PER_UNIT)
                .ok_or(OperationError::Overflow)?;
            Ok(MilliUnits::new(to_i64(units)?))
        }
        UnitsRule::PerimeterM {
            piece_width_mm,
            piece_height_mm,
            qty,
        } => perimeter_milli_m(piece_width_mm, piece_height_mm, qty),
        UnitsRule::LengthM { length_mm, qty } => length_milli_m(length_mm, qty),
        UnitsRule::Hours { hours_milli } => {
            if hours_milli.raw() <= 0 {
                return Err(OperationError::InvalidInput);
            }
            Ok(hours_milli)
        }
        UnitsRule::Fixed => Ok(MilliUnits::new(FIXED_UNITS_MILLI)),
    }
}

/// Computes an operation's cost per PRD §7.5:
/// `op_cost = max(round_half_up(units_milli × rate_c / 1000), min_charge_c)`.
///
/// # Errors
/// - [`OperationError::InvalidInput`] for non-positive rule inputs or a
///   negative rate/minimum charge.
/// - [`OperationError::Overflow`] when an intermediate or the result overflows.
pub fn calculate_operation(input: OperationInput) -> Result<OperationBreakdown, OperationError> {
    if input.rate_c.raw() < 0 || input.min_charge_c.raw() < 0 {
        return Err(OperationError::InvalidInput);
    }

    let units = operation_units(input.rule)?;
    let computed = mul_div_round_half_up(
        i128::from(units.raw()),
        i128::from(input.rate_c.raw()),
        MILLI_UNITS_PER_UNIT,
    )
    .ok_or(OperationError::Overflow)?;
    let computed_cost = Centimes::new(to_i64(computed)?);

    let min_charge = input.min_charge_c;
    let min_charge_applied = computed_cost.raw() < min_charge.raw();
    let cost = if min_charge_applied {
        min_charge
    } else {
        computed_cost
    };

    Ok(OperationBreakdown {
        rule: input.rule,
        units_milli: units,
        rate_c: input.rate_c,
        computed_cost_c: computed_cost,
        min_charge_c: min_charge,
        min_charge_applied,
        cost_c: cost,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v1_print_and_finish_operations() {
        // V1 print op: printed area 6.000 m² × 15 000 c/m² = 90 000 c.
        let print = calculate_operation(OperationInput {
            rule: UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::new(3_000),
                piece_height_mm: Millimetres::new(1_000),
                qty: 2,
                sides: 1,
            },
            rate_c: Centimes::new(15_000),
            min_charge_c: Centimes::ZERO,
        })
        .expect("V1 print operation should calculate");
        assert_eq!(print.rule.code(), "printed_area");
        assert_eq!(print.units_milli, MilliUnits::new(6_000));
        assert_eq!(print.computed_cost_c, Centimes::new(90_000));
        assert_eq!(print.min_charge_c, Centimes::ZERO);
        assert!(!print.min_charge_applied);
        assert_eq!(print.cost_c, Centimes::new(90_000));

        // V1 finishing: 2 pieces × 4 000 c/piece = 8 000 c.
        let finish = calculate_operation(OperationInput {
            rule: UnitsRule::PerPiece { qty: 2 },
            rate_c: Centimes::new(4_000),
            min_charge_c: Centimes::ZERO,
        })
        .expect("V1 finishing operation should calculate");
        assert_eq!(finish.rule.code(), "per_piece");
        assert_eq!(finish.units_milli, MilliUnits::new(2_000));
        assert_eq!(finish.computed_cost_c, Centimes::new(8_000));
        assert!(!finish.min_charge_applied);
        assert_eq!(finish.cost_c, Centimes::new(8_000));

        // Double-sided printing doubles the print units; finishing is unchanged.
        let double_sided = calculate_operation(OperationInput {
            rule: UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::new(3_000),
                piece_height_mm: Millimetres::new(1_000),
                qty: 2,
                sides: 2,
            },
            rate_c: Centimes::new(15_000),
            min_charge_c: Centimes::ZERO,
        })
        .expect("double-sided print operation should calculate");
        assert_eq!(double_sided.units_milli, MilliUnits::new(12_000));
        assert_eq!(double_sided.computed_cost_c, Centimes::new(180_000));
        assert_eq!(double_sided.cost_c, Centimes::new(180_000));
    }

    #[test]
    fn printed_area_helper_matches_prd_formula() {
        // PRD §4.1: area_milli_m2 = ceil(w × h × qty / 1000).
        assert_eq!(
            area_milli_m2(Millimetres::new(3_000), Millimetres::new(1_000), 2),
            Ok(MilliUnits::new(6_000))
        );
        // 333 × 333 = 110 889 mm² -> 110.889 milli-m² -> ceil = 111.
        assert_eq!(
            area_milli_m2(Millimetres::new(333), Millimetres::new(333), 1),
            Ok(MilliUnits::new(111))
        );
        // Any positive area is at least 1 milli-m².
        assert_eq!(
            area_milli_m2(Millimetres::new(1), Millimetres::new(1), 1),
            Ok(MilliUnits::new(1))
        );
        assert_eq!(
            area_milli_m2(Millimetres::new(1_000), Millimetres::new(1_000), 1),
            Ok(MilliUnits::new(1_000))
        );

        // Sides multiply the already-rounded base area.
        assert_eq!(
            printed_area_milli_m2(Millimetres::new(3_000), Millimetres::new(1_000), 2, 1),
            Ok(MilliUnits::new(6_000))
        );
        assert_eq!(
            printed_area_milli_m2(Millimetres::new(3_000), Millimetres::new(1_000), 2, 2),
            Ok(MilliUnits::new(12_000))
        );
        assert_eq!(
            printed_area_milli_m2(Millimetres::new(333), Millimetres::new(333), 1, 2),
            Ok(MilliUnits::new(222))
        );
        // Base area rounds up to 1 first, then doubles to 2 (not ceil(2/1000) = 1).
        assert_eq!(
            printed_area_milli_m2(Millimetres::new(1), Millimetres::new(1), 1, 2),
            Ok(MilliUnits::new(2))
        );
    }

    #[test]
    fn perimeter_m_and_length_m_rules() {
        // Banner 3000×1000 mm: perimeter 8 m per piece, 16 m for 2 pieces.
        let perimeter = calculate_operation(OperationInput {
            rule: UnitsRule::PerimeterM {
                piece_width_mm: Millimetres::new(3_000),
                piece_height_mm: Millimetres::new(1_000),
                qty: 2,
            },
            rate_c: Centimes::new(500),
            min_charge_c: Centimes::ZERO,
        })
        .expect("perimeter operation should calculate");
        assert_eq!(perimeter.rule.code(), "perimeter_m");
        assert_eq!(perimeter.units_milli, MilliUnits::new(16_000));
        assert_eq!(perimeter.computed_cost_c, Centimes::new(8_000));
        assert_eq!(perimeter.cost_c, Centimes::new(8_000));

        // 1000×500 mm piece: perimeter 3 m.
        assert_eq!(
            operation_units(UnitsRule::PerimeterM {
                piece_width_mm: Millimetres::new(1_000),
                piece_height_mm: Millimetres::new(500),
                qty: 1,
            }),
            Ok(MilliUnits::new(3_000))
        );

        // Length: 3 m per piece × 2 pieces = 6 m.
        let length = calculate_operation(OperationInput {
            rule: UnitsRule::LengthM {
                length_mm: Millimetres::new(3_000),
                qty: 2,
            },
            rate_c: Centimes::new(500),
            min_charge_c: Centimes::ZERO,
        })
        .expect("length operation should calculate");
        assert_eq!(length.rule.code(), "length_m");
        assert_eq!(length.units_milli, MilliUnits::new(6_000));
        assert_eq!(length.computed_cost_c, Centimes::new(3_000));
        assert_eq!(length.cost_c, Centimes::new(3_000));

        // 1.5 m × 3 pieces = 4.5 m; 4 500 × 250 / 1 000 = 1 125 c.
        let fractional = calculate_operation(OperationInput {
            rule: UnitsRule::LengthM {
                length_mm: Millimetres::new(1_500),
                qty: 3,
            },
            rate_c: Centimes::new(250),
            min_charge_c: Centimes::ZERO,
        })
        .expect("fractional length should calculate");
        assert_eq!(fractional.units_milli, MilliUnits::new(4_500));
        assert_eq!(fractional.computed_cost_c, Centimes::new(1_125));
        assert_eq!(fractional.cost_c, Centimes::new(1_125));
    }

    #[test]
    fn hours_rule_uses_milli_hours() {
        // 1.5 h at 2 000 DA/h (200 000 c/h) = 300 000 c.
        let hours = calculate_operation(OperationInput {
            rule: UnitsRule::Hours {
                hours_milli: MilliUnits::new(1_500),
            },
            rate_c: Centimes::new(200_000),
            min_charge_c: Centimes::ZERO,
        })
        .expect("hours operation should calculate");
        assert_eq!(hours.rule.code(), "hours");
        assert_eq!(hours.units_milli, MilliUnits::new(1_500));
        assert_eq!(hours.computed_cost_c, Centimes::new(300_000));
        assert_eq!(hours.cost_c, Centimes::new(300_000));

        // Half-up rounding on milli-hour products: 1 × 500 / 1000 = 0.5 -> 1.
        let half = calculate_operation(OperationInput {
            rule: UnitsRule::Hours {
                hours_milli: MilliUnits::new(1),
            },
            rate_c: Centimes::new(500),
            min_charge_c: Centimes::ZERO,
        })
        .expect("rounding case should calculate");
        assert_eq!(half.computed_cost_c, Centimes::new(1));
        assert_eq!(half.cost_c, Centimes::new(1));

        // 1 × 499 / 1000 = 0.499 -> 0.
        let below_half = calculate_operation(OperationInput {
            rule: UnitsRule::Hours {
                hours_milli: MilliUnits::new(1),
            },
            rate_c: Centimes::new(499),
            min_charge_c: Centimes::ZERO,
        })
        .expect("rounding case should calculate");
        assert_eq!(below_half.computed_cost_c, Centimes::ZERO);
        assert_eq!(below_half.cost_c, Centimes::ZERO);

        // 3 × 500 / 1000 = 1.5 -> 2 (tie away from zero).
        let tie = calculate_operation(OperationInput {
            rule: UnitsRule::Hours {
                hours_milli: MilliUnits::new(3),
            },
            rate_c: Centimes::new(500),
            min_charge_c: Centimes::ZERO,
        })
        .expect("tie case should calculate");
        assert_eq!(tie.computed_cost_c, Centimes::new(2));
    }

    #[test]
    fn fixed_rule_uses_one_unit_and_min_charge() {
        let fixed = calculate_operation(OperationInput {
            rule: UnitsRule::Fixed,
            rate_c: Centimes::new(25_000),
            min_charge_c: Centimes::ZERO,
        })
        .expect("fixed operation should calculate");
        assert_eq!(fixed.rule.code(), "fixed");
        assert_eq!(fixed.units_milli, MilliUnits::new(1_000));
        assert_eq!(fixed.computed_cost_c, Centimes::new(25_000));
        assert!(!fixed.min_charge_applied);
        assert_eq!(fixed.cost_c, Centimes::new(25_000));

        let raised = calculate_operation(OperationInput {
            rule: UnitsRule::Fixed,
            rate_c: Centimes::new(25_000),
            min_charge_c: Centimes::new(30_000),
        })
        .expect("fixed operation with min charge should calculate");
        assert_eq!(raised.computed_cost_c, Centimes::new(25_000));
        assert_eq!(raised.min_charge_c, Centimes::new(30_000));
        assert!(raised.min_charge_applied);
        assert_eq!(raised.cost_c, Centimes::new(30_000));

        // Equal to the minimum: not "applied" because the cost is unchanged.
        let equal = calculate_operation(OperationInput {
            rule: UnitsRule::Fixed,
            rate_c: Centimes::new(25_000),
            min_charge_c: Centimes::new(25_000),
        })
        .expect("fixed operation at min charge should calculate");
        assert!(!equal.min_charge_applied);
        assert_eq!(equal.cost_c, Centimes::new(25_000));

        let zero = calculate_operation(OperationInput {
            rule: UnitsRule::Fixed,
            rate_c: Centimes::ZERO,
            min_charge_c: Centimes::ZERO,
        })
        .expect("zero fixed operation should calculate");
        assert_eq!(zero.cost_c, Centimes::ZERO);
        assert!(!zero.min_charge_applied);
    }

    #[test]
    fn min_charge_applies_after_rounding() {
        let below = calculate_operation(OperationInput {
            rule: UnitsRule::PerPiece { qty: 1 },
            rate_c: Centimes::new(4_000),
            min_charge_c: Centimes::new(10_000),
        })
        .expect("min-charge case should calculate");
        assert_eq!(below.computed_cost_c, Centimes::new(4_000));
        assert!(below.min_charge_applied);
        assert_eq!(below.cost_c, Centimes::new(10_000));

        let above = calculate_operation(OperationInput {
            rule: UnitsRule::PerPiece { qty: 3 },
            rate_c: Centimes::new(4_000),
            min_charge_c: Centimes::new(10_000),
        })
        .expect("above-min case should calculate");
        assert_eq!(above.computed_cost_c, Centimes::new(12_000));
        assert!(!above.min_charge_applied);
        assert_eq!(above.cost_c, Centimes::new(12_000));

        // Rounding happens before the minimum-charge comparison:
        // 1 milli-m² × 500 c/m² / 1000 = 0.5 -> 1 c, so min 1 c is not applied.
        let rounded = calculate_operation(OperationInput {
            rule: UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::new(1),
                piece_height_mm: Millimetres::new(1),
                qty: 1,
                sides: 1,
            },
            rate_c: Centimes::new(500),
            min_charge_c: Centimes::new(1),
        })
        .expect("rounded min-charge case should calculate");
        assert_eq!(rounded.units_milli, MilliUnits::new(1));
        assert_eq!(rounded.computed_cost_c, Centimes::new(1));
        assert!(!rounded.min_charge_applied);
        assert_eq!(rounded.cost_c, Centimes::new(1));

        let rounded_raised = calculate_operation(OperationInput {
            rule: UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::new(1),
                piece_height_mm: Millimetres::new(1),
                qty: 1,
                sides: 1,
            },
            rate_c: Centimes::new(500),
            min_charge_c: Centimes::new(2),
        })
        .expect("rounded raised min-charge case should calculate");
        assert_eq!(rounded_raised.computed_cost_c, Centimes::new(1));
        assert!(rounded_raised.min_charge_applied);
        assert_eq!(rounded_raised.cost_c, Centimes::new(2));
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let invalid_rules = [
            UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::ZERO,
                piece_height_mm: Millimetres::new(1_000),
                qty: 1,
                sides: 1,
            },
            UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::new(1_000),
                piece_height_mm: Millimetres::new(-1),
                qty: 1,
                sides: 1,
            },
            UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::new(1_000),
                piece_height_mm: Millimetres::new(1_000),
                qty: 0,
                sides: 1,
            },
            UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::new(1_000),
                piece_height_mm: Millimetres::new(1_000),
                qty: 1,
                sides: 0,
            },
            UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::new(1_000),
                piece_height_mm: Millimetres::new(1_000),
                qty: 1,
                sides: -2,
            },
            UnitsRule::PerPiece { qty: 0 },
            UnitsRule::PerPiece { qty: -1 },
            UnitsRule::PerimeterM {
                piece_width_mm: Millimetres::ZERO,
                piece_height_mm: Millimetres::new(1_000),
                qty: 1,
            },
            UnitsRule::PerimeterM {
                piece_width_mm: Millimetres::new(1_000),
                piece_height_mm: Millimetres::new(1_000),
                qty: 0,
            },
            UnitsRule::LengthM {
                length_mm: Millimetres::ZERO,
                qty: 1,
            },
            UnitsRule::LengthM {
                length_mm: Millimetres::new(1_000),
                qty: 0,
            },
            UnitsRule::Hours {
                hours_milli: MilliUnits::ZERO,
            },
            UnitsRule::Hours {
                hours_milli: MilliUnits::new(-1),
            },
        ];
        for rule in invalid_rules {
            assert_eq!(
                calculate_operation(OperationInput {
                    rule,
                    rate_c: Centimes::new(1_000),
                    min_charge_c: Centimes::ZERO,
                }),
                Err(OperationError::InvalidInput),
                "expected InvalidInput for {rule:?}"
            );
        }

        let valid_rule = UnitsRule::PerPiece { qty: 1 };
        assert_eq!(
            calculate_operation(OperationInput {
                rule: valid_rule,
                rate_c: Centimes::new(-1),
                min_charge_c: Centimes::ZERO,
            }),
            Err(OperationError::InvalidInput)
        );
        assert_eq!(
            calculate_operation(OperationInput {
                rule: valid_rule,
                rate_c: Centimes::ZERO,
                min_charge_c: Centimes::new(-1),
            }),
            Err(OperationError::InvalidInput)
        );
        assert_eq!(
            area_milli_m2(Millimetres::new(1_000), Millimetres::new(1_000), 0),
            Err(OperationError::InvalidInput)
        );
        assert_eq!(
            perimeter_milli_m(Millimetres::new(1_000), Millimetres::new(1_000), 0),
            Err(OperationError::InvalidInput)
        );
        assert_eq!(
            length_milli_m(Millimetres::new(1_000), 0),
            Err(OperationError::InvalidInput)
        );
        assert_eq!(
            printed_area_milli_m2(Millimetres::new(1_000), Millimetres::new(1_000), 1, 0),
            Err(OperationError::InvalidInput)
        );

        assert_eq!(OperationError::InvalidInput.code(), "INVALID_INPUT");
        assert_eq!(OperationError::Overflow.code(), "OVERFLOW");
    }

    #[test]
    fn overflow_is_reported() {
        // w × h × qty exceeds i128.
        assert_eq!(
            area_milli_m2(Millimetres::MAX, Millimetres::MAX, 2),
            Err(OperationError::Overflow)
        );
        // qty × 1 000 exceeds i64.
        assert_eq!(
            operation_units(UnitsRule::PerPiece { qty: i64::MAX }),
            Err(OperationError::Overflow)
        );
        // Perimeter exceeds i64.
        assert_eq!(
            operation_units(UnitsRule::PerimeterM {
                piece_width_mm: Millimetres::MAX,
                piece_height_mm: Millimetres::MAX,
                qty: 1,
            }),
            Err(OperationError::Overflow)
        );
        // Length exceeds i64.
        assert_eq!(
            operation_units(UnitsRule::LengthM {
                length_mm: Millimetres::MAX,
                qty: 2,
            }),
            Err(OperationError::Overflow)
        );
        // Sides multiply the base area past i64.
        assert_eq!(
            operation_units(UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::new(100),
                piece_height_mm: Millimetres::new(100),
                qty: 1,
                sides: i64::MAX,
            }),
            Err(OperationError::Overflow)
        );
        // Cost exceeds i64 centimes.
        assert_eq!(
            calculate_operation(OperationInput {
                rule: UnitsRule::Hours {
                    hours_milli: MilliUnits::MAX,
                },
                rate_c: Centimes::new(2_000),
                min_charge_c: Centimes::ZERO,
            }),
            Err(OperationError::Overflow)
        );
        assert_eq!(
            calculate_operation(OperationInput {
                rule: UnitsRule::Hours {
                    hours_milli: MilliUnits::MAX,
                },
                rate_c: Centimes::MAX,
                min_charge_c: Centimes::ZERO,
            }),
            Err(OperationError::Overflow)
        );
    }

    #[test]
    fn rule_and_error_codes_are_stable() {
        let rules = [
            (
                UnitsRule::PrintedArea {
                    piece_width_mm: Millimetres::new(100),
                    piece_height_mm: Millimetres::new(100),
                    qty: 1,
                    sides: 1,
                },
                "printed_area",
            ),
            (UnitsRule::PerPiece { qty: 1 }, "per_piece"),
            (
                UnitsRule::PerimeterM {
                    piece_width_mm: Millimetres::new(100),
                    piece_height_mm: Millimetres::new(100),
                    qty: 1,
                },
                "perimeter_m",
            ),
            (
                UnitsRule::LengthM {
                    length_mm: Millimetres::new(100),
                    qty: 1,
                },
                "length_m",
            ),
            (
                UnitsRule::Hours {
                    hours_milli: MilliUnits::new(1_000),
                },
                "hours",
            ),
            (UnitsRule::Fixed, "fixed"),
        ];
        for (rule, code) in rules {
            assert_eq!(rule.code(), code);
        }
    }

    #[test]
    fn cost_is_max_of_rounded_and_min_and_monotonic() {
        let rate = Centimes::new(12_345);
        let mins = [0_i64, 1, 5_000, 50_000, 250_000];
        for min in mins {
            let min_charge = Centimes::new(min);
            let rules = [
                UnitsRule::PrintedArea {
                    piece_width_mm: Millimetres::new(333),
                    piece_height_mm: Millimetres::new(777),
                    qty: 3,
                    sides: 2,
                },
                UnitsRule::PerPiece { qty: 4 },
                UnitsRule::PerimeterM {
                    piece_width_mm: Millimetres::new(1_200),
                    piece_height_mm: Millimetres::new(800),
                    qty: 2,
                },
                UnitsRule::LengthM {
                    length_mm: Millimetres::new(1_234),
                    qty: 3,
                },
                UnitsRule::Hours {
                    hours_milli: MilliUnits::new(1_750),
                },
                UnitsRule::Fixed,
            ];
            for rule in rules {
                let result = calculate_operation(OperationInput {
                    rule,
                    rate_c: rate,
                    min_charge_c: min_charge,
                })
                .expect("sample should calculate");
                let expected = result.computed_cost_c.raw().max(min);
                assert_eq!(result.cost_c.raw(), expected);
                assert_eq!(
                    result.min_charge_applied,
                    result.computed_cost_c.raw() < min
                );
                assert!(result.cost_c.raw() >= result.computed_cost_c.raw());
                assert!(result.cost_c.raw() >= min);
            }
        }

        // More pieces never lower the cost when the minimum is zero.
        let mut previous = 0_i64;
        for qty in 1..=10 {
            let result = calculate_operation(OperationInput {
                rule: UnitsRule::PerPiece { qty },
                rate_c: Centimes::new(3_333),
                min_charge_c: Centimes::ZERO,
            })
            .expect("monotonic sample should calculate");
            assert!(result.cost_c.raw() >= previous);
            previous = result.cost_c.raw();
        }

        // Double-sided printing costs exactly twice single-sided with no minimum.
        let single = calculate_operation(OperationInput {
            rule: UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::new(333),
                piece_height_mm: Millimetres::new(777),
                qty: 3,
                sides: 1,
            },
            rate_c: rate,
            min_charge_c: Centimes::ZERO,
        })
        .expect("single-sided sample should calculate");
        let double = calculate_operation(OperationInput {
            rule: UnitsRule::PrintedArea {
                piece_width_mm: Millimetres::new(333),
                piece_height_mm: Millimetres::new(777),
                qty: 3,
                sides: 2,
            },
            rate_c: rate,
            min_charge_c: Centimes::ZERO,
        })
        .expect("double-sided sample should calculate");
        assert_eq!(
            double.cost_c.raw(),
            single.cost_c.raw().checked_mul(2).unwrap()
        );
    }
}
