//! Protocol error codes, errors and shared field validators.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    UnsupportedProtocol,
    UnsupportedVersion,
    InvalidEnvelope,
    UnexpectedMessageKind,
    InvalidPayload,
    DeviceNotTrusted,
    PairingRequired,
    UserDeclined,
    Timeout,
    DiskFull,
    PermissionDenied,
    FileChanged,
    ChecksumFailed,
    NetworkInterrupted,
    TransferCancelled,
    InternalError,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolError {
    pub code: ErrorCode,
    pub message: String,
}

impl ProtocolError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

pub(super) fn validate_non_empty(field: &str, value: &str) -> Result<(), ProtocolError> {
    if value.trim().is_empty() {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("{field} cannot be empty"),
        ));
    }
    Ok(())
}

pub(super) fn validate_optional_non_empty(
    field: &str,
    value: Option<&str>,
) -> Result<(), ProtocolError> {
    if let Some(value) = value {
        validate_non_empty(field, value)?;
    }
    Ok(())
}

pub(super) fn validate_sha256_hex(field: &str, value: &str) -> Result<(), ProtocolError> {
    if value.len() != 64 || !value.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("{field} must be a 64-character hex SHA-256"),
        ));
    }
    Ok(())
}
