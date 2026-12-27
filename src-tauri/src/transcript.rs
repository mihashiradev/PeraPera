//! What the field should contain now, and how to get there from what is already typed.

use tinyasr::Word;

#[derive(Default)]
pub struct Transcript {
    committed: Vec<Word>,
    partial: Vec<Word>,
    /// Words that ended before this moment (s) already belong to the user.
    fixed_until: f32,
}

impl Transcript {
    pub fn commit(&mut self, words: Vec<Word>) {
        self.committed.extend(words);
        self.partial.clear();
    }

    pub fn partial(&mut self, words: Vec<Word>) {
        self.partial = words;
    }

    /// Start recognition over from the same moment, for example in another language.
    pub fn restart(&mut self) {
        self.committed.clear();
        self.partial.clear();
    }

    /// Text for the field and the moment it reaches. `live` includes words that are not final yet.
    pub fn target(&self, live: bool) -> (String, f32) {
        let partial: &[Word] = if live { &self.partial } else { &[] };
        let words = || {
            self.committed
                .iter()
                .chain(partial)
                .filter(|w| (w.start + w.end) / 2.0 > self.fixed_until)
        };
        let mut text = join(words());
        if !partial.is_empty() {
            // The model puts a period after every newest word and then removes it.
            text.truncate(text.trim_end_matches(['.', '…']).len());
        }
        (
            text,
            words().map(|w| w.end).fold(self.fixed_until, f32::max),
        )
    }

    pub fn fix(&mut self, until: f32) {
        self.fixed_until = until;
    }

    /// Everything heard, for the overlay.
    pub fn text(&self) -> String {
        join(self.committed.iter().chain(&self.partial))
    }
}

fn join<'a>(words: impl Iterator<Item = &'a Word>) -> String {
    let mut out = String::new();
    for w in words {
        if !out.is_empty() && !w.join {
            out.push(' ');
        }
        out.push_str(&w.text);
    }
    out
}

/// How many characters to erase from the end of `old` and what to type to get `new`.
pub fn diff<'a>(old: &str, new: &'a str) -> (usize, &'a str) {
    let same: usize = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    (old[same..].chars().count(), &new[same..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[(&str, f32)]) -> Vec<Word> {
        list.iter()
            .map(|&(text, start)| Word {
                text: text.into(),
                start,
                end: start + 0.4,
                join: false,
            })
            .collect()
    }

    #[test]
    fn diff_replaces_only_the_tail() {
        assert_eq!(diff("", "Hello"), (0, "Hello"));
        assert_eq!(diff("The app tyres", "The app types"), (3, "pes"));
        assert_eq!(diff("word", "word"), (0, ""));
        assert_eq!(diff("word a", "word"), (2, ""));
        assert_eq!(diff("日本", "日本語"), (0, "語"));
    }

    #[test]
    fn newest_period_is_held_back() {
        let mut t = Transcript::default();
        t.partial(words(&[("Hello.", 0.0)]));
        assert_eq!(t.target(true).0, "Hello");
        t.partial(words(&[("Hello,", 0.0), ("world...", 0.5)]));
        assert_eq!(t.target(true).0, "Hello, world");
        t.commit(words(&[("Hello,", 0.0), ("world.", 0.5)]));
        assert_eq!(t.target(true).0, "Hello, world.");
    }

    #[test]
    fn sentence_mode_waits_for_commit() {
        let mut t = Transcript::default();
        t.partial(words(&[("One", 0.0)]));
        assert_eq!(t.target(false).0, "");
        assert_eq!(t.text(), "One");
        t.commit(words(&[("One.", 0.0)]));
        assert_eq!(t.target(false).0, "One.");
    }

    #[test]
    fn fixed_words_are_never_typed_again() {
        let mut t = Transcript::default();
        t.partial(words(&[("Tomorrow", 0.0), ("10:40.", 0.5)]));
        let (_, end) = t.target(true);
        t.fix(end);
        // The model changed its mind about words the user already owns and added a new one.
        t.partial(words(&[("Tomorrow", 0.0), ("10", 0.5), ("o'clock", 1.0)]));
        assert_eq!(t.target(true).0, "o'clock");
    }

    /// Any sequence of drafts applied through diff yields exactly the final text.
    #[test]
    fn edits_replay_to_the_target() {
        let drafts = [
            "",
            "T",
            "The app",
            "The app tyres",
            "The app types",
            "The app, it types: “так, ї”",
            "The",
        ];
        let mut field = String::new();
        for new in drafts {
            let (back, insert) = diff(&field, new);
            for _ in 0..back {
                field.pop();
            }
            field.push_str(insert);
            assert_eq!(field, new);
        }
    }
}
