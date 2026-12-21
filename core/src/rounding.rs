//! Normative integer rounding primitives (PRD §4.1).
//!
//! Every division in the domain layer rounds half up: ties go away from zero.
//! For positive values this is ordinary half-up rounding; for negative values
//! (credits and adjustments) it is half away from zero. All helpers operate on
//! `i128` intermediates and return `None` on division by zero or overflow
//! instead of panicking or wrapping. No floats are used.

/// Converts a magnitude and sign into an `i128`, returning `None` on overflow.
fn signed_from_magnitude(magnitude: u128, negative: bool) -> Option<i128> {
    const MAX_MAGNITUDE: u128 = i128::MAX as u128;
    const MIN_MAGNITUDE: u128 = MAX_MAGNITUDE + 1;

    if negative {
        if magnitude == MIN_MAGNITUDE {
            Some(i128::MIN)
        } else if magnitude <= MAX_MAGNITUDE {
            Some(-(magnitude as i128))
        } else {
            None
        }
    } else if magnitude <= MAX_MAGNITUDE {
        Some(magnitude as i128)
    } else {
        None
    }
}

/// Divides `numerator` by `denominator`, rounding to the nearest integer with
/// ties away from zero (the PRD's `round_half_up`).
///
/// Positive ties round up (`5 / 2 -> 3`); negative ties round away from zero
/// (`-5 / 2 -> -3`). Returns `None` when `denominator` is zero or the result
/// does not fit in `i128`.
#[must_use]
pub fn div_round_half_up(numerator: i128, denominator: i128) -> Option<i128> {
    if denominator == 0 {
        return None;
    }
    let negative = (numerator < 0) ^ (denominator < 0);
    let magnitude = numerator.unsigned_abs();
    let divisor = denominator.unsigned_abs();
    let mut quotient = magnitude / divisor;
    let remainder = magnitude % divisor;
    if remainder >= divisor - remainder {
        quotient = quotient.checked_add(1)?;
    }
    signed_from_magnitude(quotient, negative)
}

/// Divides `numerator` by `denominator`, rounding toward positive infinity
/// (mathematical ceiling: `3 / 2 -> 2`, `-3 / 2 -> -1`).
///
/// Returns `None` when `denominator` is zero or the result does not fit in
/// `i128`.
#[must_use]
pub fn div_ceil(numerator: i128, denominator: i128) -> Option<i128> {
    if denominator == 0 {
        return None;
    }
    let quotient = numerator.checked_div(denominator)?;
    let remainder = numerator.checked_rem(denominator)?;
    if remainder != 0 && (remainder > 0) == (denominator > 0) {
        quotient.checked_add(1)
    } else {
        Some(quotient)
    }
}

/// Divides `numerator` by `denominator`, rounding toward negative infinity
/// (mathematical floor: `3 / 2 -> 1`, `-3 / 2 -> -2`).
///
/// Returns `None` when `denominator` is zero or the result does not fit in
/// `i128`.
#[must_use]
pub fn div_floor(numerator: i128, denominator: i128) -> Option<i128> {
    if denominator == 0 {
        return None;
    }
    let quotient = numerator.checked_div(denominator)?;
    let remainder = numerator.checked_rem(denominator)?;
    if remainder != 0 && (remainder > 0) != (denominator > 0) {
        quotient.checked_sub(1)
    } else {
        Some(quotient)
    }
}

/// Rounds `value` to the nearest multiple of `step` with ties away from zero:
/// `round_to_step(x, s) = round_half_up(x / s) * s` (PRD §7.1 step 7).
///
/// `step` must be positive (for example 5 000 or 10 000 centimes). Returns
/// `None` when `step <= 0` or the result does not fit in `i128`.
#[must_use]
pub fn round_to_step(value: i128, step: i128) -> Option<i128> {
    if step <= 0 {
        return None;
    }
    div_round_half_up(value, step)?.checked_mul(step)
}

/// Computes `(a * b) / divisor` with a checked `i128` product and half-up
/// (ties away from zero) rounding, matching the PRD cost-of-quantity formula
/// `round_half_up(qty_milli * unit_cost_mc / 1_000_000)`.
#[must_use]
pub fn mul_div_round_half_up(a: i128, b: i128, divisor: i128) -> Option<i128> {
    div_round_half_up(a.checked_mul(b)?, divisor)
}

