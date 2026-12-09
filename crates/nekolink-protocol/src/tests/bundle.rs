//! Bundle manifest, checksum and permission contracts, with documented samples.

use super::*;

#[test]
fn validates_skill_bundle_manifest() {
    let manifest = valid_bundle_manifest();
    let checksums = valid_bundle_checksums();
    let permissions = valid_bundle_permissions(false);

    manifest.validate().unwrap();
    checksums.validate_against(&manifest).unwrap();
    assert!(permissions.can_import().unwrap());
}

#[test]
fn sensitive_bundle_types_require_authenticated_encrypted_session() {
    assert!(BundleType::Skill.requires_authenticated_encrypted_session());
    assert!(BundleType::Session.requires_authenticated_encrypted_session());
    assert!(BundleType::Workspace.requires_authenticated_encrypted_session());
    assert!(BundleType::AgentProfile.requires_authenticated_encrypted_session());
    assert!(!BundleType::ConfigSnapshot.requires_authenticated_encrypted_session());
}

#[test]
fn bundle_checksums_match_documented_path_map_json() {
    let checksums = valid_bundle_checksums();

    let json = serde_json::to_value(&checksums).unwrap();
    let files = json["files"].as_object().unwrap();

    assert_eq!(
        files["files/manifest.json"],
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
    );
    assert_eq!(
        serde_json::from_value::<BundleChecksums>(json).unwrap(),
        checksums
    );
}

#[test]
fn bundle_permissions_use_documented_scope_labels() {
    let permissions = valid_bundle_permissions(false);

    let json = serde_json::to_value(&permissions).unwrap();

    assert_eq!(json["requested_scopes"][0], "skill.install");
    assert_eq!(json["requested_scopes"][1], "workspace.import");
    assert_eq!(
        serde_json::from_value::<BundlePermissions>(json).unwrap(),
        permissions
    );
}

#[test]
fn rejects_bundle_manifest_with_mismatched_summary() {
    let mut manifest = valid_bundle_manifest();
    manifest.summary.file_count = 99;

    let error = manifest.validate().unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("file count mismatch"));
}

#[test]
fn rejects_bundle_manifest_with_unsafe_paths() {
    let mut manifest = valid_bundle_manifest();
    manifest.files[0].path = "../secret.txt".to_string();

    let error = manifest.validate().unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("unsafe path segment"));
}

#[test]
fn rejects_bundle_manifest_with_bad_sha256() {
    let mut manifest = valid_bundle_manifest();
    manifest.files[0].sha256 = "not-a-hash".to_string();

    let error = manifest.validate().unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("64-character hex"));
}

#[test]
fn rejects_bundle_manifest_with_unsupported_schema() {
    let mut manifest = valid_bundle_manifest();
    manifest.schema = "nekolink.bundle.v2".to_string();

    let error = manifest.validate().unwrap_err();

    assert_eq!(error.code, ErrorCode::UnsupportedVersion);
    assert!(error.message.contains("unsupported bundle schema"));
}

#[test]
fn rejects_bundle_payload_files_outside_files_directory() {
    let mut manifest = valid_bundle_manifest();
    manifest.files[0].path = "manifest.json".to_string();

    let error = manifest.validate().unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("under files/"));
}

#[test]
fn rejects_bundle_checksums_that_do_not_match_manifest() {
    let manifest = valid_bundle_manifest();
    let mut checksums = valid_bundle_checksums();
    *checksums.files.get_mut("files/manifest.json").unwrap() =
        "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff".to_string();

    let error = checksums.validate_against(&manifest).unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("checksum mismatch"));
}

#[test]
fn rejects_bundle_checksums_missing_manifest_files() {
    let manifest = valid_bundle_manifest();
    let mut checksums = valid_bundle_checksums();
    checksums.files.remove("files/content.bin");

    let error = checksums.validate_against(&manifest).unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("file count mismatch"));
}

#[test]
fn marks_bundle_permissions_with_secrets_as_not_importable() {
    let permissions = valid_bundle_permissions(true);

    assert!(!permissions.can_import().unwrap());
}

#[test]
fn rejects_bundle_write_permissions_with_filesystem_targets() {
    let mut permissions = valid_bundle_permissions(false);
    permissions.writes[0].target = "/Users/example/.ssh".to_string();

    let error = permissions.can_import().unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("logical target"));
}

#[test]
fn documented_bundle_samples_validate_against_protocol_types() {
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .expect("workspace root");
    let samples_root = repo_root.join("docs").join("bundle-samples");
    for sample in [
        "skill-basic",
        "session-summary",
        "workspace-fragment",
        "agent-profile",
        "config-snapshot",
    ] {
        let sample_root = samples_root.join(sample);
        let manifest = std::fs::read_to_string(sample_root.join("bundle.json")).unwrap();
        let checksums = std::fs::read_to_string(sample_root.join("checksums.json")).unwrap();
        let permissions = std::fs::read_to_string(sample_root.join("permissions.json")).unwrap();

        let manifest = serde_json::from_str::<BundleManifest>(&manifest).unwrap();
        let checksums = serde_json::from_str::<BundleChecksums>(&checksums).unwrap();
        let permissions = serde_json::from_str::<BundlePermissions>(&permissions).unwrap();

        manifest.validate().unwrap();
        checksums.validate_against(&manifest).unwrap();
        assert!(permissions.can_import().unwrap());
    }
}

fn valid_bundle_manifest() -> BundleManifest {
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
            total_bytes: 4096,
        },
        files: vec![
            BundleFile {
                path: "files/manifest.json".to_string(),
                size: 1024,
                sha256: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
                    .to_string(),
                role: "manifest".to_string(),
            },
            BundleFile {
                path: "files/content.bin".to_string(),
                size: 3072,
                sha256: "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"
                    .to_string(),
                role: "payload".to_string(),
            },
        ],
    }
}

fn valid_bundle_checksums() -> BundleChecksums {
    let mut files = BTreeMap::new();
    files.insert(
        "files/manifest.json".to_string(),
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string(),
    );
    files.insert(
        "files/content.bin".to_string(),
        "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789".to_string(),
    );
    BundleChecksums {
        algorithm: BUNDLE_CHECKSUM_SHA256.to_string(),
        files,
    }
}

fn valid_bundle_permissions(contains_secrets: bool) -> BundlePermissions {
    BundlePermissions {
        requested_scopes: vec![
            BundlePermissionScope::SkillInstall,
            BundlePermissionScope::WorkspaceImport,
        ],
        writes: vec![BundleWritePermission {
            target: "agent.skills".to_string(),
            mode: BundleWriteMode::CreateOnly,
        }],
        secrets: BundleSecretsPolicy {
            contains_secrets,
            redacted_fields: Vec::new(),
        },
    }
}
