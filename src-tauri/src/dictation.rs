//! Dictation: microphone → TinyASR → focused field. One thread that sleeps between dictations.

use crate::audio::{self, Microphone};
use crate::gesture::Action;
use crate::i18n::{Text, Ui};
use crate::settings::{Insert, Settings};
use crate::transcript::{diff, Mark, Transcript};
use crate::{models, overlay, platform, Shared};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::AppHandle;
use tinyasr::{lid, Event, Models, Options, Session};

/// How long to keep the model in memory after a dictation. Loading takes a fraction of a second
/// and audio is buffered meanwhile, so there is no point in keeping it longer.
const KEEP_LOADED: Duration = Duration::from_secs(60);
/// Keep recording briefly after "stop" so the last word is not cut off.
const TAIL: Duration = Duration::from_millis(250);
const TICK: Duration = Duration::from_millis(20);
/// Chunk fed to the model: 80 ms.
const CHUNK: usize = audio::RATE as usize * 80 / 1000;

/// How much speech language detection needs to be trusted, and when to decide regardless.
const LID_MIN: usize = audio::RATE as usize * 3 / 2;
const LID_MAX: usize = audio::RATE as usize * 4;
const LID_SURE: f32 = 0.8;

fn broken(e: &dyn std::fmt::Display, ui: Ui) -> String {
    format!("{}: {e}", Text::BrokenModel.get(ui))
}

struct Loaded {
    pack: &'static str,
    models: Models,
}

pub struct Dictation {
    app: AppHandle,
    shared: Arc<Shared>,
    actions: Receiver<Action>,
    loaded: Option<Loaded>,
    lid: Option<lid::Model>,
    /// The last recognized language: the next dictation starts with it.
    last_lang: Option<String>,
}

enum Exit {
    Done,
    /// The speech is in another language: start over with this audio.
    Switch(String),
}

impl Dictation {
    pub fn spawn(app: AppHandle, shared: Arc<Shared>, actions: Receiver<Action>) {
        let mut this = Dictation {
            app,
            shared,
            actions,
            loaded: None,
            lid: None,
            last_lang: None,
        };
        std::thread::Builder::new()
            .name("dictation".into())
            .spawn(move || this.run())
            .expect("dictation thread");
    }

