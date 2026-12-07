use std::collections::HashMap;
use std::env;
use std::fmt;
use std::path::PathBuf;

use super::filesystem::RemoteFileSystem;
use super::shell::ShellManager;
use super::types::{
    RemoteAccessRequest, RemoteAccessResponse, MAX_FILE_CHUNK_BYTES, MAX_FILE_READ_BYTES,
};

pub struct RemoteAccessRuntime {
    default_filesystem: RemoteFileSystem,
    workspaces: HashMap<String, RemoteFileSystem>,
    shells: ShellManager,
    terminal_owners: HashMap<String, String>,
}

impl RemoteAccessRuntime {
    pub fn new_default() -> Result<Self, String> {
        let home = home_directory()?;
        let default_filesystem = RemoteFileSystem::open(home)?;
        Ok(Self {
            default_filesystem,
            workspaces: HashMap::new(),
            shells: ShellManager::new(),
            terminal_owners: HashMap::new(),
        })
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
            let _ = self.shells.close(&session_id);
            self.terminal_owners.remove(&session_id);
        }
        self.workspaces
            .retain(|device_id, _| trusted_device_ids.contains(device_id));
    }

    fn handle_request(
        &mut self,
        peer_device_id: &str,
        request: RemoteAccessRequest,
    ) -> Result<RemoteAccessResponse, String> {
        match request {
            RemoteAccessRequest::GetWorkspace => {
                let filesystem = self.workspace_for_peer(peer_device_id).clone();
                Ok(workspace_response(&filesystem))
            }
            RemoteAccessRequest::SelectWorkspaceRoot { root_path } => {
                let filesystem = RemoteFileSystem::open(root_path)?;
                self.close_peer_terminals(peer_device_id);
                self.workspaces
                    .insert(peer_device_id.to_string(), filesystem.clone());
                Ok(workspace_response(&filesystem))
            }
            RemoteAccessRequest::ListDirectory { path } => {
                let filesystem = self.workspace_for_peer(peer_device_id).clone();
                let (entries, truncated) = filesystem.list_directory(&path)?;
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
                let filesystem = self.workspace_for_peer(peer_device_id).clone();
                let (bytes, eof, total_bytes) =
                    filesystem.read_file_chunk(&path, offset, max_bytes)?;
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
                self.workspace_for_peer(peer_device_id)
                    .write_file_chunk(&path, offset, truncate, &bytes)?;
                Ok(RemoteAccessResponse::Ack)
            }
            RemoteAccessRequest::CreateDirectory { path } => {
                self.workspace_for_peer(peer_device_id)
                    .create_directory(&path)?;
                Ok(RemoteAccessResponse::Ack)
            }
            RemoteAccessRequest::Rename { path, new_path } => {
                self.workspace_for_peer(peer_device_id)
                    .rename(&path, &new_path)?;
                Ok(RemoteAccessResponse::Ack)
            }
            RemoteAccessRequest::Delete { path, recursive } => {
                self.workspace_for_peer(peer_device_id)
                    .delete(&path, recursive)?;
                Ok(RemoteAccessResponse::Ack)
            }
            RemoteAccessRequest::StartTerminal { session_id, cwd } => {
                let working_directory = self
                    .workspace_for_peer(peer_device_id)
                    .resolve_directory(&cwd)?;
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

    fn ensure_terminal_owner(&self, peer_device_id: &str, session_id: &str) -> Result<(), String> {
        match self.terminal_owners.get(session_id) {
            Some(owner) if owner == peer_device_id => Ok(()),
            Some(_) => Err("终端会话属于另一台可信设备".to_string()),
            None => Err("终端会话不存在或已关闭".to_string()),
        }
    }

    fn close_peer_terminals(&mut self, peer_device_id: &str) {
        let sessions = self
            .terminal_owners
            .iter()
            .filter_map(|(session_id, owner)| {
                (owner == peer_device_id).then_some(session_id.clone())
            })
            .collect::<Vec<_>>();
        for session_id in sessions {
            let _ = self.shells.close(&session_id);
            self.terminal_owners.remove(&session_id);
        }
    }

    fn workspace_for_peer(&mut self, peer_device_id: &str) -> &mut RemoteFileSystem {
        if !self.workspaces.contains_key(peer_device_id) {
            self.workspaces
                .insert(peer_device_id.to_string(), self.default_filesystem.clone());
        }
        self.workspaces
            .get_mut(peer_device_id)
            .expect("workspace is inserted before lookup")
    }
}

fn workspace_response(filesystem: &RemoteFileSystem) -> RemoteAccessResponse {
    RemoteAccessResponse::WorkspaceOpened {
        root_label: filesystem.root_label(),
        root_path: filesystem.root_path(),
        current_path: ".".to_string(),
    }
}

impl fmt::Debug for RemoteAccessRuntime {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RemoteAccessRuntime")
            .field("terminal_count", &self.terminal_owners.len())
            .finish_non_exhaustive()
    }
}

fn home_directory() -> Result<PathBuf, String> {
    #[cfg(windows)]
    let value = env::var_os("USERPROFILE");
    #[cfg(not(windows))]
    let value = env::var_os("HOME");
    value
        .map(PathBuf::from)
        .ok_or_else(|| "无法确定本机用户目录".to_string())
}
