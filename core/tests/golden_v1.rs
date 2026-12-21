//! Golden vector V1 — bâche banner (PRD §7.9, AC-1).
//!
//! Locks the full calculation chain for the banner example: roll-material
//! consumption, print and finishing operations, and the pricing pipeline
//! (steps 1–7 plus effective margin). The vector must produce identical
//! breakdowns on every run.

use print_studio_core::breakdown::{ManualDiscount, PricingBreakdown, PricingInput};
use print_studio_core::materials::roll::{RollBreakdown, RollInput, RollPolicy, calculate_roll};
use print_studio_core::num::{BasisPoints, Centimes, MilliCentimes, MilliUnits, Millimetres};
use print_studio_core::operations::{
    OperationBreakdown, OperationInput, UnitsRule, calculate_operation,
};
use print_studio_core::pricing::calculate_price;

#[derive(Debug, PartialEq, Eq)]
struct V1Result {
    roll: RollBreakdown,
    print: OperationBreakdown,
    finish: OperationBreakdown,
    pricing: PricingBreakdown,
}

fn calculate_v1() -> V1Result {
    // Material: 3000×1000 mm banner, qty 2, on a 1600 mm roll with 20 mm side
    // margins and 20 mm gaps, no setup waste, no waste, 500 DA/m (50 000 000 mc/m).
    let roll = calculate_roll(RollInput {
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
    })
    .expect("V1 roll should calculate");

    // Print: 150 DA/m² = 15 000 c/m² on the printed area.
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

    // Finishing: 40 DA/piece = 4 000 c/piece.
    let finish = calculate_operation(OperationInput {
        rule: UnitsRule::PerPiece { qty: 2 },
        rate_c: Centimes::new(4_000),
        min_charge_c: Centimes::ZERO,
    })
    .expect("V1 finishing operation should calculate");

    let operations_cost_c = Centimes::new(print.cost_c.raw() + finish.cost_c.raw());

    // Pricing: margin 35 % (3 500 bp), client tier Entreprise (no adjustment),
    // manual discount 5 % (500 bp), min charge 2 000 DA (200 000 c),
    // rounding step 50 DA (5 000 c). Agency floor set to 1 500 bp.
    let pricing = calculate_price(PricingInput {
        materials_cost_c: roll.cost_c,
        operations_cost_c,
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
    })
    .expect("V1 pricing should calculate");

    V1Result {
        roll,
        print,
        finish,
        pricing,
    }
}

