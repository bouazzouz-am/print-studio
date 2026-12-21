//! Digital-sheet imposition calculation (PRD §7.4, §7.9 V3).
//!
//! Evaluates both piece orientations on a sheet, keeps the orientation with the
//! most pieces per sheet (ties stay not rotated), then derives the base sheet
//! count, applies waste with a ceiling, and adds setup sheets. All arithmetic
//! is checked integer math on `i128` intermediates; no floats.

use crate::num::{BasisPoints, Millimetres};
use crate::rounding::{div_ceil, div_floor, mul_div_ceil};

const BASIS_POINTS_SCALE: i128 = 10_000;

/// Inputs for the digital-sheet imposition calculation (PRD §7.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImpositionInput {
    /// Sheet width `S_w`, mm.
    pub sheet_width_mm: Millimetres,
    /// Sheet height `S_h`, mm.
    pub sheet_height_mm: Millimetres,
    /// Piece width `p_w`, mm.
    pub piece_width_mm: Millimetres,
    /// Piece height `p_h`, mm.
    pub piece_height_mm: Millimetres,
    /// Margin `m` on each side of the sheet, mm.
    pub margin_mm: Millimetres,
    /// Gap `g` between pieces, mm.
    pub gap_mm: Millimetres,
    /// Number of pieces to produce (positive count).
    pub qty: i64,
    /// Waste percentage `W` in basis points.
    pub waste_bp: BasisPoints,
    /// Setup sheets `S` added after waste.
    pub setup_sheets: i64,
}

/// Typed errors for the sheet-imposition calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImpositionError {
    /// The piece fits neither orientation on the printable sheet area.
    PieceTooLarge,
    /// An input is out of range (non-positive dimensions/quantity or negative margin/gap/waste/setup).
    InvalidInput,
    /// An intermediate or result does not fit in `i64`/`i128`.
    Overflow,
}

impl ImpositionError {
    /// Stable error code for breakdowns and UI messages.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::PieceTooLarge => "PIECE_TOO_LARGE",
            Self::InvalidInput => "INVALID_INPUT",
            Self::Overflow => "OVERFLOW",
        }
    }
}

/// Full calculation snapshot for a digital-sheet line (stored in the breakdown).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImpositionBreakdown {
    // Echoed inputs.
    pub sheet_width_mm: Millimetres,
    pub sheet_height_mm: Millimetres,
    pub piece_width_mm: Millimetres,
    pub piece_height_mm: Millimetres,
    pub margin_mm: Millimetres,
    pub gap_mm: Millimetres,
    pub qty: i64,
    pub waste_bp: BasisPoints,
    pub setup_sheets: i64,

    // Intermediates.
    /// Printable sheet width `S_w - 2m`, mm.
    pub printable_width_mm: Millimetres,
    /// Printable sheet height `S_h - 2m`, mm.
    pub printable_height_mm: Millimetres,
    /// Columns across the sheet for the not-rotated orientation (`p_w × p_h`).
    pub not_rotated_n_a: i64,
    /// Rows down the sheet for the not-rotated orientation.
    pub not_rotated_n_d: i64,
    /// Pieces per sheet for the not-rotated orientation (`0` when it does not fit).
    pub not_rotated_per_sheet: i64,
    /// Columns across the sheet for the rotated orientation (`p_h × p_w`).
    pub rotated_n_a: i64,
    /// Rows down the sheet for the rotated orientation.
    pub rotated_n_d: i64,
    /// Pieces per sheet for the rotated orientation (`0` when it does not fit).
    pub rotated_per_sheet: i64,
    /// `true` when the rotated orientation was chosen.
    pub rotated: bool,
    /// Columns across the sheet for the chosen orientation.
    pub n_a: i64,
    /// Rows down the sheet for the chosen orientation.
    pub n_d: i64,
    /// Pieces per sheet for the chosen orientation.
    pub per_sheet: i64,
    /// Base sheets before waste: `ceil(qty / per_sheet)`.
    pub sheets_base: i64,
    /// Sheets after waste: `ceil(sheets_base × (10000 + W) / 10000)`.
    pub sheets_after_waste: i64,
    /// Total sheets: `sheets_after_waste + setup_sheets`.
    pub sheets_total: i64,
}

