//! Pure FIFO lot consumption (PRD §7.6, §7.9 V2).
//!
//! Consumes available stock from lots oldest `received_at` first (tie: lowest
//! lot id), splitting a requested quantity across lots into one movement per
//! lot crossed. Each movement's cost uses that lot's `unit_cost_mc` with
//! half-up rounding. Negative-lot creation for insufficient stock is a
//! persistence-layer concern (M1); this function reports the uncovered
//! remainder instead.

use crate::num::{Centimes, MilliCentimes, MilliUnits};
use crate::rounding::mul_div_round_half_up;

const UNIT_COST_SCALE: i128 = 1_000_000;

/// One available stock lot (PRD §6.2 `stock_lots`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StockLot {
    /// Lot identifier; breaks ties between lots received at the same instant.
    pub id: i64,
    /// Sortable receipt timestamp (oldest first), e.g. UTC epoch milliseconds.
    pub received_at: i64,
    /// Quantity still available in the lot, milli-units of the base unit.
    pub remaining_qty_m: MilliUnits,
    /// Lot unit cost, milli-centimes per base unit.
    pub unit_cost_mc: MilliCentimes,
}

/// One consumption movement against a single lot (PRD §6.2 `stock_movements`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FifoMovement {
    /// Lot consumed.
    pub lot_id: i64,
    /// Receipt timestamp of the consumed lot, echoed for traceability.
    pub received_at: i64,
    /// Quantity consumed from this lot, milli-units (always positive).
    pub qty_m: MilliUnits,
    /// Lot unit cost applied to this movement, milli-centimes per base unit.
    pub unit_cost_mc: MilliCentimes,
    /// Movement cost in centimes: `round_half_up(qty_m × unit_cost_mc / 1_000_000)`.
    pub cost_c: Centimes,
    /// Lot quantity remaining after this movement, milli-units.
    pub lot_remaining_qty_m: MilliUnits,
}

/// Result of a FIFO consumption across lots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FifoConsumption {
    /// Requested quantity, milli-units.
    pub requested_qty_m: MilliUnits,
    /// One movement per lot crossed, in consumption order (oldest first).
    pub movements: Vec<FifoMovement>,
    /// Total quantity covered by lots, milli-units.
    pub total_qty_m: MilliUnits,
    /// Total cost of all movements in centimes.
    pub total_cost_c: Centimes,
    /// Quantity not covered by available lots, milli-units; zero when stock
    /// was sufficient. The caller decides how to handle it (M1 creates a
    /// negative-stock lot at the variant's last purchase cost).
    pub unallocated_qty_m: MilliUnits,
}

/// Typed errors for FIFO consumption.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FifoError {
    /// An input is out of range (non-positive request, negative lot quantity
    /// or negative unit cost).
    InvalidInput,
    /// A movement cost or the total cost does not fit in `i64`.
    Overflow,
}

impl FifoError {
    /// Stable error code for breakdowns and UI messages.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "INVALID_INPUT",
            Self::Overflow => "OVERFLOW",
        }
    }
}

fn to_i64(value: i128) -> Result<i64, FifoError> {
    i64::try_from(value).map_err(|_| FifoError::Overflow)
}

