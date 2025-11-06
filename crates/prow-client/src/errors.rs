use thiserror::Error;

#[derive(Error, Debug)]
pub enum PluginError {
    #[error("API error: {0}")]
    ApiError(String),

    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),
}

pub type PluginResult<T> = Result<T, PluginError>;

// Conversion from serde_json errors
impl From<serde_json::Error> for PluginError {
    fn from(err: serde_json::Error) -> Self {
        PluginError::SerializationError(err.to_string())
    }
}
