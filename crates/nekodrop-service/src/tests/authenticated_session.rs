//! Authenticated session identity verification, peer policy and sender identity checks.

use super::*;

#[test]
fn authenticated_session_rejects_initiator_signature_for_wrong_identity() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender_key = DeviceIdentitySigningKey::from_seed([7_u8; 32]);
    let receiver_key = DeviceIdentitySigningKey::from_seed([8_u8; 32]);
    let wrong_sender_key = DeviceIdentitySigningKey::from_seed([9_u8; 32]);
    let sender = test_identity_with_signing_key("neko-device-sender", "Sender Mac", &sender_key);
    let receiver_identity =
        test_identity_with_signing_key("neko-device-receiver", "Receiver Windows", &receiver_key);

    let receiver = thread::spawn({
        let receiver_identity = receiver_identity.clone();
        let receiver_key = receiver_key.clone();
        move || {
            let (mut stream, _) = listener.accept().unwrap();
            let frame = read_incoming_control_frame(&mut stream).unwrap();
            let IncomingControlFrame::SessionHello(hello) = frame else {
                panic!("expected encrypted session hello");
            };
            accept_authenticated_responder_session_with_peer_verifier(
                &mut stream,
                &receiver_identity,
                hello,
                |binding| {
                    nekolink_protocol::SignedSessionIdentityBinding::sign(binding, &receiver_key)
                        .map_err(protocol_error_to_service)
                },
                |_, _| Ok(()),
            )
        }
    });

    let sender_result = {
        let mut stream = connect_endpoint(&endpoint).unwrap();
        start_authenticated_initiator_session_with_peer_verifier(
            &mut stream,
            &sender,
            "transfer-auth-fail",
            |binding| {
                nekolink_protocol::SignedSessionIdentityBinding::sign(binding, &wrong_sender_key)
                    .map_err(protocol_error_to_service)
            },
            |_, _| Ok(()),
        )
    };
    let receiver_result = receiver.join().unwrap();

    assert!(sender_result.is_err());
    assert!(receiver_result.is_err());
    assert!(receiver_result
        .unwrap_err()
        .to_string()
        .contains("public key mismatch"));
}

#[test]
fn authenticated_responder_session_applies_peer_policy_after_signature_verification() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender_key = DeviceIdentitySigningKey::from_seed([21_u8; 32]);
    let receiver_key = DeviceIdentitySigningKey::from_seed([22_u8; 32]);
    let sender = test_identity_with_signing_key("neko-device-sender", "Sender Mac", &sender_key);
    let receiver_identity =
        test_identity_with_signing_key("neko-device-receiver", "Receiver Windows", &receiver_key);

    let receiver = thread::spawn({
        let receiver_identity = receiver_identity.clone();
        let receiver_key = receiver_key.clone();
        move || {
            let (mut stream, _) = listener.accept().unwrap();
            let frame = read_incoming_control_frame(&mut stream).unwrap();
            let IncomingControlFrame::SessionHello(hello) = frame else {
                panic!("expected encrypted session hello");
            };
            accept_authenticated_responder_session_with_peer_verifier(
                &mut stream,
                &receiver_identity,
                hello,
                |binding| {
                    nekolink_protocol::SignedSessionIdentityBinding::sign(binding, &receiver_key)
                        .map_err(protocol_error_to_service)
                },
                |_identity, _signed_binding| {
                    Err(NekoDropError::Network("peer key is not trusted".into()))
                },
            )
        }
    });

    let sender_result = {
        let mut stream = connect_endpoint(&endpoint).unwrap();
        start_authenticated_initiator_session_with_peer_verifier(
            &mut stream,
            &sender,
            "transfer-peer-policy-fail",
            |binding| {
                nekolink_protocol::SignedSessionIdentityBinding::sign(binding, &sender_key)
                    .map_err(protocol_error_to_service)
            },
            |_, _| Ok(()),
        )
    };
    let receiver_result = receiver.join().unwrap();

    assert!(sender_result.is_err());
    assert!(receiver_result.is_err());
    assert!(receiver_result
        .unwrap_err()
        .to_string()
        .contains("peer key is not trusted"));
}

