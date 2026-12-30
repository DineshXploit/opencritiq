use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, Clone, Serialize, Deserialize)]
#[serde(tag = "code", content = "message", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OpenCritiqError {
    #[error("Session not found: {0}")]
    SessionNotFound(String),
    #[error("Element not found: {0}")]
    ElementNotFound(String),
    #[error("Stale element reference: {0}")]
    StaleElement(String),
    #[error("Element is not interactable: {0}")]
    ElementNotInteractable(String),
    #[error("Action timed out: {0}")]
    Timeout(String),
    #[error("Confirmation required for sensitive action: {0}")]
    ConfirmationRequired(String),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Platform adapter error: {0}")]
    Adapter(String),
    #[error("Dependency missing: {0}")]
    DependencyMissing(String),
    #[error("Connection lost: {0}")]
    ConnectionLost(String),
    #[error("Cancelled: {0}")]
    Cancelled(String),
    #[error("Internal error: {0}")]
    Internal(String),
}

pub type OcResult<T> = Result<T, OpenCritiqError>;
