//! `#![no_std]` fixed-capacity non-volatile storage for the Motorola C300.
//!
//! Models the C300's 100-entry Phonebook, SMS Inbox/Outbox, Recent Calls
//! (Dialed, Received, Missed), Quick Notes, and built-in i-Melody ringtones
//! without heap allocation.

#![allow(clippy::module_name_repetitions)]

/// Maximum number of contacts in the C300 phonebook.
pub const MAX_CONTACTS: usize = 100;
/// Maximum stored SMS messages.
pub const MAX_SMS: usize = 20;
/// Maximum stored call log entries.
pub const MAX_CALL_LOG: usize = 20;
/// Maximum stored Quick Notes.
pub const MAX_QUICK_NOTES: usize = 5;

/// Fixed-capacity ASCII/UTF-8 string buffer (no heap allocation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedStr<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> Default for FixedStr<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> FixedStr<N> {
    /// Creates an empty `FixedStr`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    /// Creates a `FixedStr` from `s`, truncating cleanly at UTF-8 char boundaries.
    #[must_use]
    pub fn from_str_trunc(s: &str) -> Self {
        let mut out = Self::new();
        out.set(s);
        out
    }

    /// Replaces the contents with `s`, truncating if longer than `N`.
    pub fn set(&mut self, s: &str) {
        self.len = 0;
        for ch in s.chars() {
            let mut tmp = [0u8; 4];
            let encoded = ch.encode_utf8(&mut tmp).as_bytes();
            if self.len + encoded.len() > N {
                break;
            }
            self.buf[self.len..self.len + encoded.len()].copy_from_slice(encoded);
            self.len += encoded.len();
        }
    }

    /// Appends a single character if capacity permits.
    pub fn push(&mut self, ch: char) -> bool {
        let mut tmp = [0u8; 4];
        let encoded = ch.encode_utf8(&mut tmp).as_bytes();
        if self.len + encoded.len() > N {
            return false;
        }
        self.buf[self.len..self.len + encoded.len()].copy_from_slice(encoded);
        self.len += encoded.len();
        true
    }

    /// Removes the last character, returning `true` if one was removed.
    pub fn pop(&mut self) -> bool {
        if self.len == 0 {
            return false;
        }
        let s = self.as_str();
        if let Some((idx, _)) = s.char_indices().next_back() {
            self.len = idx;
            true
        } else {
            self.len = 0;
            false
        }
    }

    /// Clears the string.
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// Returns the string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }

    /// Returns `true` if empty.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns byte length.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }
}

/// Phonebook contact entry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Contact {
    /// Contact display name (up to 16 bytes).
    pub name: FixedStr<16>,
    /// Phone number (up to 20 bytes).
    pub number: FixedStr<20>,
    /// Optional speed-dial slot (`1..=9`, `0` = none).
    pub speed_dial: u8,
}

/// SMS folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmsFolder {
    /// Received messages.
    Inbox,
    /// Sent messages.
    Outbox,
}

/// EMS picture/icon attachment for SMS messages.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EmsIcon {
    /// Standard plain-text SMS (no EMS attachment).
    #[default]
    None,
    /// Smiley face icon.
    Smiley,
    /// Heart icon.
    Heart,
    /// Bell icon.
    Bell,
    /// Musical note icon.
    Note,
    /// Handset icon.
    Phone,
}

const EMS_SMILEY: [u8; 8] = [0x3C, 0x42, 0xA5, 0x81, 0xA5, 0x99, 0x42, 0x3C];
const EMS_HEART: [u8; 8] = [0x00, 0x66, 0xFF, 0xFF, 0xFF, 0x7E, 0x3C, 0x18];
const EMS_BELL: [u8; 8] = [0x18, 0x3C, 0x3C, 0x3C, 0x7E, 0xFF, 0x00, 0x18];
const EMS_NOTE: [u8; 8] = [0x0E, 0x0A, 0x0A, 0x0A, 0x3E, 0x7E, 0x7C, 0x00];
const EMS_PHONE: [u8; 8] = [0x3C, 0x7E, 0xC3, 0x42, 0x18, 0x18, 0x3C, 0x00];