#[test]
fn v1_golden_vector_matches_prd() {
    let result = calculate_v1();

    // --- Roll material breakdown (PRD §7.3, §7.9 V1). ---
    let roll = result.roll;
    assert_eq!(roll.piece_width_mm, Millimetres::new(3_000));
    assert_eq!(roll.piece_height_mm, Millimetres::new(1_000));
    assert_eq!(roll.qty, 2);
    assert_eq!(roll.roll_width_mm, Millimetres::new(1_600));
    assert_eq!(roll.side_margin_mm, Millimetres::new(20));
    assert_eq!(roll.gap_mm, Millimetres::new(20));
    assert_eq!(roll.setup_waste_mm, Millimetres::new(0));
    assert_eq!(roll.waste_bp, BasisPoints::new(0));
    assert_eq!(roll.last_purchase_cost_mc, MilliCentimes::new(50_000_000));
    assert_eq!(roll.policy, RollPolicy::FullWidth);
    // Printable width 1600 − 40 = 1560 mm.
    assert_eq!(roll.printable_width_mm, Millimetres::new(1_560));
    // 3000 > 1560, so the not-rotated layout does not fit; rotated fits
    // 1 across × 2 rows: 2×3000 + 1×20 = 6020 mm.
    assert_eq!(roll.not_rotated_length_mm, None);
    assert_eq!(roll.rotated_length_mm, Some(Millimetres::new(6_020)));
    assert!(roll.rotated);
    assert_eq!(roll.n_across, 1);
    assert_eq!(roll.rows, 2);
    assert_eq!(roll.length_mm, Millimetres::new(6_020));
    assert_eq!(roll.length_billed_mm, Millimetres::new(6_020));
    assert_eq!(roll.exact_area_length_mm, Millimetres::new(3_750));
    assert_eq!(roll.consumption_milli_m, MilliUnits::new(6_020));
    // 6020 × 50 000 000 / 1 000 000 = 301 000 c (3 010 DA).
    assert_eq!(roll.cost_c, Centimes::new(301_000));

    // --- Print operation (PRD §7.5, §7.9 V1). ---
    let print = result.print;
    assert_eq!(
        print.rule,
        UnitsRule::PrintedArea {
            piece_width_mm: Millimetres::new(3_000),
            piece_height_mm: Millimetres::new(1_000),
            qty: 2,
            sides: 1,
        }
    );
    assert_eq!(print.units_milli, MilliUnits::new(6_000));
    assert_eq!(print.rate_c, Centimes::new(15_000));
    assert_eq!(print.computed_cost_c, Centimes::new(90_000));
    assert_eq!(print.min_charge_c, Centimes::ZERO);
    assert!(!print.min_charge_applied);
    assert_eq!(print.cost_c, Centimes::new(90_000));

    // --- Finishing operation (PRD §7.5, §7.9 V1). ---
    let finish = result.finish;
    assert_eq!(finish.rule, UnitsRule::PerPiece { qty: 2 });
    assert_eq!(finish.units_milli, MilliUnits::new(2_000));
    assert_eq!(finish.rate_c, Centimes::new(4_000));
    assert_eq!(finish.computed_cost_c, Centimes::new(8_000));
    assert_eq!(finish.min_charge_c, Centimes::ZERO);
    assert!(!finish.min_charge_applied);
    assert_eq!(finish.cost_c, Centimes::new(8_000));

    // --- Pricing breakdown (PRD §7.1, §7.8, §7.9 V1). ---
    let pricing = result.pricing;
    // Inputs echoed.
    assert_eq!(pricing.materials_cost_c, Centimes::new(301_000));
    assert_eq!(pricing.operations_cost_c, Centimes::new(98_000));
    assert_eq!(pricing.margin_bp, BasisPoints::new(3_500));
    assert_eq!(pricing.qty_in_pricing_unit, MilliUnits::new(2_000));
    assert_eq!(pricing.volume_tier, None);
    assert_eq!(pricing.client_adjustment, None);
    assert_eq!(
        pricing.manual_discount,
        ManualDiscount::Percent {
            discount_bp: BasisPoints::new(500),
        }
    );
    assert_eq!(pricing.line_min_charge_c, Centimes::new(200_000));
    assert_eq!(pricing.rounding_step_c, Some(Centimes::new(5_000)));
    assert_eq!(pricing.price_override_c, None);
    assert_eq!(pricing.margin_floor_bp, BasisPoints::new(1_500));

    // Step 1: C_line = 301 000 + 90 000 + 8 000 = 399 000 c (3 990 DA).
    assert_eq!(pricing.c_line_c, Centimes::new(399_000));
    // Step 2: P1 = 399 000 × 13 500 / 10 000 = 538 650 c.
    assert_eq!(pricing.p1_c, Centimes::new(538_650));
    // Step 3: no volume tier.
    assert_eq!(pricing.volume_tier_price_c, None);
    assert!(!pricing.volume_tier_applied);
    assert_eq!(pricing.p2_c, Centimes::new(538_650));
    // Step 4: Entreprise tier has no adjustment.
    assert_eq!(pricing.client_adjustment_price_c, None);
    assert!(!pricing.client_adjustment_applied);
    assert_eq!(pricing.p3_c, Centimes::new(538_650));
    // Step 5: −5 % → 538 650 × 9 500 / 10 000 = 511 717.5 → 511 718 c.
    assert!(pricing.manual_discount_applied);
    assert_eq!(pricing.p4_c, Centimes::new(511_718));
    // Step 6: max(511 718, 200 000) = 511 718 c.
    assert!(!pricing.min_charge_applied);
    assert_eq!(pricing.p5_c, Centimes::new(511_718));
    // Step 7: round to 5 000 → 102 × 5 000 = 510 000 c (5 100 DA).
    assert_eq!(pricing.p_rounded_c, Centimes::new(510_000));
    // No override.
    assert!(!pricing.price_override_applied);
    assert_eq!(pricing.p_final_c, Centimes::new(510_000));
    // Effective margin on price: floor((510 000 − 399 000) × 10 000 / 510 000) = 2 176 bp.
    assert_eq!(pricing.effective_margin_bp, Some(BasisPoints::new(2_176)));
    assert!(!pricing.below_margin_floor);
}

#[test]
fn v1_is_identical_across_1000_runs() {
    let expected = calculate_v1();
    for run in 0..1_000 {
        let actual = calculate_v1();
        assert_eq!(actual, expected, "V1 diverged on run {run}");
        assert_eq!(actual.pricing.p_final_c, Centimes::new(510_000));
        assert_eq!(
            actual.pricing.effective_margin_bp,
            Some(BasisPoints::new(2_176))
        );
    }
}