#[test]
fn authenticated_responder_session_peer_policy_can_check_signed_public_key() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender_key = DeviceIdentitySigningKey::from_seed([23_u8; 32]);
    let receiver_key = DeviceIdentitySigningKey::from_seed([24_u8; 32]);
    let sender = test_identity_with_signing_key("neko-device-sender", "Sender Mac", &sender_key);
    let receiver_identity =
        test_identity_with_signing_key("neko-device-receiver", "Receiver Windows", &receiver_key);
    let sender_public_key = sender_key.public_key().public_key;

    let receiver = thread::spawn({
        let receiver_identity = receiver_identity.clone();
        let receiver_key = receiver_key.clone();
        let expected_public_key = sender_public_key.clone();
        move || {
            let (mut stream, _) = listener.accept().unwrap();
            let frame = read_incoming_control_frame(&mut stream).unwrap();
            let IncomingControlFrame::SessionHello(hello) = frame else {
                panic!("expected encrypted session hello");
            };
            accept_authenticated_responder_session_with_peer_verifier(
                &mut stream,
                &receiver_identity,
                hello,
                |binding| {
                    nekolink_protocol::SignedSessionIdentityBinding::sign(binding, &receiver_key)
                        .map_err(protocol_error_to_service)
                },
                |_identity, signed_binding| {
                    if signed_binding.public_key == expected_public_key {
                        Ok(())
                    } else {
                        Err(NekoDropError::Network(
                            "peer public key does not match trusted record".into(),
                        ))
                    }
                },
            )
        }
    });

    let sender_result = {
        let mut stream = connect_endpoint(&endpoint).unwrap();
        start_authenticated_initiator_session_with_peer_verifier(
            &mut stream,
            &sender,
            "transfer-peer-public-key-policy",
            |binding| {
                nekolink_protocol::SignedSessionIdentityBinding::sign(binding, &sender_key)
                    .map_err(protocol_error_to_service)
            },
            |_, _| Ok(()),
        )
    };
    let receiver_result = receiver.join().unwrap();

    assert!(sender_result.is_ok());
    assert!(receiver_result.is_ok());
}

#[test]
fn authenticated_session_transfer_exchanges_signed_identities_before_files() {
    let dir = unique_temp_dir("service-authenticated-session-loopback");
    let source_root = dir.join("source").join("drop");
    let receive_dir = dir.join("receive");
    let staging_root = dir.join("staging");
    fs::create_dir_all(&source_root).unwrap();
    fs::create_dir_all(&receive_dir).unwrap();
    fs::write(
        source_root.join("sample.txt"),
        b"authenticated file payload",
    )
    .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender_key = DeviceIdentitySigningKey::from_seed([10_u8; 32]);
    let receiver_key = DeviceIdentitySigningKey::from_seed([11_u8; 32]);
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
    let send_report = send_plan_with_authenticated_session_and_cancel(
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

    assert_eq!(send_report.sent_files.len(), 1);
    assert_eq!(
        receive_report.security_mode,
        TransferSecurityMode::AuthenticatedEncryptedSession
    );
    assert_eq!(receive_report.files.len(), 1);
    assert_eq!(
        fs::read_to_string(receive_dir.join("drop/sample.txt")).unwrap(),
        "authenticated file payload"
    );
    assert_eq!(
        receive_report.sender_device_id.as_deref(),
        Some("neko-device-sender")
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn encrypted_control_receiver_rejects_offer_sender_that_differs_from_session_initiator() {
    let dir = unique_temp_dir("service-encrypted-control-sender-mismatch");
    let receive_dir = dir.join("receive");
    fs::create_dir_all(&receive_dir).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender = test_identity("neko-device-sender", "Sender Mac");
    let impersonated = test_identity("neko-device-other", "Other Mac");
    let receiver_identity = test_identity("neko-device-receiver", "Receiver Windows");

    let receiver = thread::spawn({
        let receive_dir = receive_dir.clone();
        move || {
            let (mut stream, _) = listener.accept().unwrap();
            accept_incoming_stream_with_encrypted_control_and_cancel(
                &mut stream,
                &receive_dir,
                &receiver_identity,
                |_| true,
                |_| panic!("pairing should not be handled on encrypted transfer path"),
                |_| {},
                || false,
            )
        }
    });

    let mut stream = connect_endpoint(&endpoint).unwrap();
    let mut session = start_initiator_session(&mut stream, &sender, "transfer-mismatch")
        .expect("session should be established");
    let offer = TransferOffer::new(
        "transfer-mismatch",
        "drop",
        vec![TransferOfferFile {
            manifest_path: "drop/sample.txt".to_string(),
            size: 4,
            sha256: "abc123".to_string(),
        }],
    )
    .with_sender_identity(&impersonated);
    let message_id = session.next_message_id("offer");
    let header = session.next_send_control_header().unwrap();
    write_session_transfer_offer(
        &mut stream,
        session.session_id.clone(),
        message_id,
        &session.keys,
        header,
        &offer,
    )
    .unwrap();
    drop(stream);
    let receive_result = receiver.join().unwrap();

    assert!(receive_result.is_err());
    assert!(receive_result
        .unwrap_err()
        .to_string()
        .contains("offer sender identity does not match encrypted session"));

    fs::remove_dir_all(dir).unwrap();
}