    fn run(&mut self) {
        loop {
            let action = if self.loaded.is_some() {
                self.actions.recv_timeout(KEEP_LOADED)
            } else {
                self.actions
                    .recv()
                    .map_err(|_| RecvTimeoutError::Disconnected)
            };
            match action {
                Ok(Action::Start | Action::Toggle) => {
                    let shared = self.shared.clone();
                    shared.recording.store(true, Ordering::Relaxed);
                    shared.show(overlay::Cmd::Listen);
                    if let Err(e) = self.dictate() {
                        shared.show(overlay::Cmd::Notice(e));
                    }
                    shared.recording.store(false, Ordering::Relaxed);
                    shared.level.store(0, Ordering::Relaxed);
                    shared.show(overlay::Cmd::Hide);
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => {
                    self.loaded = None;
                    self.lid = None;
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn dictate(&mut self) -> Result<(), String> {
        let settings = self.shared.settings.read().unwrap().clone();
        let text = |t: Text| t.get(settings.ui);
        // Open the microphone before loading the model so the first words are not lost.
        let mut mic = Microphone::open(&settings.microphone, self.shared.level.clone())
            .map_err(|e| format!("{}: {e}", text(Text::NoMicrophone)))?;

        let langs: Vec<&str> = models::ready(&self.app)
            .flat_map(|p| p.langs)
            .copied()
            .filter(|l| !settings.auto_detect || !settings.ignored.iter().any(|i| i == l))
            .collect();
        let known = |l: &String| langs.contains(&l.as_str());
        let mut lang = self
            .last_lang
            .clone()
            .filter(|l| settings.auto_detect && known(l))
            .or(Some(settings.language.clone()).filter(known))
            .or(langs.first().map(|l| l.to_string()))
            .ok_or(text(Text::NoLanguage))?;

        let mut field = Field::new(settings.insert == Insert::Live);
        let mut heard = Vec::new();
        // Until the language is confirmed, keep all the audio.
        let mut candidates = if settings.auto_detect && langs.len() > 1 {
            langs
        } else {
            Vec::new()
        };
        loop {
            if !candidates.is_empty() && self.lid.is_none() {
                self.lid = Some(self.load_lid(settings.ui)?);
            }
            self.load(&lang, settings.ui)?;
            let exit = self.listen(
                &lang,
                &settings,
                &mut mic,
                &mut heard,
                &candidates,
                &mut field,
            )?;
            self.last_lang = Some(lang.clone());
            match exit {
                Exit::Done => return Ok(()),
                Exit::Switch(next) => {
                    field.transcript.restart();
                    candidates.clear();
                    lang = next;
                }
            }
        }
    }

    fn load(&mut self, lang: &str, ui: Ui) -> Result<(), String> {
        let pack = models::ready(&self.app)
            .find(|p| p.langs.contains(&lang))
            .ok_or(Text::NoModel.get(ui))?;
        if self.loaded.as_ref().is_some_and(|l| l.pack == pack.id) {
            return Ok(());
        }
        self.loaded = None; // free the old one first
        let vad = models::resource(&self.app, "silero_vad.onnx")?;
        let models =
            Models::load_file(models::path(&self.app, pack)?, vad).map_err(|e| broken(&e, ui))?;
        self.loaded = Some(Loaded {
            pack: pack.id,
            models,
        });
        Ok(())
    }

    fn load_lid(&self, ui: Ui) -> Result<lid::Model, String> {
        let mut model = lid::Model::from_file(models::resource(&self.app, "tinylid.bin")?)
            .map_err(|e| broken(&e, ui))?;
        let vad = std::fs::read(models::resource(&self.app, "silero_vad.onnx")?)
            .map_err(|e| broken(&e, ui))?;
        model.set_vad(&vad).map_err(|e| broken(&e, ui))?;
        Ok(model)
    }

    fn listen(
        &self,
        lang: &str,
        settings: &Settings,
        mic: &mut Microphone,
        heard: &mut Vec<f32>,
        candidates: &[&str],
        field: &mut Field,
    ) -> Result<Exit, String> {
        let models = &self.loaded.as_ref().expect("the model is loaded").models;
        let clock = Instant::now();
        let options = Options {
            clock: Some(Box::new(move || clock.elapsed().as_secs_f64())),
            low_cpu: settings.low_cpu,
            ..Default::default()
        };
        let mut session = Session::new(models, lang, options)?;

        // After a language switch this holds everything said so far.
        let mut pending = std::mem::take(heard);
        let mut detecting = !candidates.is_empty();
        let mut checked = 0;
        let mut stop_at: Option<Instant> = None;
        let mut last_words = Instant::now();
        let mut shown = String::new();

        loop {
            match self.actions.recv_timeout(TICK) {
                Ok(Action::Stop | Action::Toggle) if stop_at.is_none() => {
                    stop_at = Some(Instant::now() + TAIL);
                }
                Ok(Action::Cancel) => {
                    field.erase();
                    return Ok(Exit::Done);
                }
                Ok(Action::Interrupt) => field.let_go(true),
                Ok(_) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return Ok(Exit::Done),
            }
            if platform::mouse_clicked() {
                field.let_go(false);
            }

            let stopping = stop_at.is_some_and(|t| Instant::now() >= t);
            if !mic.read(&mut pending) && stop_at.is_none() {
                stop_at = Some(Instant::now());
            }
            if pending.len() >= CHUNK || stopping {
                let chunk = std::mem::take(&mut pending);
                if detecting {
                    heard.extend_from_slice(&chunk);
                    // At most twice a second: checking every syllable is pointless.
                    if stopping || heard.len() >= checked + audio::RATE as usize / 2 {
                        checked = heard.len();
                        match self.detect(heard, candidates, stopping) {
                            Some(found) if found != lang => return Ok(Exit::Switch(found)),
                            Some(_) => {
                                detecting = false;
                                *heard = Vec::new();
                            }
                            None => {}
                        }
                    }
                }
                field.apply(session.push(&chunk));
            }
            if stopping {
                field.apply(session.finish());
                field.finish();
                return Ok(Exit::Done);
            }

            let text = field.transcript.text();
            if text != shown {
                last_words = Instant::now();
                self.shared.show(overlay::Cmd::Text(text.clone()));
                shown = text;
            }
            field.sync();

            let silence = Duration::from_secs(settings.silence);
            if !silence.is_zero() && last_words.elapsed() > silence && stop_at.is_none() {
                stop_at = Some(Instant::now());
            }
        }
    }

    /// `None`: too early to tell.
    fn detect(&self, heard: &[f32], candidates: &[&str], last_chance: bool) -> Option<String> {
        let lid = self.lid.as_ref()?;
        let speech = lid.speech(heard)?;
        if speech.is_empty() || (speech.len() < LID_MIN && !last_chance) {
            return None;
        }
        let (lang, p) = lid.detect(&speech, candidates)?;
        (p >= LID_SURE || speech.len() >= LID_MAX || last_chance).then_some(lang)
    }
}

/// A text field in another app: we only remember what we typed ourselves.
struct Field {
    transcript: Transcript,
    live: bool,
    typed: String,
    mark: Mark,
    focus: isize,
    /// Separate the next text with a space from what is already in the field.
    gap: bool,
}

impl Field {
    fn new(live: bool) -> Field {
        Field {
            transcript: Transcript::default(),
            live,
            typed: String::new(),
            mark: Mark::default(),
            focus: platform::focus(),
            gap: false,
        }
    }

    fn apply(&mut self, events: Vec<Event>) {
        for event in events {
            match event {
                Event::Commit(words) => self.transcript.commit(words),
                Event::Partial { mut open, tail } => {
                    open.extend(tail);
                    self.transcript.partial(open);
                }
                Event::Replace(_) | Event::Eou { .. } => {}
            }
        }
    }

    /// The user stepped in: the typed text is now theirs and must not be erased.
    fn let_go(&mut self, same_place: bool) {
        if self.typed.is_empty() {
            return;
        }
        self.typed.clear();
        self.transcript.fix(self.mark.clone());
        self.gap = same_place;
    }

    /// Bring the field in line with what was heard.
    fn sync(&mut self) {
        let focus = platform::focus();
        if focus != self.focus {
            self.let_go(false);
            self.focus = focus;
        }
        let (mut target, mark) = self.transcript.target(self.live);
        if self.gap && !target.is_empty() {
            target.insert(0, ' ');
        }
        if target == self.typed {
            self.mark = mark; // the text is the same, but its timing may be more exact
            return;
        }
        if platform::modifiers_down() {
            return;
        }
        let (back, insert) = diff(&self.typed, &target);
        platform::type_text(back, insert);
        self.typed = target;
        self.mark = mark;
    }

    /// Type everything left, then a space to separate the next dictation.
    fn finish(&mut self) {
        let patience = Instant::now() + Duration::from_millis(1500);
        while platform::modifiers_down() && Instant::now() < patience {
            std::thread::sleep(TICK);
        }
        self.sync();
        if !self.typed.is_empty() {
            platform::type_text(0, " ");
        }
    }

    fn erase(&mut self) {
        if platform::focus() == self.focus {
            platform::type_text(self.typed.chars().count(), "");
        }
        self.typed.clear();
    }
}
