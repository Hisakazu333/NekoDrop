//! Encrypted session transfers and encrypted-control receive entry compatibility.

use super::*;

#[test]
fn encrypted_session_transfer_sends_control_and_file_payload_through_session() {
    let dir = unique_temp_dir("service-encrypted-session-loopback");
    let source_root = dir.join("source").join("drop");
    let receive_dir = dir.join("receive");
    fs::create_dir_all(&source_root).unwrap();
    fs::create_dir_all(&receive_dir).unwrap();
    fs::write(source_root.join("sample.txt"), b"encrypted file payload").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender = test_identity("neko-device-sender", "Sender Mac");
    let receiver_identity = test_identity("neko-device-receiver", "Receiver Windows");

    let receiver = thread::spawn({
        let receive_dir = receive_dir.clone();
        let receiver_identity = receiver_identity.clone();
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

    let plan = create_transfer_plan(&[source_root]).unwrap();
    let send_report =
        send_plan_with_encrypted_control_and_cancel(&endpoint, plan, &sender, |_| {}, || false)
            .unwrap();
    let receive_report = match receiver.join().unwrap().unwrap() {
        IncomingSessionReport::Transfer(report) => report,
        IncomingSessionReport::Pairing(_) => panic!("expected transfer report"),
    };

    assert_eq!(send_report.sent_files.len(), 1);
    assert_eq!(
        receive_report.security_mode,
        TransferSecurityMode::EncryptedSession
    );
    assert_eq!(receive_report.files.len(), 1);
    assert_eq!(
        fs::read_to_string(receive_dir.join("drop/sample.txt")).unwrap(),
        "encrypted file payload"
    );
    assert_eq!(
        receive_report.sender_device_id.as_deref(),
        Some("neko-device-sender")
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn encrypted_session_transfer_does_not_write_plain_file_payload_on_wire() {
    let dir = unique_temp_dir("service-encrypted-session-wire");
    let source_root = dir.join("source").join("drop");
    fs::create_dir_all(&source_root).unwrap();
    fs::write(source_root.join("sample.txt"), b"secret-payload-marker").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender = test_identity("neko-device-sender", "Sender Mac");
    let receiver_identity = test_identity("neko-device-receiver", "Receiver Windows");

    let receiver = thread::spawn({
        let receiver_identity = receiver_identity.clone();
        move || {
            let (mut stream, _) = listener.accept().unwrap();
            let frame = read_incoming_control_frame(&mut stream).unwrap();
            let IncomingControlFrame::SessionHello(hello) = frame else {
                panic!("expected encrypted session hello");
            };
            let mut session = accept_responder_session(&mut stream, &receiver_identity, hello)
                .expect("session should be established");
            let offer = session.read_transfer_offer(&mut stream).unwrap();
            let message_id = session.next_message_id("decision");
            let header = session.next_send_control_header().unwrap();
            write_session_transfer_decision(
                &mut stream,
                session.session_id.clone(),
                message_id,
                &session.keys,
                header,
                &TransferDecision::accept(),
            )
            .unwrap();
            stream
                .set_read_timeout(Some(Duration::from_millis(250)))
                .unwrap();
            let mut raw_payload = Vec::new();
            let _ = stream.read_to_end(&mut raw_payload);
            assert_eq!(offer.file_count, 1);
            raw_payload
        }
    });

    let plan = create_transfer_plan(&[source_root]).unwrap();
    let send_result =
        send_plan_with_encrypted_control_and_cancel(&endpoint, plan, &sender, |_| {}, || false);
    let raw_payload = receiver.join().unwrap();

    assert!(send_result.is_err());
    assert!(!raw_payload.is_empty());
    assert!(!String::from_utf8_lossy(&raw_payload).contains("secret-payload-marker"));

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn encrypted_session_transfer_resumes_from_existing_partial_file() {
    let dir = unique_temp_dir("service-encrypted-session-resume");
    let source_root = dir.join("source").join("drop");
    let receive_dir = dir.join("receive");
    fs::create_dir_all(&source_root).unwrap();
    fs::create_dir_all(receive_dir.join("drop")).unwrap();
    fs::write(source_root.join("sample.txt"), b"hello encrypted resume").unwrap();
    fs::write(
        receive_dir.join("drop/sample.txt.nekodrop-part"),
        b"hello encrypted ",
    )
    .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender = test_identity("neko-device-sender", "Sender Mac");
    let receiver_identity = test_identity("neko-device-receiver", "Receiver Windows");

    let receiver = thread::spawn({
        let receive_dir = receive_dir.clone();
        let receiver_identity = receiver_identity.clone();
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

    let plan = create_transfer_plan(&[source_root]).unwrap();
    let send_report =
        send_plan_with_encrypted_control_and_cancel(&endpoint, plan, &sender, |_| {}, || false)
            .unwrap();
    let receive_report = match receiver.join().unwrap().unwrap() {
        IncomingSessionReport::Transfer(report) => report,
        IncomingSessionReport::Pairing(_) => panic!("expected transfer report"),
    };

    assert_eq!(send_report.sent_files.len(), 1);
    assert_eq!(send_report.sent_files[0].bytes_sent, 6);
    assert_eq!(receive_report.files.len(), 1);
    assert_eq!(
        fs::read_to_string(receive_dir.join("drop/sample.txt")).unwrap(),
        "hello encrypted resume"
    );
    assert!(!receive_dir.join("drop/sample.txt.nekodrop-part").exists());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn encrypted_control_receiver_declines_before_files_are_sent() {
    let dir = unique_temp_dir("service-encrypted-control-decline");
    let source_root = dir.join("source").join("drop");
    let receive_dir = dir.join("receive");
    fs::create_dir_all(&source_root).unwrap();
    fs::create_dir_all(&receive_dir).unwrap();
    fs::write(source_root.join("sample.txt"), b"declined").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender = test_identity("neko-device-sender", "Sender Mac");
    let receiver_identity = test_identity("neko-device-receiver", "Receiver Windows");

    let receiver = thread::spawn({
        let receive_dir = receive_dir.clone();
        move || {
            let (mut stream, _) = listener.accept().unwrap();
            accept_incoming_stream_with_encrypted_control_and_cancel(
                &mut stream,
                &receive_dir,
                &receiver_identity,
                |_| false,
                |_| panic!("pairing should not be handled on encrypted transfer path"),
                |_| {},
                || false,
            )
        }
    });

    let plan = create_transfer_plan(&[source_root]).unwrap();
    let send_result =
        send_plan_with_encrypted_control_and_cancel(&endpoint, plan, &sender, |_| {}, || false);
    let receive_result = receiver.join().unwrap();

    assert!(send_result.is_err());
    assert!(receive_result.is_err());
    assert!(!receive_dir.join("drop/sample.txt").exists());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn encrypted_control_receive_entry_accepts_plaintext_offer_for_compatibility() {
    let dir = unique_temp_dir("service-encrypted-control-plaintext-compat");
    let source_root = dir.join("source").join("drop");
    let receive_dir = dir.join("receive");
    fs::create_dir_all(&source_root).unwrap();
    fs::create_dir_all(&receive_dir).unwrap();
    fs::write(source_root.join("sample.txt"), b"plaintext compat").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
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
                |_| panic!("pairing should not be handled on transfer path"),
                |_| {},
                || false,
            )
        }
    });

    let send_report = send_paths(&endpoint, &[source_root]).unwrap();
    let receive_report = match receiver.join().unwrap().unwrap() {
        IncomingSessionReport::Transfer(report) => report,
        IncomingSessionReport::Pairing(_) => panic!("expected transfer report"),
    };

    assert_eq!(send_report.sent_files.len(), 1);
    assert_eq!(
        fs::read_to_string(receive_dir.join("drop/sample.txt")).unwrap(),
        "plaintext compat"
    );
    assert_eq!(receive_report.files.len(), 1);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn plaintext_receive_entry_rejects_session_hello_first_frame() {
    let dir = unique_temp_dir("service-plaintext-rejects-session");
    let receive_dir = dir.join("receive");
    fs::create_dir_all(&receive_dir).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = Endpoint::tcp("127.0.0.1", listener.local_addr().unwrap().port());
    let sender = test_identity("neko-device-sender", "Sender Mac");

    let receiver = thread::spawn({
        let receive_dir = receive_dir.clone();
        move || accept_transfer_with_decision(&listener, &receive_dir, |_| true, |_| {})
    });

    let mut stream = connect_endpoint(&endpoint).unwrap();
    let key_pair = SessionEphemeralKeyPair::from_secret([7_u8; 32]).unwrap();
    let hello =
        SessionHelloPayload::default_crypto("session-rejected", sender, key_pair.public_key);
    write_session_hello(&mut stream, &hello).unwrap();
    drop(stream);
    let receive_result = receiver.join().unwrap();

    assert!(receive_result.is_err());
    assert!(receive_result
        .unwrap_err()
        .to_string()
        .contains("session hello"));

    fs::remove_dir_all(dir).unwrap();
}
