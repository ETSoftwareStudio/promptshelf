//! The native menu bar and the tray icon with its menu.

use tauri::image::Image;
use tauri::menu::{Menu, MenuBuilder, MenuEvent, MenuItemBuilder, MenuItemKind, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::updates::{self, Phase, UpdateView};
use crate::{about, windows};

/// Menu item IDs. The UI gets the ones it handles as a "menu" event.
pub const NEW_PROMPT: &str = "new-prompt";
pub const SYNC: &str = "sync";
pub const FIND: &str = "find";
pub const TOGGLE_SIDEBAR: &str = "toggle-sidebar";
const VIEW: &str = "view";
const SETTINGS: &str = "settings";
const LIBRARY: &str = "library";
const PANEL: &str = "panel";
const QUIT: &str = "quit";
const ABOUT: &str = "about";
const GITHUB: &str = "github";
const REPORT: &str = "report";
/// Check for Updates…, or Restart to Update once an update is ready.
const UPDATES: &str = "updates";
const TRAY: &str = "main";

pub fn app_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let settings = MenuItemBuilder::with_id(SETTINGS, "Settings…")
        .accelerator("CmdOrCtrl+,")
        .build(app)?;
    // Opens Settings → About, not the bare system dialog.
    let about = MenuItemBuilder::with_id(ABOUT, "About PromptShelf").build(app)?;
    let check = MenuItemBuilder::with_id(UPDATES, CHECK_LABEL).build(app)?;
    let quit = MenuItemBuilder::with_id(QUIT, "Quit PromptShelf")
        .accelerator("CmdOrCtrl+Q")
        .build(app)?;
    let new_prompt = MenuItemBuilder::with_id(NEW_PROMPT, "New Prompt")
        .accelerator("CmdOrCtrl+N")
        .build(app)?;
    let find = MenuItemBuilder::with_id(FIND, "Find")
        .accelerator("CmdOrCtrl+F")
        .build(app)?;
    let sync = MenuItemBuilder::with_id(SYNC, "Sync Now").build(app)?;

    let mut menu = MenuBuilder::new(app);
    if cfg!(target_os = "macos") {
        let app_sub = SubmenuBuilder::new(app, "PromptShelf")
            .item(&about)
            .item(&check)
            .separator()
            .item(&settings)
            .separator()
            .services()
            .separator()
            .hide()
            .hide_others()
            .show_all()
            .separator()
            .item(&quit)
            .build()?;
        menu = menu.item(&app_sub);
    }
    let mut file = SubmenuBuilder::new(app, "File")
        .item(&new_prompt)
        .item(&sync)
        .separator()
        .close_window();
    if !cfg!(target_os = "macos") {
        file = file.separator().item(&settings).separator().item(&quit);
    }
    let edit = SubmenuBuilder::new(app, "Edit")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .separator()
        .item(&find)
        .build()?;
    // The library window says whether its sidebar shows (`set_sidebar_label`).
    let sidebar = MenuItemBuilder::with_id(TOGGLE_SIDEBAR, "Hide Sidebar")
        .accelerator(if cfg!(target_os = "macos") {
            "Ctrl+Cmd+S"
        } else {
            "Ctrl+Alt+S"
        })
        .build(app)?;
    let view = SubmenuBuilder::with_id(app, VIEW, "View")
        .item(&sidebar)
        .separator()
        .fullscreen()
        .build()?;
    let window = SubmenuBuilder::new(app, "Window")
        .minimize()
        .item(
            &MenuItemBuilder::with_id(LIBRARY, "Library")
                .accelerator("CmdOrCtrl+0")
                .build(app)?,
        )
        .item(&MenuItemBuilder::with_id(PANEL, "Quick Panel").build(app)?)
        .build()?;
    let mut help = SubmenuBuilder::new(app, "Help")
        .item(&MenuItemBuilder::with_id(GITHUB, "PromptShelf on GitHub").build(app)?)
        .item(&MenuItemBuilder::with_id(REPORT, "Report a Problem…").build(app)?);
    if !cfg!(target_os = "macos") {
        help = help.separator().item(&check).item(&about);
    }
    menu.item(&file.build()?)
        .item(&edit)
        .item(&view)
        .item(&window)
        .item(&help.build()?)
        .build()
}

const CHECK_LABEL: &str = "Check for Updates…";

