//! Multi-tap and Motorola iTAP predictive text input engine.

use c300_hal::Key;

use crate::storage::FixedStr;

/// Text entry mode on the Motorola C300.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    /// Standard multi-tap (`2` -> a, b, c, 2).
    MultiTap,
    /// Motorola iTAP predictive word entry.
    ITap,
    /// Numeric-only (`123`).
    Numeric,
}

impl InputMode {
    /// Short label shown in the editor header.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::MultiTap => "abc",
            Self::ITap => "iTAP",
            Self::Numeric => "123",
        }
    }

    /// Cycles through `iTAP -> MultiTap -> Numeric`.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::ITap => Self::MultiTap,
            Self::MultiTap => Self::Numeric,
            Self::Numeric => Self::ITap,
        }
    }
}

/// Compact built-in iTAP dictionary of common SMS words.
const ITAP_WORDS: &[&str] = &[
    "a", "am", "and", "are", "at", "back", "be", "busy", "call", "can", "come", "day", "do", "fine",
    "for", "free", "from", "get", "go", "good", "have", "hello", "here", "hey", "hi", "home",
    "how", "i", "in", "is", "it", "later", "like", "love", "me", "meet", "moto", "my", "need",
    "no", "not", "now", "ok", "on", "one", "or", "out", "please", "see", "send", "soon", "sorry",
    "talk", "text", "thanks", "that", "the", "there", "this", "time", "to", "today", "tomorrow",
    "up", "wait", "want", "way", "we", "what", "when", "where", "who", "why", "will", "with",
    "work", "yes", "you", "your",
];

/// Text editor state supporting Multi-tap, iTAP, and Numeric modes.
#[derive(Debug, Clone)]
pub struct TextInput<const N: usize> {
    /// Committed text buffer.
    pub buffer: FixedStr<N>,
    /// Current entry mode.
    pub mode: InputMode,
    last_key: Option<Key>,
    tap_index: usize,
    last_tap_tick: u32,
    itap_digits: FixedStr<16>,
    itap_match_idx: usize,
}

impl<const N: usize> Default for TextInput<N> {
    fn default() -> Self {
        Self::new(InputMode::ITap)
    }
}

impl<const N: usize> TextInput<N> {
    /// Creates an empty text input in `mode`.
    #[must_use]
    pub const fn new(mode: InputMode) -> Self {
        Self {
            buffer: FixedStr::new(),
            mode,
            last_key: None,
            tap_index: 0,
            last_tap_tick: 0,
            itap_digits: FixedStr::new(),
            itap_match_idx: 0,
        }
    }

    /// Clears all text and pending iTAP state.
    pub fn clear(&mut self) {
        self.buffer.clear();
        self.itap_digits.clear();
        self.itap_match_idx = 0;
        self.last_key = None;
        self.tap_index = 0;
    }

    /// Cycles input mode (`iTAP` / `abc` / `123`), committing any active iTAP word.
    pub fn cycle_mode(&mut self) {
        self.commit_itap();
        self.last_key = None;
        self.mode = self.mode.next();
    }

