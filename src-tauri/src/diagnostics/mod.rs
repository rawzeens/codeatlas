//! Architecture health diagnostics.

pub mod model;
pub mod rule;
pub mod severity;

pub use model::DiagnosticRecord;
pub use rule::{
    CIRCULAR_DEPENDENCY, HIGH_FAN_IN, HIGH_FAN_OUT, POTENTIALLY_UNUSED, RuleMeta,
};
pub use severity::Severity;
