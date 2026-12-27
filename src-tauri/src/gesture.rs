//! Turns a stream of key presses into dictation commands. Pure logic, no system calls.

use crate::settings::{Mode, Settings};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Start,
    Stop,
    Toggle,
    /// Stop and erase what was typed.
    Cancel,
    /// The user is typing: leave the text already typed alone.
    Interrupt,
}

/// What to do with a key event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub action: Option<Action>,
    /// Hide the event from other apps.
    pub swallow: bool,
}

/// State known only to the caller.
#[derive(Clone, Copy, Default)]
pub struct Context {
    pub now: u64,
    pub recording: bool,
    /// A mouse button was clicked since the previous event.
    pub clicked: bool,
}

/// After this much silence keys are assumed released: the lock screen swallows key-up events.
const STALE_MS: u64 = 3000;

#[derive(Default)]
pub struct Gestures {
    held: Vec<String>,
    swallowed: Vec<String>,
    last_event: u64,
    pressed_at: Option<u64>,
    first_tap: Option<u64>,
}

const MODIFIERS: [&str; 4] = ["ctrl", "alt", "shift", "meta"];

fn is_modifier(key: &str) -> bool {
    MODIFIERS.contains(&key.split('_').next().unwrap_or(key))
}

/// "ctrl" in settings matches either of the two keys.
fn matches(setting: &str, key: &str) -> bool {
    setting == key
        || key
            .strip_suffix("_left")
            .or(key.strip_suffix("_right"))
            .is_some_and(|base| base == setting)
}

impl Gestures {
    pub fn key(&mut self, key: &str, down: bool, ctx: Context, settings: &Settings) -> Outcome {
        if down && ctx.now.saturating_sub(self.last_event) > STALE_MS {
            self.held.clear();
        }
        self.last_event = ctx.now;

        let was_swallowed = self.swallowed.iter().any(|k| k == key);
        if !down {
            self.held.retain(|k| k != key);
            self.swallowed.retain(|k| k != key);
            let action = self.released(key, ctx, settings);
            return Outcome {
                action,
                swallow: was_swallowed,
            };
        }
        if self.held.iter().any(|k| k == key) || was_swallowed {
            // Auto-repeat.
            return Outcome {
                action: None,
                swallow: was_swallowed,
            };
        }
        self.held.push(key.into());

        let outcome = self.pressed(key, ctx, settings);
        if outcome.swallow {
            self.swallowed.push(key.into());
        }
        outcome
    }

    fn pressed(&mut self, key: &str, ctx: Context, settings: &Settings) -> Outcome {
        let fire = |action, swallow| Outcome {
            action: Some(action),
            swallow,
        };
        if key == "escape" && ctx.recording {
            return fire(Action::Cancel, true);
        }

        let keys = settings.active_keys();
        let target = keys.iter().any(|k| matches(k, key));
        let alone = self.held.len() == 1;
        match settings.mode {
            Mode::Double => {
                if target && alone {
                    let quick = |t: u64| ctx.now.saturating_sub(t) <= settings.interval;
                    self.first_tap = self.first_tap.filter(|&t| quick(t) && !ctx.clicked);
                    self.pressed_at = Some(ctx.now);
                    return Outcome::default();
                }
                self.pressed_at = None;
                self.first_tap = None;
            }
            Mode::Hold if target && alone => return fire(Action::Start, true),
            Mode::Toggle if target && alone => return fire(Action::Toggle, true),
            Mode::Combo if target => {
                let complete = keys.len() == self.held.len()
                    && keys.iter().all(|k| self.held.iter().any(|h| matches(k, h)));
                if complete {
                    return fire(Action::Toggle, !is_modifier(key));
                }
            }
            _ => {}
        }

        if ctx.recording && !is_modifier(key) {
            return fire(Action::Interrupt, false);
        }
        Outcome::default()
    }

