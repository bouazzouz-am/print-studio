// Clean fixture for scripts/check-no-floats.mjs (M0-P3.3): floats appear only
// in comments, strings, raw strings and char literals, so the check must pass.
//! Documentation may mention f32, f64 and 1.5 without being code.
/* A block comment with f32 and 3.5 /* nested f64 */ still comment. */
pub fn ok() -> &'static str {
    let _range = 0..=10;
    let _tuple = (1, 2);
    let _raw = r#"f64 1.5 in a raw string"#;
    let _chars = ('f', '\'', '"');
    "f32 and 2.5 in a string"
}
