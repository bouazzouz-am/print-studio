// Synthetic violation fixture for scripts/check-no-floats.mjs (M0-P3.3).
// Not compiled; contains f32/f64 tokens and float literals on purpose.
pub fn bad_total(price: f64) -> f64 {
    let ratio = 1.5;
    let scaled = 2.0f32;
    let tiny = 1e-3;
    price * ratio * f64::from(scaled) * tiny
}
