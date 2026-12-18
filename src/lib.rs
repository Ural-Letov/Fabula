//! Fabula's experimental headless narrative runtime for Milestone A.

mod diagnostic;
pub mod syntax;

pub use diagnostic::{Diagnostic, DiagnosticKind, SourceSpan};
