//! Roll-material consumption calculation (PRD §7.3).
//!
//! Computes the printable roll width, tries both orientations (not rotated and
//! rotated), chooses the orientation with the smallest layout length (ties stay
//! not rotated), applies waste, and prices the consumed length. All arithmetic
//! is checked integer math on `i128` intermediates; no floats.

use crate::num::{BasisPoints, Centimes, MilliCentimes, MilliUnits, Millimetres};
use crate::rounding::{div_ceil, div_floor, mul_div_round_half_up};

const BASIS_POINTS_SCALE: i128 = 10_000;
const UNIT_COST_SCALE: i128 = 1_000_000;

/// How a roll material is billed (PRD §7.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RollPolicy {
    /// Charge the full consumed length across the full roll width (default for flexible media).
    #[default]
    FullWidth,
    /// Charge only the piece area plus waste, expressed as an equivalent roll length.
    ExactArea,
}

/// Inputs for the roll-material calculation (PRD §7.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RollInput {
    /// Piece width `w`, mm.
    pub piece_width_mm: Millimetres,
    /// Piece height `h`, mm.
    pub piece_height_mm: Millimetres,
    /// Number of pieces to produce (positive count).
    pub qty: i64,
    /// Roll width `R`, mm.
    pub roll_width_mm: Millimetres,
    /// Side margin `m` on each side of the roll, mm (printable width `P = R - 2m`).
    pub side_margin_mm: Millimetres,
    /// Gap `g` between pieces, mm.
    pub gap_mm: Millimetres,
    /// Setup waste `S` added to the layout length, mm.
    pub setup_waste_mm: Millimetres,
    /// Waste percentage `W` in basis points.
    pub waste_bp: BasisPoints,
    /// Variant last purchase cost in milli-centimes per metre (`mc/m`).
    pub last_purchase_cost_mc: MilliCentimes,
    /// Consumption policy stored in the breakdown.
    pub policy: RollPolicy,
}

/// Typed errors for the roll-material calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RollError {
    /// Neither orientation fits the printable roll width (`PIECE_TOO_WIDE`).
    PieceTooWide,
    /// An input is out of range (non-positive size/count or negative margin/gap/waste/cost).
    InvalidInput,
    /// An intermediate or result does not fit in `i64`/`i128`.
    Overflow,
}

impl RollError {
    /// Stable error code for breakdowns and UI messages.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::PieceTooWide => "PIECE_TOO_WIDE",
            Self::InvalidInput => "INVALID_INPUT",
            Self::Overflow => "OVERFLOW",
        }
    }
}

/// Full calculation snapshot for a roll-material line (stored in the breakdown).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RollBreakdown {
    // Echoed inputs.
    pub piece_width_mm: Millimetres,
    pub piece_height_mm: Millimetres,
    pub qty: i64,
    pub roll_width_mm: Millimetres,
    pub side_margin_mm: Millimetres,
    pub gap_mm: Millimetres,
    pub setup_waste_mm: Millimetres,
    pub waste_bp: BasisPoints,
    pub last_purchase_cost_mc: MilliCentimes,
    pub policy: RollPolicy,

    // Intermediates.
    /// Printable width `P = R - 2m`, mm.
    pub printable_width_mm: Millimetres,
    /// Layout length for the not-rotated orientation (`across = w`, `along = h`), `None` if it does not fit.
    pub not_rotated_length_mm: Option<Millimetres>,
    /// Layout length for the rotated orientation (`across = h`, `along = w`), `None` if it does not fit.
    pub rotated_length_mm: Option<Millimetres>,
    /// `true` when the rotated orientation was chosen.
    pub rotated: bool,
    /// Pieces across the roll width for the chosen orientation.
    pub n_across: i64,
    /// Rows along the roll for the chosen orientation.
    pub rows: i64,
    /// Chosen layout length `L` before waste, mm.
    pub length_mm: Millimetres,
    /// Full-width billed length `L_billed = ceil(L × (10000 + W) / 10000)`, mm (= milli-m).
    pub length_billed_mm: Millimetres,
    /// Equivalent roll length for `ExactArea`: `ceil(w × h × qty × (10000 + W) / (10000 × R))`, mm (= milli-m).
    pub exact_area_length_mm: Millimetres,
    /// Consumed quantity used for stock and cost, milli-m (`L_billed` or the exact-area equivalent length).
    pub consumption_milli_m: MilliUnits,
    /// Material cost in centimes: `round_half_up(consumption_milli_m × last_purchase_cost_mc / 1_000_000)`.
    pub cost_c: Centimes,
}