impl EmsIcon {
    /// Human-readable short label for UI.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "No Icon",
            Self::Smiley => "EMS:Smiley",
            Self::Heart => "EMS:Heart",
            Self::Bell => "EMS:Bell",
            Self::Note => "EMS:Note",
            Self::Phone => "EMS:Phone",
        }
    }

    /// Cycles to the next EMS icon.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::None => Self::Smiley,
            Self::Smiley => Self::Heart,
            Self::Heart => Self::Bell,
            Self::Bell => Self::Note,
            Self::Note => Self::Phone,
            Self::Phone => Self::None,
        }
    }

    /// Returns the 8×8 monochrome bitmap if an icon is attached.
    #[must_use]
    pub const fn bitmap(self) -> Option<&'static [u8; 8]> {
        match self {
            Self::None => None,
            Self::Smiley => Some(&EMS_SMILEY),
            Self::Heart => Some(&EMS_HEART),
            Self::Bell => Some(&EMS_BELL),
            Self::Note => Some(&EMS_NOTE),
            Self::Phone => Some(&EMS_PHONE),
        }
    }
}

/// SMS message entry (up to 160 chars).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmsMessage {
    /// Folder (`Inbox` or `Outbox`).
    pub folder: SmsFolder,
    /// Sender or recipient label/number.
    pub peer: FixedStr<20>,
    /// Message body (160-byte GSM SMS limit).
    pub body: FixedStr<160>,
    /// Optional EMS 8×8 icon attachment.
    pub ems: EmsIcon,
    /// Whether an inbox message has been read.
    pub read: bool,
}

impl Default for SmsMessage {
    fn default() -> Self {
        Self {
            folder: SmsFolder::Inbox,
            peer: FixedStr::new(),
            body: FixedStr::new(),
            ems: EmsIcon::None,
            read: true,
        }
    }
}

/// Call log category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    /// Outgoing dialed call.
    Dialed,
    /// Answered incoming call.
    Received,
    /// Unanswered incoming call.
    Missed,
}

/// Call log entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallLogEntry {
    /// Dialed, Received, or Missed.
    pub kind: CallKind,
    /// Phone number or contact name.
    pub peer: FixedStr<20>,
    /// Duration in seconds (`0` for missed).
    pub duration_secs: u16,
}

impl Default for CallLogEntry {
    fn default() -> Self {
        Self {
            kind: CallKind::Dialed,
            peer: FixedStr::new(),
            duration_secs: 0,
        }
    }
}

/// Built-in ringtone definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RingtonePreset {
    /// Tone name.
    pub name: &'static str,
    /// i-Melody payload.
    pub imelody: &'static str,
}

/// Default Motorola C300 monophonic ringtone presets.
pub const RINGTONE_PRESETS: [RingtonePreset; 5] = [
    RingtonePreset {
        name: "Moto Classic",
        imelody: "BEGIN:IMELODY\nMELODY:c2e2g2c1r3g2e2c1\nEND:IMELODY",
    },
    RingtonePreset {
        name: "Standard",
        imelody: "BEGIN:IMELODY\nMELODY:g3g3g3e2r3f3f3f3d2\nEND:IMELODY",
    },
    RingtonePreset {
        name: "Chime",
        imelody: "BEGIN:IMELODY\nMELODY:e2g2b2e1r3b2g2\nEND:IMELODY",
    },
    RingtonePreset {
        name: "Beep Once",
        imelody: "BEGIN:IMELODY\nMELODY:a3r2\nEND:IMELODY",
    },
    RingtonePreset {
        name: "Alert",
        imelody: "BEGIN:IMELODY\nMELODY:c4d4e4f4g4a4b4c3\nEND:IMELODY",
    },
];

/// Fixed-capacity NV store for the Motorola C300 OS.
#[derive(Debug, Clone)]
pub struct NvStorage {
    contacts: [Contact; MAX_CONTACTS],
    contact_count: usize,
    messages: [SmsMessage; MAX_SMS],
    message_count: usize,
    call_logs: [CallLogEntry; MAX_CALL_LOG],
    call_log_count: usize,
    quick_notes: [FixedStr<48>; MAX_QUICK_NOTES],
    custom_melody: FixedStr<64>,
    last_call_secs: u16,
    total_call_secs: u32,
}

