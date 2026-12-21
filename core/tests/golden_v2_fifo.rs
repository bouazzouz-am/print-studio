//! Golden vector V2 — FIFO lot consumption (PRD §7.6, §7.9 V2, AC-5).
//!
//! Locks the two-lot FIFO example: consuming 12 m across a 10 m lot at
//! 480 DA/m and a 50 m lot at 500 DA/m produces two movements (10 000 and
//! 2 000 milli-m) costing 480 000 c and 100 000 c, leaves 0 and 48 000
//! milli-m, and totals 580 000 c. The estimate at the last purchase cost
//! (500 DA/m) is 600 000 c, so the variance is −20 000 c.

use print_studio_core::num::{Centimes, MilliCentimes, MilliUnits};
use print_studio_core::stock::fifo::{FifoConsumption, StockLot, consume_fifo};

fn v2_lots() -> [StockLot; 2] {
    [
        StockLot {
            id: 1,
            received_at: 1_000,
            remaining_qty_m: MilliUnits::new(10_000),
            unit_cost_mc: MilliCentimes::new(48_000_000),
        },
        StockLot {
            id: 2,
            received_at: 2_000,
            remaining_qty_m: MilliUnits::new(50_000),
            unit_cost_mc: MilliCentimes::new(50_000_000),
        },
    ]
}

fn consume_v2() -> FifoConsumption {
    consume_fifo(&v2_lots(), MilliUnits::new(12_000)).expect("V2 FIFO consumption should calculate")
}

#[test]
fn v2_fifo_golden_vector_matches_prd() {
    let result = consume_v2();

    assert_eq!(result.requested_qty_m, MilliUnits::new(12_000));
    assert_eq!(result.movements.len(), 2);

    // Lot A: 10.000 m @ 480 DA/m = 480 000 c, lot emptied.
    let first = result.movements[0];
    assert_eq!(first.lot_id, 1);
    assert_eq!(first.received_at, 1_000);
    assert_eq!(first.qty_m, MilliUnits::new(10_000));
    assert_eq!(first.unit_cost_mc, MilliCentimes::new(48_000_000));
    assert_eq!(first.cost_c, Centimes::new(480_000));
    assert_eq!(first.lot_remaining_qty_m, MilliUnits::ZERO);

    // Lot B: 2.000 m @ 500 DA/m = 100 000 c, 48.000 m left.
    let second = result.movements[1];
    assert_eq!(second.lot_id, 2);
    assert_eq!(second.received_at, 2_000);
    assert_eq!(second.qty_m, MilliUnits::new(2_000));
    assert_eq!(second.unit_cost_mc, MilliCentimes::new(50_000_000));
    assert_eq!(second.cost_c, Centimes::new(100_000));
    assert_eq!(second.lot_remaining_qty_m, MilliUnits::new(48_000));

    assert_eq!(result.total_qty_m, MilliUnits::new(12_000));
    assert_eq!(result.total_cost_c, Centimes::new(580_000));
    assert_eq!(result.unallocated_qty_m, MilliUnits::ZERO);
}

#[test]
fn v2_estimate_and_variance_match_prd() {
    let result = consume_v2();

    // Variance is actual FIFO cost minus the estimate: 580 000 − 600 000 = −20 000 c.
    let estimate_c = Centimes::new(600_000);
    let variance_c = Centimes::new(result.total_cost_c.raw() - estimate_c.raw());
    assert_eq!(variance_c, Centimes::new(-20_000));
}

#[test]
fn v2_result_is_independent_of_lot_input_order() {
    let lots = v2_lots();
    let reversed = [lots[1], lots[0]];
    let expected = consume_v2();
    for run in 0..1_000 {
        assert_eq!(
            consume_fifo(&lots, MilliUnits::new(12_000)).expect("V2 consumption should calculate"),
            expected,
            "V2 diverged on run {run}"
        );
        assert_eq!(
            consume_fifo(&reversed, MilliUnits::new(12_000))
                .expect("reversed V2 consumption should calculate"),
            expected,
            "V2 diverged for reversed input on run {run}"
        );
    }
    assert_eq!(expected.total_cost_c, Centimes::new(580_000));
}
