//! What the updater knows: the phase of this run, the view for the UI and
//! the answers it remembers between runs.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use promptshelf_core::{config, fsutil};
use serde::{Deserialize, Serialize};
use tauri_plugin_updater::Update;

use crate::about::REPO;

/// Automatic checks are at least this far apart, in seconds.
pub const EVERY: u64 = 6 * 60 * 60;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    /// No check in this run yet, or the last automatic check failed.
    #[default]
    Idle,
    Checking,
    /// The last check found no newer version.
    Latest,
    Downloading,
    /// The installer is downloaded and its signature checked.
    Ready,
    /// A check, a download or an install failed. `error` says why.
    Failed,
}

/// What Settings → About, the sidebar card and the menus show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateView {
    pub current: String,
    pub phase: Phase,
    /// The new version, while it downloads and when it is ready.
    pub version: Option<String>,
    /// The release notes of the new version on GitHub.
    pub notes_url: Option<String>,
    pub error: Option<String>,
    /// True when the sidebar card asks: ready, not skipped, not put off.
    pub offer: bool,
    /// Settings → Check for updates automatically.
    pub auto: bool,
    /// Unix seconds of the last check that got an answer.
    pub checked_at: Option<u64>,
}

/// The answers on the sidebar card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Answer {
    /// Hides the card until the app starts again.
    Later,
    /// Never offers this version again. A newer one is offered.
    Skip,
}

/// What the app remembers between runs, in `desktop-updates.json` in the
/// state folder.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Memo {
    /// The version Skip This Version was clicked for.
    pub skipped: Option<String>,
    /// Unix seconds of the last check that got an answer.
    pub checked_at: Option<u64>,
}

impl Memo {
    fn path() -> PathBuf {
        config::state_dir().join("desktop-updates.json")
    }

    /// A missing or broken file starts again from nothing.
    pub fn load() -> Self {
        std::fs::read(Self::path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub(super) fn save(&self) {
        if let Ok(bytes) = serde_json::to_vec_pretty(self) {
            let _ = fsutil::write_atomic(&Self::path(), &bytes);
        }
    }

    /// True when an automatic check is due.
    pub fn due(&self, now: u64) -> bool {
        self.checked_at.is_none_or(|t| now >= t + EVERY || now < t)
    }
}

/// The update state of this run. The app manages one.
#[derive(Default)]
pub struct Updates {
    inner: Mutex<Inner>,
}

#[derive(Default)]
pub(super) struct Inner {
    pub(super) phase: Phase,
    pub(super) version: Option<String>,
    pub(super) error: Option<String>,
    /// The update and its installer, once downloaded and checked.
    pub(super) ready: Option<(Update, Vec<u8>)>,
    /// Later was clicked for this version.
    pub(super) later: Option<String>,
    pub(super) memo: Memo,
}

impl Updates {
    pub fn new() -> Self {
        Updates {
            inner: Mutex::new(Inner {
                memo: Memo::load(),
                ..Default::default()
            }),
        }
    }

    pub(super) fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().expect("updates lock")
    }

    pub fn view(&self, auto: bool) -> UpdateView {
        let s = self.lock();
        view_of(&s, auto)
    }
}

fn view_of(s: &Inner, auto: bool) -> UpdateView {
    let shown = matches!(s.phase, Phase::Downloading | Phase::Ready);
    let version = s.version.clone().filter(|_| shown);
    UpdateView {
        current: crate::about::VERSION.into(),
        phase: s.phase,
        notes_url: version.as_deref().map(notes_url),
        offer: s.phase == Phase::Ready
            && s.version.is_some()
            && s.version != s.memo.skipped
            && s.version != s.later,
        version,
        error: s.error.clone(),
        auto,
        checked_at: s.memo.checked_at,
    }
}

/// The release page of a version.
pub fn notes_url(version: &str) -> String {
    format!("{REPO}/releases/tag/v{version}")
}

pub(super) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
#[path = "../tests/updates.rs"]
mod tests;
