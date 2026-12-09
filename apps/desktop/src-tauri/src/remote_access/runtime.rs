//! 远程工作区被控端的请求处理。
//!
//! 授权全部由被控端决定（#296）：
//! - 未开启远程工作区时拒绝一切请求；
//! - 共享文件夹只能由本机用户在设置里选择，控制端无法指定路径，也没有主目录兜底；
//! - 远程终端需要本机单独开启，关闭时立即结束所有终端会话。

use std::collections::HashMap;
use std::fmt;

use nekodrop_core::RemoteAccessHostConfig;

use super::filesystem::RemoteFileSystem;
use super::shell::ShellManager;
use super::types::{
    RemoteAccessRequest, RemoteAccessResponse, MAX_FILE_CHUNK_BYTES, MAX_FILE_READ_BYTES,
};

pub const REMOTE_ACCESS_DISABLED_MESSAGE: &str = "目标电脑未开启远程工作区";
pub const SHARED_ROOT_MISSING_MESSAGE: &str =
    "目标电脑尚未选择共享文件夹，请在目标电脑的设置中选择";
pub const TERMINAL_DISABLED_MESSAGE: &str = "目标电脑未允许远程终端";

pub struct RemoteAccessRuntime {
    enabled: bool,
    shared_root: Option<RemoteFileSystem>,
    shared_root_error: Option<String>,
    terminal_enabled: bool,
    shells: ShellManager,
    terminal_owners: HashMap<String, String>,
}

impl RemoteAccessRuntime {
    /// 新建的运行时什么都不允许，直到被控端设置通过 [`Self::configure`] 生效。
    pub fn new() -> Self {
        Self {
            enabled: false,
            shared_root: None,
            shared_root_error: None,
            terminal_enabled: false,
            shells: ShellManager::new(),
            terminal_owners: HashMap::new(),
        }
    }

    /// 应用被控端设置。共享文件夹打不开（被删除、移动）时保持未共享，并记录原因。
    /// 关闭远程工作区、关闭终端或更换共享文件夹都会结束现有终端会话。
    pub fn configure(&mut self, config: &RemoteAccessHostConfig) {
        let (shared_root, shared_root_error) = match config.shared_root.as_deref() {
            Some(path) => match RemoteFileSystem::open(path) {
                Ok(filesystem) => (Some(filesystem), None),
                Err(error) => (None, Some(format!("共享文件夹不可用：{error}"))),
            },
            None => (None, None),
        };
        let root_changed = self.shared_root.as_ref().map(RemoteFileSystem::root_path)
            != shared_root.as_ref().map(RemoteFileSystem::root_path);
        let terminal_enabled = config.enabled && config.terminal_enabled;
        if !config.enabled || !terminal_enabled || root_changed {
            self.close_all_terminals();
        }
        self.enabled = config.enabled;
        self.shared_root = shared_root;
        self.shared_root_error = shared_root_error;
        self.terminal_enabled = terminal_enabled;
    }

    pub fn shared_root_label(&self) -> Option<String> {
        self.shared_root.as_ref().map(RemoteFileSystem::root_label)
    }

    pub fn shared_root_error(&self) -> Option<String> {
        self.shared_root_error.clone()
    }

    pub fn terminal_count(&self) -> usize {
        self.terminal_owners.len()
    }

    pub fn handle(
        &mut self,
        peer_device_id: &str,
        request: RemoteAccessRequest,
    ) -> RemoteAccessResponse {
        match self.handle_request(peer_device_id, request) {
            Ok(response) => response,
            Err(message) => RemoteAccessResponse::Error { message },
        }
    }

    pub fn prune_untrusted_peers(&mut self, trusted_device_ids: &[String]) {
        let revoked_sessions = self
            .terminal_owners
            .iter()
            .filter_map(|(session_id, owner)| {
                if trusted_device_ids.contains(owner) {
                    None
                } else {
                    Some(session_id.clone())
                }
            })
            .collect::<Vec<_>>();
        for session_id in revoked_sessions {
            self.close_terminal(&session_id);
        }
    }

