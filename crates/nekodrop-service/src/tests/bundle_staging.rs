//! Bundle staging policy across legacy plain, encrypted and authenticated sessions.

use super::*;

#[test]
fn legacy_plain_receive_keeps_bundle_as_plain_files_only() {
    let dir = unique_temp_dir("service-plain-bundle-not-staged");
    let source_root = create_valid_bundle_source(&dir);
    let receive_dir = dir.join("receive");
    let staging_root = dir.join("staging");
    fs::create_dir_all(&receive_dir).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());

    let receiver = thread::spawn({
        let receive_dir = receive_dir.clone();
        let staging_root = staging_root.clone();
        move || accept_transfer_with_bundle_staging(&listener, &receive_dir, &staging_root)
    });

    send_paths(&endpoint, &[source_root]).unwrap();
    let receive_report = receiver.join().unwrap().unwrap();

    assert_eq!(
        receive_report.security_mode,
        TransferSecurityMode::LegacyPlain
    );
    assert_eq!(receive_report.bundle, None);
    assert!(receive_dir.join("bundle").join("bundle.json").is_file());
    assert!(!staging_root.join("bundle_1234567890").exists());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn encrypted_control_plain_fallback_keeps_bundle_as_plain_files_only() {
    let dir = unique_temp_dir("service-encrypted-control-plain-bundle-not-staged");
    let source_root = create_valid_bundle_source(&dir);
    let receive_dir = dir.join("receive");
    let staging_root = dir.join("staging");
    fs::create_dir_all(&receive_dir).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let receiver_identity = test_identity("neko-device-receiver", "Receiver Windows");

    let receiver = thread::spawn({
        let receive_dir = receive_dir.clone();
        let staging_root = staging_root.clone();
        let receiver_identity = receiver_identity.clone();
        move || {
            let (mut stream, _) = listener.accept().unwrap();
            accept_incoming_stream_with_encrypted_control_bundle_staging_and_cancel(
                &mut stream,
                &receive_dir,
                &staging_root,
                &receiver_identity,
                |_| true,
                |_| panic!("pairing should not be handled on transfer path"),
                |_| {},
                || false,
            )
        }
    });

    send_paths(&endpoint, &[source_root]).unwrap();
    let receive_report = match receiver.join().unwrap().unwrap() {
        IncomingSessionReport::Transfer(report) => report,
        IncomingSessionReport::Pairing(_) => panic!("expected transfer report"),
    };

    assert_eq!(
        receive_report.security_mode,
        TransferSecurityMode::LegacyPlain
    );
    assert_eq!(receive_report.bundle, None);
    assert!(receive_dir.join("bundle").join("bundle.json").is_file());
    assert!(!staging_root.join("bundle_1234567890").exists());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn encrypted_session_without_authenticated_identity_keeps_sensitive_bundle_as_plain_files_only() {
    let dir = unique_temp_dir("service-encrypted-sensitive-bundle-not-staged");
    let source_root = create_valid_bundle_source(&dir);
    let receive_dir = dir.join("receive");
    let staging_root = dir.join("staging");
    fs::create_dir_all(&receive_dir).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender = test_identity("neko-device-sender", "Sender Mac");
    let receiver_identity = test_identity("neko-device-receiver", "Receiver Windows");

    let receiver = thread::spawn({
        let receive_dir = receive_dir.clone();
        let staging_root = staging_root.clone();
        let receiver_identity = receiver_identity.clone();
        move || {
            let (mut stream, _) = listener.accept().unwrap();
            accept_incoming_stream_with_encrypted_control_bundle_staging_and_cancel(
                &mut stream,
                &receive_dir,
                &staging_root,
                &receiver_identity,
                |_| true,
                |_| panic!("pairing should not be handled on encrypted transfer path"),
                |_| {},
                || false,
            )
        }
    });

    let plan = create_transfer_plan(&[source_root]).unwrap();
    send_plan_with_encrypted_control_and_cancel(&endpoint, plan, &sender, |_| {}, || false)
        .unwrap();
    let receive_report = match receiver.join().unwrap().unwrap() {
        IncomingSessionReport::Transfer(report) => report,
        IncomingSessionReport::Pairing(_) => panic!("expected transfer report"),
    };

    assert_eq!(
        receive_report.security_mode,
        TransferSecurityMode::EncryptedSession
    );
    assert_eq!(receive_report.bundle, None);
    assert!(receive_dir.join("bundle").join("bundle.json").is_file());
    assert!(!staging_root.join("bundle_1234567890").exists());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bundle_staging_policy_requires_authenticated_session_for_sensitive_types() {
    for bundle_type in [
        BundleType::Skill,
        BundleType::Session,
        BundleType::Workspace,
        BundleType::AgentProfile,
    ] {
        assert!(!can_stage_received_bundle_for_import(
            bundle_type,
            TransferSecurityMode::LegacyPlain
        ));
        assert_eq!(
            received_bundle_staging_block_reason(bundle_type, TransferSecurityMode::LegacyPlain)
                .map(ReceivedBundleStagingBlockReason::as_str),
            Some("legacy_plain")
        );
        assert!(!can_stage_received_bundle_for_import(
            bundle_type,
            TransferSecurityMode::EncryptedSession
        ));
        assert_eq!(
            received_bundle_staging_block_reason(
                bundle_type,
                TransferSecurityMode::EncryptedSession
            )
            .map(ReceivedBundleStagingBlockReason::as_str),
            Some("sensitive_bundle_requires_authenticated_session")
        );
        assert!(can_stage_received_bundle_for_import(
            bundle_type,
            TransferSecurityMode::AuthenticatedEncryptedSession
        ));
        assert_eq!(
            received_bundle_staging_block_reason(
                bundle_type,
                TransferSecurityMode::AuthenticatedEncryptedSession
            ),
            None
        );
    }

    assert!(!can_stage_received_bundle_for_import(
        BundleType::ConfigSnapshot,
        TransferSecurityMode::LegacyPlain
    ));
    assert_eq!(
        received_bundle_staging_block_reason(
            BundleType::ConfigSnapshot,
            TransferSecurityMode::LegacyPlain
        )
        .map(ReceivedBundleStagingBlockReason::as_str),
        Some("legacy_plain")
    );
    assert!(can_stage_received_bundle_for_import(
        BundleType::ConfigSnapshot,
        TransferSecurityMode::EncryptedSession
    ));
    assert_eq!(
        received_bundle_staging_block_reason(
            BundleType::ConfigSnapshot,
            TransferSecurityMode::EncryptedSession
        ),
        None
    );
    assert!(can_stage_received_bundle_for_import(
        BundleType::ConfigSnapshot,
        TransferSecurityMode::AuthenticatedEncryptedSession
    ));
    assert_eq!(
        received_bundle_staging_block_reason(
            BundleType::ConfigSnapshot,
            TransferSecurityMode::AuthenticatedEncryptedSession
        ),
        None
    );
}

#[test]
fn authenticated_session_receive_stages_bundle_for_import() {
    let dir = unique_temp_dir("service-authenticated-bundle-staging");
    let source_root = create_valid_bundle_source(&dir);
    let receive_dir = dir.join("receive");
    let staging_root = dir.join("staging");
    fs::create_dir_all(&receive_dir).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender_key = DeviceIdentitySigningKey::from_seed([12_u8; 32]);
    let receiver_key = DeviceIdentitySigningKey::from_seed([13_u8; 32]);
    let sender = test_identity_with_signing_key("neko-device-sender", "Sender Mac", &sender_key);
    let receiver_identity =
        test_identity_with_signing_key("neko-device-receiver", "Receiver Windows", &receiver_key);

    let receiver = thread::spawn({
        let receive_dir = receive_dir.clone();
        let staging_root = staging_root.clone();
        let receiver_identity = receiver_identity.clone();
        let receiver_key = receiver_key.clone();
        move || {
            let (mut stream, _) = listener.accept().unwrap();
            accept_incoming_stream_with_authenticated_control_bundle_staging_and_cancel(
                &mut stream,
                &receive_dir,
                &staging_root,
                &receiver_identity,
                |binding| {
                    nekolink_protocol::SignedSessionIdentityBinding::sign(binding, &receiver_key)
                        .map_err(protocol_error_to_service)
                },
                |_| true,
                |_| panic!("pairing should not be handled on authenticated transfer path"),
                |_| {},
                || false,
            )
        }
    });

    let plan = create_transfer_plan(&[source_root]).unwrap();
    send_plan_with_authenticated_session_and_cancel(
        &endpoint,
        plan,
        &sender,
        |binding| {
            nekolink_protocol::SignedSessionIdentityBinding::sign(binding, &sender_key)
                .map_err(protocol_error_to_service)
        },
        |_| {},
        || false,
    )
    .unwrap();
    let receive_report = match receiver.join().unwrap().unwrap() {
        IncomingSessionReport::Transfer(report) => report,
        IncomingSessionReport::Pairing(_) => panic!("expected transfer report"),
    };
    let bundle = receive_report.bundle.expect("bundle should be staged");

    assert_eq!(
        receive_report.security_mode,
        TransferSecurityMode::AuthenticatedEncryptedSession
    );
    assert_eq!(bundle.bundle_id, "bundle_1234567890");
    assert_eq!(bundle.bundle_type, BundleType::Skill);
    assert_eq!(bundle.display_name, "voice_transcribe");
    assert_eq!(bundle.source_app, "OpenNeko");
    assert_eq!(bundle.file_count, 2);
    assert_eq!(bundle.total_bytes, 28);
    assert_eq!(bundle.staging_path, staging_root.join("bundle_1234567890"));
    assert!(bundle.import_allowed);
    assert!(bundle.staging_path.join("bundle.json").is_file());

    fs::remove_dir_all(dir).unwrap();
}
