use super::*;

#[test]
fn only_a_newer_release_counts() {
    assert!(newer("v0.6.0", "0.5.9"));
    assert!(newer("1.0.0", "0.9.9"));
    assert!(newer("v0.5.10", "0.5.9"));
    assert!(!newer("v0.5.0", "0.5.0"));
    assert!(!newer("v0.4.9", "0.5.0"));
    // Pre-releases and junk are never offered.
    assert!(!newer("v0.6.0-rc.1", "0.5.0"));
    assert!(!newer("latest", "0.5.0"));
    assert!(!newer("", "0.5.0"));
}

#[test]
fn the_tag_comes_from_githubs_json() {
    assert_eq!(
        tag_name(r#"{"tag_name":"v0.6.0","name":"v0.6.0"}"#).as_deref(),
        Some("v0.6.0")
    );
    assert_eq!(tag_name(""), None);
    assert_eq!(tag_name(r#"{"tag_name":"v0.6"#), None);
    assert_eq!(tag_name(r#"{"message":"Not Found"}"#), None);
}

#[test]
fn the_hint_follows_the_install() {
    let hint = |p: &str| upgrade_hint(Path::new(p));
    assert_eq!(
        hint("/opt/homebrew/Cellar/promptshelf/0.5.0/bin/shelf"),
        "Update with: brew upgrade promptshelf"
    );
    assert_eq!(
        hint("/home/linuxbrew/.linuxbrew/Cellar/promptshelf/0.5.0/bin/shelf"),
        "Update with: brew upgrade promptshelf"
    );
    assert_eq!(
        hint("/Users/a/Library/Caches/promptshelf/0.5.0/aarch64-apple-darwin/shelf"),
        "Update with: npm install -g promptshelf-cli@latest"
    );
    assert_eq!(
        hint(r"C:\Users\a\AppData\Local\promptshelf\0.5.0\x86_64-pc-windows-msvc\shelf.exe"),
        "Update with: npm install -g promptshelf-cli@latest"
    );
    assert_eq!(
        hint("/Users/a/.cargo/bin/shelf"),
        "Update with: cargo install promptshelf"
    );
    assert_eq!(
        hint("/Applications/PromptShelf.app/Contents/MacOS/promptshelf-desktop"),
        "Update the PromptShelf app: Check for Updates in its menu."
    );
    assert_eq!(
        hint("/usr/bin/promptshelf-desktop"),
        "Update the PromptShelf app: Check for Updates in its menu."
    );
    assert_eq!(
        hint("/usr/local/bin/shelf"),
        format!("Download it from {RELEASES}")
    );
}

#[test]
fn the_message_names_both_versions() {
    let m = message("v9.0.0", Path::new("/Users/a/.cargo/bin/shelf"));
    assert_eq!(
        m,
        format!("shelf 9.0.0 is out (you have {VERSION}). Update with: cargo install promptshelf")
    );
}

#[test]
fn a_check_is_due_once_a_day() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("latest-release.json");
    let now = SystemTime::now();
    assert!(stale(&cache, now), "a missing file is stale");
    std::fs::write(&cache, "{}").unwrap();
    assert!(!stale(&cache, now + Duration::from_secs(60)));
    assert!(stale(&cache, now + DAY + Duration::from_secs(60)));
}
