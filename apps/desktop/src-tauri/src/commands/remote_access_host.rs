//! 本机作为被控端的远程工作区设置：总开关、共享文件夹、远程终端。
//! 只做桥接：持久化设置后交给 `remote_access::RemoteAccessHost` 启停监听。

use super::*;
use crate::remote_access::{RemoteAccessHostStatus, RemoteFileSystem};
use nekodrop_core::RemoteAccessHostConfig;

#[tauri::command(async)]
pub fn get_remote_access_host_status(
    state: State<'_, AppState>,
) -> Result<RemoteAccessHostStatus, String> {
    current_remote_access_host_status(&state)
}

#[tauri::command(async)]
pub fn set_remote_access_enabled(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<RemoteAccessHostStatus, String> {
    update_remote_access_config(&state, |config| config.enabled = enabled)
}

/// 共享文件夹只能由本机用户用系统文件夹选择器挑选；取消选择时保持原设置。
#[tauri::command(async)]
pub fn select_remote_access_shared_root(
    state: State<'_, AppState>,
) -> Result<RemoteAccessHostStatus, String> {
    let Some(picked) = choose_paths(PathDialogKind::SingleFolder)?
        .into_iter()
        .next()
    else {
        return current_remote_access_host_status(&state);
    };
    let shared_root = RemoteFileSystem::open(&picked)?.root_path();
    update_remote_access_config(&state, |config| config.shared_root = Some(shared_root))
}

#[tauri::command(async)]
pub fn clear_remote_access_shared_root(
    state: State<'_, AppState>,
) -> Result<RemoteAccessHostStatus, String> {
    update_remote_access_config(&state, |config| config.shared_root = None)
}

#[tauri::command(async)]
pub fn set_remote_access_terminal_enabled(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<RemoteAccessHostStatus, String> {
    update_remote_access_config(&state, |config| config.terminal_enabled = enabled)
}

/// 按当前配置启停被控端监听。启动时与每次修改设置后调用。
pub(crate) fn apply_remote_access_host_config(state: &AppState) -> RemoteAccessHostStatus {
    let config = state
        .config
        .lock()
        .map(|config| config.remote_access.clone())
        .unwrap_or_default();
    state
        .remote_access_host
        .apply(&config, &state.device_identity, &state.trusted_devices)
}

fn current_remote_access_host_status(state: &AppState) -> Result<RemoteAccessHostStatus, String> {
    let config = state
        .config
        .lock()
        .map_err(|error| error.to_string())?
        .remote_access
        .clone();
    Ok(state.remote_access_host.status(&config))
}

fn update_remote_access_config(
    state: &AppState,
    update: impl FnOnce(&mut RemoteAccessHostConfig),
) -> Result<RemoteAccessHostStatus, String> {
    {
        let mut config = state.config.lock().map_err(|error| error.to_string())?;
        let mut next_config = config.clone();
        update(&mut next_config.remote_access);
        if next_config.remote_access != config.remote_access {
            save_app_config(&next_config)?;
            *config = next_config;
        }
    }
    Ok(apply_remote_access_host_config(state))
}