/// Computes `ceil((a * b) / divisor)` with a checked `i128` product; ceiling
/// helper for area and waste calculations.
#[must_use]
pub fn mul_div_ceil(a: i128, b: i128, divisor: i128) -> Option<i128> {
    div_ceil(a.checked_mul(b)?, divisor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_values_round_half_up() {
        assert_eq!(div_round_half_up(5, 2), Some(3)); // 2.5 tie
        assert_eq!(div_round_half_up(1, 2), Some(1)); // 0.5 tie
        assert_eq!(div_round_half_up(15, 10), Some(2)); // 1.5 tie
        assert_eq!(div_round_half_up(25, 10), Some(3)); // 2.5 tie
        assert_eq!(div_round_half_up(4, 2), Some(2)); // exact
        assert_eq!(div_round_half_up(4, 3), Some(1)); // 1.333
        assert_eq!(div_round_half_up(5, 3), Some(2)); // 1.667
        assert_eq!(div_round_half_up(0, 5), Some(0));
    }

    #[test]
    fn negative_ties_round_away_from_zero() {
        assert_eq!(div_round_half_up(-5, 2), Some(-3)); // -2.5 tie
        assert_eq!(div_round_half_up(-1, 2), Some(-1)); // -0.5 tie
        assert_eq!(div_round_half_up(-15, 10), Some(-2)); // -1.5 tie
        assert_eq!(div_round_half_up(-4, 2), Some(-2)); // exact
        assert_eq!(div_round_half_up(-4, 3), Some(-1)); // -1.333
        assert_eq!(div_round_half_up(-5, 3), Some(-2)); // -1.667
        // Sign combinations follow the same tie-away-from-zero rule.
        assert_eq!(div_round_half_up(5, -2), Some(-3));
        assert_eq!(div_round_half_up(-5, -2), Some(3));
        assert_eq!(div_round_half_up(4, -3), Some(-1));
        assert_eq!(div_round_half_up(-4, -3), Some(1));
    }

    #[test]
    fn ceil_rounds_toward_positive_infinity() {
        assert_eq!(div_ceil(3, 2), Some(2));
        assert_eq!(div_ceil(4, 2), Some(2));
        assert_eq!(div_ceil(1, 3), Some(1));
        assert_eq!(div_ceil(0, 5), Some(0));
        assert_eq!(div_ceil(-3, 2), Some(-1));
        assert_eq!(div_ceil(-4, 2), Some(-2));
        assert_eq!(div_ceil(-1, 3), Some(0));
        assert_eq!(div_ceil(3, -2), Some(-1));
        assert_eq!(div_ceil(-3, -2), Some(2));
    }

    #[test]
    fn floor_rounds_toward_negative_infinity() {
        assert_eq!(div_floor(3, 2), Some(1));
        assert_eq!(div_floor(4, 2), Some(2));
        assert_eq!(div_floor(1, 3), Some(0));
        assert_eq!(div_floor(0, 5), Some(0));
        assert_eq!(div_floor(-3, 2), Some(-2));
        assert_eq!(div_floor(-4, 2), Some(-2));
        assert_eq!(div_floor(-1, 3), Some(-1));
        assert_eq!(div_floor(3, -2), Some(-2));
        assert_eq!(div_floor(-3, -2), Some(1));
    }

    #[test]
    fn round_to_step_matches_prd_step_7() {
        // PRD §7.9 V1: 511 718 / 5 000 = 102.34 -> 102 * 5 000.
        assert_eq!(round_to_step(511_718, 5_000), Some(510_000));
        assert_eq!(round_to_step(2_500, 5_000), Some(5_000)); // tie rounds away
        assert_eq!(round_to_step(2_499, 5_000), Some(0));
        assert_eq!(round_to_step(10_000, 5_000), Some(10_000));
        assert_eq!(round_to_step(0, 5_000), Some(0));
        assert_eq!(round_to_step(-2_500, 5_000), Some(-5_000)); // negative tie
        assert_eq!(round_to_step(-2_499, 5_000), Some(0));
        assert_eq!(round_to_step(-7_500, 5_000), Some(-10_000));
        assert_eq!(round_to_step(5_000, 10_000), Some(10_000));
        assert_eq!(round_to_step(4_999, 10_000), Some(0));
        assert_eq!(round_to_step(100, 0), None);
        assert_eq!(round_to_step(100, -5_000), None);
    }

    #[test]
    fn mul_div_helpers_match_prd_formulas() {
        // PRD §7.9 V1: material cost 6020 * 50 000 000 / 1 000 000.
        assert_eq!(
            mul_div_round_half_up(6_020, 50_000_000, 1_000_000),
            Some(301_000)
        );
        // PRD §7.9 V1 step 2 and step 4 (511 717.5 -> half up).
        assert_eq!(
            mul_div_round_half_up(399_000, 13_500, 10_000),
            Some(538_650)
        );
        assert_eq!(mul_div_round_half_up(538_650, 9_500, 10_000), Some(511_718));
        // Cost-of-quantity ties round away from zero.
        assert_eq!(mul_div_round_half_up(1, 500_000, 1_000_000), Some(1));
        assert_eq!(mul_div_round_half_up(-1, 500_000, 1_000_000), Some(-1));
        // PRD §4.1 area: ceil(width * height * qty / 1000).
        assert_eq!(div_ceil(3_000 * 1_000 * 2, 1_000), Some(6_000));
        assert_eq!(div_ceil(333 * 333, 1_000), Some(111));
        // PRD §7.9 V3: waste 3% on 42 sheets -> 44, then + 2 setup = 46.
        assert_eq!(mul_div_ceil(42, 10_300, 10_000), Some(44));
        assert_eq!(mul_div_ceil(100, 10, 1_000), Some(1));
        assert_eq!(mul_div_ceil(0, 10, 1_000), Some(0));
        assert_eq!(mul_div_ceil(-1, 1, 2), Some(0));
        // PRD §7.8 effective margin floor.
        assert_eq!(div_floor(111_000 * 10_000, 510_000), Some(2_176));
    }

    #[test]
    fn division_by_zero_returns_none() {
        assert_eq!(div_round_half_up(1, 0), None);
        assert_eq!(div_ceil(1, 0), None);
        assert_eq!(div_floor(1, 0), None);
        assert_eq!(mul_div_round_half_up(1, 2, 0), None);
        assert_eq!(mul_div_ceil(1, 2, 0), None);
    }

    #[test]
    fn large_i128_boundaries_are_checked() {
        assert_eq!(div_round_half_up(i128::MAX, 1), Some(i128::MAX));
        assert_eq!(div_round_half_up(i128::MIN, 1), Some(i128::MIN));
        assert_eq!(div_round_half_up(i128::MIN, -1), None);
        assert_eq!(div_round_half_up(i128::MAX, 2), Some(1_i128 << 126));
        assert_eq!(div_round_half_up(i128::MIN, 2), Some(i128::MIN / 2));
        assert_eq!(div_round_half_up(i128::MIN + 1, 2), Some(-(1_i128 << 126)));
        assert_eq!(div_round_half_up(i128::MIN, 3), Some(i128::MIN / 3 - 1));
        assert_eq!(div_round_half_up(i128::MAX, 3), Some(i128::MAX / 3));

        let big = 1_i128 << 100;
        assert_eq!(div_round_half_up(big * 2 + 1, 2), Some(big + 1));
        assert_eq!(div_round_half_up(-(big * 2 + 1), 2), Some(-(big + 1)));

        assert_eq!(div_ceil(i128::MAX, 2), Some(1_i128 << 126));
        assert_eq!(div_ceil(i128::MIN, 2), Some(i128::MIN / 2));
        assert_eq!(div_ceil(i128::MIN, -1), None);
        assert_eq!(div_ceil(i128::MIN + 1, 2), Some(-(1_i128 << 126) + 1));

        assert_eq!(div_floor(i128::MAX, 2), Some((1_i128 << 126) - 1));
        assert_eq!(div_floor(i128::MIN, 2), Some(i128::MIN / 2));
        assert_eq!(div_floor(i128::MIN, -1), None);
        assert_eq!(div_floor(i128::MIN + 1, 2), Some(-(1_i128 << 126)));

        assert_eq!(round_to_step(i128::MAX, 2), None);
        assert_eq!(round_to_step(i128::MIN, 2), Some(i128::MIN));
        assert_eq!(
            mul_div_round_half_up(1_i128 << 63, 1_i128 << 62, 1_i128 << 62),
            Some(1_i128 << 63)
        );
        assert_eq!(mul_div_round_half_up(i128::MAX, 2, 1), None);
        assert_eq!(mul_div_ceil(i128::MAX, 2, 2), None);
    }

    #[test]
    fn helpers_are_consistent_on_small_grid() {
        for divisor in [1_i128, 2, 3, 5, 7, 10] {
            for numerator in -100_i128..=100 {
                let floor = div_floor(numerator, divisor).unwrap();
                let ceil = div_ceil(numerator, divisor).unwrap();
                let round = div_round_half_up(numerator, divisor).unwrap();
                assert!(floor <= round && round <= ceil);
                assert!(ceil - floor <= 1);
                assert_eq!(div_round_half_up(-numerator, divisor), Some(-round));
                assert_eq!(div_round_half_up(numerator, -divisor), Some(-round));
                assert_eq!(div_ceil(-numerator, divisor), Some(-floor));
                assert_eq!(div_floor(-numerator, divisor), Some(-ceil));
            }
        }
    }
}
