//! Commands for updates: Settings → About and the sidebar card.

use tauri::{AppHandle, Manager};

use super::{AppState, CmdResult};
use crate::updates::{self, Answer, UpdateView, Updates};

fn view(app: &AppHandle) -> UpdateView {
    let auto = app
        .state::<AppState>()
        .settings
        .lock()
        .expect("settings lock")
        .check_updates;
    app.state::<Updates>().view(auto)
}

#[tauri::command]
pub async fn update_status(app: AppHandle) -> CmdResult<UpdateView> {
    Ok(view(&app))
}

/// Checks now, also for a skipped version. The result comes back here and as
/// an `update-status` event.
#[tauri::command]
pub async fn check_updates(app: AppHandle) -> CmdResult<UpdateView> {
    updates::check(&app, true).await;
    Ok(view(&app))
}

/// Installs the downloaded update and restarts the app.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> CmdResult<()> {
    updates::install(&app)
}

#[tauri::command]
pub async fn answer_update(app: AppHandle, answer: Answer) -> CmdResult<UpdateView> {
    updates::answer(&app, answer);
    Ok(view(&app))
}
