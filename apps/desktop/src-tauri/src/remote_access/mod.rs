mod filesystem;
mod host;
mod runtime;
mod session;
mod shell;
mod types;

pub use filesystem::RemoteFileSystem;
pub use host::start_remote_access_listener;
pub use runtime::RemoteAccessRuntime;
pub(crate) use session::AuthenticatedSession;
pub use shell::{ShellManager, MAX_SHELL_INPUT_BYTES};
pub use types::{
    DirectoryEntry, DirectoryEntryKind, RemoteAccessRequest, RemoteAccessResponse,
    TerminalOutputChunk, TerminalOutputStream,
};

pub const REMOTE_ACCESS_PORT: u16 = 45822;
