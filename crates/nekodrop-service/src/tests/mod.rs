//! nekodrop-service regression tests grouped by workflow; shared fixtures live here.

use std::fs;
use std::net::TcpListener;
use std::thread;

use nekolink_protocol::{BundleType, DeviceIdentitySigningKey, DeviceKind, PlatformKind};

use super::*;

fn unique_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "nekodrop-{name}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn test_identity(device_id: &str, device_name: &str) -> DeviceIdentity {
    DeviceIdentity::new(
        device_id,
        device_name,
        DeviceKind::Desktop,
        PlatformKind::Macos,
        format!("sha256:{:0>64}", device_id.len()),
        [
            Capability::FileTransfer,
            Capability::FileSend,
            Capability::FileReceive,
            Capability::FileSha256,
            Capability::EncryptedSession,
        ],
    )
}

fn test_identity_with_signing_key(
    device_id: &str,
    device_name: &str,
    signing_key: &DeviceIdentitySigningKey,
) -> DeviceIdentity {
    DeviceIdentity::new(
        device_id,
        device_name,
        DeviceKind::Desktop,
        PlatformKind::Macos,
        signing_key.public_key_fingerprint(),
        [
            Capability::FileTransfer,
            Capability::FileSend,
            Capability::FileReceive,
            Capability::FileSha256,
            Capability::EncryptedSession,
        ],
    )
}

fn create_valid_bundle_source(dir: &Path) -> PathBuf {
    let root = dir.join("source").join("bundle");
    fs::create_dir_all(root.join("files")).unwrap();
    fs::write(
        root.join("files").join("manifest.json"),
        b"{\"kind\":\"skill\"}",
    )
    .unwrap();
    fs::write(root.join("files").join("content.bin"), b"hello bundle").unwrap();
    fs::write(
        root.join("bundle.json"),
        r#"{
  "schema": "nekolink.bundle.v1",
  "bundle_id": "bundle_1234567890",
  "bundle_type": "skill",
  "display_name": "voice_transcribe",
  "source_app": "OpenNeko",
  "created_at": "2026-06-14T10:30:00Z",
  "sender": {
    "device_id": "neko-device-1234567890",
    "device_name": "MacBook",
    "fingerprint": "sha256:0123456789abcdef"
  },
  "compatibility": {
    "min_nekolink_version": 1,
    "required_capabilities": ["bundle_transfer"]
  },
  "summary": {
    "file_count": 2,
    "total_bytes": 28
  },
  "files": [
    {
      "path": "files/manifest.json",
      "size": 16,
      "sha256": "0bc3f835203da0c2bbb44658e66c6bc0449e7f00bd9bd8fecd5d12283baaf5c9",
      "role": "manifest"
    },
    {
      "path": "files/content.bin",
      "size": 12,
      "sha256": "04cfecf64270c52b81da10bf6890b24fa73ee79715c44d1bc443dd9dd1de04d0",
      "role": "payload"
    }
  ]
}"#,
    )
    .unwrap();
    fs::write(
        root.join("checksums.json"),
        r#"{
  "algorithm": "sha256",
  "files": {
    "files/manifest.json": "0bc3f835203da0c2bbb44658e66c6bc0449e7f00bd9bd8fecd5d12283baaf5c9",
    "files/content.bin": "04cfecf64270c52b81da10bf6890b24fa73ee79715c44d1bc443dd9dd1de04d0"
  }
}"#,
    )
    .unwrap();
    fs::write(
        root.join("permissions.json"),
        r#"{
  "requested_scopes": ["skill.install"],
  "writes": [
    {
      "target": "openneko.skills",
      "mode": "create_only"
    }
  ],
  "secrets": {
    "contains_secrets": false,
    "redacted_fields": []
  }
}"#,
    )
    .unwrap();
    root
}

mod authenticated_session;
mod bundle_staging;
mod encrypted_session;
mod pacing;
mod session_control;
mod text_snippet;
mod transfer;
