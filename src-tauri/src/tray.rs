//! Icon in the notification area. Closing the window only hides it,
//! so the services keep running; "Quit" in the tray menu ends Anvil.

use serde::Deserialize;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_opener::OpenerExt;

use crate::rig::Rig;

const ID: &str = "main";

/// Menu texts; the UI sends them in the current language.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Labels {
    show: String,
    start_all: String,
    stop_all: String,
    open_site: String,
    open_pma: String,
    #[serde(default)]
    open_adminer: String,
    open_mail: String,
    quit: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            show: tr!("Anvil öffnen", "Open Anvil"),
            start_all: tr!("Alle starten", "Start all"),
            stop_all: tr!("Alle stoppen", "Stop all"),
            open_site: tr!("localhost öffnen", "Open localhost"),
            open_pma: tr!("phpMyAdmin öffnen", "Open phpMyAdmin"),
            open_adminer: tr!("Adminer öffnen", "Open Adminer"),
            open_mail: tr!("Mailpit öffnen", "Open Mailpit"),
            quit: tr!("Anvil beenden", "Quit Anvil"),
        }
    }
}

fn menu(app: &AppHandle, l: &Labels) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    Menu::with_items(
        app,
        &[
            &item("show", &l.show)?,
            &PredefinedMenuItem::separator(app)?,
            &item("start_all", &l.start_all)?,
            &item("stop_all", &l.stop_all)?,
            &PredefinedMenuItem::separator(app)?,
            &item("open_site", &l.open_site)?,
            &item("open_pma", &l.open_pma)?,
            &item("open_adminer", if l.open_adminer.is_empty() { "Adminer" } else { &l.open_adminer })?,
            &item("open_mail", &l.open_mail)?,
            &PredefinedMenuItem::separator(app)?,
            &item("quit", &l.quit)?,
        ],
    )
}

pub fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn open(app: &AppHandle, url: String) {
    let _ = app.opener().open_url(url, None::<&str>);
}

fn on_menu(app: &AppHandle, id: &str) {
    let Some(rig) = app.try_state::<Rig>() else {
        return;
    };
    let s = rig.settings();
    let site = if s.http_port == 80 {
        "http://localhost".to_string()
    } else {
        format!("http://localhost:{}", s.http_port)
    };
    match id {
        "show" => show_window(app),
        "start_all" => rig.start_all(),
        "stop_all" => rig.stop_all(),
        "open_site" => open(app, format!("{site}/")),
        "open_pma" => open(app, format!("{site}/phpmyadmin/")),
        "open_adminer" => open(app, format!("{site}/adminer/")),
        "open_mail" => open(app, format!("http://localhost:{}/", s.mail_ui_port)),
        "quit" => {
            if !crate::files::hold_quit(app) {
                app.exit(0)
            }
        }
        _ => {}
    }
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let mut builder = TrayIconBuilder::with_id(ID)
        .menu(&menu(app, &Labels::default())?)
        .tooltip("Anvil")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| on_menu(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

pub fn update(app: &AppHandle, labels: Labels, tooltip: &str) -> Result<(), String> {
    let tray = app.tray_by_id(ID).ok_or_else(|| tr!("Kein Tray-Symbol", "No tray icon"))?;
    let menu = menu(app, &labels).map_err(|e| e.to_string())?;
    tray.set_menu(Some(menu)).map_err(|e| e.to_string())?;
    tray.set_tooltip(Some(tooltip)).map_err(|e| e.to_string())
}
