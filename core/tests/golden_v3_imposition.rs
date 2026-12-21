//! Golden vector V3 — card imposition (PRD §7.4, §7.9 V3).
//!
//! Locks the SRA3 card example: 90×50 mm cards on a 320×450 mm sheet with a
//! 5 mm margin and 2 mm gap. Both orientations yield 24 pieces per sheet, so
//! the not-rotated layout wins; 1 000 cards give 42 base sheets, 3 % waste
//! raises that to 44, and 2 setup sheets bring the total to 46.

use print_studio_core::imposition::{ImpositionBreakdown, ImpositionInput, calculate_imposition};
use print_studio_core::num::{BasisPoints, Millimetres};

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

fn calculate_v3() -> ImpositionBreakdown {
    calculate_imposition(v3_input()).expect("V3 imposition should calculate")
}

#[test]
fn v3_imposition_golden_vector_matches_prd() {
    let result = calculate_v3();

    // Echoed inputs.
    assert_eq!(result.sheet_width_mm, Millimetres::new(320));
    assert_eq!(result.sheet_height_mm, Millimetres::new(450));
    assert_eq!(result.piece_width_mm, Millimetres::new(90));
    assert_eq!(result.piece_height_mm, Millimetres::new(50));
    assert_eq!(result.margin_mm, Millimetres::new(5));
    assert_eq!(result.gap_mm, Millimetres::new(2));
    assert_eq!(result.qty, 1_000);
    assert_eq!(result.waste_bp, BasisPoints::new(300));
    assert_eq!(result.setup_sheets, 2);

    // Printable sheet 310 × 440 mm.
    assert_eq!(result.printable_width_mm, Millimetres::new(310));
    assert_eq!(result.printable_height_mm, Millimetres::new(440));

    // Not rotated: floor((310+2)/(90+2)) = 3 × floor((440+2)/(50+2)) = 8 = 24.
    assert_eq!(result.not_rotated_n_a, 3);
    assert_eq!(result.not_rotated_n_d, 8);
    assert_eq!(result.not_rotated_per_sheet, 24);

    // Rotated: floor((310+2)/(50+2)) = 6 × floor((440+2)/(90+2)) = 4 = 24.
    assert_eq!(result.rotated_n_a, 6);
    assert_eq!(result.rotated_n_d, 4);
    assert_eq!(result.rotated_per_sheet, 24);

    // Tie keeps the piece not rotated.
    assert!(!result.rotated);
    assert_eq!(result.n_a, 3);
    assert_eq!(result.n_d, 8);
    assert_eq!(result.per_sheet, 24);

    // ceil(1 000 / 24) = 42 base; ceil(42 × 10 300 / 10 000) = ceil(43.26) = 44;
    // 44 + 2 setup = 46 total.
    assert_eq!(result.sheets_base, 42);
    assert_eq!(result.sheets_after_waste, 44);
    assert_eq!(result.sheets_total, 46);
}

#[test]
fn v3_result_is_identical_across_1000_runs() {
    let expected = calculate_v3();
    for run in 0..1_000 {
        assert_eq!(
            calculate_v3(),
            expected,
            "V3 imposition diverged on run {run}"
        );
        assert_eq!(expected.per_sheet, 24);
        assert_eq!(expected.sheets_total, 46);
    }
}
