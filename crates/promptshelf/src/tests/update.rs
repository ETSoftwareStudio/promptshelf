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
        "To upgrade, run: brew upgrade promptshelf"
    );
    assert_eq!(
        hint("/home/linuxbrew/.linuxbrew/Cellar/promptshelf/0.5.0/bin/shelf"),
        "To upgrade, run: brew upgrade promptshelf"
    );
    assert_eq!(
        hint("/Users/a/Library/Caches/promptshelf/0.5.0/aarch64-apple-darwin/shelf"),
        "To upgrade, run: npm install -g promptshelf-cli@latest"
    );
    assert_eq!(
        hint(r"C:\Users\a\AppData\Local\promptshelf\0.5.0\x86_64-pc-windows-msvc\shelf.exe"),
        "To upgrade, run: npm install -g promptshelf-cli@latest"
    );
    assert_eq!(
        hint("/Users/a/.cargo/bin/shelf"),
        "To upgrade, run: cargo install promptshelf"
    );
    assert_eq!(
        hint("/Applications/PromptShelf.app/Contents/MacOS/promptshelf-desktop"),
        "To upgrade, open PromptShelf and choose Check for Updates."
    );
    assert_eq!(
        hint("/usr/bin/promptshelf-desktop"),
        "To upgrade, open PromptShelf and choose Check for Updates."
    );
    assert_eq!(
        hint("/usr/local/bin/shelf"),
        "To upgrade, download it from the release page:"
    );
}

#[test]
fn the_message_follows_ghs_layout() {
    let m = message("v9.0.0", Path::new("/Users/a/.cargo/bin/shelf"), false);
    assert_eq!(
        m,
        format!(
            "\nA new release of shelf is available: {VERSION} → 9.0.0\n\
             To upgrade, run: cargo install promptshelf\n\
             https://github.com/ETSoftwareStudio/promptshelf/releases/tag/v9.0.0\n"
        )
    );
}

#[test]
fn color_paints_the_lines_and_no_color_does_not() {
    let painted = message("9.0.0", Path::new("/usr/local/bin/shelf"), true);
    assert!(painted.contains("\x1b[33mA new release of shelf is available:\x1b[0m"));
    assert!(painted.contains("\x1b[36m9.0.0\x1b[0m"));
    assert!(!message("9.0.0", Path::new("/usr/local/bin/shelf"), false).contains('\x1b'));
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
