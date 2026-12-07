use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError};
use std::sync::Arc;
use std::thread;

use super::types::{TerminalOutputChunk, TerminalOutputStream};

pub const MAX_SHELL_INPUT_BYTES: usize = 64 * 1024;
const OUTPUT_CHUNK_BYTES: usize = 8 * 1024;
const OUTPUT_QUEUE_CHUNKS: usize = 256;
const MAX_POLL_CHUNKS: usize = 256;
static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);

pub struct ShellManager {
    sessions: HashMap<String, ShellSession>,
}

struct ShellSession {
    child: Child,
    stdin: ChildStdin,
    output: Receiver<TerminalOutputChunk>,
    dropped_bytes: Arc<AtomicU64>,
}

impl ShellManager {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    pub fn start(
        &mut self,
        session_id: Option<&str>,
        cwd: impl AsRef<Path>,
    ) -> Result<(String, String, String), String> {
        if self.sessions.len() >= 8 {
            return Err("此设备最多同时运行 8 个远程终端".to_string());
        }
        let cwd = cwd
            .as_ref()
            .canonicalize()
            .map_err(|error| format!("无法打开终端工作目录：{error}"))?;
        if !cwd.is_dir() {
            return Err("终端工作目录必须是文件夹".to_string());
        }
        let id = session_id
            .map(str::to_string)
            .unwrap_or_else(next_session_id);
        validate_session_id(&id)?;
        if self.sessions.contains_key(&id) {
            return Err("终端会话 ID 已存在".to_string());
        }

        let (mut child, shell_label) = spawn_native_shell(&cwd)?;
        let Some(stdin) = child.stdin.take() else {
            let _ = stop_child(&mut child);
            return Err("无法连接终端输入流".to_string());
        };
        let mut stdin = stdin;
        if let Err(error) = initialize_shell(&mut stdin) {
            let _ = stop_child(&mut child);
            return Err(error);
        }
        let Some(stdout) = child.stdout.take() else {
            let _ = stop_child(&mut child);
            return Err("无法连接终端输出流".to_string());
        };
        let Some(stderr) = child.stderr.take() else {
            let _ = stop_child(&mut child);
            return Err("无法连接终端错误流".to_string());
        };
        let (output_sender, output) = mpsc::sync_channel(OUTPUT_QUEUE_CHUNKS);
        let dropped_bytes = Arc::new(AtomicU64::new(0));
        spawn_output_reader(
            stdout,
            TerminalOutputStream::Stdout,
            output_sender.clone(),
            dropped_bytes.clone(),
        );
        spawn_output_reader(
            stderr,
            TerminalOutputStream::Stderr,
            output_sender,
            dropped_bytes.clone(),
        );
        let cwd_label = cwd.display().to_string();
        self.sessions.insert(
            id.clone(),
            ShellSession {
                child,
                stdin,
                output,
                dropped_bytes,
            },
        );
        Ok((id, cwd_label, shell_label))
    }

    pub fn write_input(&mut self, session_id: &str, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() > MAX_SHELL_INPUT_BYTES {
            return Err("终端输入超过 64 KiB".to_string());
        }
        let session = self.session_mut(session_id)?;
        session.stdin.write_all(bytes).map_err(display_io_error)?;
        session.stdin.flush().map_err(display_io_error)
    }

    pub fn poll_output(
        &mut self,
        session_id: &str,
        max_chunks: usize,
    ) -> Result<(Vec<TerminalOutputChunk>, bool, Option<i32>, u64), String> {
        let session = self.session_mut(session_id)?;
        let mut chunks = Vec::new();
        for _ in 0..max_chunks.clamp(1, MAX_POLL_CHUNKS) {
            match session.output.try_recv() {
                Ok(chunk) => chunks.push(chunk),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
            }
        }
        let status = session.child.try_wait().map_err(display_io_error)?;
        let dropped = session.dropped_bytes.swap(0, Ordering::Relaxed);
        Ok((
            chunks,
            status.is_some(),
            status.and_then(|status| status.code()),
            dropped,
        ))
    }

    pub fn close(&mut self, session_id: &str) -> Result<(), String> {
        let mut session = self
            .sessions
            .remove(session_id)
            .ok_or_else(|| "终端会话不存在".to_string())?;
        stop_child(&mut session.child)
    }

    fn session_mut(&mut self, session_id: &str) -> Result<&mut ShellSession, String> {
        self.sessions
            .get_mut(session_id)
            .ok_or_else(|| "终端会话不存在".to_string())
    }
}

