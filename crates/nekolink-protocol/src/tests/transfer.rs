//! Transfer offer, decision and resume contracts.

use super::*;

#[test]
fn validates_transfer_offer_totals() {
    let offer = TransferOffer::new(
        "transfer-1",
        "drop",
        vec![TransferOfferFile {
            manifest_path: "drop/file.txt".to_string(),
            size: 10,
            sha256: "abc".to_string(),
        }],
    );

    assert_eq!(offer.file_count, 1);
    assert_eq!(offer.total_bytes, 10);
    offer.validate().unwrap();
}

#[test]
fn transfer_offer_rejects_empty_root_name() {
    let offer = TransferOffer::new("transfer-1", " ", Vec::new());

    let error = offer.validate().unwrap_err();

    assert!(error.message.contains("root_name"));
}

#[test]
fn transfer_offer_rejects_unsafe_manifest_paths() {
    for manifest_path in [
        "/tmp/file.txt",
        "drop/../secret.txt",
        "drop//file.txt",
        r"drop\file.txt",
        "drop/CON.txt",
        "drop/file.txt:stream",
        "drop/trailing.",
        "drop/trailing ",
    ] {
        let offer = TransferOffer::new(
            "transfer-1",
            "drop",
            vec![TransferOfferFile {
                manifest_path: manifest_path.to_string(),
                size: 1,
                sha256: "abc".to_string(),
            }],
        );

        assert!(
            offer.validate().is_err(),
            "expected invalid manifest path: {manifest_path}"
        );
    }
}

#[test]
fn transfer_offer_can_include_sender_identity() {
    let identity = DeviceIdentity::new(
        "neko-device-abc123",
        "Hisakazu Mac",
        DeviceKind::Desktop,
        PlatformKind::Macos,
        "sha256:abc123",
        vec![Capability::FileSend],
    );
    let offer =
        TransferOffer::new("transfer-1", "drop", Vec::new()).with_sender_identity(&identity);

    assert_eq!(
        offer.sender_device_id.as_deref(),
        Some("neko-device-abc123")
    );
    assert_eq!(offer.sender_device_name.as_deref(), Some("Hisakazu Mac"));
    assert_eq!(
        offer.sender_public_key_fingerprint.as_deref(),
        Some("sha256:abc123")
    );
    offer.validate().unwrap();
}

#[test]
fn transfer_decision_can_include_resume_files() {
    let decision =
        TransferDecision::accept_with_resume(vec![
            TransferResumeFile::new("drop/sample.txt", 128).unwrap()
        ]);

    decision.validate().unwrap();
    assert_eq!(decision.resume_files[0].manifest_path, "drop/sample.txt");
    assert_eq!(decision.resume_files[0].received_bytes, 128);
}

#[test]
fn transfer_decision_rejects_invalid_resume_files() {
    assert!(TransferResumeFile::new("drop/../secret.txt", 128).is_err());
    assert!(TransferResumeFile::new("drop/sample.txt", 0).is_err());

    let mut decision = TransferDecision::decline("no");
    decision.resume_files = vec![TransferResumeFile::new("drop/sample.txt", 1).unwrap()];

    let error = decision.validate().unwrap_err();
    assert!(error.message.contains("declined transfer decisions"));
}

#[test]
fn transfer_offer_rejects_partial_sender_identity() {
    let mut offer = TransferOffer::new("transfer-1", "drop", Vec::new());
    offer.sender_device_id = Some("neko-device-abc123".to_string());

    let error = offer.validate().unwrap_err();

    assert!(error
        .message
        .contains("requires both device_id and public_key_fingerprint"));
}