impl Default for NvStorage {
    fn default() -> Self {
        Self::with_defaults()
    }
}

impl NvStorage {
    /// Creates NV storage populated with realistic Motorola C300 defaults.
    #[must_use]
    pub fn with_defaults() -> Self {
        let mut store = Self {
            contacts: [Contact::default(); MAX_CONTACTS],
            contact_count: 0,
            messages: [SmsMessage::default(); MAX_SMS],
            message_count: 0,
            call_logs: [CallLogEntry::default(); MAX_CALL_LOG],
            call_log_count: 0,
            quick_notes: [FixedStr::new(); MAX_QUICK_NOTES],
            custom_melody: FixedStr::from_str_trunc("c2e2g2c1"),
            last_call_secs: 0,
            total_call_secs: 0,
        };

        let _ = store.add_contact("Voicemail", "*86", 1);
        let _ = store.add_contact("Abhishek", "+919800012345", 2);
        let _ = store.add_contact("Support", "198", 3);
        let _ = store.add_contact("Emergency", "112", 0);

        let _ = store.add_sms(
            SmsFolder::Inbox,
            "MOTO-GSM",
            "Welcome to Motorola C300 Rust OS!",
            false,
        );
        let _ = store.add_sms(
            SmsFolder::Inbox,
            "Abhishek",
            "Call me back when free.",
            true,
        );
        let _ = store.add_sms(SmsFolder::Outbox, "Abhishek", "On my way!", true);

        let _ = store.add_call_log(CallKind::Dialed, "Abhishek", 42);
        let _ = store.add_call_log(CallKind::Received, "Support", 18);
        let _ = store.add_call_log(CallKind::Missed, "+919811100000", 0);

        store.quick_notes[0].set("Call me back");
        store.quick_notes[1].set("On my way!");
        store.quick_notes[2].set("Busy, talk later");
        store.quick_notes[3].set("Where are you?");
        store.quick_notes[4].set("OK, thanks!");

        store
    }

    /// Returns slice of active contacts.
    #[must_use]
    pub fn contacts(&self) -> &[Contact] {
        &self.contacts[..self.contact_count]
    }

    /// Adds a contact if space (< 100) remains.
    pub fn add_contact(&mut self, name: &str, number: &str, speed_dial: u8) -> bool {
        if self.contact_count >= MAX_CONTACTS || name.is_empty() || number.is_empty() {
            return false;
        }
        self.contacts[self.contact_count] = Contact {
            name: FixedStr::from_str_trunc(name),
            number: FixedStr::from_str_trunc(number),
            speed_dial,
        };
        self.contact_count += 1;
        true
    }

    /// Deletes contact at `index`.
    pub fn delete_contact(&mut self, index: usize) -> bool {
        if index >= self.contact_count {
            return false;
        }
        for i in index..self.contact_count - 1 {
            self.contacts[i] = self.contacts[i + 1];
        }
        self.contact_count -= 1;
        true
    }

    /// Looks up a contact by speed dial (`1..=9`).
    #[must_use]
    pub fn find_speed_dial(&self, digit: u8) -> Option<&Contact> {
        self.contacts[..self.contact_count]
            .iter()
            .find(|c| c.speed_dial == digit && digit != 0)
    }

    /// Assigns a speed-dial digit (`0..=9`, `0` clears) to contact at `index`.
    pub fn set_contact_speed_dial(&mut self, index: usize, digit: u8) -> bool {
        if index >= self.contact_count || digit > 9 {
            return false;
        }
        if digit != 0 {
            for c in &mut self.contacts[..self.contact_count] {
                if c.speed_dial == digit {
                    c.speed_dial = 0;
                }
            }
        }
        self.contacts[index].speed_dial = digit;
        true
    }

    /// Adds a plain SMS message (evicts oldest if full).
    pub fn add_sms(&mut self, folder: SmsFolder, peer: &str, body: &str, read: bool) -> bool {
        self.add_ems(folder, peer, body, EmsIcon::None, read)
    }