    /// Returns the currently highlighted iTAP word prediction, if any.
    #[must_use]
    pub fn itap_candidate(&self) -> Option<&'static str> {
        if self.mode != InputMode::ITap || self.itap_digits.is_empty() {
            return None;
        }
        let prefix = self.itap_digits.as_str();
        let mut count = 0usize;
        let mut first_match: Option<&'static str> = None;
        for &word in ITAP_WORDS {
            if word_matches_digits(word, prefix) {
                if first_match.is_none() {
                    first_match = Some(word);
                }
                if count == self.itap_match_idx {
                    return Some(word);
                }
                count += 1;
            }
        }
        first_match
    }

    /// Handles a key press at `tick`. Returns `true` if handled.
    pub fn handle_key(&mut self, key: Key, tick: u32) -> bool {
        match key {
            Key::Hash => {
                self.cycle_mode();
                true
            }
            Key::Clear => {
                if !self.itap_digits.is_empty() {
                    self.itap_digits.pop();
                    self.itap_match_idx = 0;
                } else {
                    self.buffer.pop();
                }
                self.last_key = None;
                true
            }
            Key::Star => {
                if self.mode == InputMode::ITap && !self.itap_digits.is_empty() {
                    self.itap_match_idx = self.itap_match_idx.wrapping_add(1);
                    if self.itap_candidate().is_none() {
                        self.itap_match_idx = 0;
                    }
                } else {
                    self.buffer.push('.');
                }
                true
            }
            Key::Digit0 => {
                if self.mode == InputMode::Numeric {
                    self.buffer.push('0');
                } else {
                    self.commit_itap();
                    self.buffer.push(' ');
                    self.last_key = None;
                }
                true
            }
            Key::Digit1
            | Key::Digit2
            | Key::Digit3
            | Key::Digit4
            | Key::Digit5
            | Key::Digit6
            | Key::Digit7
            | Key::Digit8
            | Key::Digit9 => {
                match self.mode {
                    InputMode::Numeric => {
                        if let Some(ch) = key.as_dial_char() {
                            self.buffer.push(ch);
                        }
                    }
                    InputMode::MultiTap => self.handle_multitap(key, tick),
                    InputMode::ITap => {
                        if let Some(ch) = key.as_dial_char() {
                            if ch == '1' {
                                self.commit_itap();
                                self.buffer.push('.');
                            } else {
                                self.itap_digits.push(ch);
                                self.itap_match_idx = 0;
                            }
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// Commits any pending iTAP prediction into `buffer`.
    pub fn commit_itap(&mut self) {
        if self.itap_digits.is_empty() {
            return;
        }
        if let Some(word) = self.itap_candidate() {
            for ch in word.chars() {
                self.buffer.push(ch);
            }
        } else {
            for ch in self.itap_digits.as_str().chars() {
                self.buffer.push(ch);
            }
        }
        self.itap_digits.clear();
        self.itap_match_idx = 0;
    }

    fn handle_multitap(&mut self, key: Key, tick: u32) {
        let chars = key_chars(key);
        if chars.is_empty() {
            return;
        }
        let same_key = self.last_key == Some(key) && tick.saturating_sub(self.last_tap_tick) <= 2;
        if same_key {
            self.buffer.pop();
            self.tap_index = (self.tap_index + 1) % chars.len();
        } else {
            self.tap_index = 0;
        }
        self.buffer.push(chars[self.tap_index]);
        self.last_key = Some(key);
        self.last_tap_tick = tick;
    }
}

const fn key_chars(key: Key) -> &'static [char] {
    match key {
        Key::Digit1 => &['.', ',', '?', '!', '1'],
        Key::Digit2 => &['a', 'b', 'c', '2'],
        Key::Digit3 => &['d', 'e', 'f', '3'],
        Key::Digit4 => &['g', 'h', 'i', '4'],
        Key::Digit5 => &['j', 'k', 'l', '5'],
        Key::Digit6 => &['m', 'n', 'o', '6'],
        Key::Digit7 => &['p', 'q', 'r', 's', '7'],
        Key::Digit8 => &['t', 'u', 'v', '8'],
        Key::Digit9 => &['w', 'x', 'y', 'z', '9'],
        _ => &[],
    }
}

const fn char_to_digit(ch: u8) -> Option<u8> {
    match ch {
        b'a'..=b'c' => Some(b'2'),
        b'd'..=b'f' => Some(b'3'),
        b'g'..=b'i' => Some(b'4'),
        b'j'..=b'l' => Some(b'5'),
        b'm'..=b'o' => Some(b'6'),
        b'p'..=b's' => Some(b'7'),
        b't'..=b'v' => Some(b'8'),
        b'w'..=b'z' => Some(b'9'),
        _ => None,
    }
}

fn word_matches_digits(word: &str, digits: &str) -> bool {
    let wb = word.as_bytes();
    let db = digits.as_bytes();
    if wb.len() < db.len() {
        return false;
    }
    for i in 0..db.len() {
        if char_to_digit(wb[i]) != Some(db[i]) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn itap_predicts_hello() {
        let mut input = TextInput::<64>::new(InputMode::ITap);
        // "hello" -> 4, 3, 5, 5, 6
        for k in [
            Key::Digit4,
            Key::Digit3,
            Key::Digit5,
            Key::Digit5,
            Key::Digit6,
        ] {
            input.handle_key(k, 1);
        }
        assert_eq!(input.itap_candidate(), Some("hello"));
        input.handle_key(Key::Digit0, 2);
        assert_eq!(input.buffer.as_str(), "hello ");
    }

    #[test]
    fn multitap_cycles_letters() {
        let mut input = TextInput::<32>::new(InputMode::MultiTap);
        input.handle_key(Key::Digit2, 1);
        input.handle_key(Key::Digit2, 1);
        assert_eq!(input.buffer.as_str(), "b");
    }
}
