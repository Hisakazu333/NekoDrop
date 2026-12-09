//! Local Bridge requests, client identity, permission scopes and request validation.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "payload")]
pub enum LocalBridgeRequest {
    #[serde(rename = "devices.list")]
    ListDevices(LocalBridgeListDevicesRequest),
    #[serde(rename = "bundle.send")]
    SendBundle(LocalBridgeSendBundleRequest),
    #[serde(rename = "bundle.detail")]
    BundleDetail(LocalBridgeBundleDetailRequest),
    #[serde(rename = "bundle.import")]
    ImportBundle(LocalBridgeImportBundleRequest),
    #[serde(rename = "bundle.rollback")]
    RollbackBundleImport(LocalBridgeRollbackBundleImportRequest),
    #[serde(rename = "authorization.request")]
    AuthorizationRequest(LocalBridgeAuthorizationRequest),
    #[serde(rename = "transfer.status")]
    TransferStatus(LocalBridgeTransferStatusRequest),
    #[serde(rename = "events.poll")]
    PollEvents(LocalBridgePollEventsRequest),
    #[serde(rename = "actions.results")]
    ActionResults(LocalBridgeActionResultsRequest),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeClientIdentity {
    pub client_id: String,
    pub display_name: String,
    pub app_kind: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeListDevicesRequest {
    pub request_id: String,
    pub client: Option<LocalBridgeClientIdentity>,
    pub trusted_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeSendBundleRequest {
    pub request_id: String,
    pub client: Option<LocalBridgeClientIdentity>,
    pub target_device_id: Option<String>,
    pub bundle_root: String,
    pub bundle_type: BundleType,
    pub require_trusted_device: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeBundleDetailRequest {
    pub request_id: String,
    pub client: Option<LocalBridgeClientIdentity>,
    pub staged_bundle_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeImportBundleRequest {
    pub request_id: String,
    pub client: Option<LocalBridgeClientIdentity>,
    pub staged_bundle_id: String,
    pub expected_bundle_type: Option<BundleType>,
    #[serde(default)]
    pub conflict_strategy: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeRollbackBundleImportRequest {
    pub request_id: String,
    pub client: Option<LocalBridgeClientIdentity>,
    pub bundle_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeTransferStatusRequest {
    pub request_id: String,
    pub client: Option<LocalBridgeClientIdentity>,
    pub transfer_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgePollEventsRequest {
    pub request_id: String,
    #[serde(default)]
    pub client: Option<LocalBridgeClientIdentity>,
    #[serde(default)]
    pub after_event_id: Option<String>,
    #[serde(default)]
    pub action_request_id: Option<String>,
    #[serde(default)]
    pub limit: Option<usize>,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeActionResultsRequest {
    pub request_id: String,
    pub client: Option<LocalBridgeClientIdentity>,
    #[serde(default)]
    pub action_request_id: Option<String>,
    pub after_claimed_at_ms: Option<u128>,
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeAuthorizationRequest {
    pub request_id: String,
    pub client: LocalBridgeClientIdentity,
    pub requested_scopes: Vec<LocalBridgePermissionScope>,
    pub reason: String,
    pub ttl_seconds: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocalBridgePermissionScope {
    #[serde(rename = "device.read")]
    DeviceRead,
    #[serde(rename = "transfer.status.read")]
    TransferStatusRead,
    #[serde(rename = "bundle.read")]
    BundleRead,
    #[serde(rename = "bundle.send")]
    BundleSend,
    #[serde(rename = "bundle.import.request")]
    BundleImportRequest,
}

impl LocalBridgeRequest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        match self {
            Self::ListDevices(request) => request.validate(),
            Self::SendBundle(request) => request.validate(),
            Self::BundleDetail(request) => request.validate(),
            Self::ImportBundle(request) => request.validate(),
            Self::RollbackBundleImport(request) => request.validate(),
            Self::AuthorizationRequest(request) => request.validate(),
            Self::TransferStatus(request) => request.validate(),
            Self::PollEvents(request) => request.validate(),
            Self::ActionResults(request) => request.validate(),
        }
    }
}

impl LocalBridgeListDevicesRequest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("request_id", &self.request_id)?;
        validate_optional_bridge_client(self.client.as_ref())
    }
}

impl LocalBridgeSendBundleRequest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("request_id", &self.request_id)?;
        validate_optional_bridge_client(self.client.as_ref())?;
        validate_optional_non_empty("target_device_id", self.target_device_id.as_deref())?;
        validate_bridge_bundle_root(&self.bundle_root)
    }
}

impl LocalBridgeBundleDetailRequest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("request_id", &self.request_id)?;
        validate_optional_bridge_client(self.client.as_ref())?;
        validate_staged_bundle_id(&self.staged_bundle_id)
    }
}

impl LocalBridgeImportBundleRequest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("request_id", &self.request_id)?;
        validate_optional_bridge_client(self.client.as_ref())?;
        validate_staged_bundle_id(&self.staged_bundle_id)?;
        if let Some(strategy) = self.conflict_strategy.as_deref() {
            if !matches!(strategy, "reject" | "rename" | "skip_conflicts") {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidPayload,
                    "bundle import conflict_strategy must be reject, rename, or skip_conflicts",
                ));
            }
        }
        Ok(())
    }
}