#[derive(Debug, Clone, Copy)]
struct Candidate {
    n_across: i64,
    rows: i64,
    length_mm: i64,
}

fn to_i64(value: i128) -> Result<i64, RollError> {
    i64::try_from(value).map_err(|_| RollError::Overflow)
}

/// Evaluates one orientation: `across` is the dimension across the roll width
/// and `along` is the dimension along the roll. Returns `Ok(None)` when the
/// piece is wider than the printable width.
fn layout_candidate(
    across: i64,
    along: i64,
    printable_width: i64,
    gap: i64,
    qty: i64,
    setup_waste: i64,
) -> Result<Option<Candidate>, RollError> {
    if across > printable_width {
        return Ok(None);
    }

    let across = i128::from(across);
    let along = i128::from(along);
    let printable = i128::from(printable_width);
    let gap = i128::from(gap);
    let qty = i128::from(qty);
    let setup = i128::from(setup_waste);

    let n_across = div_floor(
        printable.checked_add(gap).ok_or(RollError::Overflow)?,
        across.checked_add(gap).ok_or(RollError::Overflow)?,
    )
    .ok_or(RollError::Overflow)?;
    if n_across <= 0 {
        return Err(RollError::InvalidInput);
    }

    let rows = div_ceil(qty, n_across).ok_or(RollError::Overflow)?;
    let gaps = rows.checked_sub(1).ok_or(RollError::Overflow)?;
    let length = rows
        .checked_mul(along)
        .ok_or(RollError::Overflow)?
        .checked_add(gaps.checked_mul(gap).ok_or(RollError::Overflow)?)
        .ok_or(RollError::Overflow)?
        .checked_add(setup)
        .ok_or(RollError::Overflow)?;

    Ok(Some(Candidate {
        n_across: to_i64(n_across)?,
        rows: to_i64(rows)?,
        length_mm: to_i64(length)?,
    }))
}

