use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("path does not exist: {0}")]
    NotFound(String),
    #[error("path is not a directory: {0}")]
    NotADirectory(String),
    #[error("file system error: {0}")]
    Io(#[from] std::io::Error),
    #[error("data format error: {0}")]
    Format(#[from] serde_json::Error),
    #[error("unsupported report format: {0}")]
    UnsupportedFormat(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;
