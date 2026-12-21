//! Pricing inputs and the full calculation snapshot (PRD §7.1–7.2, §7.8).
//!
//! These types are pure data. The pipeline in [`crate::pricing`] fills every
//! intermediate so a quote line can persist the complete calculation
//! breakdown, including the resolved inputs that produced the final price.

use crate::num::{BasisPoints, Centimes, MilliUnits};

/// Volume-tier mode (PRD §7.1 step 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeTierMode {
    /// Replace P1 with `unit_price_c × qty_in_pricing_unit`.
    UnitPrice {
        /// Price in centimes per whole pricing unit.
        unit_price_c: Centimes,
    },
    /// Recompute P2 as markup on C_line with this margin.
    Margin {
        /// Markup on cost in basis points.
        margin_bp: BasisPoints,
    },
}

/// One volume-tier band (PRD §7.1 step 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolumeTier {
    /// Inclusive lower bound in milli-units of the pricing unit.
    pub from_qty_m: MilliUnits,
    /// Exclusive upper bound; `None` means unbounded.
    pub to_qty_m: Option<MilliUnits>,
    /// Band mode and value.
    pub mode: VolumeTierMode,
}

impl VolumeTier {
    /// Returns `true` when `qty_m` falls in `[from_qty_m, to_qty_m)`.
    #[must_use]
    pub fn contains(self, qty_m: MilliUnits) -> bool {
        let qty = qty_m.raw();
        let from = self.from_qty_m.raw();
        match self.to_qty_m {
            Some(to) => qty >= from && qty < to.raw(),
            None => qty >= from,
        }
    }
}

/// Client-tier adjustment (PRD §7.1 step 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientAdjustment {
    /// Percentage discount on P2.
    Discount {
        /// Discount in basis points (0–10 000).
        discount_bp: BasisPoints,
    },
    /// Lower-only margin override computed from C_line.
    MarginOverride {
        /// Override markup on cost in basis points.
        margin_bp: BasisPoints,
    },
}

/// Manual discount applied after the client adjustment (PRD §7.1 step 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ManualDiscount {
    /// No manual discount.
    #[default]
    None,
    /// Percentage discount on P3.
    Percent {
        /// Discount in basis points (0–10 000).
        discount_bp: BasisPoints,
    },
    /// Fixed discount in centimes, never below zero.
    Fixed {
        /// Discount amount in centimes (non-negative).
        amount_c: Centimes,
    },
}

/// Inputs for one quote-line pricing calculation (PRD §7.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PricingInput {
    /// Sum of material costs for the line, centimes.
    pub materials_cost_c: Centimes,
    /// Sum of operation costs for the line, centimes.
    pub operations_cost_c: Centimes,
    /// Resolved markup on cost in basis points (step 2).
    pub margin_bp: BasisPoints,
    /// Line quantity in milli-units of the pricing unit.
    pub qty_in_pricing_unit: MilliUnits,
    /// Resolved volume-tier band, if one applies to this quantity (step 3).
    pub volume_tier: Option<VolumeTier>,
    /// Resolved client-tier adjustment, if any (step 4).
    pub client_adjustment: Option<ClientAdjustment>,
    /// Manual discount entered on the line (step 5).
    pub manual_discount: ManualDiscount,
    /// Largest applicable line minimum charge in centimes (step 6).
    pub line_min_charge_c: Centimes,
    /// Rounding step: `Some(5 000)`, `Some(10 000)` or `None` for no rounding (step 7).
    pub rounding_step_c: Option<Centimes>,
    /// Operator price override in centimes, if any (replaces P_final).
    pub price_override_c: Option<Centimes>,
    /// Agency margin floor in basis points (PRD §7.8).
    pub margin_floor_bp: BasisPoints,
}

/// Full calculation snapshot for one quote line (persisted in `breakdown` JSON).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PricingBreakdown {
    // Inputs.
    pub materials_cost_c: Centimes,
    pub operations_cost_c: Centimes,
    pub margin_bp: BasisPoints,
    pub qty_in_pricing_unit: MilliUnits,
    pub volume_tier: Option<VolumeTier>,
    pub client_adjustment: Option<ClientAdjustment>,
    pub manual_discount: ManualDiscount,
    pub line_min_charge_c: Centimes,
    pub rounding_step_c: Option<Centimes>,
    pub price_override_c: Option<Centimes>,
    pub margin_floor_bp: BasisPoints,

    // Step 1: base cost.
    /// `C_line = C_materials + C_operations`.
    pub c_line_c: Centimes,

    // Step 2: markup on cost.
    /// `P1 = round_half_up(C_line × (10000 + margin_bp) / 10000)`.
    pub p1_c: Centimes,

    // Step 3: volume tier.
    /// Candidate price from the volume tier, if one was supplied.
    pub volume_tier_price_c: Option<Centimes>,
    /// `true` when the volume tier changed the running price (P2 ≠ P1).
    pub volume_tier_applied: bool,
    /// `P2`, after the volume tier (or P1 when no tier applies).
    pub p2_c: Centimes,

    // Step 4: client adjustment.
    /// Candidate price from the client adjustment, if one was supplied.
    pub client_adjustment_price_c: Option<Centimes>,
    /// `true` when the client adjustment lowered the running price (P3 < P2).
    pub client_adjustment_applied: bool,
    /// `P3`, after the client adjustment.
    pub p3_c: Centimes,

    // Step 5: manual discount.
    /// `true` when the manual discount lowered the running price (P4 < P3).
    pub manual_discount_applied: bool,
    /// `P4`, after the manual discount (never below zero).
    pub p4_c: Centimes,

    // Step 6: line minimum charge.
    /// `true` when the minimum charge raised the running price (P5 > P4).
    pub min_charge_applied: bool,
    /// `P5 = max(P4, line_min_charge_c)`.
    pub p5_c: Centimes,

    // Step 7: rounding.
    /// `round_to_step(P5, rounding_step)` or P5 when rounding is disabled.
    pub p_rounded_c: Centimes,

    // Price override.
    /// `true` when an operator price override replaced the rounded price.
    pub price_override_applied: bool,
    /// Final line price (override when present, otherwise `p_rounded_c`).
    pub p_final_c: Centimes,

    // Margin floor.
    /// `floor((P_final − C_line) × 10000 / P_final)`; `None` when P_final is zero.
    pub effective_margin_bp: Option<BasisPoints>,
    /// `true` when the effective margin is below `margin_floor_bp`.
    pub below_margin_floor: bool,
}