#[derive(Debug, Clone, Copy)]
struct Orientation {
    n_a: i64,
    n_d: i64,
    per_sheet: i64,
}

fn to_i64(value: i128) -> Result<i64, ImpositionError> {
    i64::try_from(value).map_err(|_| ImpositionError::Overflow)
}

/// Evaluates one orientation: `across` runs along the sheet width and `along`
/// runs down the sheet height. An orientation that does not fit yields zero
/// pieces.
fn evaluate_orientation(
    across: i64,
    along: i64,
    printable_width: i64,
    printable_height: i64,
    gap: i64,
) -> Result<Orientation, ImpositionError> {
    if across > printable_width || along > printable_height {
        return Ok(Orientation {
            n_a: 0,
            n_d: 0,
            per_sheet: 0,
        });
    }

    let gap = i128::from(gap);
    let n_a = div_floor(
        i128::from(printable_width)
            .checked_add(gap)
            .ok_or(ImpositionError::Overflow)?,
        i128::from(across)
            .checked_add(gap)
            .ok_or(ImpositionError::Overflow)?,
    )
    .ok_or(ImpositionError::Overflow)?;
    let n_d = div_floor(
        i128::from(printable_height)
            .checked_add(gap)
            .ok_or(ImpositionError::Overflow)?,
        i128::from(along)
            .checked_add(gap)
            .ok_or(ImpositionError::Overflow)?,
    )
    .ok_or(ImpositionError::Overflow)?;
    let per_sheet = n_a.checked_mul(n_d).ok_or(ImpositionError::Overflow)?;

    Ok(Orientation {
        n_a: to_i64(n_a)?,
        n_d: to_i64(n_d)?,
        per_sheet: to_i64(per_sheet)?,
    })
}

