//! Send retry, transfer DTO, timestamp and progress tests.

use super::*;

#[test]
fn history_retry_reuses_existing_transfer_id() {
    assert_eq!(
        history_transfer_id(42, Some("send-original")),
        "send-original"
    );
    assert_eq!(history_transfer_id(42, None), "send-42");
}

#[test]
fn send_auto_retry_retries_once_for_transient_network_error() {
    let mut attempts = 0;
    let mut retry_events = Vec::new();

    let result = send_with_auto_retry(
        || {
            attempts += 1;
            if attempts == 1 {
                Err(NekoDropError::Network(
                    "failed to connect to 192.168.1.20:45821: Connection refused".to_string(),
                ))
            } else {
                Ok("sent")
            }
        },
        |retry_number, retry_limit, error| {
            retry_events.push((retry_number, retry_limit, error.to_string()));
        },
    );

    assert_eq!(result.unwrap(), "sent");
    assert_eq!(attempts, 2);
    assert_eq!(retry_events.len(), 1);
    assert_eq!(retry_events[0].0, 1);
    assert_eq!(retry_events[0].1, 1);
    assert!(retry_events[0].2.contains("Connection refused"));
}

#[test]
fn send_auto_retry_does_not_retry_terminal_failures() {
    let terminal_errors = [
        NekoDropError::TransferCancelled,
        NekoDropError::TransferDeclined("no reason provided".to_string()),
        NekoDropError::Storage("incoming file does not match accepted offer".to_string()),
    ];
    for error in terminal_errors {
        let mut attempts = 0;

        let result = send_with_auto_retry(
            || {
                attempts += 1;
                Err::<(), _>(error.clone())
            },
            |_, _, _| panic!("terminal send failures must not be retried"),
        );

        assert_eq!(result.unwrap_err(), error);
        assert_eq!(attempts, 1);
    }
}

#[test]
fn send_auto_retry_stops_after_retry_limit() {
    let mut attempts = 0;

    let result = send_with_auto_retry(
        || {
            attempts += 1;
            Err::<(), _>(NekoDropError::Network(
                "connection reset by peer".to_string(),
            ))
        },
        |_, _, _| {},
    );

    assert_eq!(
        result.unwrap_err(),
        NekoDropError::Network("connection reset by peer".to_string())
    );
    assert_eq!(attempts, 2);
}

#[test]
fn current_utc_timestamp_uses_utc_iso_8601_shape() {
    let timestamp = current_utc_timestamp();

    assert!(timestamp.contains('T'));
    assert!(timestamp.ends_with('Z'));
}

#[test]
fn pending_receive_offer_dto_includes_resume_summary() {
    let offer = PendingReceiveOffer {
        transfer_id: "transfer-a".to_string(),
        root_name: "drop".to_string(),
        file_count: 2,
        total_bytes: 4096,
        sender_device_id: None,
        sender_device_name: None,
        sender_public_key_fingerprint: None,
        files: Vec::new(),
        resume_summary: Some(PendingReceiveResumeSummary {
            resumable_file_count: 2,
            completed_file_count: 1,
            partial_file_count: 1,
            received_bytes: 1536,
        }),
        decision: Arc::new((Mutex::new(None), Condvar::new())),
    };

    let dto = pending_offer_to_dto(&offer);

    let summary = dto
        .resume_summary
        .expect("resume summary should be present");
    assert_eq!(summary.resumable_file_count, 2);
    assert_eq!(summary.completed_file_count, 1);
    assert_eq!(summary.partial_file_count, 1);
    assert_eq!(summary.received_bytes, 1536);
}

#[test]
fn pending_receive_offer_dto_limits_file_preview_for_large_folders() {
    let offer = PendingReceiveOffer {
        transfer_id: "transfer-a".to_string(),
        root_name: "drop".to_string(),
        file_count: 100,
        total_bytes: 4096,
        sender_device_id: None,
        sender_device_name: None,
        sender_public_key_fingerprint: None,
        files: (0..100)
            .map(|index| PendingReceiveFile {
                manifest_path: format!("drop/file-{index:03}.txt"),
                size: 1,
                sha256: "a".repeat(64),
            })
            .collect(),
        resume_summary: None,
        decision: Arc::new((Mutex::new(None), Condvar::new())),
    };

    let dto = pending_offer_to_dto(&offer);

    assert_eq!(dto.file_count, 100);
    assert_eq!(dto.preview_file_count, RECEIVE_FILE_PREVIEW_LIMIT);
    assert_eq!(dto.files.len(), RECEIVE_FILE_PREVIEW_LIMIT);
    assert_eq!(dto.files[0].manifest_path, "drop/file-000.txt");
}

#[test]
fn transfer_history_dto_exposes_optional_security_mode() {
    let mut record = new_transfer_history_record(
        "receive-a".to_string(),
        "receive",
        "completed",
        "drop",
        1,
        10,
        10,
        20,
    );
    record.security_mode = Some("authenticated_encrypted_session".to_string());

    let dto = transfer_to_dto(&record);

    assert_eq!(
        dto.security_mode.as_deref(),
        Some("authenticated_encrypted_session")
    );
}

#[test]
fn current_transfer_progress_uses_last_status_bytes() {
    let status = Arc::new(Mutex::new(Some(TransferStatusState {
        direction: "send".to_string(),
        phase: "sending".to_string(),
        root_name: Some("drop".to_string()),
        file_count: 2,
        file_index: 1,
        current_file: Some("drop/a.txt".to_string()),
        bytes_transferred: 42,
        total_bytes: 100,
        message: "发送中".to_string(),
        updated_at_ms: 1,
    })));

    let (file_index, current_file, bytes_transferred, total_bytes) =
        current_transfer_progress(&status);

    assert_eq!(file_index, 1);
    assert_eq!(current_file.as_deref(), Some("drop/a.txt"));
    assert_eq!(bytes_transferred, 42);
    assert_eq!(total_bytes, 100);
}
