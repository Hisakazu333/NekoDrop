use super::*;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEST_DIRECTORY: AtomicU64 = AtomicU64::new(1);
const PEER: &str = "peer-device";

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new(label: &str) -> Self {
        let sequence = NEXT_TEST_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "nekodrop-remote-runtime-{label}-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> String {
        self.0.display().to_string()
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn config(enabled: bool, shared_root: Option<String>, terminal: bool) -> RemoteAccessHostConfig {
    RemoteAccessHostConfig {
        enabled,
        shared_root,
        terminal_enabled: terminal,
    }
}

fn error_message(response: RemoteAccessResponse) -> String {
    match response {
        RemoteAccessResponse::Error { message } => message,
        other => panic!("expected error response, got {other:?}"),
    }
}

fn list(path: &str) -> RemoteAccessRequest {
    RemoteAccessRequest::ListDirectory {
        path: path.to_string(),
    }
}

fn start_terminal() -> RemoteAccessRequest {
    RemoteAccessRequest::StartTerminal {
        session_id: String::new(),
        cwd: ".".to_string(),
    }
}

#[test]
fn new_runtime_refuses_every_request_until_enabled() {
    let shared = TestDirectory::new("disabled");
    let mut runtime = RemoteAccessRuntime::new();
    assert_eq!(
        error_message(runtime.handle(PEER, RemoteAccessRequest::GetWorkspace)),
        REMOTE_ACCESS_DISABLED_MESSAGE
    );

    // 共享文件夹和终端都已选好，但总开关关闭时仍然全部拒绝。
    runtime.configure(&config(false, Some(shared.path()), true));
    for request in [
        RemoteAccessRequest::GetWorkspace,
        list("."),
        start_terminal(),
    ] {
        assert_eq!(
            error_message(runtime.handle(PEER, request)),
            REMOTE_ACCESS_DISABLED_MESSAGE
        );
    }
}

#[test]
fn enabled_runtime_without_shared_root_has_no_home_fallback() {
    let mut runtime = RemoteAccessRuntime::new();
    runtime.configure(&config(true, None, false));

    for request in [
        RemoteAccessRequest::GetWorkspace,
        list("."),
        RemoteAccessRequest::ReadFile {
            path: ".zshrc".to_string(),
            offset: 0,
            max_bytes: 16,
        },
        RemoteAccessRequest::CreateDirectory {
            path: "new".to_string(),
        },
    ] {
        assert_eq!(
            error_message(runtime.handle(PEER, request)),
            SHARED_ROOT_MISSING_MESSAGE
        );
    }
}

#[test]
fn requests_stay_inside_the_target_chosen_shared_root() {
    let shared = TestDirectory::new("shared");
    fs::write(shared.0.join("notes.txt"), "hello").unwrap();
    let mut runtime = RemoteAccessRuntime::new();
    runtime.configure(&config(true, Some(shared.path()), false));

    match runtime.handle(PEER, RemoteAccessRequest::GetWorkspace) {
        RemoteAccessResponse::WorkspaceOpened {
            root_label,
            current_path,
        } => {
            assert_eq!(
                Some(root_label),
                shared
                    .0
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
            );
            assert_eq!(current_path, ".");
        }
        other => panic!("expected workspace, got {other:?}"),
    }
    match runtime.handle(PEER, list(".")) {
        RemoteAccessResponse::Directory { entries, .. } => {
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].name, "notes.txt");
        }
        other => panic!("expected directory, got {other:?}"),
    }
    assert!(matches!(
        runtime.handle(PEER, list("..")),
        RemoteAccessResponse::Error { .. }
    ));
}

#[test]
fn missing_shared_root_is_reported_instead_of_falling_back() {
    let shared = TestDirectory::new("removed");
    let removed_path = shared.path();
    drop(shared);
    let mut runtime = RemoteAccessRuntime::new();
    runtime.configure(&config(true, Some(removed_path), false));

    assert!(runtime.shared_root_label().is_none());
    let reason = runtime.shared_root_error().expect("open error is recorded");
    assert!(reason.starts_with("共享文件夹不可用"));
    assert_eq!(
        error_message(runtime.handle(PEER, RemoteAccessRequest::GetWorkspace)),
        reason
    );
}

#[test]
fn terminal_requires_separate_target_consent() {
    let shared = TestDirectory::new("terminal-off");
    let mut runtime = RemoteAccessRuntime::new();
    runtime.configure(&config(true, Some(shared.path()), false));

    assert_eq!(
        error_message(runtime.handle(PEER, start_terminal())),
        TERMINAL_DISABLED_MESSAGE
    );
    assert_eq!(runtime.terminal_count(), 0);
}

#[test]
fn turning_terminal_or_access_off_closes_open_sessions() {
    let shared = TestDirectory::new("terminal-on");
    let mut runtime = RemoteAccessRuntime::new();
    runtime.configure(&config(true, Some(shared.path()), true));

    let session_id = match runtime.handle(PEER, start_terminal()) {
        RemoteAccessResponse::TerminalStarted { session_id, .. } => session_id,
        other => panic!("expected terminal, got {other:?}"),
    };
    assert_eq!(runtime.terminal_count(), 1);

    runtime.configure(&config(true, Some(shared.path()), false));
    assert_eq!(runtime.terminal_count(), 0);
    let poll = RemoteAccessRequest::PollTerminal {
        session_id,
        max_chunks: 1,
    };
    assert!(matches!(
        runtime.handle(PEER, poll),
        RemoteAccessResponse::Error { .. }
    ));

    runtime.configure(&config(true, Some(shared.path()), true));
    assert!(matches!(
        runtime.handle(PEER, start_terminal()),
        RemoteAccessResponse::TerminalStarted { .. }
    ));
    runtime.configure(&config(false, Some(shared.path()), true));
    assert_eq!(runtime.terminal_count(), 0);
}

#[test]
fn controller_cannot_send_a_workspace_root() {
    let request = r#"{"op":"select_workspace_root","root_path":"/"}"#;
    assert!(serde_json::from_str::<RemoteAccessRequest>(request).is_err());
}

#[test]
fn workspace_response_does_not_reveal_absolute_paths() {
    let response = RemoteAccessResponse::WorkspaceOpened {
        root_label: "Shared".to_string(),
        current_path: ".".to_string(),
    };
    let json = serde_json::to_value(&response).unwrap();
    assert!(json.get("root_path").is_none());
    assert_eq!(json["root_label"], "Shared");
}
