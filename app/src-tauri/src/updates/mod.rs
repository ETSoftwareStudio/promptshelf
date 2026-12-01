//! Updates for the desktop app. The app asks GitHub for `latest.json` of the
//! newest release, downloads the installer for this system in the background
//! and checks its signature with the public key in `tauri.conf.json`. Then the
//! sidebar, the menus and Settings → About offer Restart to Update. Nothing is
//! installed until the person clicks it.
//!
//! The request sends no data about the person or their prompts: the address is
//! fixed, and GitHub sees only what any download shows.

mod model;

pub use model::{Answer, EVERY, Memo, Phase, UpdateView, Updates, notes_url};
