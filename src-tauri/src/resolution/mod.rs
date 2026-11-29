//! Import resolution and path alias handling.

pub mod extensions;
pub mod relative;
pub mod resolve;
pub mod specifier;
pub mod status;

pub use extensions::{with_extensions, CANDIDATE_EXTENSIONS};
pub use relative::join_relative;
pub use specifier::SpecifierKind;
pub use resolve::resolve_repository_imports;
pub use status::ResolutionStatus;
