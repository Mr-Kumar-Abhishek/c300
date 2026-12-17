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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contact {
    /// Contact display name (up to 16 bytes).
    pub name: FixedStr<16>,
    /// Phone number (up to 20 bytes).
    pub number: FixedStr<20>,
    /// Optional speed-dial slot (`1..=9`, `0` = none).
    pub speed_dial: u8,
}

impl Default for Contact {
    fn default() -> Self {
        Self {
            name: FixedStr::new(),
            number: FixedStr::new(),
            speed_dial: 0,
        }
    }
}

/// SMS folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmsFolder {
    /// Received messages.
    Inbox,
    /// Sent messages.
    Outbox,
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
    /// Whether an inbox message has been read.
    pub read: bool,
}

impl Default for SmsMessage {
    fn default() -> Self {
        Self {
            folder: SmsFolder::Inbox,
            peer: FixedStr::new(),
            body: FixedStr::new(),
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

    /// Adds an SMS message (evicts oldest if full).
    pub fn add_sms(&mut self, folder: SmsFolder, peer: &str, body: &str, read: bool) -> bool {
        if body.is_empty() {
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
        true
    }

    /// Returns call log entries (newest first).
    #[must_use]
    pub fn call_logs(&self) -> &[CallLogEntry] {
        &self.call_logs[..self.call_log_count]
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
