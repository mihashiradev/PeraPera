//! Everything system-specific: keyboard hook, typing into other windows, the focused window.

#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_os = "macos", path = "macos.rs")]
mod system;

pub use system::{accessibility_granted, elevated, listen, restart_elevated, wait_for_predecessor};

/// Tells a restarted copy which process it replaces.
pub const REPLACES: &str = "--replaces=";

/// Key event handler: name, pressed or not, whether the mouse was clicked. `true` swallows the event.
pub type OnKey = Box<dyn FnMut(&str, bool, bool) -> bool + Send>;

/// A file instead of the microphone (`PERAPERA_WAV`, debug builds only). In this mode the app does
/// not listen to keys or type into windows; it prints every edit to the console.
pub fn wav() -> Option<std::ffi::OsString> {
    if cfg!(debug_assertions) {
        std::env::var_os("PERAPERA_WAV")
    } else {
        None
    }
}

/// Erases `back` characters and types `text`.
pub fn type_text(back: usize, text: &str) {
    if wav().is_some() {
        println!("-{back} +{text:?}");
    } else {
        system::type_text(back, text);
    }
}

/// The window that will receive the input.
pub fn focus() -> isize {
    if wav().is_some() {
        0
    } else {
        system::focus()
    }
}

/// Whether keys are held that would turn a typed letter into a command.
pub fn modifiers_down() -> bool {
    wav().is_none() && system::modifiers_down()
}

/// Whether a mouse button is down now or was pressed since the previous call.
pub fn mouse_clicked() -> bool {
    wav().is_none() && system::mouse_clicked()
}