/// The update item's name: Restart to Update once an update is ready.
fn update_label(view: &UpdateView) -> String {
    match (&view.phase, &view.version) {
        (Phase::Ready, Some(v)) => format!("Restart to Update to {v}"),
        _ => CHECK_LABEL.into(),
    }
}

/// Renames the update item in the menu bar and the tray menu.
pub fn set_update_label(app: &AppHandle, view: &UpdateView) {
    let text = update_label(view);
    let mut items = Vec::new();
    if let Some(menu) = app.menu() {
        items.extend(menu.items().unwrap_or_default());
    }
    while let Some(item) = items.pop() {
        match item {
            MenuItemKind::Submenu(sub) => items.extend(sub.items().unwrap_or_default()),
            MenuItemKind::MenuItem(item) if item.id().as_ref() == UPDATES => {
                let _ = item.set_text(&text);
            }
            _ => {}
        }
    }
    if let Some(item) = app
        .state::<TrayMenu>()
        .0
        .lock()
        .expect("tray menu lock")
        .as_ref()
    {
        let _ = item.set_text(&text);
    }
}

/// The tray menu's update item, kept to rename it.
#[derive(Default)]
pub struct TrayMenu(pub std::sync::Mutex<Option<tauri::menu::MenuItem<tauri::Wry>>>);

/// Names the View menu's sidebar item for what it does next.
pub fn set_sidebar_label<R: Runtime>(app: &AppHandle<R>, shown: bool) -> tauri::Result<()> {
    let Some(MenuItemKind::Submenu(view)) = app.menu().and_then(|m| m.get(VIEW)) else {
        return Ok(());
    };
    if let Some(MenuItemKind::MenuItem(item)) = view.get(TOGGLE_SIDEBAR) {
        item.set_text(if shown {
            "Hide Sidebar"
        } else {
            "Show Sidebar"
        })?;
    }
    Ok(())
}

/// Handles a click on the menu bar or the tray menu.
pub fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        SETTINGS => windows::show_settings(app),
        LIBRARY => windows::show_library(app),
        PANEL => windows::show_panel(app, None),
        QUIT => app.exit(0),
        ABOUT => {
            windows::show_settings(app);
            let _ = app.emit_to(windows::SETTINGS, "settings-tab", "about");
        }
        GITHUB => {
            let _ = about::open(about::REPO);
        }
        REPORT => {
            let _ = about::open(&about::issue_url());
        }
        UPDATES => {
            let ready = app.state::<updates::Updates>().view(true).phase == Phase::Ready;
            if ready && updates::install(app).is_ok() {
                return;
            }
            windows::show_settings(app);
            let _ = app.emit_to(windows::SETTINGS, "settings-tab", "about");
            let app = app.clone();
            tauri::async_runtime::spawn(async move { updates::check(&app, true).await });
        }
        id @ (NEW_PROMPT | FIND | TOGGLE_SIDEBAR) => {
            windows::show_library(app);
            let _ = app.emit_to(windows::LIBRARY, "menu", id);
        }
        SYNC => {
            let _ = app.emit_to(windows::LIBRARY, "menu", SYNC);
        }
        _ => {}
    }
}

/// The tray icon. A left click opens the panel; the menu has the rest. Linux
/// trays only show the menu, so the menu opens the panel too.
pub fn tray(app: &AppHandle) -> tauri::Result<()> {
    let check = MenuItemBuilder::with_id(UPDATES, CHECK_LABEL).build(app)?;
    let menu = MenuBuilder::new(app)
        .item(&MenuItemBuilder::with_id(PANEL, "Quick Panel").build(app)?)
        .item(&MenuItemBuilder::with_id(LIBRARY, "Open Library").build(app)?)
        .item(&MenuItemBuilder::with_id(SYNC, "Sync Now").build(app)?)
        .item(&MenuItemBuilder::with_id(SETTINGS, "Settings…").build(app)?)
        .item(&check)
        .separator()
        .item(&MenuItemBuilder::with_id(QUIT, "Quit PromptShelf").build(app)?)
        .build()?;
    *app.state::<TrayMenu>().0.lock().expect("tray menu lock") = Some(check);
    let icon = Image::from_bytes(include_bytes!("../icons/tray.png"))?;
    TrayIconBuilder::with_id(TRAY)
        .icon(icon)
        .icon_as_template(true)
        .tooltip("PromptShelf")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu_event)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                ..
            } = event
            {
                windows::toggle_panel(tray.app_handle(), Some(rect));
            }
        })
        .build(app)?;
    Ok(())
}
