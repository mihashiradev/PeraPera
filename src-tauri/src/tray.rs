//! The Windows tray and macOS menu bar icon: the only way into settings.

use crate::i18n::{Text, Ui};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewWindowBuilder, Wry,
};

const ID: &str = "main";

fn menu(app: &AppHandle, ui: Ui) -> tauri::Result<Menu<Wry>> {
    let item = |id, text: Text| MenuItem::with_id(app, id, text.get(ui), true, None::<&str>);
    Menu::with_items(
        app,
        &[
            &item("settings", Text::Settings)?,
            &item("quit", Text::Quit)?,
        ],
    )
}

pub fn translate(app: &AppHandle, ui: Ui) -> tauri::Result<()> {
    match app.tray_by_id(ID) {
        Some(tray) => tray.set_menu(Some(menu(app, ui)?)),
        None => Ok(()),
    }
}

pub fn create(app: &AppHandle, ui: Ui) -> tauri::Result<()> {
    TrayIconBuilder::with_id(ID)
        .icon(tauri::include_image!("icons/32x32.png"))
        .tooltip("PeraPera")
        .menu(&menu(app, ui)?)
        // On macOS a left click customarily opens the menu; on Windows it opens settings.
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(|app, event| match event.id().as_ref() {
            "settings" => open_settings(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                if cfg!(not(target_os = "macos")) {
                    open_settings(tray.app_handle());
                }
            }
        })
        .build(app)?;
    Ok(())
}

/// The window is created on demand and destroyed on close to save memory.
pub fn open_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }
    let app = app.clone();
    // Creating a window inside an event handler deadlocks WebView2, hence the thread.
    std::thread::spawn(move || {
        let config = app.config().app.windows.iter().find(|w| w.label == "main");
        let result = config
            .ok_or(tauri::Error::WindowNotFound)
            .and_then(|c| WebviewWindowBuilder::from_config(&app, c)?.build());
        match result {
            Ok(window) => {
                let _ = window.set_focus();
            }
            Err(e) => eprintln!("failed to open settings: {e}"),
        }
    });
}
