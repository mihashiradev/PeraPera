//! What the field should contain now, and how to get there from what is already typed.

use tinyasr::Word;

/// How far the typed text goes.
#[derive(Clone, Debug)]
pub struct Mark {
    /// The middle of the last word, s.
    time: f32,
    word: String,
}

impl Default for Mark {
    fn default() -> Self {
        Mark {
            time: f32::NEG_INFINITY,
            word: String::new(),
        }
    }
}

impl Mark {
    /// Whether `word` is already covered. Later drafts refine the newest word, moving its bounds
    /// and changing its ending, so right after the mark the text is compared as well.
    fn covers(&self, word: &Word) -> bool {
        word.start <= self.time
            || (word.start < self.time + REFINED && same_beginning(&self.word, &word.text))
    }
}

/// How much later a refined word may start than its first draft suggested, s.
const REFINED: f32 = 0.6;

fn same_beginning(a: &str, b: &str) -> bool {
    let letters = |s: &str| -> Vec<char> {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let (a, b) = (letters(a), letters(b));
    let common = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    common > 0 && common >= a.len().min(b.len()).min(3)
}

#[derive(Default)]
pub struct Transcript {
    committed: Vec<Word>,
    partial: Vec<Word>,
    /// Everything up to here already belongs to the user.
    fixed: Mark,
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

    /// Text for the field and how far it goes. `live` includes words that are not final yet.
    pub fn target(&self, live: bool) -> (String, Mark) {
        let partial: &[Word] = if live { &self.partial } else { &[] };
        let words = || {
            self.committed
                .iter()
                .chain(partial)
                .skip_while(|w| self.fixed.covers(w))
        };
        let mut text = join(words());
        if partial.is_empty() {
            // At the end of a dictation "..." marks a sentence cut short. Nobody dictated it.
            text.truncate(text.trim_end_matches("...").len());
        } else {
            // The model puts a period after every newest word and then removes it.
            text.truncate(text.trim_end_matches(['.', '…']).len());
        }
        let mark = words().last().map_or(self.fixed.clone(), |w| Mark {
            time: (w.start + w.end) / 2.0,
            word: w.text.clone(),
        });
        (text, mark)
    }

    pub fn fix(&mut self, mark: Mark) {
        self.fixed = mark;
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
        let (_, mark) = t.target(true);
        t.fix(mark);
        // The model changed its mind about words the user already owns and added a new one.
        t.partial(words(&[("Tomorrow", 0.0), ("10", 0.5), ("o'clock", 1.0)]));
        assert_eq!(t.target(true).0, "o'clock");
    }

    /// The user pressed a key mid-word, and the model then heard the rest of that word.
    #[test]
    fn a_refined_word_is_not_typed_twice() {
        let mut t = Transcript::default();
        let word = |text: &str, start, end| Word {
            text: text.into(),
            start,
            end,
            join: false,
        };
        t.partial(vec![word("a", 0.0, 0.1), word("voi", 0.2, 0.5)]);
        let (_, mark) = t.target(true);
        t.fix(mark);
        t.partial(vec![
            word("a", 0.04, 0.12),
            word("voice", 0.16, 0.8),
            word("note", 0.8, 1.1),
        ]);
        assert_eq!(t.target(true).0, "note");
        // The refined word may even start later than the draft ended.
        t.partial(vec![
            word("a", 0.04, 0.12),
            word("Voice.", 0.55, 0.8),
            word("note", 0.8, 1.1),
        ]);
        assert_eq!(t.target(true).0, "note");
    }

    #[test]
    fn unfinished_sentence_gets_no_ellipsis() {
        let mut t = Transcript::default();
        t.commit(words(&[("buy", 0.0), ("milk...", 0.5)]));
        assert_eq!(t.target(true).0, "buy milk");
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
