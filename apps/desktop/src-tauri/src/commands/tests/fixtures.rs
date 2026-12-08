//! Shared identity, trust, authorization and bundle fixtures for desktop command tests.

use super::*;

pub(super) fn nearby_device(device_id: &str, fingerprint: &str) -> Device {
    let public_key = test_public_key(device_id);
    let mut device = Device::new(
        nekodrop_core::DeviceId::new(device_id).unwrap(),
        "MacBook",
        nekodrop_core::DevicePlatform::MacOS,
        "192.168.1.20",
        45821,
    )
    .unwrap();
    device.public_key = Some(public_key.public_key);
    device.public_key_fingerprint = Some(fingerprint.to_string());
    device
}

pub(super) fn trusted_record(
    device_id: &str,
    device_name: &str,
    public_key_fingerprint: &str,
) -> TrustedDeviceRecord {
    let public_key = test_public_key(device_id);
    trusted_record_with_public_key(
        device_id,
        device_name,
        public_key.public_key.as_str(),
        public_key_fingerprint,
    )
}

pub(super) fn trusted_record_with_public_key(
    device_id: &str,
    device_name: &str,
    public_key: &str,
    public_key_fingerprint: &str,
) -> TrustedDeviceRecord {
    TrustedDeviceRecord {
        alias: None,
        schema_version: 1,
        device_id: device_id.to_string(),
        device_name: device_name.to_string(),
        platform: "macos".to_string(),
        host: "192.168.1.20".to_string(),
        port: 45821,
        public_key: public_key.to_string(),
        public_key_fingerprint: public_key_fingerprint.to_string(),
        pairing_code: "AAA-BBB".to_string(),
        paired_at_ms: 1,
        last_seen_at_ms: 1,
    }
}

pub(super) fn local_bridge_authorization(
    client_id: &str,
    scopes: &[LocalBridgePermissionScope],
    granted_at_ms: u128,
    expires_at_ms: u128,
) -> LocalBridgeAuthorizationRecord {
    LocalBridgeAuthorizationRecord {
        client_id: client_id.to_string(),
        display_name: "Local Agent App".to_string(),
        app_kind: Some("agent".to_string()),
        scopes: scopes.to_vec(),
        granted_at_ms,
        last_used_at_ms: granted_at_ms,
        expires_at_ms: Some(expires_at_ms),
    }
}

pub(super) fn test_public_key(label: &str) -> nekolink_protocol::DeviceIdentityPublicKey {
    let mut seed = [0_u8; nekolink_protocol::DEVICE_IDENTITY_SIGNING_KEY_LEN];
    for (index, byte) in label.as_bytes().iter().enumerate() {
        seed[index % seed.len()] ^= *byte;
    }
    nekolink_protocol::DeviceIdentitySigningKey::from_seed(seed).public_key()
}

pub(super) fn test_identity(device_id: &str) -> DeviceIdentity {
    DeviceIdentity::new(
        device_id,
        "This Mac",
        nekolink_protocol::DeviceKind::Desktop,
        nekolink_protocol::PlatformKind::Macos,
        "sha256:self",
        [],
    )
}

pub(super) fn test_identity_signing_key(
    device_id: &str,
) -> nekolink_protocol::DeviceIdentitySigningKey {
    let mut seed = [0_u8; nekolink_protocol::DEVICE_IDENTITY_SIGNING_KEY_LEN];
    for (index, byte) in device_id.as_bytes().iter().enumerate() {
        seed[index % seed.len()] ^= byte.rotate_left((index % 8) as u32);
    }
    nekolink_protocol::DeviceIdentitySigningKey::from_seed(seed)
}

pub(super) fn test_identity_with_signing_key(
    device_id: &str,
    signing_key: &nekolink_protocol::DeviceIdentitySigningKey,
) -> DeviceIdentity {
    let public_key = signing_key.public_key();
    DeviceIdentity::new(
        device_id,
        "This Mac",
        nekolink_protocol::DeviceKind::Desktop,
        nekolink_protocol::PlatformKind::Macos,
        public_key.fingerprint,
        [nekolink_protocol::Capability::EncryptedSession],
    )
}

