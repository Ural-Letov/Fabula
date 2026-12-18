//! Fabula's experimental headless narrative runtime for Milestone A.

mod diagnostic;
mod runtime;
pub mod story;
pub mod syntax;

pub use diagnostic::{Diagnostic, DiagnosticKind, SourceSpan};
pub use runtime::{
    Advance, ChoiceOption, Event, PlayerOutput, Runtime, Status, StopReason, TraceEntry,
    TransitionReason, start,
};
pub use story::{Story, Value, compile};
