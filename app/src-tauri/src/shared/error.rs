use serde::Serialize;
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("I/O error: {0}")]
    Io(String),

    #[error("EPUB error: {0}")]
    Epub(String),

    #[error("Device error: {0}")]
    Device(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "VALIDATION",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Database(_) => "DATABASE",
            Self::Io(_) => "IO",
            Self::Epub(_) => "EPUB",
            Self::Device(_) => "DEVICE",
            Self::Network(_) => "NETWORK",
            Self::Internal(_) => "INTERNAL",
        }
    }
}

#[derive(Serialize)]
struct SerializedError<'a> {
    code: &'a str,
    message: String,
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        SerializedError {
            code: self.code(),
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Database(err.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        Self::Internal(format!("JSON error: {err}"))
    }
}

impl From<String> for AppError {
    fn from(message: String) -> Self {
        Self::Internal(message)
    }
}

impl From<&str> for AppError {
    fn from(message: &str) -> Self {
        Self::Internal(message.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_structured_code_and_message() {
        let err = AppError::Validation("Name is required".to_string());
        assert_eq!(err.code(), "VALIDATION");
        let v = serde_json::to_value(&err).unwrap();
        assert_eq!(v["code"], "VALIDATION");
        assert!(v["message"].as_str().unwrap().contains("Name is required"));
    }

    #[test]
    fn maps_codes_for_all_variants() {
        assert_eq!(AppError::NotFound("x".into()).code(), "NOT_FOUND");
        assert_eq!(AppError::Database("x".into()).code(), "DATABASE");
        assert_eq!(AppError::Io("x".into()).code(), "IO");
        assert_eq!(AppError::Epub("x".into()).code(), "EPUB");
        assert_eq!(AppError::Device("x".into()).code(), "DEVICE");
        assert_eq!(AppError::Network("x".into()).code(), "NETWORK");
        assert_eq!(AppError::Internal("x".into()).code(), "INTERNAL");
    }
}
