//! 回环端到端：真实 TCP + 认证会话，验证被控端开关与授权边界（#296）。

use super::*;
use std::fs;
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use nekolink_protocol::MessageKind;

use crate::remote_access::runtime::{SHARED_ROOT_MISSING_MESSAGE, TERMINAL_DISABLED_MESSAGE};
use crate::remote_access::{AuthenticatedSession, RemoteAccessRequest, RemoteAccessResponse};

static NEXT_TEST_DIRECTORY: AtomicU64 = AtomicU64::new(1);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new(label: &str) -> Self {
        let sequence = NEXT_TEST_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "nekodrop-remote-host-{label}-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn loopback_host() -> RemoteAccessHost {
    RemoteAccessHost::new(SocketAddr::from(([127, 0, 0, 1], 0)))
}

fn trusted_record(identity: &LocalDeviceIdentity) -> TrustedDeviceRecord {
    let public = identity.public_identity();
    TrustedDeviceRecord {
        schema_version: 1,
        device_id: public.device_id,
        device_name: public.device_name,
        alias: None,
        platform: "macos".to_string(),
        host: "127.0.0.1".to_string(),
        port: 45821,
        public_key: identity.public_key().unwrap(),
        public_key_fingerprint: public.public_key_fingerprint,
        pairing_code: "000000".to_string(),
        paired_at_ms: 0,
        last_seen_at_ms: 0,
    }
}

fn shared_config(root: &TestDirectory, terminal: bool) -> RemoteAccessHostConfig {
    RemoteAccessHostConfig {
        enabled: true,
        shared_root: Some(root.0.display().to_string()),
        terminal_enabled: terminal,
    }
}

fn send(
    addr: SocketAddr,
    controller: &LocalDeviceIdentity,
    request: RemoteAccessRequest,
) -> Result<RemoteAccessResponse, String> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(2))
        .map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| error.to_string())?;
    let signer = controller.clone();
    let mut session = AuthenticatedSession::connect_initiator(
        &mut stream,
        &controller.public_identity(),
        move |binding| signer.sign_session_identity_binding(binding),
        |_, _| Ok(()),
    )?;
    session.write_payload(&mut stream, MessageKind::AgentCommand, &request)?;
    session.read_payload_once(&mut stream, MessageKind::AgentResult)
}

fn error_message(response: RemoteAccessResponse) -> String {
    match response {
        RemoteAccessResponse::Error { message } => message,
        other => panic!("expected error response, got {other:?}"),
    }
}

#[test]
fn disabled_host_does_not_listen() {
    let host = loopback_host();
    let identity = LocalDeviceIdentity::generate_for_tests();
    let trusted = Arc::new(Mutex::new(Vec::new()));

    let status = host.apply(&RemoteAccessHostConfig::default(), &identity, &trusted);

    assert!(!status.enabled);
    assert!(!status.listening);
    assert!(host.listening_addr().is_none());
}

#[test]
fn paired_controller_only_reaches_the_shared_folder_and_no_terminal() {
    let shared = TestDirectory::new("shared");
    fs::write(shared.0.join("notes.txt"), "hello").unwrap();
    let host_identity = LocalDeviceIdentity::generate_for_tests();
    let controller = LocalDeviceIdentity::generate_for_tests();
    let trusted = Arc::new(Mutex::new(vec![trusted_record(&controller)]));
    let host = loopback_host();

    let status = host.apply(
        &RemoteAccessHostConfig {
            enabled: true,
            ..RemoteAccessHostConfig::default()
        },
        &host_identity,
        &trusted,
    );
    assert!(status.listening);
    let addr = host.listening_addr().unwrap();
    let response = send(addr, &controller, RemoteAccessRequest::GetWorkspace).unwrap();
    assert_eq!(error_message(response), SHARED_ROOT_MISSING_MESSAGE);

    host.apply(&shared_config(&shared, false), &host_identity, &trusted);
    assert_eq!(host.listening_addr(), Some(addr));
    match send(addr, &controller, RemoteAccessRequest::GetWorkspace).unwrap() {
        RemoteAccessResponse::WorkspaceOpened { current_path, .. } => {
            assert_eq!(current_path, ".")
        }
        other => panic!("expected workspace, got {other:?}"),
    }
    let listing = send(
        addr,
        &controller,
        RemoteAccessRequest::ListDirectory {
            path: ".".to_string(),
        },
    )
    .unwrap();
    assert!(matches!(
        listing,
        RemoteAccessResponse::Directory { ref entries, .. } if entries.len() == 1
    ));
    let outside = send(
        addr,
        &controller,
        RemoteAccessRequest::ListDirectory {
            path: "..".to_string(),
        },
    )
    .unwrap();
    assert!(matches!(outside, RemoteAccessResponse::Error { .. }));
    let terminal = send(
        addr,
        &controller,
        RemoteAccessRequest::StartTerminal {
            session_id: String::new(),
            cwd: ".".to_string(),
        },
    )
    .unwrap();
    assert_eq!(error_message(terminal), TERMINAL_DISABLED_MESSAGE);

    host.apply(&RemoteAccessHostConfig::default(), &host_identity, &trusted);
}

#[test]
fn unpaired_device_is_rejected_during_handshake() {
    let shared = TestDirectory::new("unpaired");
    let host_identity = LocalDeviceIdentity::generate_for_tests();
    let paired = LocalDeviceIdentity::generate_for_tests();
    let stranger = LocalDeviceIdentity::generate_for_tests();
    let trusted = Arc::new(Mutex::new(vec![trusted_record(&paired)]));
    let host = loopback_host();
    host.apply(&shared_config(&shared, true), &host_identity, &trusted);
    let addr = host.listening_addr().unwrap();

    assert!(send(addr, &stranger, RemoteAccessRequest::GetWorkspace).is_err());

    host.apply(&RemoteAccessHostConfig::default(), &host_identity, &trusted);
}

#[test]
fn turning_remote_access_off_closes_the_port() {
    let shared = TestDirectory::new("off");
    let host_identity = LocalDeviceIdentity::generate_for_tests();
    let controller = LocalDeviceIdentity::generate_for_tests();
    let trusted = Arc::new(Mutex::new(vec![trusted_record(&controller)]));
    let host = loopback_host();
    host.apply(&shared_config(&shared, false), &host_identity, &trusted);
    let addr = host.listening_addr().unwrap();
    assert!(send(addr, &controller, RemoteAccessRequest::GetWorkspace).is_ok());

    let status = host.apply(
        &RemoteAccessHostConfig {
            enabled: false,
            ..shared_config(&shared, false)
        },
        &host_identity,
        &trusted,
    );

    assert!(!status.listening);
    assert!(host.listening_addr().is_none());
    assert!(TcpStream::connect_timeout(&addr, Duration::from_millis(500)).is_err());
}