/// Consumes `requested_qty_m` from `lots` using FIFO (PRD §7.6).
///
/// Lots are ordered by ascending `received_at`, then ascending `id`. Each lot
/// crossed produces exactly one [`FifoMovement`]; lots with zero remaining are
/// skipped. The input slice is not mutated.
///
/// # Errors
/// - [`FifoError::InvalidInput`] when `requested_qty_m` is not positive, or a
///   lot has negative `remaining_qty_m` or negative `unit_cost_mc`.
/// - [`FifoError::Overflow`] when a movement cost or the total cost does not
///   fit in `i64`.
pub fn consume_fifo(
    lots: &[StockLot],
    requested_qty_m: MilliUnits,
) -> Result<FifoConsumption, FifoError> {
    let requested = requested_qty_m.raw();
    if requested <= 0 {
        return Err(FifoError::InvalidInput);
    }
    for lot in lots {
        if lot.remaining_qty_m.raw() < 0 || lot.unit_cost_mc.raw() < 0 {
            return Err(FifoError::InvalidInput);
        }
    }

    let mut ordered: Vec<StockLot> = lots.to_vec();
    ordered.sort_unstable_by_key(|lot| (lot.received_at, lot.id));

    let mut needed = requested;
    let mut total_cost: i128 = 0;
    let mut movements = Vec::new();

    for lot in ordered {
        if needed == 0 {
            break;
        }
        let available = lot.remaining_qty_m.raw();
        if available == 0 {
            continue;
        }
        let taken = available.min(needed);
        let cost = mul_div_round_half_up(
            i128::from(taken),
            i128::from(lot.unit_cost_mc.raw()),
            UNIT_COST_SCALE,
        )
        .ok_or(FifoError::Overflow)?;
        let cost_c = to_i64(cost)?;
        total_cost = total_cost
            .checked_add(i128::from(cost_c))
            .ok_or(FifoError::Overflow)?;
        movements.push(FifoMovement {
            lot_id: lot.id,
            received_at: lot.received_at,
            qty_m: MilliUnits::new(taken),
            unit_cost_mc: lot.unit_cost_mc,
            cost_c: Centimes::new(cost_c),
            lot_remaining_qty_m: MilliUnits::new(available - taken),
        });
        needed -= taken;
    }

    let total_cost_c = to_i64(total_cost)?;
    let total_qty = requested - needed;

    Ok(FifoConsumption {
        requested_qty_m,
        movements,
        total_qty_m: MilliUnits::new(total_qty),
        total_cost_c: Centimes::new(total_cost_c),
        unallocated_qty_m: MilliUnits::new(needed),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn v2_fifo_consumption_matches_prd() {
        let result = consume_fifo(&v2_lots(), MilliUnits::new(12_000))
            .expect("V2 consumption should calculate");
        assert_eq!(result.requested_qty_m, MilliUnits::new(12_000));
        assert_eq!(result.movements.len(), 2);

        let first = result.movements[0];
        assert_eq!(first.lot_id, 1);
        assert_eq!(first.received_at, 1_000);
        assert_eq!(first.qty_m, MilliUnits::new(10_000));
        assert_eq!(first.unit_cost_mc, MilliCentimes::new(48_000_000));
        assert_eq!(first.cost_c, Centimes::new(480_000));
        assert_eq!(first.lot_remaining_qty_m, MilliUnits::ZERO);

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
    fn oldest_received_at_is_consumed_first_regardless_of_input_order() {
        let lots = [
            StockLot {
                id: 30,
                received_at: 3_000,
                remaining_qty_m: MilliUnits::new(5_000),
                unit_cost_mc: MilliCentimes::new(30_000_000),
            },
            StockLot {
                id: 10,
                received_at: 1_000,
                remaining_qty_m: MilliUnits::new(2_000),
                unit_cost_mc: MilliCentimes::new(10_000_000),
            },
            StockLot {
                id: 20,
                received_at: 2_000,
                remaining_qty_m: MilliUnits::new(4_000),
                unit_cost_mc: MilliCentimes::new(20_000_000),
            },
        ];
        let result = consume_fifo(&lots, MilliUnits::new(5_000))
            .expect("out-of-order lots should calculate");
        assert_eq!(result.movements.len(), 2);
        assert_eq!(result.movements[0].lot_id, 10);
        assert_eq!(result.movements[0].qty_m, MilliUnits::new(2_000));
        assert_eq!(result.movements[0].cost_c, Centimes::new(20_000));
        assert_eq!(result.movements[0].lot_remaining_qty_m, MilliUnits::ZERO);
        assert_eq!(result.movements[1].lot_id, 20);
        assert_eq!(result.movements[1].qty_m, MilliUnits::new(3_000));
        assert_eq!(result.movements[1].cost_c, Centimes::new(60_000));
        assert_eq!(
            result.movements[1].lot_remaining_qty_m,
            MilliUnits::new(1_000)
        );
        assert_eq!(result.total_cost_c, Centimes::new(80_000));
        assert_eq!(result.unallocated_qty_m, MilliUnits::ZERO);
    }

    #[test]
    fn received_at_tie_uses_lowest_lot_id() {
        let lots = [
            StockLot {
                id: 7,
                received_at: 5_000,
                remaining_qty_m: MilliUnits::new(1_000),
                unit_cost_mc: MilliCentimes::new(7_000_000),
            },
            StockLot {
                id: 3,
                received_at: 5_000,
                remaining_qty_m: MilliUnits::new(1_000),
                unit_cost_mc: MilliCentimes::new(3_000_000),
            },
            StockLot {
                id: 5,
                received_at: 5_000,
                remaining_qty_m: MilliUnits::new(1_000),
                unit_cost_mc: MilliCentimes::new(5_000_000),
            },
        ];
        let result =
            consume_fifo(&lots, MilliUnits::new(2_500)).expect("tied lots should calculate");
        assert_eq!(result.movements.len(), 3);
        assert_eq!(result.movements[0].lot_id, 3);
        assert_eq!(result.movements[1].lot_id, 5);
        assert_eq!(result.movements[2].lot_id, 7);
        assert_eq!(result.movements[0].qty_m, MilliUnits::new(1_000));
        assert_eq!(result.movements[1].qty_m, MilliUnits::new(1_000));
        assert_eq!(result.movements[2].qty_m, MilliUnits::new(500));
        assert_eq!(result.movements[0].cost_c, Centimes::new(3_000));
        assert_eq!(result.movements[1].cost_c, Centimes::new(5_000));
        assert_eq!(result.movements[2].cost_c, Centimes::new(3_500));
        assert_eq!(result.total_cost_c, Centimes::new(11_500));
        assert_eq!(result.unallocated_qty_m, MilliUnits::ZERO);
    }

    #[test]
    fn consumption_splits_across_multiple_lots() {
        let lots = [
            StockLot {
                id: 1,
                received_at: 1,
                remaining_qty_m: MilliUnits::new(1_000),
                unit_cost_mc: MilliCentimes::new(1_000_000),
            },
            StockLot {
                id: 2,
                received_at: 2,
                remaining_qty_m: MilliUnits::new(2_000),
                unit_cost_mc: MilliCentimes::new(2_000_000),
            },
            StockLot {
                id: 3,
                received_at: 3,
                remaining_qty_m: MilliUnits::new(3_000),
                unit_cost_mc: MilliCentimes::new(3_000_000),
            },
        ];
        let result =
            consume_fifo(&lots, MilliUnits::new(6_000)).expect("multi-lot consumption should work");
        assert_eq!(result.movements.len(), 3);
        assert_eq!(result.movements[0].lot_id, 1);
        assert_eq!(result.movements[1].lot_id, 2);
        assert_eq!(result.movements[2].lot_id, 3);
        assert_eq!(result.movements[0].qty_m, MilliUnits::new(1_000));
        assert_eq!(result.movements[1].qty_m, MilliUnits::new(2_000));
        assert_eq!(result.movements[2].qty_m, MilliUnits::new(3_000));
        assert_eq!(result.movements[0].cost_c, Centimes::new(1_000));
        assert_eq!(result.movements[1].cost_c, Centimes::new(4_000));
        assert_eq!(result.movements[2].cost_c, Centimes::new(9_000));
        assert_eq!(result.total_qty_m, MilliUnits::new(6_000));
        assert_eq!(result.total_cost_c, Centimes::new(14_000));
        assert_eq!(result.unallocated_qty_m, MilliUnits::ZERO);
    }

    #[test]
    fn exact_boundary_does_not_create_empty_or_zero_movements() {
        let lots = [
            StockLot {
                id: 1,
                received_at: 1,
                remaining_qty_m: MilliUnits::ZERO,
                unit_cost_mc: MilliCentimes::new(10_000_000),
            },
            StockLot {
                id: 2,
                received_at: 2,
                remaining_qty_m: MilliUnits::new(4_000),
                unit_cost_mc: MilliCentimes::new(20_000_000),
            },
            StockLot {
                id: 3,
                received_at: 3,
                remaining_qty_m: MilliUnits::new(5_000),
                unit_cost_mc: MilliCentimes::new(30_000_000),
            },
        ];
        let result = consume_fifo(&lots, MilliUnits::new(4_000))
            .expect("boundary consumption should calculate");
        assert_eq!(result.movements.len(), 1);
        assert_eq!(result.movements[0].lot_id, 2);
        assert_eq!(result.movements[0].qty_m, MilliUnits::new(4_000));
        assert_eq!(result.movements[0].cost_c, Centimes::new(80_000));
        assert_eq!(result.movements[0].lot_remaining_qty_m, MilliUnits::ZERO);
        assert_eq!(result.total_cost_c, Centimes::new(80_000));
        assert_eq!(result.unallocated_qty_m, MilliUnits::ZERO);
    }

    #[test]
    fn partial_consumption_within_one_lot() {
        let result = consume_fifo(&v2_lots(), MilliUnits::new(2_500))
            .expect("partial consumption should calculate");
        assert_eq!(result.movements.len(), 1);
        assert_eq!(result.movements[0].lot_id, 1);
        assert_eq!(result.movements[0].qty_m, MilliUnits::new(2_500));
        assert_eq!(result.movements[0].cost_c, Centimes::new(120_000));
        assert_eq!(
            result.movements[0].lot_remaining_qty_m,
            MilliUnits::new(7_500)
        );
        assert_eq!(result.total_qty_m, MilliUnits::new(2_500));
        assert_eq!(result.total_cost_c, Centimes::new(120_000));
        assert_eq!(result.unallocated_qty_m, MilliUnits::ZERO);
    }

    #[test]
    fn movement_cost_rounds_half_up() {
        // 1 milli-m × 500 000 mc/m = 0.5 c -> 1 c (tie away from zero).
        let tie = [StockLot {
            id: 1,
            received_at: 1,
            remaining_qty_m: MilliUnits::new(10),
            unit_cost_mc: MilliCentimes::new(500_000),
        }];
        let result = consume_fifo(&tie, MilliUnits::new(1)).expect("tie cost should calculate");
        assert_eq!(result.movements[0].cost_c, Centimes::new(1));

        // 3 milli-m × 500 000 mc/m = 1.5 c -> 2 c.
        let result = consume_fifo(&tie, MilliUnits::new(3)).expect("tie cost should calculate");
        assert_eq!(result.movements[0].cost_c, Centimes::new(2));

        // 1 milli-m × 499 999 mc/m = 0.499999 c -> 0 c.
        let below = [StockLot {
            unit_cost_mc: MilliCentimes::new(499_999),
            ..tie[0]
        }];
        let result = consume_fifo(&below, MilliUnits::new(1)).expect("below tie should calculate");
        assert_eq!(result.movements[0].cost_c, Centimes::ZERO);

        // Free stock costs zero.
        let free = [StockLot {
            unit_cost_mc: MilliCentimes::ZERO,
            ..tie[0]
        }];
        let result = consume_fifo(&free, MilliUnits::new(5)).expect("free stock should calculate");
        assert_eq!(result.total_cost_c, Centimes::ZERO);
    }

    #[test]
    fn insufficient_stock_reports_unallocated_remainder() {
        let lots = [
            StockLot {
                id: 1,
                received_at: 1,
                remaining_qty_m: MilliUnits::new(10_000),
                unit_cost_mc: MilliCentimes::new(48_000_000),
            },
            StockLot {
                id: 2,
                received_at: 2,
                remaining_qty_m: MilliUnits::new(5_000),
                unit_cost_mc: MilliCentimes::new(50_000_000),
            },
        ];
        let result = consume_fifo(&lots, MilliUnits::new(20_000))
            .expect("short stock still consumes available lots");
        assert_eq!(result.movements.len(), 2);
        assert_eq!(result.movements[0].qty_m, MilliUnits::new(10_000));
        assert_eq!(result.movements[1].qty_m, MilliUnits::new(5_000));
        assert_eq!(result.movements[1].lot_remaining_qty_m, MilliUnits::ZERO);
        assert_eq!(result.total_qty_m, MilliUnits::new(15_000));
        assert_eq!(result.total_cost_c, Centimes::new(730_000));
        assert_eq!(result.unallocated_qty_m, MilliUnits::new(5_000));

        // No lots at all: everything is unallocated and nothing is consumed.
        let empty =
            consume_fifo(&[], MilliUnits::new(1_000)).expect("empty stock should calculate");
        assert!(empty.movements.is_empty());
        assert_eq!(empty.total_qty_m, MilliUnits::ZERO);
        assert_eq!(empty.total_cost_c, Centimes::ZERO);
        assert_eq!(empty.unallocated_qty_m, MilliUnits::new(1_000));
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let base = [StockLot {
            id: 1,
            received_at: 1,
            remaining_qty_m: MilliUnits::new(1_000),
            unit_cost_mc: MilliCentimes::new(1_000_000),
        }];
        assert_eq!(
            consume_fifo(&base, MilliUnits::ZERO),
            Err(FifoError::InvalidInput)
        );
        assert_eq!(
            consume_fifo(&base, MilliUnits::new(-1)),
            Err(FifoError::InvalidInput)
        );
        let negative_remaining = [StockLot {
            remaining_qty_m: MilliUnits::new(-1),
            ..base[0]
        }];
        assert_eq!(
            consume_fifo(&negative_remaining, MilliUnits::new(100)),
            Err(FifoError::InvalidInput)
        );
        let negative_cost = [StockLot {
            unit_cost_mc: MilliCentimes::new(-1),
            ..base[0]
        }];
        assert_eq!(
            consume_fifo(&negative_cost, MilliUnits::new(100)),
            Err(FifoError::InvalidInput)
        );
        assert_eq!(FifoError::InvalidInput.code(), "INVALID_INPUT");
        assert_eq!(FifoError::Overflow.code(), "OVERFLOW");
    }

    #[test]
    fn overflow_is_reported() {
        // Single movement cost exceeds i64 centimes.
        let huge_cost = [StockLot {
            id: 1,
            received_at: 1,
            remaining_qty_m: MilliUnits::new(i64::MAX),
            unit_cost_mc: MilliCentimes::new(i64::MAX),
        }];
        assert_eq!(
            consume_fifo(&huge_cost, MilliUnits::new(i64::MAX)),
            Err(FifoError::Overflow)
        );

        // Each movement fits, but their sum exceeds i64 centimes.
        let lots = [
            StockLot {
                id: 1,
                received_at: 1,
                remaining_qty_m: MilliUnits::new(4_000_000_000_000_000_000),
                unit_cost_mc: MilliCentimes::new(2_000_000),
            },
            StockLot {
                id: 2,
                received_at: 2,
                remaining_qty_m: MilliUnits::new(4_000_000_000_000_000_000),
                unit_cost_mc: MilliCentimes::new(2_000_000),
            },
        ];
        assert_eq!(
            consume_fifo(&lots, MilliUnits::new(8_000_000_000_000_000_000)),
            Err(FifoError::Overflow)
        );
    }

    #[test]
    fn totals_are_consistent_for_sample_requests() {
        let lots = v2_lots();
        let mut previous_cost = 0_i64;
        let mut previous_qty = 0_i64;
        for qty in [1_i64, 2_500, 10_000, 10_001, 12_000, 60_000, 80_000] {
            let result =
                consume_fifo(&lots, MilliUnits::new(qty)).expect("sample request should calculate");
            let movement_qty: i64 = result.movements.iter().map(|m| m.qty_m.raw()).sum();
            let movement_cost: i64 = result.movements.iter().map(|m| m.cost_c.raw()).sum();
            assert_eq!(movement_qty, result.total_qty_m.raw());
            assert_eq!(movement_cost, result.total_cost_c.raw());
            assert_eq!(
                result.total_qty_m.raw() + result.unallocated_qty_m.raw(),
                qty
            );
            assert!(result.total_qty_m.raw() >= previous_qty);
            assert!(result.total_cost_c.raw() >= previous_cost);
            previous_qty = result.total_qty_m.raw();
            previous_cost = result.total_cost_c.raw();
        }
    }
}
