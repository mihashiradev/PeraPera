//! Settings: one JSON file, with defaults for everything missing from it.

use crate::i18n::Ui;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Double,
    Hold,
    Toggle,
    Combo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Anchor {
    TopLeft,
    Top,
    TopRight,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Anchor {
    /// Share of the free space to the left of and above the overlay.
    pub fn factors(self) -> (f64, f64) {
        match self {
            Anchor::TopLeft => (0.0, 0.0),
            Anchor::Top => (0.5, 0.0),
            Anchor::TopRight => (1.0, 0.0),
            Anchor::BottomLeft => (0.0, 1.0),
            Anchor::Bottom => (0.5, 1.0),
            Anchor::BottomRight => (1.0, 1.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Wave {
    Bars,
    Line,
    Dots,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Insert {
    /// Every word at once, with corrections.
    Live,
    /// Finished sentences only.
    Sentence,
}

/// Keys for each way to start. "ctrl" is either Ctrl, "ctrl_right" only the right one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keys {
    pub double: Vec<String>,
    pub hold: Vec<String>,
    pub toggle: Vec<String>,
    pub combo: Vec<String>,
}

impl Default for Keys {
    fn default() -> Self {
        let keys = |list: &[&str]| list.iter().map(|k| k.to_string()).collect();
        Keys {
            double: keys(&["ctrl"]),
            hold: keys(&["ctrl_right"]),
            toggle: keys(&["f9"]),
            combo: if cfg!(target_os = "macos") {
                keys(&["alt", "space"])
            } else {
                keys(&["ctrl", "shift", "space"])
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// Interface language.
    pub ui: Ui,
    pub mode: Mode,
    pub keys: Keys,
    /// Longest pause between two taps, ms.
    pub interval: u64,
    pub anchor: Anchor,
    pub wave: Wave,
    pub show_text: bool,
    pub auto_detect: bool,
    /// Dictation language; the first guess when detection is on.
    pub language: String,
    /// Languages that detection does not offer.
    pub ignored: Vec<String>,
    pub insert: Insert,
    /// Device identifier; empty means the system default.
    pub microphone: String,
    /// Stop after this many seconds without new words; 0 means never.
    pub silence: u64,
    pub low_cpu: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            ui: Ui::En,
            mode: Mode::Double,
            keys: Keys::default(),
            interval: 300,
            anchor: Anchor::Top,
            wave: Wave::Bars,
            show_text: true,
            auto_detect: true,
            language: "en".into(),
            ignored: Vec::new(),
            insert: Insert::Live,
            microphone: String::new(),
            silence: 0,
            low_cpu: false,
        }
    }
}

impl Settings {
    pub fn active_keys(&self) -> &[String] {
        match self.mode {
            Mode::Double => &self.keys.double,
            Mode::Hold => &self.keys.hold,
            Mode::Toggle => &self.keys.toggle,
            Mode::Combo => &self.keys.combo,
        }
    }

    /// A broken or missing file is not an error: fall back to defaults.
    pub fn load(path: &Path) -> Settings {
        fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// Through a temporary file, so a crash mid-write cannot corrupt the settings.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_get_defaults() {
        let s: Settings = serde_json::from_str(r#"{"mode":"hold","interval":200}"#).unwrap();
        assert_eq!(s.mode, Mode::Hold);
        assert_eq!(s.interval, 200);
        assert_eq!(s.keys, Keys::default());
    }

    #[test]
    fn survives_save_and_load() {
        let dir = std::env::temp_dir().join(format!("perapera-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        let s = Settings {
            anchor: Anchor::BottomRight,
            silence: 5,
            ..Default::default()
        };
        s.save(&path).unwrap();
        s.save(&path).unwrap(); // over an existing file
        assert_eq!(Settings::load(&path), s);
        fs::write(&path, b"{oops").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        fs::remove_dir_all(dir).unwrap();
    }
}
