mod filesystem;
mod host;
mod host_control;
mod runtime;
mod session;
mod shell;
mod types;

pub use filesystem::RemoteFileSystem;
pub use host_control::{RemoteAccessHost, RemoteAccessHostStatus};
pub(crate) use session::AuthenticatedSession;
pub use types::{
    DirectoryEntryKind, RemoteAccessRequest, RemoteAccessResponse, TerminalOutputChunk,
};

pub const REMOTE_ACCESS_PORT: u16 = 45822;