/// Computes digital-sheet imposition per PRD §7.4.
///
/// Both orientations are evaluated and the one with the most pieces per sheet
/// wins; a tie keeps the piece not rotated. If neither orientation fits, the
/// result is [`ImpositionError::PieceTooLarge`] (`PIECE_TOO_LARGE`).
///
/// # Errors
/// - [`ImpositionError::InvalidInput`] for non-positive dimensions or
///   quantity, or negative margin/gap/waste/setup sheets.
/// - [`ImpositionError::PieceTooLarge`] when neither orientation fits the
///   printable sheet area.
/// - [`ImpositionError::Overflow`] when an intermediate or result overflows.
pub fn calculate_imposition(
    input: ImpositionInput,
) -> Result<ImpositionBreakdown, ImpositionError> {
    let sheet_width = input.sheet_width_mm.raw();
    let sheet_height = input.sheet_height_mm.raw();
    let piece_width = input.piece_width_mm.raw();
    let piece_height = input.piece_height_mm.raw();
    let margin = input.margin_mm.raw();
    let gap = input.gap_mm.raw();
    let waste_bp = input.waste_bp.raw();

    if sheet_width <= 0
        || sheet_height <= 0
        || piece_width <= 0
        || piece_height <= 0
        || input.qty <= 0
    {
        return Err(ImpositionError::InvalidInput);
    }
    if margin < 0 || gap < 0 || waste_bp < 0 || input.setup_sheets < 0 {
        return Err(ImpositionError::InvalidInput);
    }

    let printable_width = i128::from(sheet_width)
        .checked_sub(
            i128::from(margin)
                .checked_mul(2)
                .ok_or(ImpositionError::Overflow)?,
        )
        .ok_or(ImpositionError::Overflow)?;
    let printable_height = i128::from(sheet_height)
        .checked_sub(
            i128::from(margin)
                .checked_mul(2)
                .ok_or(ImpositionError::Overflow)?,
        )
        .ok_or(ImpositionError::Overflow)?;
    if printable_width <= 0 || printable_height <= 0 {
        return Err(ImpositionError::PieceTooLarge);
    }
    let printable_width = to_i64(printable_width)?;
    let printable_height = to_i64(printable_height)?;

    let not_rotated = evaluate_orientation(
        piece_width,
        piece_height,
        printable_width,
        printable_height,
        gap,
    )?;
    let rotated = evaluate_orientation(
        piece_height,
        piece_width,
        printable_width,
        printable_height,
        gap,
    )?;

    let (chosen_rotated, chosen) = if rotated.per_sheet > not_rotated.per_sheet {
        (true, rotated)
    } else {
        (false, not_rotated)
    };
    if chosen.per_sheet <= 0 {
        return Err(ImpositionError::PieceTooLarge);
    }

    let sheets_base = div_ceil(i128::from(input.qty), i128::from(chosen.per_sheet))
        .ok_or(ImpositionError::Overflow)?;

    let waste_factor = BASIS_POINTS_SCALE
        .checked_add(i128::from(waste_bp))
        .ok_or(ImpositionError::Overflow)?;
    let sheets_after_waste = mul_div_ceil(sheets_base, waste_factor, BASIS_POINTS_SCALE)
        .ok_or(ImpositionError::Overflow)?;

    let sheets_after_waste = to_i64(sheets_after_waste)?;
    let sheets_total = sheets_after_waste
        .checked_add(input.setup_sheets)
        .ok_or(ImpositionError::Overflow)?;

    Ok(ImpositionBreakdown {
        sheet_width_mm: input.sheet_width_mm,
        sheet_height_mm: input.sheet_height_mm,
        piece_width_mm: input.piece_width_mm,
        piece_height_mm: input.piece_height_mm,
        margin_mm: input.margin_mm,
        gap_mm: input.gap_mm,
        qty: input.qty,
        waste_bp: input.waste_bp,
        setup_sheets: input.setup_sheets,
        printable_width_mm: Millimetres::new(printable_width),
        printable_height_mm: Millimetres::new(printable_height),
        not_rotated_n_a: not_rotated.n_a,
        not_rotated_n_d: not_rotated.n_d,
        not_rotated_per_sheet: not_rotated.per_sheet,
        rotated_n_a: rotated.n_a,
        rotated_n_d: rotated.n_d,
        rotated_per_sheet: rotated.per_sheet,
        rotated: chosen_rotated,
        n_a: chosen.n_a,
        n_d: chosen.n_d,
        per_sheet: chosen.per_sheet,
        sheets_base: to_i64(sheets_base)?,
        sheets_after_waste,
        sheets_total,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v3_input() -> ImpositionInput {
        ImpositionInput {
            sheet_width_mm: Millimetres::new(320),
            sheet_height_mm: Millimetres::new(450),
            piece_width_mm: Millimetres::new(90),
            piece_height_mm: Millimetres::new(50),
            margin_mm: Millimetres::new(5),
            gap_mm: Millimetres::new(2),
            qty: 1_000,
            waste_bp: BasisPoints::new(300),
            setup_sheets: 2,
        }
    }

    #[test]
    fn v3_card_imposition_matches_prd() {
        let result = calculate_imposition(v3_input()).expect("V3 imposition should calculate");
        // Inputs echoed.
        assert_eq!(result.sheet_width_mm, Millimetres::new(320));
        assert_eq!(result.sheet_height_mm, Millimetres::new(450));
        assert_eq!(result.piece_width_mm, Millimetres::new(90));
        assert_eq!(result.piece_height_mm, Millimetres::new(50));
        assert_eq!(result.margin_mm, Millimetres::new(5));
        assert_eq!(result.gap_mm, Millimetres::new(2));
        assert_eq!(result.qty, 1_000);
        assert_eq!(result.waste_bp, BasisPoints::new(300));
        assert_eq!(result.setup_sheets, 2);
        // Printable sheet 310 × 440.
        assert_eq!(result.printable_width_mm, Millimetres::new(310));
        assert_eq!(result.printable_height_mm, Millimetres::new(440));
        // Not rotated: floor(312/92)=3 × floor(442/52)=8 = 24.
        assert_eq!(result.not_rotated_n_a, 3);
        assert_eq!(result.not_rotated_n_d, 8);
        assert_eq!(result.not_rotated_per_sheet, 24);
        // Rotated: floor(312/52)=6 × floor(442/92)=4 = 24.
        assert_eq!(result.rotated_n_a, 6);
        assert_eq!(result.rotated_n_d, 4);
        assert_eq!(result.rotated_per_sheet, 24);
        // Tie keeps the piece not rotated.
        assert!(!result.rotated);
        assert_eq!(result.n_a, 3);
        assert_eq!(result.n_d, 8);
        assert_eq!(result.per_sheet, 24);
        // 1000 / 24 -> 42 base; 42 × 1.03 -> ceil(43.26) = 44; + 2 setup = 46.
        assert_eq!(result.sheets_base, 42);
        assert_eq!(result.sheets_after_waste, 44);
        assert_eq!(result.sheets_total, 46);
    }

    #[test]
    fn rotation_wins_when_it_yields_more_pieces() {
        // Sheet 100 × 150, piece 60 × 40, no margin/gap.
        // Not rotated: floor(100/60)=1 × floor(150/40)=3 -> 3.
        // Rotated: floor(100/40)=2 × floor(150/60)=2 -> 4.
        let input = ImpositionInput {
            sheet_width_mm: Millimetres::new(100),
            sheet_height_mm: Millimetres::new(150),
            piece_width_mm: Millimetres::new(60),
            piece_height_mm: Millimetres::new(40),
            margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            qty: 10,
            waste_bp: BasisPoints::new(0),
            setup_sheets: 0,
        };
        let result = calculate_imposition(input).expect("rotated layout should calculate");
        assert_eq!(result.not_rotated_n_a, 1);
        assert_eq!(result.not_rotated_n_d, 3);
        assert_eq!(result.not_rotated_per_sheet, 3);
        assert_eq!(result.rotated_n_a, 2);
        assert_eq!(result.rotated_n_d, 2);
        assert_eq!(result.rotated_per_sheet, 4);
        assert!(result.rotated);
        assert_eq!(result.n_a, 2);
        assert_eq!(result.n_d, 2);
        assert_eq!(result.per_sheet, 4);
        assert_eq!(result.sheets_base, 3);
        assert_eq!(result.sheets_after_waste, 3);
        assert_eq!(result.sheets_total, 3);
    }

    #[test]
    fn orientation_tie_prefers_not_rotated() {
        // Square piece: both orientations give 3 × 3 = 9.
        let square = ImpositionInput {
            sheet_width_mm: Millimetres::new(100),
            sheet_height_mm: Millimetres::new(100),
            piece_width_mm: Millimetres::new(30),
            piece_height_mm: Millimetres::new(30),
            margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(5),
            qty: 9,
            waste_bp: BasisPoints::new(0),
            setup_sheets: 0,
        };
        let result = calculate_imposition(square).expect("square layout should calculate");
        assert_eq!(result.not_rotated_n_a, 3);
        assert_eq!(result.not_rotated_n_d, 3);
        assert_eq!(result.not_rotated_per_sheet, 9);
        assert_eq!(result.rotated_per_sheet, 9);
        assert!(!result.rotated);
        assert_eq!(result.n_a, 3);
        assert_eq!(result.n_d, 3);
        assert_eq!(result.per_sheet, 9);
        assert_eq!(result.sheets_base, 1);
    }

    #[test]
    fn margins_and_gaps_are_applied() {
        // Margin 10 on a 100 × 100 sheet leaves 80 × 80; 30 × 30 pieces with no gap -> 2 × 2 = 4.
        let base = ImpositionInput {
            sheet_width_mm: Millimetres::new(100),
            sheet_height_mm: Millimetres::new(100),
            piece_width_mm: Millimetres::new(30),
            piece_height_mm: Millimetres::new(30),
            margin_mm: Millimetres::new(10),
            gap_mm: Millimetres::new(0),
            qty: 4,
            waste_bp: BasisPoints::new(0),
            setup_sheets: 0,
        };
        let result = calculate_imposition(base).expect("margin layout should calculate");
        assert_eq!(result.printable_width_mm, Millimetres::new(80));
        assert_eq!(result.printable_height_mm, Millimetres::new(80));
        assert_eq!(result.per_sheet, 4);
        assert_eq!(result.sheets_base, 1);

        // Gap 10: floor((80+10)/(30+10)) = 2 -> still 4, but 25 mm pieces would drop to 2 × 2 = 4 too.
        let gapped = ImpositionInput {
            gap_mm: Millimetres::new(10),
            ..base
        };
        let result = calculate_imposition(gapped).expect("gapped layout should calculate");
        assert_eq!(result.not_rotated_n_a, 2);
        assert_eq!(result.not_rotated_n_d, 2);
        assert_eq!(result.per_sheet, 4);

        // Without gap, 25 mm pieces fit 3 across 80: floor(80/25) = 3 -> 3 × 3 = 9.
        // With gap 10: floor((80+10)/(25+10)) = 2 -> 2 × 2 = 4.
        let tight = ImpositionInput {
            piece_width_mm: Millimetres::new(25),
            piece_height_mm: Millimetres::new(25),
            gap_mm: Millimetres::new(0),
            ..base
        };
        let without_gap = calculate_imposition(tight).expect("tight layout should calculate");
        assert_eq!(without_gap.not_rotated_n_a, 3);
        assert_eq!(without_gap.not_rotated_n_d, 3);
        assert_eq!(without_gap.per_sheet, 9);
        let with_gap = calculate_imposition(ImpositionInput {
            gap_mm: Millimetres::new(10),
            ..tight
        })
        .expect("tight gapped layout should calculate");
        assert_eq!(with_gap.not_rotated_n_a, 2);
        assert_eq!(with_gap.not_rotated_n_d, 2);
        assert_eq!(with_gap.per_sheet, 4);

        // Margin 1 on a 100 sheet leaves 98: 50 mm pieces only fit 1 × 1.
        let shrunk = ImpositionInput {
            sheet_width_mm: Millimetres::new(100),
            sheet_height_mm: Millimetres::new(100),
            piece_width_mm: Millimetres::new(50),
            piece_height_mm: Millimetres::new(50),
            margin_mm: Millimetres::new(1),
            gap_mm: Millimetres::new(0),
            qty: 1,
            waste_bp: BasisPoints::new(0),
            setup_sheets: 0,
        };
        let result = calculate_imposition(shrunk).expect("shrunk layout should calculate");
        assert_eq!(result.printable_width_mm, Millimetres::new(98));
        assert_eq!(result.per_sheet, 1);
    }

    #[test]
    fn waste_and_setup_are_applied_with_ceiling() {
        // 10 pieces, 4 per sheet -> 3 base. 3 % waste -> ceil(3.09) = 4; + 2 setup = 6.
        let base = ImpositionInput {
            sheet_width_mm: Millimetres::new(100),
            sheet_height_mm: Millimetres::new(100),
            piece_width_mm: Millimetres::new(50),
            piece_height_mm: Millimetres::new(50),
            margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            qty: 10,
            waste_bp: BasisPoints::new(300),
            setup_sheets: 2,
        };
        let result = calculate_imposition(base).expect("waste layout should calculate");
        assert_eq!(result.per_sheet, 4);
        assert_eq!(result.sheets_base, 3);
        assert_eq!(result.sheets_after_waste, 4);
        assert_eq!(result.sheets_total, 6);

        // Zero waste and setup: total equals base.
        let clean = calculate_imposition(ImpositionInput {
            waste_bp: BasisPoints::new(0),
            setup_sheets: 0,
            ..base
        })
        .expect("clean layout should calculate");
        assert_eq!(clean.sheets_base, 3);
        assert_eq!(clean.sheets_after_waste, 3);
        assert_eq!(clean.sheets_total, 3);

        // Exact division is not rounded up: 8 pieces / 4 per sheet = 2 base;
        // 5 % waste -> ceil(2.1) = 3.
        let exact = calculate_imposition(ImpositionInput {
            qty: 8,
            waste_bp: BasisPoints::new(500),
            setup_sheets: 0,
            ..base
        })
        .expect("exact layout should calculate");
        assert_eq!(exact.sheets_base, 2);
        assert_eq!(exact.sheets_after_waste, 3);
        assert_eq!(exact.sheets_total, 3);

        // Waste is applied before setup: 2 base × 1.05 -> 3, then + 2 = 5
        // (applying waste after setup would give ceil(4.2) = 5 as well; use
        // setup 5 to distinguish: ceil(2.1)=3 + 5 = 8 vs ceil(7.35)=8).
        // A cleaner distinguishing case: base 2, waste 50 %, setup 1:
        // waste first -> ceil(3) = 3 + 1 = 4; setup first -> ceil(4.5) = 5.
        let order = calculate_imposition(ImpositionInput {
            qty: 8,
            waste_bp: BasisPoints::new(5_000),
            setup_sheets: 1,
            ..base
        })
        .expect("waste-order layout should calculate");
        assert_eq!(order.sheets_base, 2);
        assert_eq!(order.sheets_after_waste, 3);
        assert_eq!(order.sheets_total, 4);
    }

    #[test]
    fn piece_too_large_when_neither_orientation_fits() {
        // Piece 200 × 100 on a 100 × 100 sheet: neither orientation fits.
        let too_large = ImpositionInput {
            sheet_width_mm: Millimetres::new(100),
            sheet_height_mm: Millimetres::new(100),
            piece_width_mm: Millimetres::new(200),
            piece_height_mm: Millimetres::new(100),
            margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            qty: 1,
            waste_bp: BasisPoints::new(0),
            setup_sheets: 0,
        };
        let error = calculate_imposition(too_large).expect_err("200 > 100 must fail");
        assert_eq!(error, ImpositionError::PieceTooLarge);
        assert_eq!(error.code(), "PIECE_TOO_LARGE");

        // Margins consume the whole sheet: printable area <= 0.
        let no_printable = ImpositionInput {
            margin_mm: Millimetres::new(50),
            ..too_large
        };
        assert_eq!(
            calculate_imposition(no_printable),
            Err(ImpositionError::PieceTooLarge)
        );
        let negative_printable = ImpositionInput {
            margin_mm: Millimetres::new(60),
            ..too_large
        };
        assert_eq!(
            calculate_imposition(negative_printable),
            Err(ImpositionError::PieceTooLarge)
        );

        // Exact fit in one orientation: piece 100 × 100 on a 100 × 100 sheet.
        let exact_fit = ImpositionInput {
            sheet_width_mm: Millimetres::new(100),
            sheet_height_mm: Millimetres::new(100),
            piece_width_mm: Millimetres::new(100),
            piece_height_mm: Millimetres::new(100),
            margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            qty: 1,
            waste_bp: BasisPoints::new(0),
            setup_sheets: 0,
        };
        let result = calculate_imposition(exact_fit).expect("exact fit should calculate");
        assert_eq!(result.per_sheet, 1);
        assert_eq!(result.sheets_total, 1);

        // Fits only when rotated: 100 × 200 piece on a 200 × 100 sheet.
        let only_rotated = ImpositionInput {
            sheet_width_mm: Millimetres::new(200),
            sheet_height_mm: Millimetres::new(100),
            piece_width_mm: Millimetres::new(100),
            piece_height_mm: Millimetres::new(200),
            margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            qty: 1,
            waste_bp: BasisPoints::new(0),
            setup_sheets: 0,
        };
        let result = calculate_imposition(only_rotated).expect("rotated-only fit should calculate");
        assert_eq!(result.not_rotated_per_sheet, 0);
        assert_eq!(result.rotated_per_sheet, 1);
        assert!(result.rotated);
        assert_eq!(result.per_sheet, 1);
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let base = v3_input();
        let invalid = [
            ImpositionInput {
                sheet_width_mm: Millimetres::new(0),
                ..base
            },
            ImpositionInput {
                sheet_height_mm: Millimetres::new(-1),
                ..base
            },
            ImpositionInput {
                piece_width_mm: Millimetres::new(0),
                ..base
            },
            ImpositionInput {
                piece_height_mm: Millimetres::new(-5),
                ..base
            },
            ImpositionInput {
                margin_mm: Millimetres::new(-1),
                ..base
            },
            ImpositionInput {
                gap_mm: Millimetres::new(-1),
                ..base
            },
            ImpositionInput { qty: 0, ..base },
            ImpositionInput { qty: -1, ..base },
            ImpositionInput {
                waste_bp: BasisPoints::new(-1),
                ..base
            },
            ImpositionInput {
                setup_sheets: -1,
                ..base
            },
        ];
        for input in invalid {
            assert_eq!(
                calculate_imposition(input),
                Err(ImpositionError::InvalidInput),
                "expected InvalidInput for {input:?}"
            );
        }
        assert_eq!(ImpositionError::InvalidInput.code(), "INVALID_INPUT");
        assert_eq!(ImpositionError::Overflow.code(), "OVERFLOW");
    }

    #[test]
    fn overflow_is_reported() {
        // per_sheet product overflows i64: i64::MAX × i64::MAX pieces.
        let huge_sheet = ImpositionInput {
            sheet_width_mm: Millimetres::new(i64::MAX),
            sheet_height_mm: Millimetres::new(i64::MAX),
            piece_width_mm: Millimetres::new(1),
            piece_height_mm: Millimetres::new(1),
            margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            qty: 1,
            waste_bp: BasisPoints::new(0),
            setup_sheets: 0,
        };
        assert_eq!(
            calculate_imposition(huge_sheet),
            Err(ImpositionError::Overflow)
        );

        // Waste result exceeds i64: 1 piece/sheet, qty i64::MAX, 100 % waste.
        let huge_waste = ImpositionInput {
            sheet_width_mm: Millimetres::new(100),
            sheet_height_mm: Millimetres::new(100),
            piece_width_mm: Millimetres::new(100),
            piece_height_mm: Millimetres::new(100),
            margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            qty: i64::MAX,
            waste_bp: BasisPoints::new(10_000),
            setup_sheets: 0,
        };
        assert_eq!(
            calculate_imposition(huge_waste),
            Err(ImpositionError::Overflow)
        );

        // Setup sheets push the total past i64.
        let huge_setup = ImpositionInput {
            sheet_width_mm: Millimetres::new(100),
            sheet_height_mm: Millimetres::new(100),
            piece_width_mm: Millimetres::new(50),
            piece_height_mm: Millimetres::new(50),
            margin_mm: Millimetres::new(0),
            gap_mm: Millimetres::new(0),
            qty: i64::MAX,
            waste_bp: BasisPoints::new(0),
            setup_sheets: i64::MAX,
        };
        assert_eq!(
            calculate_imposition(huge_setup),
            Err(ImpositionError::Overflow)
        );
    }

    #[test]
    fn sheets_never_decrease_with_quantity() {
        let base = v3_input();
        let mut previous_base = 0_i64;
        let mut previous_total = 0_i64;
        for qty in [1_i64, 23, 24, 25, 48, 49, 1_000, 2_400, 10_000] {
            let result = calculate_imposition(ImpositionInput { qty, ..base })
                .expect("quantity sample should calculate");
            assert!(result.sheets_base >= previous_base);
            assert!(result.sheets_total >= previous_total);
            assert!(result.sheets_total >= result.sheets_base);
            assert!(result.sheets_after_waste >= result.sheets_base);
            assert_eq!(result.sheets_total, result.sheets_after_waste + 2);
            previous_base = result.sheets_base;
            previous_total = result.sheets_total;
        }
    }
}
