//! Text snippet staging shared by the desktop app and the sidecar CLI.

use super::*;

/// 文本快送暂存：把文本写入 base_dir 下的时间戳命名 .txt（同秒重名追加序号），
/// 供桌面端与 sidecar CLI 共用。
pub const MAX_TEXT_SNIPPET_BYTES: usize = 2 * 1024 * 1024;

pub fn stage_text_snippet(base_dir: &Path, text: &str, now_millis: u64) -> NekoDropResult<PathBuf> {
    let io_error = |error: std::io::Error| NekoDropError::Io {
        kind: error.kind().to_string(),
        message: error.to_string(),
    };
    let dir = base_dir.join("nekodrop-snippets");
    std::fs::create_dir_all(&dir).map_err(io_error)?;
    let seconds = (now_millis / 1000) % 86_400;
    let (hour, minute, second) = (seconds / 3600, (seconds % 3600) / 60, seconds % 60);
    // 同一秒重复发送时避免覆盖：文件已存在则追加序号
    let mut seq = 0;
    loop {
        let suffix = if seq == 0 {
            String::new()
        } else {
            format!("-{seq}")
        };
        let path = dir.join(format!(
            "NekoDrop 文本 {hour:02}{minute:02}{second:02}{suffix}.txt"
        ));
        if !path.exists() {
            std::fs::write(&path, text).map_err(io_error)?;
            return Ok(path);
        }
        seq += 1;
    }
}
