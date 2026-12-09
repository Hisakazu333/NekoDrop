use serde::{Deserialize, Serialize};

pub const MAX_FILE_CHUNK_BYTES: u32 = 1024 * 1024;
pub const MAX_FILE_READ_BYTES: u32 = 256 * 1024;

/// 控制端可发起的请求。没有「选择根目录」：共享文件夹只能由被控端用户在本机设置里选择（#296）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum RemoteAccessRequest {
    GetWorkspace,
    ListDirectory {
        path: String,
    },
    ReadFile {
        path: String,
        offset: u64,
        max_bytes: u32,
    },
    WriteFile {
        path: String,
        offset: u64,
        truncate: bool,
        bytes: Vec<u8>,
    },
    CreateDirectory {
        path: String,
    },
    Rename {
        path: String,
        new_path: String,
    },
    Delete {
        path: String,
        recursive: bool,
    },
    StartTerminal {
        session_id: String,
        cwd: String,
    },
    TerminalInput {
        session_id: String,
        bytes: Vec<u8>,
    },
    PollTerminal {
        session_id: String,
        max_chunks: u16,
    },
    CloseTerminal {
        session_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DirectoryEntryKind {
    File,
    Directory,
    Symlink,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryEntry {
    pub name: String,
    pub path: String,
    pub kind: DirectoryEntryKind,
    pub size: u64,
    /// u64 毫秒：u128 在内部标记枚举（`#[serde(tag = ...)]`）里无法反序列化。
    pub modified_unix_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminalOutputStream {
    Stdout,
    Stderr,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalOutputChunk {
    pub stream: TerminalOutputStream,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RemoteAccessResponse {
    /// 只返回共享文件夹名称，不把被控端的绝对路径（含用户名等）发给控制端。
    WorkspaceOpened {
        root_label: String,
        current_path: String,
    },
    Directory {
        path: String,
        entries: Vec<DirectoryEntry>,
        truncated: bool,
    },
    FileChunk {
        path: String,
        offset: u64,
        bytes: Vec<u8>,
        eof: bool,
        total_bytes: u64,
    },
    Ack,
    TerminalStarted {
        session_id: String,
        cwd: String,
        shell_label: String,
    },
    TerminalOutput {
        session_id: String,
        chunks: Vec<TerminalOutputChunk>,
        exited: bool,
        exit_code: Option<i32>,
        dropped_bytes: u64,
    },
    Error {
        message: String,
    },
}
