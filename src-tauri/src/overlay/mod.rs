//! The always-on-top overlay. Drawn without a WebView, which would take more memory than the model.

mod draw;
#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_os = "macos", path = "macos.rs")]
mod window;

use crate::i18n::Text;
use crate::settings::Settings;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use tauri::AppHandle;

pub enum Cmd {
    Listen,
    Text(String),
    /// A message that disappears by itself.
    Notice(String),
    /// Preview from settings: the wave moves without a microphone.
    Preview(bool),
    Hide,
}

const FRAME: Duration = Duration::from_millis(50);
const NOTICE: Duration = Duration::from_secs(4);
/// Distance from the edge of the work area, in logical pixels.
const MARGIN: f64 = 16.0;

enum View {
    Listen(String),
    Notice(String, Instant),
    Preview(Instant),
}

/// `level` is the microphone loudness, 0..1 as f32 bits.
pub fn spawn(
    app: AppHandle,
    settings: Arc<RwLock<Settings>>,
    level: Arc<AtomicU32>,
) -> Sender<Cmd> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("overlay".into())
        .spawn(move || run(app, settings, level, rx))
        .expect("overlay thread");
    tx
}

fn run(app: AppHandle, settings: Arc<RwLock<Settings>>, level: Arc<AtomicU32>, rx: Receiver<Cmd>) {
    // While there is nothing to show the thread sleeps and no window exists.
    while let Ok(cmd) = rx.recv() {
        let Some(mut view) = next(None, cmd) else {
            continue;
        };
        let mut window = window::Window::new(&app);
        let mut history = VecDeque::from([0.0; draw::HISTORY]);
        loop {
            let loudness = match &view {
                View::Listen(_) => f32::from_bits(level.load(Ordering::Relaxed)),
                View::Notice(..) => 0.0,
                View::Preview(since) => speech_level(since.elapsed().as_millis() as f32),
            };
            history.pop_front();
            history.push_back(loudness);

            let (wave, show_text, anchor, ui) = {
                let s = settings.read().unwrap();
                (s.wave, s.show_text, s.anchor, s.ui)
            };
            let text = match &view {
                View::Listen(text) if show_text => text.clone(),
                View::Preview(_) if show_text => Text::Sample.get(ui).into(),
                View::Notice(text, _) => text.clone(),
                _ => String::new(),
            };
            let notice = matches!(view, View::Notice(..));
            window.present(
                draw::Frame {
                    level: loudness,
                    history: history.iter().copied().collect(),
                    wave: (!notice).then_some(wave),
                    text,
                },
                anchor,
            );

            match rx.recv_timeout(FRAME) {
                Ok(cmd) => match next(Some(view), cmd) {
                    Some(v) => view = v,
                    None => break,
                },
                Err(RecvTimeoutError::Timeout) => {
                    if matches!(view, View::Notice(_, since) if since.elapsed() > NOTICE) {
                        break;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

fn next(view: Option<View>, cmd: Cmd) -> Option<View> {
    match (cmd, view) {
        (Cmd::Listen, _) => Some(View::Listen(String::new())),
        (Cmd::Text(text), Some(View::Listen(_))) => Some(View::Listen(text)),
        (Cmd::Notice(text), _) => Some(View::Notice(text, Instant::now())),
        (Cmd::Preview(true), None) => Some(View::Preview(Instant::now())),
        (Cmd::Preview(false), Some(View::Preview(_))) => None,
        // Hiding does not cut an error message short.
        (Cmd::Hide, Some(v @ View::Notice(..))) => Some(v),
        (Cmd::Hide, _) => None,
        (_, view) => view,
    }
}

/// Loudness that looks like speech.
fn speech_level(ms: f32) -> f32 {
    let syllable = (ms / 95.0).sin().abs();
    let phrase = 0.65 + 0.35 * (ms / 610.0).sin();
    let gap = if ms % 300.0 > 250.0 { 0.3 } else { 1.0 };
    (syllable * phrase * gap).max(0.06)
}
