//! Regenerates the committed TypeScript bindings (`src/lib/bindings.ts`).
//!
//! Run with `npm run bindings:generate` (or
//! `cargo run -p app --example export_bindings`).

use std::error::Error;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(|root| root.join("src/lib/bindings.ts"))
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../src/lib/bindings.ts")
        });
    app_lib::bindings::export_bindings_to(&path)?;
    println!("wrote {}", path.display());
    Ok(())
}
