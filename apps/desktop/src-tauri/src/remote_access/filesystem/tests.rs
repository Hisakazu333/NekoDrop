use super::*;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEST_DIRECTORY: AtomicU64 = AtomicU64::new(1);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new(label: &str) -> Self {
        let sequence = NEXT_TEST_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "nekodrop-remote-fs-{label}-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn file_operations_stay_inside_selected_workspace_root() {
    let directory = TestDirectory::new("operations");
    let filesystem = RemoteFileSystem::open(&directory.0).unwrap();

    assert!(filesystem.list_directory(".").is_ok());
    assert!(filesystem.create_directory("../outside").is_err());
    filesystem.create_directory("src").unwrap();
    filesystem
        .write_file_chunk("src/main.rs", 0, true, b"fn main() {}")
        .unwrap();

    let (entries, truncated) = filesystem.list_directory("src").unwrap();
    assert!(!truncated);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "main.rs");

    let (contents, eof, total_bytes) = filesystem
        .read_file_chunk("src/main.rs", 0, MAX_FILE_READ_BYTES)
        .unwrap();
    assert!(eof);
    assert_eq!(total_bytes, b"fn main() {}".len() as u64);
    assert_eq!(contents, b"fn main() {}");

    filesystem.rename("src/main.rs", "src/lib.rs").unwrap();
    filesystem.delete("src", true).unwrap();
    assert!(!directory.0.join("src").exists());
}

#[cfg(unix)]
#[test]
fn file_operations_reject_symlink_escape() {
    let workspace = TestDirectory::new("symlink-workspace");
    let outside = TestDirectory::new("symlink-outside");
    fs::write(outside.0.join("secret.txt"), "secret").unwrap();
    std::os::unix::fs::symlink(&outside.0, workspace.0.join("linked")).unwrap();
    let filesystem = RemoteFileSystem::open(&workspace.0).unwrap();

    assert!(filesystem.list_directory("linked").is_err());
    assert!(filesystem
        .read_file_chunk("linked/secret.txt", 0, 16)
        .is_err());
}
