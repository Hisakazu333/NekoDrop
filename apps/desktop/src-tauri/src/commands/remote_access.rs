use super::*;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use crate::remote_access::{
    AuthenticatedSession, DirectoryEntryKind, RemoteAccessRequest, RemoteAccessResponse,
    TerminalOutputChunk, REMOTE_ACCESS_PORT,
};
use nekolink_protocol::MessageKind;
use serde::Serialize;

const REMOTE_ACCESS_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const REMOTE_ACCESS_READ_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_REMOTE_TEXT_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct RemoteAccessDirectoryDto {
    pub path: String,
    pub entries: Vec<RemoteAccessEntryDto>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemoteAccessEntryDto {
    pub name: String,
    pub path: String,
    pub is_directory: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub modified_at_ms: Option<u128>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemoteAccessWorkspaceDto {
    pub root_label: String,
    pub root_path: String,
    pub current_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemoteAccessFileDto {
    pub path: String,
    pub content: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemoteAccessTerminalDto {
    pub session_id: String,
    pub cwd: String,
    pub shell_label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemoteAccessTerminalOutputDto {
    pub chunks: Vec<TerminalOutputChunk>,
    pub exited: bool,
    pub exit_code: Option<i32>,
    pub dropped_bytes: u64,
}

#[tauri::command(async)]
pub fn remote_access_get_workspace(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<RemoteAccessWorkspaceDto, String> {
    match request_remote_access(&state, &device_id, RemoteAccessRequest::GetWorkspace)? {
        RemoteAccessResponse::WorkspaceOpened {
            root_label,
            root_path,
            current_path,
        } => Ok(RemoteAccessWorkspaceDto {
            root_label,
            root_path,
            current_path,
        }),
        _ => Err("远程设备返回了无效的工作区响应".to_string()),
    }
}

#[tauri::command(async)]
pub fn remote_access_set_workspace_root(
    state: State<'_, AppState>,
    device_id: String,
    root_path: String,
) -> Result<RemoteAccessWorkspaceDto, String> {
    match request_remote_access(
        &state,
        &device_id,
        RemoteAccessRequest::SelectWorkspaceRoot { root_path },
    )? {
        RemoteAccessResponse::WorkspaceOpened {
            root_label,
            root_path,
            current_path,
        } => Ok(RemoteAccessWorkspaceDto {
            root_label,
            root_path,
            current_path,
        }),
        _ => Err("远程设备返回了无效的工作区响应".to_string()),
    }
}

#[tauri::command(async)]
pub fn remote_access_list_directory(
    state: State<'_, AppState>,
    device_id: String,
    path: String,
) -> Result<RemoteAccessDirectoryDto, String> {
    match request_remote_access(
        &state,
        &device_id,
        RemoteAccessRequest::ListDirectory { path },
    )? {
        RemoteAccessResponse::Directory {
            path,
            entries,
            truncated,
        } => Ok(RemoteAccessDirectoryDto {
            path,
            entries: entries
                .into_iter()
                .map(|entry| RemoteAccessEntryDto {
                    name: entry.name,
                    path: entry.path,
                    is_directory: entry.kind == DirectoryEntryKind::Directory,
                    is_symlink: entry.kind == DirectoryEntryKind::Symlink,
                    size: entry.size,
                    modified_at_ms: entry.modified_unix_ms,
                })
                .collect(),
            truncated,
        }),
        _ => Err("远程设备返回了无效的目录响应".to_string()),
    }
}

#[tauri::command(async)]
pub fn remote_access_read_file(
    state: State<'_, AppState>,
    device_id: String,
    path: String,
) -> Result<RemoteAccessFileDto, String> {
    match request_remote_access(
        &state,
        &device_id,
        RemoteAccessRequest::ReadFile {
            path,
            offset: 0,
            max_bytes: MAX_REMOTE_TEXT_BYTES as u32,
        },
    )? {
        RemoteAccessResponse::FileChunk {
            path,
            bytes,
            eof,
            total_bytes,
            ..
        } => {
            if !eof {
                return Err("文件超过 256 KiB，暂不支持在编辑器中预览".to_string());
            }
            let content = String::from_utf8(bytes)
                .map_err(|_| "该文件不是 UTF-8 文本，不能在编辑器中预览".to_string())?;
            Ok(RemoteAccessFileDto {
                path,
                content,
                size: total_bytes,
            })
        }
        _ => Err("远程设备返回了无效的文件响应".to_string()),
    }
}

#[tauri::command(async)]
pub fn remote_access_write_file(
    state: State<'_, AppState>,
    device_id: String,
    path: String,
    content: String,
) -> Result<(), String> {
    if content.len() > MAX_REMOTE_TEXT_BYTES {
        return Err("单个文本文件编辑上限为 256 KiB".to_string());
    }
    expect_ack(request_remote_access(
        &state,
        &device_id,
        RemoteAccessRequest::WriteFile {
            path,
            offset: 0,
            truncate: true,
            bytes: content.into_bytes(),
        },
    )?)
}

#[tauri::command(async)]
pub fn remote_access_create_directory(
    state: State<'_, AppState>,
    device_id: String,
    path: String,
) -> Result<(), String> {
    expect_ack(request_remote_access(
        &state,
        &device_id,
        RemoteAccessRequest::CreateDirectory { path },
    )?)
}

#[tauri::command(async)]
pub fn remote_access_rename(
    state: State<'_, AppState>,
    device_id: String,
    path: String,
    new_path: String,
) -> Result<(), String> {
    expect_ack(request_remote_access(
        &state,
        &device_id,
        RemoteAccessRequest::Rename { path, new_path },
    )?)
}

#[tauri::command(async)]
pub fn remote_access_delete(
    state: State<'_, AppState>,
    device_id: String,
    path: String,
    recursive: bool,
) -> Result<(), String> {
    expect_ack(request_remote_access(
        &state,
        &device_id,
        RemoteAccessRequest::Delete { path, recursive },
    )?)
}

#[tauri::command(async)]
pub fn remote_access_start_terminal(
    state: State<'_, AppState>,
    device_id: String,
    cwd: String,
) -> Result<RemoteAccessTerminalDto, String> {
    match request_remote_access(
        &state,
        &device_id,
        RemoteAccessRequest::StartTerminal {
            session_id: String::new(),
            cwd,
        },
    )? {
        RemoteAccessResponse::TerminalStarted {
            session_id,
            cwd,
            shell_label,
        } => Ok(RemoteAccessTerminalDto {
            session_id,
            cwd,
            shell_label,
        }),
        _ => Err("远程设备返回了无效的终端响应".to_string()),
    }
}

#[tauri::command(async)]
pub fn remote_access_terminal_input(
    state: State<'_, AppState>,
    device_id: String,
    session_id: String,
    input: String,
) -> Result<(), String> {
    expect_ack(request_remote_access(
        &state,
        &device_id,
        RemoteAccessRequest::TerminalInput {
            session_id,
            bytes: input.into_bytes(),
        },
    )?)
}

#[tauri::command(async)]
pub fn remote_access_poll_terminal(
    state: State<'_, AppState>,
    device_id: String,
    session_id: String,
) -> Result<RemoteAccessTerminalOutputDto, String> {
    match request_remote_access(
        &state,
        &device_id,
        RemoteAccessRequest::PollTerminal {
            session_id,
            max_chunks: 64,
        },
    )? {
        RemoteAccessResponse::TerminalOutput {
            chunks,
            exited,
            exit_code,
            dropped_bytes,
            ..
        } => Ok(RemoteAccessTerminalOutputDto {
            chunks,
            exited,
            exit_code,
            dropped_bytes,
        }),
        _ => Err("远程设备返回了无效的终端输出".to_string()),
    }
}

#[tauri::command(async)]
pub fn remote_access_close_terminal(
    state: State<'_, AppState>,
    device_id: String,
    session_id: String,
) -> Result<(), String> {
    expect_ack(request_remote_access(
        &state,
        &device_id,
        RemoteAccessRequest::CloseTerminal { session_id },
    )?)
}

fn request_remote_access(
    state: &AppState,
    device_id: &str,
    request: RemoteAccessRequest,
) -> Result<RemoteAccessResponse, String> {
    let (endpoint, peer) = endpoint_and_peer_for_device_id(state, device_id)?;
    let address = (endpoint.host.as_str(), REMOTE_ACCESS_PORT)
        .to_socket_addrs()
        .map_err(|error| format!("无法解析远程设备地址：{error}"))?
        .next()
        .ok_or_else(|| "远程设备没有可连接的地址".to_string())?;
    let mut stream = TcpStream::connect_timeout(&address, REMOTE_ACCESS_CONNECT_TIMEOUT)
        .map_err(|error| format!("无法连接远程工作区：{error}"))?;
    stream
        .set_nodelay(true)
        .map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(REMOTE_ACCESS_READ_TIMEOUT))
        .map_err(|error| error.to_string())?;
    stream
        .set_write_timeout(Some(REMOTE_ACCESS_READ_TIMEOUT))
        .map_err(|error| error.to_string())?;
    let local_identity = state.device_identity.public_identity();
    let local_device_identity = state.device_identity.clone();
    let mut session = AuthenticatedSession::connect_initiator(
        &mut stream,
        &local_identity,
        move |binding| local_device_identity.sign_session_identity_binding(binding),
        move |identity, binding| verify_peer_matches_transfer_peer(&peer, identity, binding),
    )?;
    session.write_payload(&mut stream, MessageKind::AgentCommand, &request)?;
    let response: RemoteAccessResponse =
        session.read_payload_once(&mut stream, MessageKind::AgentResult)?;
    match response {
        RemoteAccessResponse::Error { message } => Err(message),
        response => Ok(response),
    }
}

fn expect_ack(response: RemoteAccessResponse) -> Result<(), String> {
    match response {
        RemoteAccessResponse::Ack => Ok(()),
        _ => Err("远程设备返回了无效的操作确认".to_string()),
    }
}