    fn handle_request(
        &mut self,
        peer_device_id: &str,
        request: RemoteAccessRequest,
    ) -> Result<RemoteAccessResponse, String> {
        if !self.enabled {
            return Err(REMOTE_ACCESS_DISABLED_MESSAGE.to_string());
        }
        match request {
            RemoteAccessRequest::GetWorkspace => {
                let filesystem = self.shared_root()?;
                Ok(RemoteAccessResponse::WorkspaceOpened {
                    root_label: filesystem.root_label(),
                    current_path: ".".to_string(),
                })
            }
            RemoteAccessRequest::ListDirectory { path } => {
                let (entries, truncated) = self.shared_root()?.list_directory(&path)?;
                Ok(RemoteAccessResponse::Directory {
                    path,
                    entries,
                    truncated,
                })
            }
            RemoteAccessRequest::ReadFile {
                path,
                offset,
                max_bytes,
            } => {
                if max_bytes > MAX_FILE_READ_BYTES {
                    return Err("单次读取不能超过 256 KiB".to_string());
                }
                let (bytes, eof, total_bytes) = self
                    .shared_root()?
                    .read_file_chunk(&path, offset, max_bytes)?;
                Ok(RemoteAccessResponse::FileChunk {
                    path,
                    offset,
                    bytes,
                    eof,
                    total_bytes,
                })
            }
            RemoteAccessRequest::WriteFile {
                path,
                offset,
                truncate,
                bytes,
            } => {
                if bytes.len() > MAX_FILE_CHUNK_BYTES as usize {
                    return Err("单次写入不能超过 1 MiB".to_string());
                }
                self.shared_root()?
                    .write_file_chunk(&path, offset, truncate, &bytes)?;
                Ok(RemoteAccessResponse::Ack)
            }
            RemoteAccessRequest::CreateDirectory { path } => {
                self.shared_root()?.create_directory(&path)?;
                Ok(RemoteAccessResponse::Ack)
            }
            RemoteAccessRequest::Rename { path, new_path } => {
                self.shared_root()?.rename(&path, &new_path)?;
                Ok(RemoteAccessResponse::Ack)
            }
            RemoteAccessRequest::Delete { path, recursive } => {
                self.shared_root()?.delete(&path, recursive)?;
                Ok(RemoteAccessResponse::Ack)
            }
            RemoteAccessRequest::StartTerminal { session_id, cwd } => {
                if !self.terminal_enabled {
                    return Err(TERMINAL_DISABLED_MESSAGE.to_string());
                }
                let working_directory = self.shared_root()?.resolve_directory(&cwd)?;
                let requested_id = (!session_id.is_empty()).then_some(session_id.as_str());
                let (session_id, cwd, shell_label) =
                    self.shells.start(requested_id, working_directory)?;
                self.terminal_owners
                    .insert(session_id.clone(), peer_device_id.to_string());
                Ok(RemoteAccessResponse::TerminalStarted {
                    session_id,
                    cwd,
                    shell_label,
                })
            }
            RemoteAccessRequest::TerminalInput { session_id, bytes } => {
                self.ensure_terminal_owner(peer_device_id, &session_id)?;
                self.shells.write_input(&session_id, &bytes)?;
                Ok(RemoteAccessResponse::Ack)
            }
            RemoteAccessRequest::PollTerminal {
                session_id,
                max_chunks,
            } => {
                self.ensure_terminal_owner(peer_device_id, &session_id)?;
                let (chunks, exited, exit_code, dropped_bytes) = self
                    .shells
                    .poll_output(&session_id, usize::from(max_chunks))?;
                Ok(RemoteAccessResponse::TerminalOutput {
                    session_id,
                    chunks,
                    exited,
                    exit_code,
                    dropped_bytes,
                })
            }
            RemoteAccessRequest::CloseTerminal { session_id } => {
                self.ensure_terminal_owner(peer_device_id, &session_id)?;
                self.shells.close(&session_id)?;
                self.terminal_owners.remove(&session_id);
                Ok(RemoteAccessResponse::Ack)
            }
        }
    }

    fn shared_root(&self) -> Result<&RemoteFileSystem, String> {
        match (&self.shared_root, &self.shared_root_error) {
            (Some(filesystem), _) => Ok(filesystem),
            (None, Some(error)) => Err(error.clone()),
            (None, None) => Err(SHARED_ROOT_MISSING_MESSAGE.to_string()),
        }
    }

    fn ensure_terminal_owner(&self, peer_device_id: &str, session_id: &str) -> Result<(), String> {
        match self.terminal_owners.get(session_id) {
            Some(owner) if owner == peer_device_id => Ok(()),
            Some(_) => Err("终端会话属于另一台可信设备".to_string()),
            None => Err("终端会话不存在或已关闭".to_string()),
        }
    }

    fn close_all_terminals(&mut self) {
        let sessions = self.terminal_owners.keys().cloned().collect::<Vec<_>>();
        for session_id in sessions {
            self.close_terminal(&session_id);
        }
    }

    fn close_terminal(&mut self, session_id: &str) {
        let _ = self.shells.close(session_id);
        self.terminal_owners.remove(session_id);
    }
}

impl Default for RemoteAccessRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for RemoteAccessRuntime {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RemoteAccessRuntime")
            .field("enabled", &self.enabled)
            .field("terminal_enabled", &self.terminal_enabled)
            .field("terminal_count", &self.terminal_owners.len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "runtime/tests.rs"]
mod tests;
