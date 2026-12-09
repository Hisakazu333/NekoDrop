//! 被控端开关：按本机设置启动或停止远程工作区监听，并把设置同步给请求处理。
//!
//! 默认关闭（#296）：没有开启时端口不监听；开启后也只开放本机用户选择的共享文件夹。

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use nekodrop_core::RemoteAccessHostConfig;
use serde::Serialize;

use crate::device_identity::LocalDeviceIdentity;
use crate::trusted_devices::TrustedDeviceRecord;

use super::host::{start_remote_access_listener, RemoteAccessListener};
use super::runtime::RemoteAccessRuntime;
use super::REMOTE_ACCESS_PORT;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoteAccessHostStatus {
    pub enabled: bool,
    pub listening: bool,
    pub port: u16,
    pub shared_root: Option<String>,
    pub shared_root_label: Option<String>,
    pub terminal_enabled: bool,
    pub active_terminals: usize,
    pub error: Option<String>,
}

#[derive(Debug)]
pub struct RemoteAccessHost {
    bind_addr: SocketAddr,
    runtime: Arc<Mutex<RemoteAccessRuntime>>,
    listener: Mutex<Option<RemoteAccessListener>>,
    listener_error: Mutex<Option<String>>,
}

impl RemoteAccessHost {
    pub fn new(bind_addr: SocketAddr) -> Self {
        Self {
            bind_addr,
            runtime: Arc::new(Mutex::new(RemoteAccessRuntime::new())),
            listener: Mutex::new(None),
            listener_error: Mutex::new(None),
        }
    }

    /// 局域网监听地址（所有网卡的固定端口）。
    pub fn lan() -> Self {
        Self::new(SocketAddr::from(([0, 0, 0, 0], REMOTE_ACCESS_PORT)))
    }

    /// 应用本机设置：先让请求处理按新设置拒绝或放行，再启动或停止监听。
    pub fn apply(
        &self,
        config: &RemoteAccessHostConfig,
        local_device_identity: &LocalDeviceIdentity,
        trusted_devices: &Arc<Mutex<Vec<TrustedDeviceRecord>>>,
    ) -> RemoteAccessHostStatus {
        if let Ok(mut runtime) = self.runtime.lock() {
            runtime.configure(config);
        }
        let mut listener = match self.listener.lock() {
            Ok(listener) => listener,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut listener_error = None;
        if config.enabled {
            if listener.is_none() {
                match start_remote_access_listener(
                    self.bind_addr,
                    self.runtime.clone(),
                    local_device_identity.clone(),
                    trusted_devices.clone(),
                ) {
                    Ok(started) => *listener = Some(started),
                    Err(error) => listener_error = Some(error),
                }
            }
        } else if let Some(running) = listener.take() {
            running.stop();
        }
        drop(listener);
        if let Ok(mut slot) = self.listener_error.lock() {
            *slot = listener_error;
        }
        self.status(config)
    }

    pub fn status(&self, config: &RemoteAccessHostConfig) -> RemoteAccessHostStatus {
        let listening_addr = self.listening_addr();
        let (shared_root_label, root_error, active_terminals) = match self.runtime.lock() {
            Ok(runtime) => (
                runtime.shared_root_label(),
                runtime.shared_root_error(),
                runtime.terminal_count(),
            ),
            Err(error) => (None, Some(error.to_string()), 0),
        };
        let listener_error = self
            .listener_error
            .lock()
            .ok()
            .and_then(|error| error.clone());
        RemoteAccessHostStatus {
            enabled: config.enabled,
            listening: listening_addr.is_some(),
            port: listening_addr
                .map(|addr| addr.port())
                .unwrap_or(self.bind_addr.port()),
            shared_root: config.shared_root.clone(),
            shared_root_label,
            terminal_enabled: config.enabled && config.terminal_enabled,
            active_terminals,
            error: listener_error.or(root_error),
        }
    }

    pub fn listening_addr(&self) -> Option<SocketAddr> {
        self.listener
            .lock()
            .ok()
            .and_then(|listener| listener.as_ref().map(RemoteAccessListener::local_addr))
    }
}

#[cfg(test)]
#[path = "host_control/tests.rs"]
mod tests;
