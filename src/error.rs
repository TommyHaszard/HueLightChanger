use thiserror::Error;

#[derive(Error, Debug)]
pub enum LightError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Connection error: {0}")]
    Connection(#[from] reqwest::Error),

    #[error("Target not found: {0}")]
    NotFound(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serde error: {0}")]
    Serde(String),
}

impl LightError {
    pub fn exit_code(&self) -> i32 {
        match self {
            LightError::Config(_) => 1,
            LightError::Connection(_) => 2,
            LightError::NotFound(_) => 3,
            LightError::Io(_) => 1,
            LightError::Serde(_) => 1,
        }
    }
}

impl From<serde_json::Error> for LightError {
    fn from(value: serde_json::Error) -> Self {
        Self::Serde(value.to_string())
    }

}

pub type Result<T> = std::result::Result<T, LightError>;
