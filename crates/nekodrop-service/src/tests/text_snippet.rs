//! Text snippet staging.

use super::*;

#[test]
fn stage_text_snippet_writes_readable_unique_files() {
    let base = std::env::temp_dir().join(format!("nekodrop-svc-test-{}", std::process::id()));
    let first = stage_text_snippet(&base, "hello neko", 1_000_000_000).unwrap();
    let second = stage_text_snippet(&base, "second", 1_000_000_000).unwrap();
    assert_ne!(first, second);
    assert_eq!(std::fs::read_to_string(&first).unwrap(), "hello neko");
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "second");
    assert!(first.to_string_lossy().ends_with(".txt"));
    let _ = std::fs::remove_dir_all(&base);
}
