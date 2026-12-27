mod audio;
mod dictation;
mod gesture;
mod hotkeys;
mod i18n;
mod models;
mod overlay;
mod platform;
mod settings;
mod transcript;
mod tray;

use settings::Settings;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, RwLock};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WindowEvent};

/// State shared between threads.
pub struct Shared {
    pub settings: Arc<RwLock<Settings>>,
    path: PathBuf,
    pub recording: AtomicBool,
    /// Settings are waiting for a new key.
    pub capturing: AtomicBool,
    pub level: Arc<AtomicU32>,
    overlay: Sender<overlay::Cmd>,
}

impl Shared {
    pub fn show(&self, cmd: overlay::Cmd) {
        let _ = self.overlay.send(cmd);
    }
}

#[tauri::command]
fn get_settings(shared: State<Arc<Shared>>) -> Settings {
    shared.settings.read().unwrap().clone()
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    shared: State<Arc<Shared>>,
    settings: Settings,
) -> Result<(), String> {
    settings.save(&shared.path).map_err(|e| e.to_string())?;
    let ui = settings.ui;
    let old = std::mem::replace(&mut *shared.settings.write().unwrap(), settings);
    if old.ui != ui {
        tray::translate(&app, ui).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn capture_key(shared: State<Arc<Shared>>, on: bool) {
    shared.capturing.store(on, Ordering::Relaxed);
}

#[tauri::command]
fn preview_overlay(shared: State<Arc<Shared>>, on: bool) {
    shared.show(overlay::Cmd::Preview(on));
}

#[tauri::command(async)]
fn microphones() -> Vec<audio::Device> {
    audio::devices()
}

#[tauri::command]
fn model_list(app: AppHandle) -> Vec<models::Status> {
    models::status(&app)
}

#[tauri::command(async)]
fn download_model(app: AppHandle, id: String) -> Result<(), String> {
    let mut last = 0;
    models::download(&app, &id, |part| {
        let percent = (part * 100.0) as u32;
        if percent != last {
            last = percent;
            let _ = app.emit("download", (&id, percent));
        }
    })
}

#[tauri::command(async)]
fn delete_model(app: AppHandle, id: String) -> Result<(), String> {
    models::delete(&app, &id)
}

/// On macOS hotkeys and typing do not work without this permission.
#[tauri::command]
fn accessibility(ask: bool) -> bool {
    platform::accessibility_granted(ask)
}

/// `null` where running as administrator makes no difference.
#[tauri::command]
fn elevated() -> Option<bool> {
    platform::elevated()
}

/// `false` if the user refused; otherwise this copy quits and an elevated one takes over.
#[tauri::command(async)]
fn restart_elevated(app: AppHandle) -> bool {
    let accepted = platform::restart_elevated();
    if accepted {
        app.exit(0);
    }
    accepted
}

pub fn run() {
    let replaces = std::env::args().find_map(|a| a.strip_prefix(platform::REPLACES)?.parse().ok());
    if let Some(pid) = replaces {
        platform::wait_for_predecessor(pid);
    }
    tauri::Builder::default()
        // A second launch opens the settings of the first instance.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            tray::open_settings(app)
        }))
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            capture_key,
            preview_overlay,
            microphones,
            model_list,
            download_model,
            delete_model,
            accessibility,
            elevated,
            restart_elevated,
        ])
        .setup(move |app| {
            // Menu bar only, no Dock icon.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let handle = app.handle();

            let path = app.path().app_config_dir()?.join("settings.json");
            let first_run = !path.exists();
            let settings = Arc::new(RwLock::new(Settings::load(&path)));
            let level = Arc::new(AtomicU32::new(0));
            let shared = Arc::new(Shared {
                overlay: overlay::spawn(handle.clone(), settings.clone(), level.clone()),
                settings,
                path,
                recording: AtomicBool::new(false),
                capturing: AtomicBool::new(false),
                level,
            });
            app.manage(shared.clone());

            let ui = shared.settings.read().unwrap().ui;
            tray::create(handle, ui)?;
            if replaces.is_some() {
                // The user restarted from settings: bring them back there.
                tray::open_settings(handle);
            }
            if first_run {
                // No window opens on launch, so explain once what to do.
                shared.show(overlay::Cmd::Notice(i18n::Text::Welcome.get(ui).into()));
                let _ = shared.settings.read().unwrap().save(&shared.path);
            }

            let (tx, rx) = std::sync::mpsc::channel();
            dictation::Dictation::spawn(handle.clone(), shared.clone(), rx);
            if platform::wav().is_some() {
                let _ = tx.send(gesture::Action::Start);
                std::mem::forget(tx); // the channel must live as long as the app
            } else {
                hotkeys::spawn(handle.clone(), shared, tx);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Settings were closed during an overlay preview or key recording.
            if matches!(event, WindowEvent::Destroyed) {
                let shared = window.state::<Arc<Shared>>();
                shared.capturing.store(false, Ordering::Relaxed);
                shared.show(overlay::Cmd::Preview(false));
            }
        })
        .build(tauri::generate_context!())
        .expect("failed to start PeraPera")
        .run(|_, event| {
            // Closing the window does not quit: the app lives in the tray until "Quit".
            if let RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}