impl Default for ShellManager {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ShellSession {
    fn drop(&mut self) {
        let _ = stop_child(&mut self.child);
    }
}

fn spawn_native_shell(cwd: &Path) -> Result<(Child, String), String> {
    let mut command = native_shell_command();
    command
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("TERM", "dumb");
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let shell_label = command.get_program().to_string_lossy().into_owned();
    let child = command
        .spawn()
        .map_err(|error| format!("启动本机 shell 失败：{error}"))?;
    Ok((child, shell_label))
}

#[cfg(windows)]
fn initialize_shell(stdin: &mut ChildStdin) -> Result<(), String> {
    stdin
        .write_all(b"[Console]::InputEncoding = [System.Text.UTF8Encoding]::new(); [Console]::OutputEncoding = [System.Text.UTF8Encoding]::new(); $OutputEncoding = [Console]::OutputEncoding\r\n")
        .map_err(display_io_error)?;
    stdin.flush().map_err(display_io_error)
}

#[cfg(not(windows))]
fn initialize_shell(_stdin: &mut ChildStdin) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
fn native_shell_command() -> Command {
    use std::env;

    let shell = env::var_os("WINDIR")
        .map(|root| Path::new(&root).join("System32/WindowsPowerShell/v1.0/powershell.exe"))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| "powershell.exe".into());
    let mut command = Command::new(shell);
    command.args(["-NoLogo", "-NoProfile", "-NoExit", "-Command", "-"]);
    command
}

#[cfg(not(windows))]
fn native_shell_command() -> Command {
    let shell = std::env::var_os("SHELL")
        .filter(|shell| !shell.is_empty())
        .map(PathBuf::from)
        .filter(|shell| shell.is_file())
        .unwrap_or_else(default_unix_shell);
    let mut command = Command::new(shell);
    command.arg("-i");
    command
}

#[cfg(target_os = "macos")]
fn default_unix_shell() -> PathBuf {
    if Path::new("/bin/zsh").is_file() {
        PathBuf::from("/bin/zsh")
    } else {
        PathBuf::from("/bin/sh")
    }
}

#[cfg(target_os = "linux")]
fn default_unix_shell() -> PathBuf {
    if Path::new("/bin/bash").is_file() {
        PathBuf::from("/bin/bash")
    } else {
        PathBuf::from("/bin/sh")
    }
}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "linux"))))]
fn default_unix_shell() -> PathBuf {
    PathBuf::from("/bin/sh")
}

fn spawn_output_reader<R: Read + Send + 'static>(
    mut reader: R,
    stream: TerminalOutputStream,
    sender: SyncSender<TerminalOutputChunk>,
    dropped_bytes: Arc<AtomicU64>,
) {
    thread::spawn(move || {
        let mut buffer = vec![0; OUTPUT_CHUNK_BYTES];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(bytes_read) => {
                    let chunk = TerminalOutputChunk {
                        stream: stream.clone(),
                        bytes: buffer[..bytes_read].to_vec(),
                    };
                    if sender.try_send(chunk).is_err() {
                        dropped_bytes.fetch_add(bytes_read as u64, Ordering::Relaxed);
                    }
                }
            }
        }
    });
}

fn stop_child(child: &mut Child) -> Result<(), String> {
    match child.try_wait().map_err(display_io_error)? {
        Some(_) => {
            #[cfg(unix)]
            let _ = terminate_process_tree(child.id());
            Ok(())
        }
        None => {
            if terminate_process_tree(child.id()).is_err() {
                child.kill().map_err(display_io_error)?;
            }
            child.wait().map_err(display_io_error)?;
            Ok(())
        }
    }
}

#[cfg(windows)]
fn terminate_process_tree(process_id: u32) -> Result<(), String> {
    let process_id = process_id.to_string();
    let status = Command::new("taskkill.exe")
        .args(["/F", "/T", "/PID", process_id.as_str()])
        .status()
        .map_err(display_io_error)?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("taskkill exited with status {status}"))
    }
}

#[cfg(unix)]
fn terminate_process_tree(process_id: u32) -> Result<(), String> {
    let process_group = format!("-{process_id}");
    let status = Command::new("kill")
        .args(["-KILL", "--", process_group.as_str()])
        .status()
        .map_err(display_io_error)?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("kill exited with status {status}"))
    }
}

#[cfg(not(any(unix, windows)))]
fn terminate_process_tree(_process_id: u32) -> Result<(), String> {
    Err("process tree termination is not supported on this platform".to_string())
}

fn validate_session_id(session_id: &str) -> Result<(), String> {
    if session_id.is_empty()
        || session_id.len() > 128
        || session_id
            .chars()
            .any(|character| !(character.is_ascii_alphanumeric() || "-_.".contains(character)))
    {
        return Err("终端会话 ID 格式无效".to_string());
    }
    Ok(())
}

fn next_session_id() -> String {
    let sequence = NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed);
    format!("terminal-{}-{sequence}", std::process::id())
}

fn display_io_error(error: std::io::Error) -> String {
    error.to_string()
}