/// Computes roll-material layout, waste billing, consumption and cost per PRD §7.3.
///
/// Orientation tie-break: smallest `L` wins; an equal `L` keeps the piece
/// not rotated. If neither orientation fits the printable width the result is
/// [`RollError::PieceTooWide`] (`PIECE_TOO_WIDE`).
///
/// # Errors
/// - [`RollError::InvalidInput`] for non-positive dimensions, roll width or
///   quantity, or negative margin/gap/setup waste/waste bp/cost.
/// - [`RollError::PieceTooWide`] when neither orientation fits the printable width.
/// - [`RollError::Overflow`] when an intermediate or result overflows.
pub fn calculate_roll(input: RollInput) -> Result<RollBreakdown, RollError> {
    let width = input.piece_width_mm.raw();
    let height = input.piece_height_mm.raw();
    let roll_width = input.roll_width_mm.raw();
    let margin = input.side_margin_mm.raw();
    let gap = input.gap_mm.raw();
    let setup = input.setup_waste_mm.raw();
    let waste_bp = input.waste_bp.raw();
    let cost_mc = input.last_purchase_cost_mc.raw();

    if width <= 0 || height <= 0 || input.qty <= 0 || roll_width <= 0 {
        return Err(RollError::InvalidInput);
    }
    if margin < 0 || gap < 0 || setup < 0 || waste_bp < 0 || cost_mc < 0 {
        return Err(RollError::InvalidInput);
    }

    let printable = i128::from(roll_width)
        .checked_sub(
            i128::from(margin)
                .checked_mul(2)
                .ok_or(RollError::Overflow)?,
        )
        .ok_or(RollError::Overflow)?;
    if printable <= 0 {
        return Err(RollError::PieceTooWide);
    }
    let printable_width = to_i64(printable)?;

    let not_rotated = layout_candidate(width, height, printable_width, gap, input.qty, setup)?;
    let rotated = layout_candidate(height, width, printable_width, gap, input.qty, setup)?;

    let (chosen_rotated, candidate) = match (not_rotated, rotated) {
        (None, None) => return Err(RollError::PieceTooWide),
        (Some(nr), None) => (false, nr),
        (None, Some(r)) => (true, r),
        (Some(nr), Some(r)) => {
            if r.length_mm < nr.length_mm {
                (true, r)
            } else {
                (false, nr)
            }
        }
    };

    let waste_factor = BASIS_POINTS_SCALE
        .checked_add(i128::from(waste_bp))
        .ok_or(RollError::Overflow)?;

    // L_billed = ceil(L * (10000 + W) / 10000).
    let length_billed = div_ceil(
        i128::from(candidate.length_mm)
            .checked_mul(waste_factor)
            .ok_or(RollError::Overflow)?,
        BASIS_POINTS_SCALE,
    )
    .ok_or(RollError::Overflow)?;

    // ExactArea: only piece area plus W, expressed as equivalent roll length:
    // ceil(w * h * qty * (10000 + W) / (10000 * R)).
    let exact_area_numerator = i128::from(width)
        .checked_mul(i128::from(height))
        .ok_or(RollError::Overflow)?
        .checked_mul(i128::from(input.qty))
        .ok_or(RollError::Overflow)?
        .checked_mul(waste_factor)
        .ok_or(RollError::Overflow)?;
    let exact_area_denominator = BASIS_POINTS_SCALE
        .checked_mul(i128::from(roll_width))
        .ok_or(RollError::Overflow)?;
    let exact_area_length =
        div_ceil(exact_area_numerator, exact_area_denominator).ok_or(RollError::Overflow)?;

    let consumption = match input.policy {
        RollPolicy::FullWidth => length_billed,
        RollPolicy::ExactArea => exact_area_length,
    };

    // Cost = round_half_up(consumption_milli_m * last_purchase_cost_mc / 1_000_000).
    let cost = mul_div_round_half_up(consumption, i128::from(cost_mc), UNIT_COST_SCALE)
        .ok_or(RollError::Overflow)?;

    Ok(RollBreakdown {
        piece_width_mm: input.piece_width_mm,
        piece_height_mm: input.piece_height_mm,
        qty: input.qty,
        roll_width_mm: input.roll_width_mm,
        side_margin_mm: input.side_margin_mm,
        gap_mm: input.gap_mm,
        setup_waste_mm: input.setup_waste_mm,
        waste_bp: input.waste_bp,
        last_purchase_cost_mc: input.last_purchase_cost_mc,
        policy: input.policy,
        printable_width_mm: Millimetres::new(printable_width),
        not_rotated_length_mm: not_rotated.map(|c| Millimetres::new(c.length_mm)),
        rotated_length_mm: rotated.map(|c| Millimetres::new(c.length_mm)),
        rotated: chosen_rotated,
        n_across: candidate.n_across,
        rows: candidate.rows,
        length_mm: Millimetres::new(candidate.length_mm),
        length_billed_mm: Millimetres::new(to_i64(length_billed)?),
        exact_area_length_mm: Millimetres::new(to_i64(exact_area_length)?),
        consumption_milli_m: MilliUnits::new(to_i64(consumption)?),
        cost_c: Centimes::new(to_i64(cost)?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v1_input() -> RollInput {
        RollInput {
            piece_width_mm: Millimetres::new(3_000),
            piece_height_mm: Millimetres::new(1_000),
            qty: 2,
            roll_width_mm: Millimetres::new(1_600),
            side_margin_mm: Millimetres::new(20),
            gap_mm: Millimetres::new(20),
            setup_waste_mm: Millimetres::new(0),
            waste_bp: BasisPoints::new(0),
            last_purchase_cost_mc: MilliCentimes::new(50_000_000),
            policy: RollPolicy::FullWidth,
        }
    }

    #[test]
    fn v1_banner_full_width_matches_prd() {
        let result = calculate_roll(v1_input()).expect("V1 roll should calculate");
        assert_eq!(result.printable_width_mm, Millimetres::new(1_560));
        assert_eq!(result.not_rotated_length_mm, None);
        assert_eq!(result.rotated_length_mm, Some(Millimetres::new(6_020)));
        assert!(result.rotated);
        assert_eq!(result.n_across, 1);
        assert_eq!(result.rows, 2);
        assert_eq!(result.length_mm, Millimetres::new(6_020));
        assert_eq!(result.length_billed_mm, Millimetres::new(6_020));
        assert_eq!(result.exact_area_length_mm, Millimetres::new(3_750));
        assert_eq!(result.consumption_milli_m, MilliUnits::new(6_020));
        assert_eq!(result.cost_c, Centimes::new(301_000));
        assert_eq!(result.policy, RollPolicy::FullWidth);
        // Inputs are echoed in the breakdown.
        assert_eq!(result.piece_width_mm, Millimetres::new(3_000));
        assert_eq!(result.qty, 2);
        assert_eq!(result.last_purchase_cost_mc, MilliCentimes::new(50_000_000));
    }

    #[test]
    fn v1_banner_exact_area_policy() {
        let mut input = v1_input();
        input.policy = RollPolicy::ExactArea;
        let result = calculate_roll(input).expect("V1 exact area should calculate");
        assert_eq!(result.policy, RollPolicy::ExactArea);
        // Layout and full-width billing are still recorded in the breakdown.
        assert_eq!(result.length_mm, Millimetres::new(6_020));
        assert_eq!(result.length_billed_mm, Millimetres::new(6_020));
        assert_eq!(result.exact_area_length_mm, Millimetres::new(3_750));
        // ExactArea bills only piece area: 6 m² / 1.6 m = 3.750 m.
        assert_eq!(result.consumption_milli_m, MilliUnits::new(3_750));
        assert_eq!(result.cost_c, Centimes::new(187_500));
    }

    #[test]
    fn orientation_tie_prefers_not_rotated_and_rotated_when_smaller() {
        // Square pieces: both orientations give L = 100 -> tie keeps not rotated.
        let square = RollInput {
            piece_width_mm: Millimetres::new(100),
            piece_height_mm: Millimetres::new(100),
            qty: 2,
            roll_width_mm: Millimetres::new(300),
            side_margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            setup_waste_mm: Millimetres::new(0),
            waste_bp: BasisPoints::new(0),
            last_purchase_cost_mc: MilliCentimes::new(1_000_000),
            policy: RollPolicy::FullWidth,
        };
        let result = calculate_roll(square).expect("square pieces should calculate");
        assert_eq!(result.not_rotated_length_mm, Some(Millimetres::new(100)));
        assert_eq!(result.rotated_length_mm, Some(Millimetres::new(100)));
        assert!(!result.rotated);
        assert_eq!(result.n_across, 3);
        assert_eq!(result.rows, 1);
        assert_eq!(result.length_mm, Millimetres::new(100));

        // Tall piece: rotated (across = 400, along = 100) gives L = 100 < 400.
        let tall = RollInput {
            piece_width_mm: Millimetres::new(100),
            piece_height_mm: Millimetres::new(400),
            qty: 1,
            roll_width_mm: Millimetres::new(500),
            side_margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            setup_waste_mm: Millimetres::new(0),
            waste_bp: BasisPoints::new(0),
            last_purchase_cost_mc: MilliCentimes::new(1_000_000),
            policy: RollPolicy::FullWidth,
        };
        let result = calculate_roll(tall).expect("tall piece should calculate");
        assert_eq!(result.not_rotated_length_mm, Some(Millimetres::new(400)));
        assert_eq!(result.rotated_length_mm, Some(Millimetres::new(100)));
        assert!(result.rotated);
        assert_eq!(result.n_across, 1);
        assert_eq!(result.rows, 1);
        assert_eq!(result.length_mm, Millimetres::new(100));

        // Wide piece: not rotated (across = 400, along = 100) gives L = 100 < 400.
        let wide = RollInput {
            piece_width_mm: Millimetres::new(400),
            piece_height_mm: Millimetres::new(100),
            ..tall
        };
        let result = calculate_roll(wide).expect("wide piece should calculate");
        assert_eq!(result.not_rotated_length_mm, Some(Millimetres::new(100)));
        assert_eq!(result.rotated_length_mm, Some(Millimetres::new(400)));
        assert!(!result.rotated);
        assert_eq!(result.length_mm, Millimetres::new(100));

        // Multi-row case with gaps: rotated L = 610 beats not-rotated L = 620.
        let multi = RollInput {
            piece_width_mm: Millimetres::new(300),
            piece_height_mm: Millimetres::new(200),
            qty: 7,
            roll_width_mm: Millimetres::new(1_000),
            side_margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(10),
            setup_waste_mm: Millimetres::new(0),
            waste_bp: BasisPoints::new(0),
            last_purchase_cost_mc: MilliCentimes::new(1_000_000),
            policy: RollPolicy::FullWidth,
        };
        let result = calculate_roll(multi).expect("multi-row case should calculate");
        assert_eq!(result.not_rotated_length_mm, Some(Millimetres::new(620)));
        assert_eq!(result.rotated_length_mm, Some(Millimetres::new(610)));
        assert!(result.rotated);
        assert_eq!(result.n_across, 4);
        assert_eq!(result.rows, 2);
        assert_eq!(result.length_mm, Millimetres::new(610));
    }

    #[test]
    fn printable_width_gap_and_setup_are_applied() {
        let input = RollInput {
            piece_width_mm: Millimetres::new(400),
            piece_height_mm: Millimetres::new(500),
            qty: 5,
            roll_width_mm: Millimetres::new(1_000),
            side_margin_mm: Millimetres::new(50),
            gap_mm: Millimetres::new(20),
            setup_waste_mm: Millimetres::new(30),
            waste_bp: BasisPoints::new(0),
            last_purchase_cost_mc: MilliCentimes::new(1_000_000),
            policy: RollPolicy::FullWidth,
        };
        let result = calculate_roll(input).expect("layout should calculate");
        assert_eq!(result.printable_width_mm, Millimetres::new(900));
        // Not rotated: n_across = floor((900+20)/(400+20)) = 2, rows = ceil(5/2) = 3,
        // L = 3*500 + 2*20 + 30 = 1570.
        assert_eq!(result.not_rotated_length_mm, Some(Millimetres::new(1_570)));
        // Rotated: n_across = floor(920/520) = 1, rows = 5, L = 5*400 + 4*20 + 30 = 2110.
        assert_eq!(result.rotated_length_mm, Some(Millimetres::new(2_110)));
        assert!(!result.rotated);
        assert_eq!(result.n_across, 2);
        assert_eq!(result.rows, 3);
        assert_eq!(result.length_mm, Millimetres::new(1_570));
        assert_eq!(result.length_billed_mm, Millimetres::new(1_570));
        assert_eq!(result.consumption_milli_m, MilliUnits::new(1_570));
        assert_eq!(result.cost_c, Centimes::new(1_570));
    }

    #[test]
    fn waste_is_applied_with_ceiling() {
        // V1 layout with 3 % waste: ceil(6020 * 10300 / 10000) = ceil(6200.6) = 6201.
        let mut input = v1_input();
        input.waste_bp = BasisPoints::new(300);
        let full = calculate_roll(input).expect("full width with waste should calculate");
        assert_eq!(full.length_billed_mm, Millimetres::new(6_201));
        assert_eq!(full.exact_area_length_mm, Millimetres::new(3_863));
        assert_eq!(full.consumption_milli_m, MilliUnits::new(6_201));
        assert_eq!(full.cost_c, Centimes::new(310_050));

        input.policy = RollPolicy::ExactArea;
        let exact = calculate_roll(input).expect("exact area with waste should calculate");
        assert_eq!(exact.consumption_milli_m, MilliUnits::new(3_863));
        assert_eq!(exact.cost_c, Centimes::new(193_150));

        // Simple 5 % case: L = 100 -> 105; exact area length 100*100*1*10500/(10000*500) = 21.
        let simple = RollInput {
            piece_width_mm: Millimetres::new(100),
            piece_height_mm: Millimetres::new(100),
            qty: 1,
            roll_width_mm: Millimetres::new(500),
            side_margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            setup_waste_mm: Millimetres::new(0),
            waste_bp: BasisPoints::new(500),
            last_purchase_cost_mc: MilliCentimes::new(1_000_000),
            policy: RollPolicy::FullWidth,
        };
        let result = calculate_roll(simple).expect("simple waste case should calculate");
        assert_eq!(result.length_mm, Millimetres::new(100));
        assert_eq!(result.length_billed_mm, Millimetres::new(105));
        assert_eq!(result.exact_area_length_mm, Millimetres::new(21));
        assert_eq!(result.cost_c, Centimes::new(105));
    }

    #[test]
    fn piece_too_wide_when_neither_orientation_fits() {
        let too_wide = RollInput {
            piece_width_mm: Millimetres::new(950),
            piece_height_mm: Millimetres::new(950),
            qty: 1,
            roll_width_mm: Millimetres::new(1_000),
            side_margin_mm: Millimetres::new(50),
            gap_mm: Millimetres::new(0),
            setup_waste_mm: Millimetres::new(0),
            waste_bp: BasisPoints::new(0),
            last_purchase_cost_mc: MilliCentimes::new(1_000_000),
            policy: RollPolicy::FullWidth,
        };
        let error = calculate_roll(too_wide).expect_err("950 > 900 printable must fail");
        assert_eq!(error, RollError::PieceTooWide);
        assert_eq!(error.code(), "PIECE_TOO_WIDE");

        // Printable width zero or negative: nothing fits.
        let zero_printable = RollInput {
            side_margin_mm: Millimetres::new(500),
            ..too_wide
        };
        assert_eq!(calculate_roll(zero_printable), Err(RollError::PieceTooWide));
        let negative_printable = RollInput {
            side_margin_mm: Millimetres::new(600),
            ..too_wide
        };
        assert_eq!(
            calculate_roll(negative_printable),
            Err(RollError::PieceTooWide)
        );

        // Boundary: across == printable width fits.
        let exact_fit = RollInput {
            piece_width_mm: Millimetres::new(900),
            piece_height_mm: Millimetres::new(100),
            qty: 1,
            roll_width_mm: Millimetres::new(1_000),
            side_margin_mm: Millimetres::new(50),
            gap_mm: Millimetres::new(0),
            setup_waste_mm: Millimetres::new(0),
            waste_bp: BasisPoints::new(0),
            last_purchase_cost_mc: MilliCentimes::new(1_000_000),
            policy: RollPolicy::FullWidth,
        };
        let result = calculate_roll(exact_fit).expect("exact printable fit should calculate");
        assert_eq!(result.printable_width_mm, Millimetres::new(900));
        assert!(!result.rotated);
        assert_eq!(result.length_mm, Millimetres::new(100));
        assert_eq!(result.n_across, 1);
        assert_eq!(result.rows, 1);
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let base = v1_input();
        let invalid = [
            RollInput { qty: 0, ..base },
            RollInput { qty: -1, ..base },
            RollInput {
                piece_width_mm: Millimetres::new(0),
                ..base
            },
            RollInput {
                piece_height_mm: Millimetres::new(-5),
                ..base
            },
            RollInput {
                roll_width_mm: Millimetres::new(0),
                ..base
            },
            RollInput {
                side_margin_mm: Millimetres::new(-1),
                ..base
            },
            RollInput {
                gap_mm: Millimetres::new(-1),
                ..base
            },
            RollInput {
                setup_waste_mm: Millimetres::new(-1),
                ..base
            },
            RollInput {
                waste_bp: BasisPoints::new(-1),
                ..base
            },
            RollInput {
                last_purchase_cost_mc: MilliCentimes::new(-1),
                ..base
            },
        ];
        for input in invalid {
            assert_eq!(
                calculate_roll(input),
                Err(RollError::InvalidInput),
                "expected InvalidInput for {input:?}"
            );
        }
        assert_eq!(RollError::InvalidInput.code(), "INVALID_INPUT");
        assert_eq!(RollError::Overflow.code(), "OVERFLOW");
    }

    #[test]
    fn overflow_is_reported() {
        // Layout length exceeds i64.
        let huge_qty = RollInput {
            piece_width_mm: Millimetres::new(100),
            piece_height_mm: Millimetres::new(100),
            qty: i64::MAX,
            roll_width_mm: Millimetres::new(1_000),
            side_margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            setup_waste_mm: Millimetres::new(0),
            waste_bp: BasisPoints::new(0),
            last_purchase_cost_mc: MilliCentimes::new(0),
            policy: RollPolicy::FullWidth,
        };
        assert_eq!(calculate_roll(huge_qty), Err(RollError::Overflow));

        // Exact-area numerator (w * h * qty * (10000 + W)) exceeds i128.
        let huge_area = RollInput {
            piece_width_mm: Millimetres::new(i64::MAX),
            piece_height_mm: Millimetres::new(i64::MAX),
            qty: 1,
            roll_width_mm: Millimetres::new(i64::MAX),
            side_margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            setup_waste_mm: Millimetres::new(0),
            waste_bp: BasisPoints::new(0),
            last_purchase_cost_mc: MilliCentimes::new(0),
            policy: RollPolicy::FullWidth,
        };
        assert_eq!(calculate_roll(huge_area), Err(RollError::Overflow));

        // Cost exceeds i64 centimes.
        let huge_cost = RollInput {
            piece_width_mm: Millimetres::new(100),
            piece_height_mm: Millimetres::new(100),
            qty: 1,
            roll_width_mm: Millimetres::new(1_000),
            side_margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            setup_waste_mm: Millimetres::new(0),
            waste_bp: BasisPoints::new(i32::MAX),
            last_purchase_cost_mc: MilliCentimes::MAX,
            policy: RollPolicy::FullWidth,
        };
        assert_eq!(calculate_roll(huge_cost), Err(RollError::Overflow));
    }

    #[test]
    fn exact_area_never_exceeds_full_width() {
        let samples = [
            (
                3_000_i64, 1_000_i64, 2_i64, 1_600_i64, 20_i64, 20_i64, 0_i64, 0_i32,
            ),
            (300, 200, 7, 1_000, 0, 10, 0, 300),
            (100, 100, 1, 500, 0, 0, 0, 500),
            (900, 100, 1, 1_000, 50, 0, 0, 0),
            (250, 700, 13, 1_200, 15, 5, 40, 150),
        ];
        for (w, h, qty, r, m, g, s, wbp) in samples {
            let base = RollInput {
                piece_width_mm: Millimetres::new(w),
                piece_height_mm: Millimetres::new(h),
                qty,
                roll_width_mm: Millimetres::new(r),
                side_margin_mm: Millimetres::new(m),
                gap_mm: Millimetres::new(g),
                setup_waste_mm: Millimetres::new(s),
                waste_bp: BasisPoints::new(wbp),
                last_purchase_cost_mc: MilliCentimes::new(50_000_000),
                policy: RollPolicy::FullWidth,
            };
            let full = calculate_roll(base).expect("full width sample should calculate");
            let exact = calculate_roll(RollInput {
                policy: RollPolicy::ExactArea,
                ..base
            })
            .expect("exact area sample should calculate");

            assert_eq!(full.consumption_milli_m.raw(), full.length_billed_mm.raw());
            assert_eq!(
                exact.consumption_milli_m.raw(),
                exact.exact_area_length_mm.raw()
            );
            assert!(exact.exact_area_length_mm.raw() <= full.length_billed_mm.raw());
            assert!(exact.cost_c.raw() <= full.cost_c.raw());
            assert!(full.length_billed_mm.raw() >= full.length_mm.raw());
        }
    }
}
