//! Monophonic ringtone buzzer, i-Melody parser, and VibraCall motor state.

/// Motorola C300 Ring Style profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RingStyle {
    /// Loud monophonic ringer.
    Loud,
    /// Soft monophonic ringer.
    Soft,
    /// VibraCall silent vibration.
    Vibrate,
    /// Vibrate then ring.
    VibeAndRing,
    /// Completely silent.
    Silent,
}

impl RingStyle {
    /// Human-readable label for the Ring Styles menu.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Loud => "Loud",
            Self::Soft => "Soft",
            Self::Vibrate => "Vibrate",
            Self::VibeAndRing => "Vibe & Ring",
            Self::Silent => "Silent",
        }
    }

    /// Short status-bar tag.
    #[must_use]
    pub const fn short_tag(self) -> &'static str {
        match self {
            Self::Loud => "L",
            Self::Soft => "S",
            Self::Vibrate => "V",
            Self::VibeAndRing => "VR",
            Self::Silent => "-",
        }
    }

    /// All 5 standard C300 ring styles in menu order.
    pub const ALL: [Self; 5] = [
        Self::Loud,
        Self::Soft,
        Self::Vibrate,
        Self::VibeAndRing,
        Self::Silent,
    ];
}

/// A single monophonic note in a ringtone sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MelodyNote {
    /// Frequency in Hz (`0` = rest).
    pub freq_hz: u16,
    /// Duration in milliseconds.
    pub duration_ms: u16,
}

/// Hardware audio & VibraCall state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioState {
    /// Active ring style.
    pub ring_style: RingStyle,
    /// Active ringer volume (`0..=7`).
    pub volume: u8,
    /// Current buzzer frequency in Hz (`0` = off).
    pub buzzer_hz: u16,
    /// Whether VibraCall motor is active.
    pub vibra_active: bool,
    /// Selected ringtone index.
    pub selected_tone: usize,
}

impl Default for AudioState {
    fn default() -> Self {
        Self {
            ring_style: RingStyle::Loud,
            volume: 5,
            buzzer_hz: 0,
            vibra_active: false,
            selected_tone: 0,
        }
    }
}

/// Parses a compact i-Melody (`MELODY:` line) into up to `N` [`MelodyNote`]s.
///
/// Supports basic notes `c`, `d`, `e`, `f`, `g`, `a`, `b`, `r` (rest) with optional
/// duration digit (`0..=5`) and `#` sharp.
#[must_use]
pub fn parse_imelody_preview<const N: usize>(imelody: &str) -> ([MelodyNote; N], usize) {
    let mut out = [MelodyNote {
        freq_hz: 0,
        duration_ms: 0,
    }; N];
    let mut count = 0usize;

    let melody_line = imelody
        .lines()
        .find_map(|l| l.strip_prefix("MELODY:"))
        .unwrap_or(imelody);

    let bytes = melody_line.as_bytes();
    let mut i = 0;
    while i < bytes.len() && count < N {
        let ch = bytes[i];
        let base_freq: Option<u16> = match ch {
            b'c' | b'C' => Some(523),
            b'd' | b'D' => Some(587),
            b'e' | b'E' => Some(659),
            b'f' | b'F' => Some(698),
            b'g' | b'G' => Some(784),
            b'a' | b'A' => Some(880),
            b'b' | b'B' => Some(988),
            b'r' | b'R' => Some(0),
            _ => None,
        };
        if let Some(mut freq) = base_freq {
            i += 1;
            if i < bytes.len() && bytes[i] == b'#' && freq > 0 {
                freq = (freq * 106) / 100;
                i += 1;
            }
            let dur = if i < bytes.len() && bytes[i].is_ascii_digit() {
                let d = bytes[i] - b'0';
                i += 1;
                match d {
                    0 => 500,
                    1 => 400,
                    2 => 300,
                    3 => 200,
                    4 => 125,
                    _ => 80,
                }
            } else {
                250
            };
            out[count] = MelodyNote {
                freq_hz: freq,
                duration_ms: dur,
            };
            count += 1;
        } else {
            i += 1;
        }
    }
    (out, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imelody_parses_notes() {
        let sample = "BEGIN:IMELODY\nMELODY:c2d2e2g1r3c1\nEND:IMELODY";
        let (notes, count) = parse_imelody_preview::<16>(sample);
        assert_eq!(count, 6);
        assert_eq!(notes[0].freq_hz, 523);
        assert_eq!(notes[4].freq_hz, 0);
    }
}
