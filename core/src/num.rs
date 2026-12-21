//! Checked integer newtypes for every domain quantity (PRD §4.1).
//!
//! All money, percentage, dimension, quantity and unit-cost math uses these
//! wrappers instead of bare integers, so values of different units cannot be
//! mixed by accident. Arithmetic is checked: overflow returns `None` rather
//! than panicking or wrapping. Intermediate calculations that need a wider
//! range (for example `qty_milli × unit_cost_mc`) are widened to `i128` by the
//! calculation modules; floats are never used on these paths.

macro_rules! integer_newtype {
    (
        $(#[$meta:meta])*
        $name:ident($repr:ty)
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
        pub struct $name($repr);

        impl $name {
            /// Zero in this unit.
            pub const ZERO: Self = Self(0);
            /// Smallest representable value.
            pub const MIN: Self = Self(<$repr>::MIN);
            /// Largest representable value.
            pub const MAX: Self = Self(<$repr>::MAX);

            /// Wraps a raw integer value in this unit.
            #[must_use]
            pub const fn new(raw: $repr) -> Self {
                Self(raw)
            }

            /// Returns the raw integer value.
            #[must_use]
            pub const fn raw(self) -> $repr {
                self.0
            }

            /// Returns `true` when the value is zero.
            #[must_use]
            pub const fn is_zero(self) -> bool {
                self.0 == 0
            }

            /// Checked addition; `None` on overflow.
            #[must_use]
            pub fn checked_add(self, rhs: Self) -> Option<Self> {
                self.0.checked_add(rhs.0).map(Self)
            }

            /// Checked subtraction; `None` on overflow.
            #[must_use]
            pub fn checked_sub(self, rhs: Self) -> Option<Self> {
                self.0.checked_sub(rhs.0).map(Self)
            }

            /// Checked multiplication by a raw integer factor; `None` on overflow.
            #[must_use]
            pub fn checked_mul(self, factor: $repr) -> Option<Self> {
                self.0.checked_mul(factor).map(Self)
            }

            /// Checked negation (credits and adjustments); `None` on overflow.
            #[must_use]
            pub fn checked_neg(self) -> Option<Self> {
                self.0.checked_neg().map(Self)
            }
        }

        impl From<$repr> for $name {
            fn from(raw: $repr) -> Self {
                Self(raw)
            }
        }

        impl From<$name> for $repr {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

integer_newtype! {
    /// Money in centimes (1 DA = 100 centimes). Used for prices, costs, totals and payments.
    Centimes(i64)
}

integer_newtype! {
    /// Percentages and rates in basis points (1 % = 100 bp, 100 % = 10 000 bp).
    BasisPoints(i32)
}

integer_newtype! {
    /// Dimensions in millimetres.
    Millimetres(i64)
}

integer_newtype! {
    /// Quantities in milli-units of the material's base unit (1 unit = 1 000 milli-units).
    MilliUnits(i64)
}

integer_newtype! {
    /// Unit costs in milli-centimes per base unit (1 centime per unit = 1 000 mc).
    MilliCentimes(i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_round_trip_and_constants() {
        assert_eq!(Centimes::new(12_500).raw(), 12_500);
        assert_eq!(BasisPoints::new(3_500).raw(), 3_500);
        assert_eq!(Millimetres::new(3_000).raw(), 3_000);
        assert_eq!(MilliUnits::new(1_250).raw(), 1_250);
        assert_eq!(MilliCentimes::new(50_000_000).raw(), 50_000_000);

        assert_eq!(Centimes::ZERO.raw(), 0);
        assert_eq!(Centimes::MIN.raw(), i64::MIN);
        assert_eq!(Centimes::MAX.raw(), i64::MAX);
        assert_eq!(BasisPoints::MIN.raw(), i32::MIN);
        assert_eq!(BasisPoints::MAX.raw(), i32::MAX);

        assert!(Centimes::ZERO.is_zero());
        assert!(!Centimes::new(1).is_zero());
        assert!(!Centimes::new(-1).is_zero());
        assert_eq!(Centimes::default(), Centimes::ZERO);
        assert_eq!(BasisPoints::default(), BasisPoints::ZERO);
    }

    #[test]
    fn from_conversions() {
        let money: Centimes = 5_000_i64.into();
        assert_eq!(money, Centimes::new(5_000));
        let raw: i64 = money.into();
        assert_eq!(raw, 5_000);

        let rate: BasisPoints = 1_900_i32.into();
        assert_eq!(rate, BasisPoints::new(1_900));
        let raw_rate: i32 = rate.into();
        assert_eq!(raw_rate, 1_900);
    }

    #[test]
    fn checked_add_and_sub_within_range() {
        assert_eq!(
            Centimes::new(2_500).checked_add(Centimes::new(1_500)),
            Some(Centimes::new(4_000))
        );
        assert_eq!(
            Centimes::new(2_500).checked_sub(Centimes::new(1_000)),
            Some(Centimes::new(1_500))
        );
        assert_eq!(
            BasisPoints::new(3_500).checked_add(BasisPoints::new(500)),
            Some(BasisPoints::new(4_000))
        );
        assert_eq!(
            BasisPoints::new(1_900).checked_sub(BasisPoints::new(500)),
            Some(BasisPoints::new(1_400))
        );
        assert_eq!(
            Millimetres::new(1_600).checked_sub(Millimetres::new(40)),
            Some(Millimetres::new(1_560))
        );
        assert_eq!(
            MilliUnits::new(1_250).checked_add(MilliUnits::new(2_000)),
            Some(MilliUnits::new(3_250))
        );
        assert_eq!(
            MilliCentimes::new(50_000_000).checked_add(MilliCentimes::new(1)),
            Some(MilliCentimes::new(50_000_001))
        );
    }

    #[test]
    fn negative_credits_and_adjustments() {
        assert_eq!(
            Centimes::new(-500).checked_add(Centimes::new(200)),
            Some(Centimes::new(-300))
        );
        assert_eq!(
            Centimes::new(1_000).checked_sub(Centimes::new(1_500)),
            Some(Centimes::new(-500))
        );
        assert_eq!(
            BasisPoints::new(-500).checked_add(BasisPoints::new(500)),
            Some(BasisPoints::ZERO)
        );
        assert_eq!(
            MilliUnits::new(1_000).checked_sub(MilliUnits::new(1_250)),
            Some(MilliUnits::new(-250))
        );
    }

    #[test]
    fn checked_add_overflow_and_underflow() {
        assert_eq!(Centimes::MAX.checked_add(Centimes::new(1)), None);
        assert_eq!(Centimes::MIN.checked_add(Centimes::new(-1)), None);
        assert_eq!(Centimes::MAX.checked_add(Centimes::MAX), None);
        assert_eq!(
            Centimes::MIN.checked_add(Centimes::MAX),
            Some(Centimes::new(-1))
        );

        assert_eq!(BasisPoints::MAX.checked_add(BasisPoints::new(1)), None);
        assert_eq!(BasisPoints::MIN.checked_add(BasisPoints::new(-1)), None);

        assert_eq!(Millimetres::MAX.checked_add(Millimetres::new(1)), None);
        assert_eq!(MilliUnits::MIN.checked_add(MilliUnits::new(-1)), None);
        assert_eq!(MilliCentimes::MAX.checked_add(MilliCentimes::new(1)), None);
    }

    #[test]
    fn checked_sub_overflow_and_underflow() {
        assert_eq!(Centimes::MIN.checked_sub(Centimes::new(1)), None);
        assert_eq!(Centimes::MAX.checked_sub(Centimes::new(-1)), None);
        assert_eq!(Centimes::MAX.checked_sub(Centimes::MIN), None);
        assert_eq!(Centimes::MIN.checked_sub(Centimes::MAX), None);

        assert_eq!(BasisPoints::MIN.checked_sub(BasisPoints::new(1)), None);
        assert_eq!(BasisPoints::MAX.checked_sub(BasisPoints::new(-1)), None);

        assert_eq!(Millimetres::MIN.checked_sub(Millimetres::new(1)), None);
        assert_eq!(MilliUnits::MAX.checked_sub(MilliUnits::new(-1)), None);
        assert_eq!(MilliCentimes::MIN.checked_sub(MilliCentimes::new(1)), None);
    }

    #[test]
    fn checked_mul_within_range() {
        assert_eq!(
            Centimes::new(1_250).checked_mul(2),
            Some(Centimes::new(2_500))
        );
        assert_eq!(
            Centimes::new(1_250).checked_mul(-3),
            Some(Centimes::new(-3_750))
        );
        assert_eq!(Centimes::new(1_250).checked_mul(0), Some(Centimes::ZERO));
        assert_eq!(
            BasisPoints::new(3_500).checked_mul(2),
            Some(BasisPoints::new(7_000))
        );
        assert_eq!(
            Millimetres::new(1_600).checked_mul(3),
            Some(Millimetres::new(4_800))
        );
        assert_eq!(
            MilliUnits::new(1_250).checked_mul(4),
            Some(MilliUnits::new(5_000))
        );
        assert_eq!(
            MilliCentimes::new(50_000_000).checked_mul(2),
            Some(MilliCentimes::new(100_000_000))
        );
    }

    #[test]
    fn checked_mul_overflow_and_boundaries() {
        assert_eq!(Centimes::MAX.checked_mul(2), None);
        assert_eq!(Centimes::MIN.checked_mul(-1), None);
        assert_eq!(
            Centimes::MAX.checked_mul(-1),
            Some(Centimes::new(-i64::MAX))
        );
        assert_eq!(Centimes::new(0).checked_mul(i64::MIN), Some(Centimes::ZERO));

        assert_eq!(BasisPoints::MAX.checked_mul(2), None);
        assert_eq!(BasisPoints::MIN.checked_mul(-1), None);
        assert_eq!(
            BasisPoints::new(0).checked_mul(i32::MIN),
            Some(BasisPoints::ZERO)
        );

        assert_eq!(Millimetres::MAX.checked_mul(2), None);
        assert_eq!(MilliUnits::MIN.checked_mul(-1), None);
        assert_eq!(MilliCentimes::MAX.checked_mul(2), None);
    }

    #[test]
    fn checked_neg_boundaries() {
        assert_eq!(Centimes::new(500).checked_neg(), Some(Centimes::new(-500)));
        assert_eq!(Centimes::new(-500).checked_neg(), Some(Centimes::new(500)));
        assert_eq!(Centimes::ZERO.checked_neg(), Some(Centimes::ZERO));
        assert_eq!(Centimes::MIN.checked_neg(), None);
        assert_eq!(
            BasisPoints::new(3_500).checked_neg(),
            Some(BasisPoints::new(-3_500))
        );
        assert_eq!(BasisPoints::MIN.checked_neg(), None);
        assert_eq!(Millimetres::MIN.checked_neg(), None);
        assert_eq!(MilliUnits::new(1).checked_neg(), Some(MilliUnits::new(-1)));
        assert_eq!(MilliCentimes::MIN.checked_neg(), None);
    }
}
