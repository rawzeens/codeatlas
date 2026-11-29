//! Repository lifecycle and validation.

pub mod store;
pub mod validation;

pub use store::{add_repository, list_repositories, remove_repository};
pub use validation::{validate_repository_path, ValidatedRepositoryPath};
