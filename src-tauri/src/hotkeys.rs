//! Connects the keyboard to dictation and to key recording in settings.

use crate::gesture::{Action, Capture, Context, Gestures};
use crate::settings::Mode;
use crate::{platform, Shared};
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Instant;
use tauri::{AppHandle, Emitter};

pub fn spawn(app: AppHandle, shared: Arc<Shared>, actions: Sender<Action>) {
    let start = Instant::now();
    let mut gestures = Gestures::default();
    let mut capture = Capture::default();

    let on_key = move |key: &str, down: bool, clicked: bool| {
        let settings = shared.settings.read().unwrap();
        if shared.capturing.load(Ordering::Relaxed) {
            if let Some(captured) = capture.key(key, down, settings.mode == Mode::Combo) {
                if captured.done {
                    shared.capturing.store(false, Ordering::Relaxed);
                }
                let _ = app.emit("capture", captured);
            }
            return down;
        }
        capture = Capture::default();

        let ctx = Context {
            // Not from zero: otherwise the first seconds look like "no events for a long time".
            now: start.elapsed().as_millis() as u64 + 10_000,
            recording: shared.recording.load(Ordering::Relaxed),
            clicked,
        };
        let outcome = gestures.key(key, down, ctx, &settings);
        if let Some(action) = outcome.action {
            let _ = actions.send(action);
        }
        outcome.swallow
    };

    std::thread::Builder::new()
        .name("hotkeys".into())
        .spawn(move || platform::listen(Box::new(on_key)))
        .expect("keyboard thread");
}
