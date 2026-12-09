//! Bundle contracts: manifest, checksums, permissions, sender and compatibility.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BundleType {
    Skill,
    Session,
    Workspace,
    AgentProfile,
    ConfigSnapshot,
}

impl BundleType {
    pub fn requires_authenticated_encrypted_session(self) -> bool {
        matches!(
            self,
            Self::Skill | Self::Session | Self::Workspace | Self::AgentProfile
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleSender {
    pub device_id: String,
    pub device_name: String,
    pub fingerprint: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleCompatibility {
    pub min_nekolink_version: u16,
    pub required_capabilities: Vec<Capability>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleSummary {
    pub file_count: usize,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleFile {
    pub path: String,
    pub size: u64,
    pub sha256: String,
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleManifest {
    pub schema: String,
    pub bundle_id: String,
    pub bundle_type: BundleType,
    pub display_name: String,
    pub source_app: String,
    pub created_at: String,
    pub sender: BundleSender,
    pub compatibility: BundleCompatibility,
    pub summary: BundleSummary,
    pub files: Vec<BundleFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleChecksum {
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleChecksums {
    pub algorithm: String,
    pub files: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BundlePermissionScope {
    #[serde(rename = "skill.install")]
    SkillInstall,
    #[serde(rename = "session.import")]
    SessionImport,
    #[serde(rename = "workspace.import")]
    WorkspaceImport,
    #[serde(rename = "agent_profile.import")]
    AgentProfileImport,
    #[serde(rename = "config.import")]
    ConfigImport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BundleWriteMode {
    CreateOnly,
    ManualImport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleWritePermission {
    pub target: String,
    pub mode: BundleWriteMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleSecretsPolicy {
    pub contains_secrets: bool,
    pub redacted_fields: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundlePermissions {
    pub requested_scopes: Vec<BundlePermissionScope>,
    pub writes: Vec<BundleWritePermission>,
    pub secrets: BundleSecretsPolicy,
}

impl BundleManifest {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        if self.schema != BUNDLE_SCHEMA_V1 {
            return Err(ProtocolError::new(
                ErrorCode::UnsupportedVersion,
                format!("unsupported bundle schema: {}", self.schema),
            ));
        }
        validate_non_empty("bundle_id", &self.bundle_id)?;
        validate_non_empty("display_name", &self.display_name)?;
        validate_non_empty("source_app", &self.source_app)?;
        validate_non_empty("created_at", &self.created_at)?;
        self.sender.validate()?;
        self.compatibility.validate()?;
        if self.summary.file_count != self.files.len() {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                format!(
                    "bundle file count mismatch: {} != {}",
                    self.summary.file_count,
                    self.files.len()
                ),
            ));
        }
        let total_bytes = self.files.iter().map(|file| file.size).sum::<u64>();
        if self.summary.total_bytes != total_bytes {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                format!(
                    "bundle total bytes mismatch: {} != {}",
                    self.summary.total_bytes, total_bytes
                ),
            ));
        }
        for file in &self.files {
            file.validate()?;
        }
        Ok(())
    }
}

impl BundleSender {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("sender device_id", &self.device_id)?;
        validate_non_empty("sender device_name", &self.device_name)?;
        validate_non_empty("sender fingerprint", &self.fingerprint)
    }
}

impl BundleCompatibility {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        if self.min_nekolink_version == 0 {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "min_nekolink_version cannot be 0",
            ));
        }
        if self.required_capabilities.is_empty() {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "required_capabilities cannot be empty",
            ));
        }
        Ok(())
    }
}

impl BundleFile {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_bundle_path(&self.path)?;
        validate_sha256_hex("bundle file sha256", &self.sha256)?;
        validate_non_empty("bundle file role", &self.role)
    }
}

impl BundleChecksums {
    pub fn validate_against(&self, manifest: &BundleManifest) -> Result<(), ProtocolError> {
        if self.algorithm != BUNDLE_CHECKSUM_SHA256 {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                format!("unsupported bundle checksum algorithm: {}", self.algorithm),
            ));
        }
        if self.files.len() != manifest.files.len() {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "bundle checksum file count mismatch",
            ));
        }
        for (path, sha256) in &self.files {
            validate_bundle_path(path)?;
            validate_sha256_hex("bundle checksum sha256", sha256)?;
        }
        for manifest_file in &manifest.files {
            let checksum = self.files.get(&manifest_file.path).ok_or_else(|| {
                ProtocolError::new(
                    ErrorCode::InvalidPayload,
                    format!("missing checksum for {}", manifest_file.path),
                )
            })?;
            if checksum != &manifest_file.sha256 {
                return Err(ProtocolError::new(
                    ErrorCode::InvalidPayload,
                    format!("checksum mismatch for {}", manifest_file.path),
                ));
            }
        }
        Ok(())
    }
}

impl BundlePermissions {
    pub fn can_import(&self) -> Result<bool, ProtocolError> {
        self.validate()?;
        Ok(!self.secrets.contains_secrets)
    }

    pub fn validate(&self) -> Result<(), ProtocolError> {
        if self.requested_scopes.is_empty() {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "requested_scopes cannot be empty",
            ));
        }
        for write in &self.writes {
            write.validate()?;
        }
        for field in &self.secrets.redacted_fields {
            validate_non_empty("redacted field", field)?;
        }
        Ok(())
    }
}

impl BundleWritePermission {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_logical_target(&self.target)
    }
}

fn validate_bundle_path(path: &str) -> Result<(), ProtocolError> {
    validate_transfer_manifest_path(path)?;
    if matches!(path, "bundle.json" | "checksums.json" | "permissions.json") {
        return Ok(());
    }
    if !path.starts_with("files/") {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "bundle payload path must be under files/",
        ));
    }
    Ok(())
}