    fn released(&mut self, key: &str, ctx: Context, settings: &Settings) -> Option<Action> {
        if !settings.active_keys().iter().any(|k| matches(k, key)) {
            return None;
        }
        match settings.mode {
            Mode::Hold if ctx.recording => Some(Action::Stop),
            Mode::Double => {
                let pressed = self.pressed_at.take()?;
                // A long hold or a Ctrl+click is not a tap.
                if ctx.clicked || ctx.now.saturating_sub(pressed) > settings.interval {
                    self.first_tap = None;
                    return None;
                }
                if self.first_tap.take().is_some() {
                    return Some(Action::Toggle);
                }
                self.first_tap = Some(ctx.now);
                None
            }
            _ => None,
        }
    }
}

/// Records a new key in settings.
#[derive(Default)]
pub struct Capture {
    held: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Captured {
    pub keys: Vec<String>,
    pub done: bool,
}

impl Capture {
    /// `None`: nothing to show. An empty finished set means recording was cancelled.
    pub fn key(&mut self, key: &str, down: bool, combo: bool) -> Option<Captured> {
        if key == "escape" {
            self.held.clear();
            return down.then(|| Captured {
                keys: vec![],
                done: true,
            });
        }
        // A left key is recorded as "either", a right key as right only.
        let key = key.strip_suffix("_left").unwrap_or(key).to_string();
        if down {
            if self.held.contains(&key) {
                return None;
            }
            if !combo {
                self.held.clear();
            }
            self.held.push(key);
            return Some(Captured {
                keys: self.held.clone(),
                done: false,
            });
        }
        if !self.held.contains(&key) {
            return None;
        }
        let keys = std::mem::take(&mut self.held);
        let done = !combo || keys.len() > 1;
        Some(Captured {
            keys: if done { keys } else { vec![] },
            done,
        })
        .filter(|c| c.done || combo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(mode: Mode) -> Settings {
        let mut s = Settings {
            mode,
            ..Default::default()
        };
        s.keys.combo = vec!["ctrl".into(), "shift".into(), "space".into()];
        s
    }

    /// (key, down, time) → actions and swallowed events.
    fn run(s: &Settings, recording: bool, events: &[(&str, bool, u64)]) -> Vec<Outcome> {
        let mut g = Gestures::default();
        events
            .iter()
            .map(|&(k, down, now)| {
                let ctx = Context {
                    now,
                    recording,
                    clicked: false,
                };
                g.key(k, down, ctx, s)
            })
            .collect()
    }

    fn actions(out: &[Outcome]) -> Vec<Action> {
        out.iter().filter_map(|o| o.action).collect()
    }

    #[test]
    fn double_tap_fires_on_second_release() {
        let s = settings(Mode::Double);
        let out = run(
            &s,
            false,
            &[
                ("ctrl_left", true, 5000),
                ("ctrl_left", false, 5080),
                ("ctrl_left", true, 5200),
                ("ctrl_left", false, 5280),
            ],
        );
        assert_eq!(out[3].action, Some(Action::Toggle));
        assert_eq!(actions(&out).len(), 1);
        assert!(out.iter().all(|o| !o.swallow));
    }

    #[test]
    fn slow_taps_and_shortcuts_do_not_fire() {
        let s = settings(Mode::Double);
        let slow = [
            ("ctrl_left", true, 5000),
            ("ctrl_left", false, 5080),
            ("ctrl_left", true, 5500),
            ("ctrl_left", false, 5580),
        ];
        assert!(actions(&run(&s, false, &slow)).is_empty());
        // Ctrl+C, then Ctrl+V
        let copy_paste = [
            ("ctrl_left", true, 5000),
            ("c", true, 5040),
            ("c", false, 5080),
            ("ctrl_left", false, 5100),
            ("ctrl_left", true, 5200),
            ("v", true, 5240),
            ("v", false, 5280),
            ("ctrl_left", false, 5300),
        ];
        assert!(actions(&run(&s, false, &copy_paste)).is_empty());
        // Tap, letter, tap
        let between = [
            ("ctrl_left", true, 5000),
            ("ctrl_left", false, 5050),
            ("a", true, 5080),
            ("a", false, 5100),
            ("ctrl_left", true, 5150),
            ("ctrl_left", false, 5200),
        ];
        assert!(actions(&run(&s, false, &between)).is_empty());
    }

    #[test]
    fn ctrl_click_is_not_a_tap() {
        let s = settings(Mode::Double);
        let mut g = Gestures::default();
        let ctx = |now, clicked| Context {
            now,
            clicked,
            recording: false,
        };
        g.key("ctrl_left", true, ctx(5000, false), &s);
        g.key("ctrl_left", false, ctx(5050, true), &s);
        g.key("ctrl_left", true, ctx(5100, false), &s);
        let out = g.key("ctrl_left", false, ctx(5150, false), &s);
        assert_eq!(out.action, None);
    }

    #[test]
    fn hold_starts_and_stops_and_hides_the_key() {
        let s = settings(Mode::Hold);
        let mut g = Gestures::default();
        let ctx = |now, recording| Context {
            now,
            recording,
            clicked: false,
        };
        let down = g.key("ctrl_right", true, ctx(5000, false), &s);
        assert_eq!((down.action, down.swallow), (Some(Action::Start), true));
        let repeat = g.key("ctrl_right", true, ctx(9000, true), &s);
        assert_eq!((repeat.action, repeat.swallow), (None, true));
        let up = g.key("ctrl_right", false, ctx(9500, true), &s);
        assert_eq!((up.action, up.swallow), (Some(Action::Stop), true));
        // The left Ctrl is untouched
        let left = g.key("ctrl_left", true, ctx(9600, false), &s);
        assert_eq!(left, Outcome::default());
    }

    #[test]
    fn toggle_key_is_swallowed_with_its_release() {
        let s = settings(Mode::Toggle);
        let out = run(&s, false, &[("f9", true, 5000), ("f9", false, 5050)]);
        assert_eq!(out[0].action, Some(Action::Toggle));
        assert!(out[0].swallow && out[1].swallow);
        // Alt+F9 belongs to another app
        let out = run(&s, false, &[("alt_left", true, 5000), ("f9", true, 5050)]);
        assert!(actions(&out).is_empty());
    }

    #[test]
    fn combo_needs_exactly_its_keys() {
        let s = settings(Mode::Combo);
        let good = [
            ("ctrl_left", true, 5000),
            ("shift_right", true, 5050),
            ("space", true, 5100),
            ("space", false, 5150),
        ];
        let out = run(&s, false, &good);
        assert_eq!(out[2].action, Some(Action::Toggle));
        assert!(!out[0].swallow && out[2].swallow && out[3].swallow);
        let extra = [
            ("alt_left", true, 5000),
            ("ctrl_left", true, 5010),
            ("shift_left", true, 5050),
            ("space", true, 5100),
        ];
        assert!(actions(&run(&s, false, &extra)).is_empty());
    }

    #[test]
    fn typing_interrupts_and_escape_cancels_only_while_recording() {
        let s = settings(Mode::Double);
        let keys = [
            ("a", true, 5000),
            ("a", false, 5010),
            ("escape", true, 5100),
        ];
        assert!(actions(&run(&s, false, &keys)).is_empty());
        let out = run(&s, true, &keys);
        assert_eq!(actions(&out), [Action::Interrupt, Action::Cancel]);
        assert!(!out[0].swallow && out[2].swallow);
    }

    #[test]
    fn lost_releases_are_forgotten() {
        let s = settings(Mode::Toggle);
        // Win+L: the lock screen swallowed the key-up events
        let keys = [
            ("meta_left", true, 5000),
            ("l", true, 5050),
            ("f9", true, 60_000),
        ];
        assert_eq!(actions(&run(&s, false, &keys)), [Action::Toggle]);
    }

    #[test]
    fn captures_single_key_and_combo() {
        let mut c = Capture::default();
        c.key("ctrl_left", true, false);
        let one = c.key("ctrl_left", false, false).unwrap();
        assert_eq!((one.keys, one.done), (vec!["ctrl".to_string()], true));

        c.key("ctrl_right", true, true);
        c.key("d", true, true);
        let two = c.key("d", false, true).unwrap();
        assert_eq!(two.keys, ["ctrl_right", "d"]);
        assert!(two.done);

        c.key("d", true, true);
        assert!(!c.key("d", false, true).unwrap().done);
        assert!(c.key("escape", true, true).unwrap().keys.is_empty());
    }
}