pub(super) fn create_desktop_test_bundle(
    dir: &std::path::Path,
    directory_name: &str,
    bundle_id: &str,
) -> PathBuf {
    create_desktop_test_bundle_with_type(dir, directory_name, bundle_id, BundleType::Skill)
}

pub(super) fn create_desktop_test_bundle_with_type(
    dir: &std::path::Path,
    directory_name: &str,
    bundle_id: &str,
    bundle_type: BundleType,
) -> PathBuf {
    let root = dir.join(directory_name);
    fs::create_dir_all(root.join("files")).unwrap();
    fs::write(
        root.join("files").join("manifest.json"),
        b"{\"kind\":\"skill\"}",
    )
    .unwrap();
    fs::write(root.join("files").join("content.bin"), b"hello bundle").unwrap();
    let mut manifest = desktop_test_bundle_manifest();
    manifest.bundle_id = bundle_id.to_string();
    manifest.bundle_type = bundle_type;
    write_json(root.join("bundle.json"), &manifest);
    write_json(
        root.join("checksums.json"),
        &desktop_test_bundle_checksums(),
    );
    write_json(
        root.join("permissions.json"),
        &desktop_test_bundle_permissions(),
    );
    root
}

pub(super) fn desktop_test_bundle_manifest() -> BundleManifest {
    BundleManifest {
        schema: BUNDLE_SCHEMA_V1.to_string(),
        bundle_id: "bundle_1234567890".to_string(),
        bundle_type: BundleType::Skill,
        display_name: "voice_transcribe".to_string(),
        source_app: "Generic Agent App".to_string(),
        created_at: "2026-06-14T10:30:00Z".to_string(),
        sender: BundleSender {
            device_id: "neko-device-1234567890".to_string(),
            device_name: "MacBook".to_string(),
            fingerprint: "sha256:0123456789abcdef".to_string(),
        },
        compatibility: BundleCompatibility {
            min_nekolink_version: PROTOCOL_VERSION,
            required_capabilities: vec![Capability::BundleTransfer],
        },
        summary: BundleSummary {
            file_count: 2,
            total_bytes: 28,
        },
        files: vec![
            BundleFile {
                path: "files/manifest.json".to_string(),
                size: 16,
                sha256: "0bc3f835203da0c2bbb44658e66c6bc0449e7f00bd9bd8fecd5d12283baaf5c9"
                    .to_string(),
                role: "manifest".to_string(),
            },
            BundleFile {
                path: "files/content.bin".to_string(),
                size: 12,
                sha256: "04cfecf64270c52b81da10bf6890b24fa73ee79715c44d1bc443dd9dd1de04d0"
                    .to_string(),
                role: "payload".to_string(),
            },
        ],
    }
}

pub(super) fn desktop_test_bundle_checksums() -> BundleChecksums {
    let mut files = BTreeMap::new();
    files.insert(
        "files/manifest.json".to_string(),
        "0bc3f835203da0c2bbb44658e66c6bc0449e7f00bd9bd8fecd5d12283baaf5c9".to_string(),
    );
    files.insert(
        "files/content.bin".to_string(),
        "04cfecf64270c52b81da10bf6890b24fa73ee79715c44d1bc443dd9dd1de04d0".to_string(),
    );
    BundleChecksums {
        algorithm: BUNDLE_CHECKSUM_SHA256.to_string(),
        files,
    }
}

pub(super) fn desktop_test_bundle_permissions() -> BundlePermissions {
    BundlePermissions {
        requested_scopes: vec![BundlePermissionScope::SkillInstall],
        writes: vec![BundleWritePermission {
            target: "agent.skills".to_string(),
            mode: BundleWriteMode::CreateOnly,
        }],
        secrets: BundleSecretsPolicy {
            contains_secrets: false,
            redacted_fields: Vec::new(),
        },
    }
}

pub(super) fn write_json(path: impl AsRef<std::path::Path>, value: &impl serde::Serialize) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

pub(super) fn unique_bundle_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "nekodrop-{name}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}
