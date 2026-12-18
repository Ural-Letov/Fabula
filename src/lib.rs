//! Fabula's experimental headless narrative runtime for Milestone A.

mod diagnostic;
pub mod story;
pub mod syntax;

pub use diagnostic::{Diagnostic, DiagnosticKind, SourceSpan};
pub use story::{Story, Value, compile};