    /// Adds an EMS/SMS message with an optional 8×8 icon (evicts oldest if full).
    pub fn add_ems(
        &mut self,
        folder: SmsFolder,
        peer: &str,
        body: &str,
        ems: EmsIcon,
        read: bool,
    ) -> bool {
        if body.is_empty() && ems == EmsIcon::None {
            return false;
        }
        if self.message_count >= MAX_SMS {
            for i in 0..MAX_SMS - 1 {
                self.messages[i] = self.messages[i + 1];
            }
            self.message_count = MAX_SMS - 1;
        }
        self.messages[self.message_count] = SmsMessage {
            folder,
            peer: FixedStr::from_str_trunc(peer),
            body: FixedStr::from_str_trunc(body),
            ems,
            read,
        };
        self.message_count += 1;
        true
    }

    /// Returns all stored messages.
    #[must_use]
    pub fn messages(&self) -> &[SmsMessage] {
        &self.messages[..self.message_count]
    }

    /// Marks an inbox message at `index` as read.
    pub fn mark_sms_read(&mut self, index: usize) {
        if index < self.message_count {
            self.messages[index].read = true;
        }
    }

    /// Deletes message at `index`.
    pub fn delete_sms(&mut self, index: usize) -> bool {
        if index >= self.message_count {
            return false;
        }
        for i in index..self.message_count - 1 {
            self.messages[i] = self.messages[i + 1];
        }
        self.message_count -= 1;
        true
    }

    /// Count of unread inbox messages.
    #[must_use]
    pub fn unread_sms_count(&self) -> usize {
        self.messages[..self.message_count]
            .iter()
            .filter(|m| m.folder == SmsFolder::Inbox && !m.read)
            .count()
    }

    /// Records a call log entry (most recent first).
    pub fn add_call_log(&mut self, kind: CallKind, peer: &str, duration_secs: u16) -> bool {
        if peer.is_empty() {
            return false;
        }
        let new_len = (self.call_log_count + 1).min(MAX_CALL_LOG);
        for i in (1..new_len).rev() {
            self.call_logs[i] = self.call_logs[i - 1];
        }
        self.call_logs[0] = CallLogEntry {
            kind,
            peer: FixedStr::from_str_trunc(peer),
            duration_secs,
        };
        self.call_log_count = new_len;
        self.last_call_secs = duration_secs;
        self.total_call_secs = self
            .total_call_secs
            .saturating_add(u32::from(duration_secs));
        true
    }

    /// Returns call log entries (newest first).
    #[must_use]
    pub fn call_logs(&self) -> &[CallLogEntry] {
        &self.call_logs[..self.call_log_count]
    }

    /// Clears all stored call log entries.
    pub fn clear_call_logs(&mut self) {
        self.call_log_count = 0;
    }

    /// Returns duration of the most recent logged call in seconds.
    #[must_use]
    pub const fn last_call_secs(&self) -> u16 {
        self.last_call_secs
    }

    /// Returns cumulative call duration in seconds.
    #[must_use]
    pub const fn total_call_secs(&self) -> u32 {
        self.total_call_secs
    }

    /// Returns the user-composed i-Melody string ("My Tone").
    #[must_use]
    pub fn custom_melody(&self) -> &str {
        self.custom_melody.as_str()
    }

    /// Updates the user-composed i-Melody string ("My Tone").
    pub fn set_custom_melody(&mut self, melody: &str) {
        self.custom_melody.set(melody);
    }

    /// Returns built-in Quick Notes.
    #[must_use]
    pub const fn quick_notes(&self) -> &[FixedStr<48>; MAX_QUICK_NOTES] {
        &self.quick_notes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phonebook_capacity_and_delete() {
        let mut store = NvStorage::with_defaults();
        let initial = store.contacts().len();
        assert!(store.add_contact("Test", "12345", 9));
        assert_eq!(store.contacts().len(), initial + 1);
        assert!(store.find_speed_dial(9).is_some());
        assert!(store.delete_contact(initial));
        assert_eq!(store.contacts().len(), initial);
    }
}
