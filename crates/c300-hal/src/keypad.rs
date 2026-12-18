//! Motorola C300 physical keypad definitions.

/// Physical keys on the Motorola C300 handset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Digit `0` (also `+` on long press / space in text).
    Digit0,
    /// Digit `1` (also voicemail on long press).
    Digit1,
    /// Digit `2` (`ABC`).
    Digit2,
    /// Digit `3` (`DEF`).
    Digit3,
    /// Digit `4` (`GHI`).
    Digit4,
    /// Digit `5` (`JKL`).
    Digit5,
    /// Digit `6` (`MNO`).
    Digit6,
    /// Digit `7` (`PQRS`).
    Digit7,
    /// Digit `8` (`TUV`).
    Digit8,
    /// Digit `9` (`WXYZ`).
    Digit9,
    /// `*` key (also keypad lock combo with `Menu`).
    Star,
    /// `#` key (also ring style toggle on long press).
    Hash,
    /// Central Menu key.
    Menu,
    /// Left soft key.
    SoftLeft,
    /// Right soft key.
    SoftRight,
    /// Navigation Up.
    Up,
    /// Navigation Down.
    Down,
    /// Navigation Left.
    Left,
    /// Navigation Right.
    Right,
    /// Green Send / Call key.
    Call,
    /// Red End / Power key.
    End,
    /// Clear / Backspace key (`C`).
    Clear,
}

impl Key {
    /// Returns the ASCII digit/symbol if this is a dialpad key.
    #[must_use]
    pub const fn as_dial_char(self) -> Option<char> {
        match self {
            Self::Digit0 => Some('0'),
            Self::Digit1 => Some('1'),
            Self::Digit2 => Some('2'),
            Self::Digit3 => Some('3'),
            Self::Digit4 => Some('4'),
            Self::Digit5 => Some('5'),
            Self::Digit6 => Some('6'),
            Self::Digit7 => Some('7'),
            Self::Digit8 => Some('8'),
            Self::Digit9 => Some('9'),
            Self::Star => Some('*'),
            Self::Hash => Some('#'),
            _ => None,
        }
    }
}

/// Type of key interaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    /// Standard short key press.
    Press,
    /// Held key press (e.g. `#` for Vibrate/Ring toggle, `End` for power).
    LongPress,
}

/// Keypad input event delivered to the OS kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    /// The key that was pressed.
    pub key: Key,
    /// Press vs long press.
    pub kind: KeyKind,
}

impl KeyEvent {
    /// Convenience constructor for a short press.
    #[must_use]
    pub const fn press(key: Key) -> Self {
        Self {
            key,
            kind: KeyKind::Press,
        }
    }

    /// Convenience constructor for a long press.
    #[must_use]
    pub const fn long_press(key: Key) -> Self {
        Self {
            key,
            kind: KeyKind::LongPress,
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keypad_dial_chars_and_events() {
        assert_eq!(Key::Digit0.as_dial_char(), Some('0'));
        assert_eq!(Key::Digit9.as_dial_char(), Some('9'));
        assert_eq!(Key::Star.as_dial_char(), Some('*'));
        assert_eq!(Key::Hash.as_dial_char(), Some('#'));
        assert_eq!(Key::Menu.as_dial_char(), None);

        let press = KeyEvent::press(Key::Call);
        assert_eq!(press.kind, KeyKind::Press);
        let long = KeyEvent::long_press(Key::Hash);
        assert_eq!(long.kind, KeyKind::LongPress);
    }
}
