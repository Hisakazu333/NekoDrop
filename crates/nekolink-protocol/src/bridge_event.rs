//! Local Bridge events and their lifecycle and transfer phase labels.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "payload")]
pub enum LocalBridgeEvent {
    #[serde(rename = "bundle.received")]
    BundleReceived(LocalBridgeBundleReceivedEvent),
    #[serde(rename = "bundle.send.preflight")]
    BundleSendPreflight(LocalBridgeBundleSendPreflightEvent),
    #[serde(rename = "action.updated")]
    ActionUpdated(LocalBridgeActionUpdatedEvent),
    #[serde(rename = "transfer.updated")]
    TransferUpdated(LocalBridgeTransferUpdatedEvent),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeBundleReceivedEvent {
    pub event_id: String,
    pub transfer_id: String,
    pub bundle_id: String,
    pub bundle_type: BundleType,
    pub display_name: String,
    pub source_app: String,
    pub file_count: usize,
    pub total_bytes: u64,
    pub import_allowed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeBundleSendPreflightEvent {
    pub event_id: String,
    pub request_id: String,
    pub client_id: String,
    #[serde(default)]
    pub client_app_kind: Option<String>,
    pub status: LocalBridgeBundleSendPreflightStatus,
    pub reason: Option<String>,
    pub bundle_id: Option<String>,
    pub bundle_type: Option<BundleType>,
    pub target_device_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalBridgeBundleSendPreflightStatus {
    Ready,
    FailedPreflight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalBridgeActionLifecycleStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
    Conflict,
    Cancelled,
}

impl LocalBridgeActionLifecycleStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Conflict => "conflict",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeActionUpdatedEvent {
    pub event_id: String,
    pub request_id: String,
    pub action_kind: String,
    pub client_id: String,
    #[serde(default)]
    pub client_app_kind: Option<String>,
    pub status: LocalBridgeActionLifecycleStatus,
    pub reason: Option<String>,
    pub message: String,
    pub bundle_id: Option<String>,
    pub bundle_type: Option<BundleType>,
    pub target_device_id: Option<String>,
    pub updated_at_ms: u128,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeTransferUpdatedEvent {
    pub event_id: String,
    pub transfer_id: String,
    pub phase: LocalBridgeTransferPhase,
    pub bytes_transferred: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalBridgeTransferPhase {
    Queued,
    Sending,
    Receiving,
    Completed,
    Failed,
    Cancelled,
}

impl LocalBridgeEvent {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        match self {
            Self::BundleReceived(event) => event.validate(),
            Self::BundleSendPreflight(event) => event.validate(),
            Self::ActionUpdated(event) => event.validate(),
            Self::TransferUpdated(event) => event.validate(),
        }
    }
}

impl LocalBridgeBundleReceivedEvent {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("event_id", &self.event_id)?;
        validate_non_empty("transfer_id", &self.transfer_id)?;
        validate_staged_bundle_id(&self.bundle_id)?;
        validate_non_empty("display_name", &self.display_name)?;
        validate_non_empty("source_app", &self.source_app)?;
        if self.file_count == 0 {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "bundle received file_count must be greater than 0",
            ));
        }
        Ok(())
    }
}

impl LocalBridgeBundleSendPreflightEvent {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("event_id", &self.event_id)?;
        validate_non_empty("request_id", &self.request_id)?;
        validate_bridge_client_id(&self.client_id)?;
        validate_optional_non_empty("client_app_kind", self.client_app_kind.as_deref())?;
        validate_optional_non_empty("reason", self.reason.as_deref())?;
        if let Some(bundle_id) = self.bundle_id.as_deref() {
            validate_staged_bundle_id(bundle_id)?;
        }
        validate_optional_non_empty("target_device_id", self.target_device_id.as_deref())
    }
}

impl LocalBridgeActionUpdatedEvent {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("event_id", &self.event_id)?;
        validate_non_empty("request_id", &self.request_id)?;
        validate_non_empty("action_kind", &self.action_kind)?;
        validate_bridge_client_id(&self.client_id)?;
        validate_optional_non_empty("client_app_kind", self.client_app_kind.as_deref())?;
        validate_optional_non_empty("reason", self.reason.as_deref())?;
        validate_non_empty("message", &self.message)?;
        if let Some(bundle_id) = self.bundle_id.as_deref() {
            validate_staged_bundle_id(bundle_id)?;
        }
        validate_optional_non_empty("target_device_id", self.target_device_id.as_deref())
    }
}

impl LocalBridgeTransferUpdatedEvent {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("event_id", &self.event_id)?;
        validate_non_empty("transfer_id", &self.transfer_id)?;
        if self.bytes_transferred > self.total_bytes {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "bytes_transferred cannot exceed total_bytes",
            ));
        }
        Ok(())
    }
}
