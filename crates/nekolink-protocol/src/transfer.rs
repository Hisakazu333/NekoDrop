//! Transfer contracts: offer, manifest path safety, decision, resume and completion.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferOfferFile {
    pub manifest_path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferOffer {
    pub transfer_id: String,
    pub root_name: String,
    pub file_count: usize,
    pub total_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_device_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_device_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_public_key_fingerprint: Option<String>,
    pub files: Vec<TransferOfferFile>,
}

impl TransferOffer {
    pub fn new(
        transfer_id: impl Into<String>,
        root_name: impl Into<String>,
        files: Vec<TransferOfferFile>,
    ) -> Self {
        let file_count = files.len();
        let total_bytes = files.iter().map(|file| file.size).sum();
        Self {
            transfer_id: transfer_id.into(),
            root_name: root_name.into(),
            file_count,
            total_bytes,
            sender_device_id: None,
            sender_device_name: None,
            sender_public_key_fingerprint: None,
            files,
        }
    }

    pub fn with_sender_identity(mut self, identity: &DeviceIdentity) -> Self {
        self.sender_device_id = Some(identity.device_id.clone());
        self.sender_device_name = Some(identity.device_name.clone());
        self.sender_public_key_fingerprint = Some(identity.public_key_fingerprint.clone());
        self
    }

    pub fn validate(&self) -> Result<(), ProtocolError> {
        if self.transfer_id.trim().is_empty() {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "transfer_id cannot be empty",
            ));
        }
        if self.root_name.trim().is_empty() {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "root_name cannot be empty",
            ));
        }
        if self.file_count != self.files.len() {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                format!(
                    "transfer offer file count mismatch: {} != {}",
                    self.file_count,
                    self.files.len()
                ),
            ));
        }
        let total_bytes = self.files.iter().map(|file| file.size).sum::<u64>();
        if self.total_bytes != total_bytes {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                format!(
                    "transfer offer size mismatch: {} != {}",
                    self.total_bytes, total_bytes
                ),
            ));
        }
        if self
            .sender_device_id
            .as_deref()
            .is_some_and(|value| value.trim().is_empty())
        {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "sender_device_id cannot be empty",
            ));
        }
        if self
            .sender_device_name
            .as_deref()
            .is_some_and(|value| value.trim().is_empty())
        {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "sender_device_name cannot be empty",
            ));
        }
        if self
            .sender_public_key_fingerprint
            .as_deref()
            .is_some_and(|value| value.trim().is_empty())
        {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "sender_public_key_fingerprint cannot be empty",
            ));
        }
        if self.sender_device_id.is_some() != self.sender_public_key_fingerprint.is_some() {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "sender identity requires both device_id and public_key_fingerprint",
            ));
        }
        for file in &self.files {
            validate_transfer_manifest_path(&file.manifest_path)?;
            if file.sha256.trim().is_empty() {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidPayload,
                    "file sha256 cannot be empty",
                ));
            }
        }
        Ok(())
    }
}

pub(super) fn validate_transfer_manifest_path(path: &str) -> Result<(), ProtocolError> {
    let original = path;
    let trimmed = original.trim();
    if trimmed.is_empty() {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "file manifest_path cannot be empty",
        ));
    }
    if original != trimmed {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "file manifest_path contains leading or trailing whitespace",
        ));
    }
    let path = trimmed;
    if path.starts_with('/') || path.starts_with('\\') || path.contains('\\') {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "file manifest_path must be a relative slash-separated path",
        ));
    }
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "file manifest_path contains an unsafe path segment",
            ));
        }
        if is_windows_unsafe_path_segment(segment) {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "file manifest_path contains a Windows-unsafe path segment",
            ));
        }
    }
    Ok(())
}

fn is_windows_unsafe_path_segment(segment: &str) -> bool {
    segment.ends_with(' ')
        || segment.ends_with('.')
        || segment
            .chars()
            .any(|ch| matches!(ch, '<' | '>' | ':' | '"' | '|' | '?' | '*') || ch.is_control())
        || is_windows_reserved_name(segment)
}

fn is_windows_reserved_name(segment: &str) -> bool {
    let stem = segment.split('.').next().unwrap_or(segment);
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferCompletePayload {
    pub transfer_id: String,
    pub verified: bool,
    pub file_count: usize,
    pub total_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl TransferCompletePayload {
    pub fn verified(transfer_id: impl Into<String>, file_count: usize, total_bytes: u64) -> Self {
        Self {
            transfer_id: transfer_id.into(),
            verified: true,
            file_count,
            total_bytes,
            error: None,
        }
    }

    pub fn failed(transfer_id: impl Into<String>, error: impl Into<String>) -> Self {
        Self {
            transfer_id: transfer_id.into(),
            verified: false,
            file_count: 0,
            total_bytes: 0,
            error: Some(error.into()),
        }
    }

    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("transfer_id", &self.transfer_id)?;
        if !self.verified
            && self
                .error
                .as_deref()
                .is_none_or(|value| value.trim().is_empty())
        {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "failed transfer completion requires an error reason",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferDecision {
    pub accepted: bool,
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resume_files: Vec<TransferResumeFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferResumeFile {
    pub manifest_path: String,
    pub received_bytes: u64,
}

impl TransferDecision {
    pub fn accept() -> Self {
        Self {
            accepted: true,
            reason: None,
            resume_files: Vec::new(),
        }
    }

    pub fn accept_with_resume(resume_files: Vec<TransferResumeFile>) -> Self {
        Self {
            accepted: true,
            reason: None,
            resume_files,
        }
    }

    pub fn decline(reason: impl Into<String>) -> Self {
        Self {
            accepted: false,
            reason: Some(reason.into()),
            resume_files: Vec::new(),
        }
    }

    pub fn validate(&self) -> Result<(), ProtocolError> {
        if !self.accepted && !self.resume_files.is_empty() {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "declined transfer decisions cannot include resume files",
            ));
        }
        for file in &self.resume_files {
            validate_transfer_manifest_path(&file.manifest_path)?;
            if file.received_bytes == 0 {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidPayload,
                    "resume file received_bytes must be greater than 0",
                ));
            }
        }
        Ok(())
    }
}

impl TransferResumeFile {
    pub fn new(
        manifest_path: impl Into<String>,
        received_bytes: u64,
    ) -> Result<Self, ProtocolError> {
        let file = Self {
            manifest_path: manifest_path.into(),
            received_bytes,
        };
        validate_transfer_manifest_path(&file.manifest_path)?;
        if file.received_bytes == 0 {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "resume file received_bytes must be greater than 0",
            ));
        }
        Ok(file)
    }
}
