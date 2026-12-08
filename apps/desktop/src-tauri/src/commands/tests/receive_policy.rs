//! Receive policy decisions and legacy plain offer/report trust handling tests.

use super::fixtures::*;
use super::*;

#[test]
fn legacy_plain_receive_report_does_not_refresh_trusted_device_contact() {
    let public_key = test_public_key("device-a");
    let trusted = Arc::new(Mutex::new(vec![TrustedDeviceRecord {
        alias: None,
        schema_version: 1,
        device_id: "device-a".to_string(),
        device_name: "Known Mac".to_string(),
        platform: "macos".to_string(),
        host: "192.168.1.20".to_string(),
        port: 45821,
        public_key: public_key.public_key,
        public_key_fingerprint: public_key.fingerprint.clone(),
        pairing_code: "AAA-BBB".to_string(),
        paired_at_ms: 1,
        last_seen_at_ms: 1,
    }]));
    let report = TransferReceiveReport {
        transfer_id: "transfer-a".to_string(),
        root_name: "drop".to_string(),
        security_mode: TransferSecurityMode::LegacyPlain,
        sender_device_id: Some("device-a".to_string()),
        sender_device_name: Some("Spoofed Name".to_string()),
        sender_public_key_fingerprint: Some(public_key.fingerprint),
        bundle: None,
        files: Vec::new(),
    };

    refresh_trusted_device_contact_from_receive_report(&trusted, &report);

    let trusted = trusted.lock().unwrap();
    assert_eq!(trusted[0].device_name, "Known Mac");
    assert_eq!(trusted[0].last_seen_at_ms, 1);
}

#[test]
fn receive_policy_block_all_rejects_offer_without_pending_prompt() {
    let pending = Arc::new(Mutex::new(None));
    let status = Arc::new(Mutex::new(None));
    let trusted = Arc::new(Mutex::new(Vec::new()));
    let offer = TransferOffer::new("transfer-a", "example.txt", Vec::new());

    let accepted = wait_for_receive_decision(
        &offer,
        &pending,
        &status,
        ReceivePolicy::BlockAll,
        &trusted,
        ReceiveTrustContext::Untrusted,
        None,
    );

    assert!(!accepted);
    assert!(pending.lock().unwrap().is_none());
    let status = status.lock().unwrap().clone().unwrap();
    assert_eq!(status.phase, "blocked");
    assert!(status.message.contains("阻止"));
}

#[test]
fn receive_policy_auto_accept_trusted_requires_authenticated_session() {
    let public_key = test_public_key("device-a");
    let trusted = Arc::new(Mutex::new(vec![TrustedDeviceRecord {
        alias: None,
        schema_version: 1,
        device_id: "device-a".to_string(),
        device_name: "MacBook".to_string(),
        platform: "macos".to_string(),
        host: "192.168.1.20".to_string(),
        port: 45821,
        public_key: public_key.public_key.clone(),
        public_key_fingerprint: public_key.fingerprint.clone(),
        pairing_code: "AAA-BBB".to_string(),
        paired_at_ms: 1,
        last_seen_at_ms: 1,
    }]));
    let mut offer = TransferOffer::new("transfer-a", "example.txt", Vec::new());
    offer.sender_device_id = Some("device-a".to_string());
    offer.sender_public_key_fingerprint = Some(public_key.fingerprint);

    let accepted = should_auto_accept_receive_offer(
        &offer,
        ReceivePolicy::AutoAcceptTrusted,
        &trusted,
        ReceiveTrustContext::Untrusted,
    );

    assert!(!accepted);
}

#[test]
fn receive_policy_auto_accept_trusted_accepts_authenticated_trusted_session() {
    let public_key = test_public_key("device-a");
    let trusted = Arc::new(Mutex::new(vec![trusted_record_with_public_key(
        "device-a",
        "MacBook",
        public_key.public_key.as_str(),
        public_key.fingerprint.as_str(),
    )]));
    let mut offer = TransferOffer::new("transfer-a", "example.txt", Vec::new());
    offer.sender_device_id = Some("device-a".to_string());
    offer.sender_public_key_fingerprint = Some(public_key.fingerprint);

    let accepted = should_auto_accept_receive_offer(
        &offer,
        ReceivePolicy::AutoAcceptTrusted,
        &trusted,
        ReceiveTrustContext::AuthenticatedTrusted,
    );

    assert!(accepted);
}