impl LocalBridgeRollbackBundleImportRequest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("request_id", &self.request_id)?;
        validate_optional_bridge_client(self.client.as_ref())?;
        validate_staged_bundle_id(&self.bundle_id)
    }
}

impl LocalBridgeTransferStatusRequest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("request_id", &self.request_id)?;
        validate_optional_bridge_client(self.client.as_ref())?;
        validate_optional_non_empty("transfer_id", self.transfer_id.as_deref())
    }
}

impl LocalBridgePollEventsRequest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("request_id", &self.request_id)?;
        validate_optional_bridge_client(self.client.as_ref())?;
        validate_optional_non_empty("after_event_id", self.after_event_id.as_deref())?;
        validate_optional_non_empty("action_request_id", self.action_request_id.as_deref())?;
        if let Some(limit) = self.limit {
            if limit == 0 || limit > 100 {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidPayload,
                    "event poll limit must be between 1 and 100",
                ));
            }
        }
        if let Some(timeout_ms) = self.timeout_ms {
            if timeout_ms > 30_000 {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidPayload,
                    "event poll timeout_ms must be between 0 and 30000",
                ));
            }
        }
        Ok(())
    }
}

impl LocalBridgeActionResultsRequest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("request_id", &self.request_id)?;
        validate_optional_bridge_client(self.client.as_ref())?;
        validate_optional_non_empty("action_request_id", self.action_request_id.as_deref())?;
        if let Some(limit) = self.limit {
            if limit == 0 || limit > 100 {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidPayload,
                    "action results limit must be between 1 and 100",
                ));
            }
        }
        Ok(())
    }
}

impl LocalBridgeAuthorizationRequest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("request_id", &self.request_id)?;
        self.client.validate()?;
        if self.requested_scopes.is_empty() {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "requested_scopes cannot be empty",
            ));
        }
        for (index, scope) in self.requested_scopes.iter().enumerate() {
            if self.requested_scopes[..index].contains(scope) {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidPayload,
                    "requested_scopes cannot contain duplicates",
                ));
            }
        }
        validate_non_empty("reason", &self.reason)?;
        if let Some(ttl_seconds) = self.ttl_seconds {
            if ttl_seconds == 0 || ttl_seconds > 604_800 {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidPayload,
                    "ttl_seconds must be between 1 and 604800",
                ));
            }
        }
        Ok(())
    }
}

impl LocalBridgeClientIdentity {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_bridge_client_id(&self.client_id)?;
        validate_non_empty("client display_name", &self.display_name)?;
        validate_optional_non_empty("client app_kind", self.app_kind.as_deref())
    }
}

fn validate_bridge_bundle_root(path: &str) -> Result<(), ProtocolError> {
    validate_non_empty("bundle_root", path)?;
    if path.starts_with('/')
        || path.starts_with('\\')
        || path.contains('\\')
        || path.contains("..")
        || path.contains(':')
        || path.contains('\0')
    {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "bundle_root must be a safe relative bundle path",
        ));
    }
    validate_transfer_manifest_path(path).map_err(|error| {
        ProtocolError::new(
            error.code,
            format!(
                "bundle_root must be a safe relative bundle path: {}",
                error.message
            ),
        )
    })
}

fn validate_optional_bridge_client(
    client: Option<&LocalBridgeClientIdentity>,
) -> Result<(), ProtocolError> {
    if let Some(client) = client {
        client.validate()?;
    }
    Ok(())
}

pub(super) fn validate_bridge_client_id(client_id: &str) -> Result<(), ProtocolError> {
    let trimmed = client_id.trim();
    if trimmed.is_empty()
        || trimmed != client_id
        || client_id.len() > 80
        || !client_id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
    {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "client_id must use only ASCII letters, numbers, underscore, hyphen, or dot",
        ));
    }
    Ok(())
}

pub(super) fn validate_staged_bundle_id(bundle_id: &str) -> Result<(), ProtocolError> {
    let trimmed = bundle_id.trim();
    if trimmed.is_empty()
        || trimmed != bundle_id
        || bundle_id.contains('/')
        || bundle_id.contains('\\')
        || bundle_id.contains("..")
        || bundle_id.contains(':')
        || bundle_id.contains('\0')
    {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "staged_bundle_id must be a safe staging id",
        ));
    }
    Ok(())
}

pub(super) fn validate_logical_target(target: &str) -> Result<(), ProtocolError> {
    validate_non_empty("write target", target)?;
    if target.starts_with('/')
        || target.starts_with('\\')
        || target.contains('\\')
        || target.contains("..")
        || target.contains(':')
    {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "write target must be a logical target, not a filesystem path",
        ));
    }
    Ok(())
}
