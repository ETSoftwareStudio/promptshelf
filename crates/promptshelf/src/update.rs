//! A one-line notice when a newer `shelf` is out, with the command that
//! updates it the way it was installed.
//!
//! `shelf` never replaces itself: Homebrew, npm and cargo keep track of the
//! files they install. Once a day, a `curl` in the background saves GitHub's
//! answer about the newest release in the state folder. The next run reads
//! that file, so a command never waits for the network.
//!
//! The notice goes to stderr, and only for a person at a terminal. Agents,
//! scripts, `--json`, `shelf mcp` and CI never see it. `SHELF_NO_UPDATE_CHECK=1`
//! turns it off. The request sends nothing about the person or their prompts.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use promptshelf_core::config;

/// Turns the check and the notice off.
pub const OFF_ENV: &str = "SHELF_NO_UPDATE_CHECK";
const URL: &str = "https://api.github.com/repos/ETSoftwareStudio/promptshelf/releases/latest";
const RELEASE_TAG: &str = "https://github.com/ETSoftwareStudio/promptshelf/releases/tag/";
const DAY: Duration = Duration::from_secs(86_400);
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Prints the notice when a newer version is known, and starts a new check
/// when the last one is a day old. Call it after the command's own output.
pub fn notify(json: bool, agent: bool) {
    if json || agent || turned_off() || !std::io::stderr().is_terminal() {
        return;
    }
    let cache = cache_path();
    if let Some(latest) = std::fs::read_to_string(&cache)
        .ok()
        .and_then(|t| tag_name(&t))
        .filter(|tag| newer(tag, VERSION))
    {
        let exe = std::env::current_exe()
            .and_then(|p| p.canonicalize())
            .unwrap_or_default();
        let color = std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
        eprint!("{}", message(&latest, &exe, color));
    }
    if stale(&cache, SystemTime::now()) {
        refresh(&cache);
    }
}

fn turned_off() -> bool {
    let set = |name: &str| std::env::var(name).is_ok_and(|v| !v.is_empty() && v != "0");
    set(OFF_ENV) || set("CI")
}

fn cache_path() -> PathBuf {
    config::state_dir().join("latest-release.json")
}

/// The notice, after a blank line, in the layout `gh` uses:
///
/// ```text
/// A new release of shelf is available: 0.5.0 → 0.6.0
/// To upgrade, run: brew upgrade promptshelf
/// https://github.com/ETSoftwareStudio/promptshelf/releases/tag/v0.6.0
/// ```
///
/// `color` adds yellow and cyan, as `gh` does. `NO_COLOR` turns it off.
pub fn message(latest: &str, exe: &Path, color: bool) -> String {
    let tag = format!("v{}", latest.trim_start_matches('v'));
    let paint = |code: &str, text: &str| {
        if color {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    };
    let versions = format!("{} → {}", paint("36", VERSION), paint("36", &tag[1..]));
    format!(
        "\n{} {versions}\n{}\n{}\n",
        paint("33", "A new release of shelf is available:"),
        upgrade_hint(exe),
        paint("33", &format!("{RELEASE_TAG}{tag}")),
    )
}

/// How to update, from where the binary is.
pub fn upgrade_hint(exe: &Path) -> String {
    let path = exe.to_string_lossy().replace('\\', "/");
    let parts: Vec<&str> = path.split('/').collect();
    let npm = parts
        .windows(3)
        .any(|w| w[0] == "promptshelf" && version_of(w[1]).is_some() && w[2].contains('-'));
    if path.contains("/Cellar/") || path.contains("/linuxbrew/") {
        "To upgrade, run: brew upgrade promptshelf".into()
    } else if npm {
        "To upgrade, run: npm install -g promptshelf-cli@latest".into()
    } else if path.contains("/.cargo/bin/") {
        "To upgrade, run: cargo install promptshelf".into()
    } else if path.contains(".app/Contents/MacOS/")
        || exe.file_stem().is_some_and(|n| n == "promptshelf-desktop")
    {
        "To upgrade, open PromptShelf and choose Check for Updates.".into()
    } else {
        "To upgrade, download it from the release page:".into()
    }
}

/// The `tag_name` of GitHub's release JSON.
pub fn tag_name(json: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    value.get("tag_name")?.as_str().map(String::from)
}

/// `1.2.3` from `v1.2.3` or `1.2.3`. A pre-release (`1.2.3-rc.1`) is not one.
fn version_of(text: &str) -> Option<(u64, u64, u64)> {
    let mut parts = text.trim_start_matches('v').split('.');
    let mut next = || parts.next()?.parse::<u64>().ok();
    let version = (next()?, next()?, next()?);
    parts.next().is_none().then_some(version)
}

/// True when `tag` is a newer release than `current`.
pub fn newer(tag: &str, current: &str) -> bool {
    matches!((version_of(tag), version_of(current)), (Some(t), Some(c)) if t > c)
}

/// True when the saved answer is missing or a day old.
fn stale(cache: &Path, now: SystemTime) -> bool {
    let modified = std::fs::metadata(cache).and_then(|m| m.modified());
    match modified {
        Ok(t) => now.duration_since(t).is_ok_and(|age| age >= DAY),
        Err(_) => true,
    }
}

/// Starts `curl` in the background and returns at once. The file's time is
/// set first, so an offline computer tries again only the next day.
fn refresh(cache: &Path) {
    if let Some(dir) = cache.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let touched = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(cache)
        .and_then(|f| f.set_modified(SystemTime::now()));
    if touched.is_err() {
        return;
    }
    let _ = Command::new("curl")
        .args(["-fsSL", "--max-time", "10"])
        .args(["-H", "Accept: application/vnd.github+json"])
        .arg("-o")
        .arg(cache)
        .arg(URL)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

#[cfg(test)]
#[path = "tests/update.rs"]
mod tests;
