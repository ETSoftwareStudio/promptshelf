//! Updates for the desktop app. The app asks GitHub for `latest.json` of the
//! newest release, downloads the installer for this system in the background
//! and checks its signature with the public key in `tauri.conf.json`. Then the
//! sidebar, the menus and Settings → About offer Restart to Update. Nothing is
//! installed until the person clicks it.
//!
//! The request sends no data about the person or their prompts: the address is
//! fixed, and GitHub sees only what any download shows.

mod model;

use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::UpdaterExt;

use crate::commands::AppState;
use model::now;
pub use model::{Answer, EVERY, Memo, Phase, UpdateView, Updates, notes_url};

/// The event that carries an [`UpdateView`] to every window.
pub const EVENT: &str = "update-status";
/// The first automatic check waits this long after start-up.
const FIRST_CHECK: Duration = Duration::from_secs(20);
/// The loop wakes up this often to see if a check is due. The wall clock
/// decides, so a computer that slept checks soon after it wakes up.
const TICK: Duration = Duration::from_secs(10 * 60);

fn auto(app: &AppHandle) -> bool {
    app.state::<AppState>()
        .settings
        .lock()
        .expect("settings lock")
        .check_updates
}

/// Sends the current state to every window and names the menu items.
fn publish(app: &AppHandle) {
    let view = app.state::<Updates>().view(auto(app));
    crate::menu::set_update_label(app, &view);
    let _ = app.emit(EVENT, &view);
}

/// The plugin's errors in words for the person.
pub fn explain(e: &tauri_plugin_updater::Error) -> String {
    use tauri_plugin_updater::Error as E;
    match e {
        E::TargetNotFound(_) | E::TargetsNotFound(_) => {
            "The newest release has no update for this system yet.".into()
        }
        E::ReleaseNotFound => "GitHub has no update information yet.".into(),
        E::Reqwest(_) => format!("Could not reach GitHub ({e})."),
        _ => e.to_string(),
    }
}

/// Checks for an update and downloads it. A manual check also offers a
/// version that was skipped, and shows its errors; an automatic check only
/// logs them, because a computer is often offline.
pub async fn check(app: &AppHandle, manual: bool) {
    let updates = app.state::<Updates>();
    {
        let mut s = updates.lock();
        if matches!(s.phase, Phase::Checking | Phase::Downloading) {
            return;
        }
        // A downloaded update stays ready; there is nothing more to fetch.
        if s.phase == Phase::Ready {
            if manual {
                s.later = None;
                s.memo.skipped = None;
                s.memo.save();
            }
            drop(s);
            publish(app);
            return;
        }
        s.phase = Phase::Checking;
        s.error = None;
    }
    publish(app);

    let found = match app.updater() {
        Ok(updater) => updater.check().await,
        Err(e) => Err(e),
    };
    let update = match found {
        Ok(found) => {
            let mut s = updates.lock();
            s.memo.checked_at = Some(now());
            if manual && found.is_some() {
                s.memo.skipped = None;
            }
            s.memo.save();
            let skipped = found
                .as_ref()
                .is_some_and(|u| s.memo.skipped.as_deref() == Some(u.version.as_str()));
            match found {
                Some(update) if !skipped => {
                    s.phase = Phase::Downloading;
                    s.version = Some(update.version.clone());
                    Some(update)
                }
                _ => {
                    s.phase = Phase::Latest;
                    None
                }
            }
        }
        Err(e) => {
            fail(app, manual, explain(&e));
            return;
        }
    };
    publish(app);
    let Some(update) = update else {
        return;
    };

    match update.download(|_, _| {}, || {}).await {
        Ok(bytes) => {
            let mut s = updates.lock();
            s.phase = Phase::Ready;
            s.ready = Some((update, bytes));
        }
        Err(e) => {
            let message = format!("Could not download the update: {}", explain(&e));
            fail(app, manual, message);
            return;
        }
    }
    publish(app);
}

fn fail(app: &AppHandle, manual: bool, message: String) {
    eprintln!("PromptShelf: update check failed: {message}");
    {
        let updates = app.state::<Updates>();
        let mut s = updates.lock();
        s.version = None;
        if manual {
            s.phase = Phase::Failed;
            s.error = Some(message);
        } else {
            s.phase = Phase::Idle;
        }
    }
    publish(app);
}

/// Installs the downloaded update and starts the new version. On Windows the
/// installer quits the app itself.
pub fn install(app: &AppHandle) -> Result<(), String> {
    let ready = app.state::<Updates>().lock().ready.clone();
    let Some((update, bytes)) = ready else {
        return Err("No update is ready. Check for updates first.".into());
    };
    if let Err(e) = update.install(&bytes) {
        let message = format!("Could not install the update: {}", explain(&e));
        {
            let updates = app.state::<Updates>();
            updates.lock().error = Some(message.clone());
        }
        publish(app);
        return Err(message);
    }
    app.restart();
}

/// Saves an answer from the sidebar card.
pub fn answer(app: &AppHandle, answer: Answer) {
    {
        let updates = app.state::<Updates>();
        let mut s = updates.lock();
        let version = s.version.clone();
        match answer {
            Answer::Later => s.later = version,
            Answer::Skip => {
                s.memo.skipped = version;
                s.memo.save();
            }
        }
    }
    publish(app);
}

/// Checks soon after start-up, then every six hours, while Settings allows
/// it. Development builds check only when asked.
pub fn start(app: &AppHandle) {
    if cfg!(debug_assertions) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(FIRST_CHECK);
        let mut first = true;
        loop {
            let due = first || app.state::<Updates>().lock().memo.due(now());
            if auto(&app) && due {
                tauri::async_runtime::block_on(check(&app, false));
            }
            first = false;
            std::thread::sleep(TICK);
        }
    });
}
