use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use super::types::{DirectoryEntry, DirectoryEntryKind, MAX_FILE_CHUNK_BYTES, MAX_FILE_READ_BYTES};

const MAX_DIRECTORY_ENTRIES: usize = 4_000;

#[derive(Debug, Clone)]
pub struct RemoteFileSystem {
    root: PathBuf,
}

impl RemoteFileSystem {
    pub fn open(root_path: impl AsRef<Path>) -> Result<Self, String> {
        if !root_path.as_ref().is_absolute() {
            return Err("工作区根目录必须是绝对路径".to_string());
        }
        let root = fs::canonicalize(root_path.as_ref())
            .map_err(|error| format!("无法打开远程工作目录：{error}"))?;
        if !root.is_dir() {
            return Err("远程工作目录必须是文件夹".to_string());
        }
        Ok(Self { root })
    }

    pub fn root_label(&self) -> String {
        self.root
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| self.root.display().to_string())
    }

    pub fn root_path(&self) -> String {
        self.root.display().to_string()
    }

    pub fn resolve_directory(&self, relative_path: &str) -> Result<PathBuf, String> {
        let path = self.resolve_existing(relative_path)?;
        if path.is_dir() {
            Ok(path)
        } else {
            Err("终端工作路径不是文件夹".to_string())
        }
    }

    pub fn list_directory(
        &self,
        relative_path: &str,
    ) -> Result<(Vec<DirectoryEntry>, bool), String> {
        let directory = self.resolve_existing(relative_path)?;
        if !directory.is_dir() {
            return Err("目标路径不是文件夹".to_string());
        }

        let mut entries = Vec::new();
        let mut truncated = false;
        for item in fs::read_dir(&directory).map_err(display_io_error)? {
            if entries.len() == MAX_DIRECTORY_ENTRIES {
                truncated = true;
                break;
            }
            let item = item.map_err(display_io_error)?;
            let file_type = item.file_type().map_err(display_io_error)?;
            let metadata = fs::symlink_metadata(item.path()).map_err(display_io_error)?;
            let path = item.path();
            let relative = path
                .strip_prefix(&self.root)
                .map_err(|_| "目标路径超出远程工作目录".to_string())?;
            let name = item.file_name().to_string_lossy().into_owned();
            let kind = if file_type.is_symlink() {
                DirectoryEntryKind::Symlink
            } else if file_type.is_dir() {
                DirectoryEntryKind::Directory
            } else if file_type.is_file() {
                DirectoryEntryKind::File
            } else {
                DirectoryEntryKind::Other
            };
            let modified_unix_ms = metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .and_then(|duration| u64::try_from(duration.as_millis()).ok());
            entries.push(DirectoryEntry {
                name,
                path: path_to_wire(relative),
                kind,
                size: if file_type.is_file() {
                    metadata.len()
                } else {
                    0
                },
                modified_unix_ms,
            });
        }

        entries.sort_by(|left, right| {
            let left_is_directory = left.kind == DirectoryEntryKind::Directory;
            let right_is_directory = right.kind == DirectoryEntryKind::Directory;
            right_is_directory
                .cmp(&left_is_directory)
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
        });
        Ok((entries, truncated))
    }

    pub fn read_file_chunk(
        &self,
        relative_path: &str,
        offset: u64,
        max_bytes: u32,
    ) -> Result<(Vec<u8>, bool, u64), String> {
        let path = self.resolve_existing(relative_path)?;
        let metadata = fs::metadata(&path).map_err(display_io_error)?;
        if !metadata.is_file() {
            return Err("目标路径不是普通文件".to_string());
        }
        if offset > metadata.len() {
            return Err("读取位置超过文件大小".to_string());
        }
        let chunk_size = max_bytes.clamp(1, MAX_FILE_READ_BYTES.min(MAX_FILE_CHUNK_BYTES));
        let mut file = File::open(path).map_err(display_io_error)?;
        file.seek(SeekFrom::Start(offset))
            .map_err(display_io_error)?;
        let mut bytes = vec![0; chunk_size as usize];
        let bytes_read = file.read(&mut bytes).map_err(display_io_error)?;
        bytes.truncate(bytes_read);
        let eof = offset.saturating_add(bytes_read as u64) >= metadata.len();
        Ok((bytes, eof, metadata.len()))
    }

    pub fn write_file_chunk(
        &self,
        relative_path: &str,
        offset: u64,
        truncate: bool,
        bytes: &[u8],
    ) -> Result<(), String> {
        if bytes.len() > MAX_FILE_CHUNK_BYTES as usize {
            return Err("单次写入超过 1 MiB".to_string());
        }
        if truncate && offset != 0 {
            return Err("截断写入必须从文件开头开始".to_string());
        }
        let path = self.resolve_new_or_existing(relative_path)?;
        let current_length = fs::metadata(&path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        if !truncate && offset > current_length {
            return Err("写入位置不能跳过文件现有内容".to_string());
        }
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(truncate);
        let mut file = options.open(path).map_err(display_io_error)?;
        file.seek(SeekFrom::Start(offset))
            .map_err(display_io_error)?;
        file.write_all(bytes).map_err(display_io_error)
    }

    pub fn create_directory(&self, relative_path: &str) -> Result<(), String> {
        let path = self.resolve_new_path(relative_path)?;
        fs::create_dir(path).map_err(display_io_error)
    }

    pub fn rename(&self, relative_path: &str, new_relative_path: &str) -> Result<(), String> {
        let source = self.resolve_existing_non_root(relative_path)?;
        let destination = self.resolve_new_path(new_relative_path)?;
        match fs::symlink_metadata(&destination) {
            Ok(_) => return Err("目标名称已经存在".to_string()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(display_io_error(error)),
        }
        fs::rename(source, destination).map_err(display_io_error)
    }

    pub fn delete(&self, relative_path: &str, recursive: bool) -> Result<(), String> {
        let path = self.resolve_existing_non_root(relative_path)?;
        let metadata = fs::symlink_metadata(&path).map_err(display_io_error)?;
        if metadata.is_dir() {
            if recursive {
                fs::remove_dir_all(path).map_err(display_io_error)
            } else {
                fs::remove_dir(path).map_err(display_io_error)
            }
        } else {
            fs::remove_file(path).map_err(display_io_error)
        }
    }

    fn resolve_existing(&self, relative_path: &str) -> Result<PathBuf, String> {
        let relative = relative_path_to_path(relative_path)?;
        let candidate = self.root.join(&relative);
        let mut current = self.root.clone();
        for component in relative.components() {
            let Component::Normal(segment) = component else {
                return Err("远程路径包含不安全的路径段".to_string());
            };
            current.push(segment);
            let metadata = fs::symlink_metadata(&current).map_err(display_io_error)?;
            if metadata.file_type().is_symlink() {
                return Err("不允许通过符号链接访问远程工作目录".to_string());
            }
        }
        let resolved = fs::canonicalize(candidate).map_err(display_io_error)?;
        self.ensure_inside_root(&resolved)?;
        Ok(resolved)
    }

    fn resolve_existing_non_root(&self, relative_path: &str) -> Result<PathBuf, String> {
        if relative_path.trim().is_empty() || relative_path == "." {
            return Err("不能对远程工作目录本身执行此操作".to_string());
        }
        self.resolve_existing(relative_path)
    }

    fn resolve_new_path(&self, relative_path: &str) -> Result<PathBuf, String> {
        if relative_path.trim().is_empty() || relative_path == "." {
            return Err("目标路径不能为空".to_string());
        }
        let relative = relative_path_to_path(relative_path)?;
        let parent = relative
            .parent()
            .ok_or_else(|| "目标路径缺少父目录".to_string())?;
        let parent = self.resolve_existing(&path_to_wire(parent))?;
        let name = relative
            .file_name()
            .ok_or_else(|| "目标路径缺少文件名".to_string())?;
        let destination = parent.join(name);
        self.ensure_inside_root(&destination)?;
        match fs::symlink_metadata(&destination) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() {
                    return Err("不允许通过符号链接写入远程工作目录".to_string());
                }
                let resolved = fs::canonicalize(&destination).map_err(display_io_error)?;
                self.ensure_inside_root(&resolved)?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(display_io_error(error)),
        }
        Ok(destination)
    }

    fn resolve_new_or_existing(&self, relative_path: &str) -> Result<PathBuf, String> {
        let path = self.resolve_new_path(relative_path)?;
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err("不允许通过符号链接写入远程工作目录".to_string());
            }
            Ok(metadata) if !metadata.is_file() => {
                return Err("目标路径不是普通文件".to_string());
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(display_io_error(error)),
        }
        Ok(path)
    }

    fn ensure_inside_root(&self, path: &Path) -> Result<(), String> {
        if path.starts_with(&self.root) {
            Ok(())
        } else {
            Err("目标路径超出远程工作目录".to_string())
        }
    }
}

fn relative_path_to_path(relative_path: &str) -> Result<PathBuf, String> {
    if relative_path.is_empty() || relative_path == "." {
        return Ok(PathBuf::new());
    }
    if Path::new(relative_path).is_absolute() {
        return Err("远程路径必须是工作目录内的相对路径".to_string());
    }
    let mut path = PathBuf::new();
    for segment in relative_path.split('/') {
        if segment.is_empty()
            || segment == "."
            || segment == ".."
            || segment.contains('\\')
            || segment.contains(':')
            || segment.contains('\0')
        {
            return Err("远程路径必须是工作目录内的相对路径".to_string());
        }
        let mut components = Path::new(segment).components();
        if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
            return Err("远程路径包含不安全的路径段".to_string());
        }
        path.push(segment);
    }
    Ok(path)
}

fn path_to_wire(path: &Path) -> String {
    path.components()
        .filter_map(|component| match component {
            Component::Normal(value) => Some(value.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn display_io_error(error: std::io::Error) -> String {
    error.to_string()
}

#[cfg(test)]
#[path = "filesystem/tests.rs"]
mod tests;