#[test]
fn authenticated_trusted_receive_policy_auto_accepts_without_pending_prompt() {
    let public_key = test_public_key("device-a");
    let pending = Arc::new(Mutex::new(None));
    let status = Arc::new(Mutex::new(None));
    let trusted = Arc::new(Mutex::new(vec![trusted_record_with_public_key(
        "device-a",
        "MacBook",
        public_key.public_key.as_str(),
        public_key.fingerprint.as_str(),
    )]));
    let mut offer = TransferOffer::new("transfer-a", "example.txt", Vec::new());
    offer.sender_device_id = Some("device-a".to_string());
    offer.sender_public_key_fingerprint = Some(public_key.fingerprint);

    let accepted = wait_for_receive_decision(
        &offer,
        &pending,
        &status,
        ReceivePolicy::AutoAcceptTrusted,
        &trusted,
        ReceiveTrustContext::AuthenticatedTrusted,
        None,
    );

    assert!(accepted);
    assert!(pending.lock().unwrap().is_none());
    let status = status.lock().unwrap().clone().unwrap();
    assert_eq!(status.phase, "auto_accepted");
}

#[test]
fn legacy_plain_offer_from_trusted_device_identity_is_rejected_before_prompt() {
    let public_key = test_public_key("device-a");
    let pending = Arc::new(Mutex::new(None));
    let status = Arc::new(Mutex::new(None));
    let trusted = Arc::new(Mutex::new(vec![trusted_record_with_public_key(
        "device-a",
        "MacBook",
        public_key.public_key.as_str(),
        public_key.fingerprint.as_str(),
    )]));
    let mut offer = TransferOffer::new("transfer-a", "example.txt", Vec::new());
    offer.sender_device_id = Some("device-a".to_string());
    offer.sender_public_key_fingerprint = Some(public_key.fingerprint);

    let accepted = wait_for_receive_decision(
        &offer,
        &pending,
        &status,
        ReceivePolicy::AlwaysAsk,
        &trusted,
        ReceiveTrustContext::Untrusted,
        None,
    );

    assert!(!accepted);
    assert!(pending.lock().unwrap().is_none());
    let status = status.lock().unwrap().clone().unwrap();
    assert_eq!(status.phase, "blocked");
    assert!(status.message.contains("明文"));
}

#[test]
fn legacy_plain_offer_rejects_known_device_id_even_with_mismatched_fingerprint() {
    let public_key = test_public_key("device-a");
    let pending = Arc::new(Mutex::new(None));
    let status = Arc::new(Mutex::new(None));
    let trusted = Arc::new(Mutex::new(vec![trusted_record_with_public_key(
        "device-a",
        "MacBook",
        public_key.public_key.as_str(),
        public_key.fingerprint.as_str(),
    )]));
    let mut offer = TransferOffer::new("transfer-a", "example.txt", Vec::new());
    offer.sender_device_id = Some("device-a".to_string());
    offer.sender_public_key_fingerprint = Some("sha256:rotated".to_string());

    let accepted = wait_for_receive_decision(
        &offer,
        &pending,
        &status,
        ReceivePolicy::AlwaysAsk,
        &trusted,
        ReceiveTrustContext::Untrusted,
        None,
    );

    assert!(!accepted);
    assert!(pending.lock().unwrap().is_none());
    let status = status.lock().unwrap().clone().unwrap();
    assert_eq!(status.phase, "blocked");
    assert!(status.message.contains("已认证加密"));
}

#[test]
fn legacy_plain_offer_from_unknown_identity_remains_manual_compatibility() {
    let trusted_public_key = test_public_key("device-a");
    let unknown_public_key = test_public_key("device-b");
    let trusted = Arc::new(Mutex::new(vec![trusted_record_with_public_key(
        "device-a",
        "MacBook",
        trusted_public_key.public_key.as_str(),
        trusted_public_key.fingerprint.as_str(),
    )]));
    let mut offer = TransferOffer::new("transfer-b", "example.txt", Vec::new());
    offer.sender_device_id = Some("device-b".to_string());
    offer.sender_public_key_fingerprint = Some(unknown_public_key.fingerprint);

    assert!(!legacy_plain_offer_matches_trusted_device(&offer, &trusted));
}

#[test]
fn legacy_plain_offer_matches_trusted_device_by_known_device_id() {
    let trusted_public_key = test_public_key("device-a");
    let trusted = Arc::new(Mutex::new(vec![trusted_record_with_public_key(
        "device-a",
        "MacBook",
        trusted_public_key.public_key.as_str(),
        trusted_public_key.fingerprint.as_str(),
    )]));
    let mut offer = TransferOffer::new("transfer-a", "example.txt", Vec::new());
    offer.sender_device_id = Some("device-a".to_string());
    offer.sender_public_key_fingerprint = Some("sha256:rotated".to_string());

    assert!(legacy_plain_offer_matches_trusted_device(&offer, &trusted));
}

#[test]
fn receive_policy_input_rejects_unknown_values() {
    assert_eq!(
        receive_policy_from_input("always_ask").unwrap(),
        ReceivePolicy::AlwaysAsk
    );
    assert_eq!(
        receive_policy_from_input("auto_accept_trusted").unwrap(),
        ReceivePolicy::AutoAcceptTrusted
    );
    assert_eq!(
        receive_policy_from_input("block_all").unwrap(),
        ReceivePolicy::BlockAll
    );
    assert!(receive_policy_from_input("unknown").is_err());
}
