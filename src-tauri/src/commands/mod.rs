//! Thin Tauri IPC entrypoints.
//!
//! Each command parses input, obtains the authenticated/authorized context,
//! calls a service, and maps errors to typed serializable payloads. Commands
//! stay thin: no business rules and no direct SQL here.

pub mod probe;

pub use probe::probe_message;
