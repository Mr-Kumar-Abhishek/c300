//! Dual-band GSM 900/1800 modem state machine and Mini-SIM status.

/// Mini-SIM card presence and lock status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimStatus {
    /// Mini-SIM inserted and ready.
    Ready,
    /// No SIM inserted (emergency calls only).
    Missing,
}

/// Active GSM voice call state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallState {
    /// No active call.
    Idle,
    /// Outgoing call being established.
    Dialing,
    /// Incoming call ringing.
    Ringing,
    /// Active connected call with elapsed seconds.
    Connected {
        /// Call duration in seconds.
        duration_secs: u32,
    },
}

/// Simulated GSM 900/1800 baseband modem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GsmModem {
    /// Signal strength (`0..=5`).
    pub signal_bars: u8,
    /// Registered GSM band label.
    pub band: &'static str,
    /// Registered network operator name.
    pub operator: &'static str,
    /// Mini-SIM status.
    pub sim: SimStatus,
    /// Current call state.
    pub call_state: CallState,
    /// Active remote phone number (ASCII bytes, zero-padded).
    active_number: [u8; 24],
    active_number_len: usize,
}

impl Default for GsmModem {
    fn default() -> Self {
        Self {
            signal_bars: 4,
            band: "GSM 900/1800",
            operator: "MOTO-GSM",
            sim: SimStatus::Ready,
            call_state: CallState::Idle,
            active_number: [0; 24],
            active_number_len: 0,
        }
    }
}

impl GsmModem {
    /// Initiates an outgoing call to `number`.
    pub fn dial(&mut self, number: &str) -> bool {
        if number.is_empty() || self.sim != SimStatus::Ready && number != "112" && number != "911" {
            return false;
        }
        self.set_active_number(number);
        self.call_state = CallState::Dialing;
        true
    }

    /// Transitions a dialing/ringing call to connected.
    pub fn connect(&mut self) {
        if matches!(self.call_state, CallState::Dialing | CallState::Ringing) {
            self.call_state = CallState::Connected { duration_secs: 0 };
        }
    }

    /// Ends the current call and returns to `Idle`.
    pub fn hangup(&mut self) {
        self.call_state = CallState::Idle;
        self.active_number_len = 0;
    }

    /// Advances active call timer by `seconds`.
    pub fn tick_seconds(&mut self, seconds: u32) {
        if let CallState::Connected { duration_secs } = &mut self.call_state {
            *duration_secs = duration_secs.saturating_add(seconds);
        }
    }

    /// Returns the currently dialed/connected number as `&str`.
    #[must_use]
    pub fn active_number(&self) -> &str {
        core::str::from_utf8(&self.active_number[..self.active_number_len]).unwrap_or("")
    }

    fn set_active_number(&mut self, number: &str) {
        let bytes = number.as_bytes();
        let len = bytes.len().min(self.active_number.len());
        self.active_number[..len].copy_from_slice(&bytes[..len]);
        self.active_number_len = len;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gsm_dial_connect_tick_and_hangup() {
        let mut modem = GsmModem::default();
        assert!(!modem.dial(""));
        assert!(modem.dial("5551234"));
        assert_eq!(modem.call_state, CallState::Dialing);
        assert_eq!(modem.active_number(), "5551234");

        modem.connect();
        assert_eq!(modem.call_state, CallState::Connected { duration_secs: 0 });
        modem.tick_seconds(12);
        assert_eq!(modem.call_state, CallState::Connected { duration_secs: 12 });

        modem.hangup();
        assert_eq!(modem.call_state, CallState::Idle);
        assert_eq!(modem.active_number(), "");
    }

    #[test]
    fn gsm_missing_sim_allows_emergency_only() {
        let mut modem = GsmModem {
            sim: SimStatus::Missing,
            ..GsmModem::default()
        };
        assert!(!modem.dial("5551234"));
        assert!(modem.dial("112"));
        modem.hangup();
        assert!(modem.dial("911"));
    }
}
