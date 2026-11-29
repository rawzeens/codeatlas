use serde::Serialize;
use thiserror::Error;

/// Structured application error returned to the frontend.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Invalid repository: {0}")]
    InvalidRepository(String),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("Filesystem error: {0}")]
    FileSystem(String),
    #[error("Database error: {0}")]
    Database(String),
    #[error("Parse error: {0}")]
    Parse(String),
    #[error("Configuration error: {0}")]
    Configuration(String),
    #[error("Scan cancelled")]
    ScanCancelled,
    #[error("Export error: {0}")]
    Export(String),
    #[error("Internal error: {0}")]
    Internal(String),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppErrorDto {
    pub code: String,
    pub message: String,
    pub recoverable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_action: Option<String>,
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidRepository(_) => "INVALID_REPOSITORY",
            Self::PermissionDenied(_) => "PERMISSION_DENIED",
            Self::FileSystem(_) => "FILESYSTEM",
            Self::Database(_) => "DATABASE",
            Self::Parse(_) => "PARSE",
            Self::Configuration(_) => "CONFIGURATION",
            Self::ScanCancelled => "SCAN_CANCELLED",
            Self::Export(_) => "EXPORT",
            Self::Internal(_) => "INTERNAL",
        }
    }

    pub fn recoverable(&self) -> bool {
        !matches!(self, Self::Internal(_))
    }

    pub fn suggested_action(&self) -> Option<&'static str> {
        match self {
            Self::InvalidRepository(_) => {
                Some("Choose a different folder that contains a TypeScript or JavaScript project.")
            }
            Self::PermissionDenied(_) => {
                Some("Grant CodeAtlas read access to the selected folder and try again.")
            }
            Self::Database(_) => Some("Restart CodeAtlas. If the problem continues, delete the local index."),
            Self::ScanCancelled => Some("Start a new scan when you are ready."),
            _ => None,
        }
    }

    pub fn to_dto(&self) -> AppErrorDto {
        AppErrorDto {
            code: self.code().to_string(),
            message: self.to_string(),
            recoverable: self.recoverable(),
            suggested_action: self.suggested_action().map(str::to_string),
        }
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.to_dto().serialize(serializer)
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Database(value.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(value: std::io::Error) -> Self {
        Self::FileSystem(value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dto_includes_code_and_recoverable_flag() {
        let err = AppError::InvalidRepository("missing path".into());
        let dto = err.to_dto();
        assert_eq!(dto.code, "INVALID_REPOSITORY");
        assert!(dto.recoverable);
        assert!(dto.suggested_action.is_some());
    }
}
