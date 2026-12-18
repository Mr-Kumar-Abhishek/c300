//! `#![no_std]` microkernel & OS runtime for the Motorola C300.

#![no_std]

pub mod input;
pub mod storage;

use c300_hal::{CallState, HardwarePlatform, Key, KeyEvent, KeyKind, RingStyle};
pub use input::{InputMode, TextInput};
pub use storage::{
    CallKind, CallLogEntry, Contact, EmsIcon, FixedStr, MAX_CALL_LOG, MAX_CONTACTS,
    MAX_QUICK_NOTES, MAX_SMS, NvStorage, RINGTONE_PRESETS, SmsFolder, SmsMessage,
};

/// Selectable Motorola C300 LCD backlight colors.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BacklightColor {
    /// Classic C300 green backlight.
    #[default]
    Green,
    /// Cool blue backlight.
    Blue,
    /// Warm amber backlight.
    Amber,
    /// Crisp white backlight.
    White,
}

impl BacklightColor {
    /// Human-readable label for Settings UI.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Green => "Green",
            Self::Blue => "Blue",
            Self::Amber => "Amber",
            Self::White => "White",
        }
    }

    /// Cycles to the next backlight color.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Green => Self::Blue,
            Self::Blue => Self::Amber,
            Self::Amber => Self::White,
            Self::White => Self::Green,
        }
    }
}

/// Built-in idle screen monochrome wallpapers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Wallpaper {
    /// Plain idle screen.
    None,
    /// Motorola wing emblem.
    #[default]
    MotoWing,
    /// Scattered pixel starfield.
    Starfield,
    /// Subtle corner grid.
    Grid,
}

impl Wallpaper {
    /// Human-readable label for Settings UI.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::MotoWing => "Moto Wing",
            Self::Starfield => "Starfield",
            Self::Grid => "Grid",
        }
    }

    /// Cycles to the next wallpaper.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::None => Self::MotoWing,
            Self::MotoWing => Self::Starfield,
            Self::Starfield => Self::Grid,
            Self::Grid => Self::None,
        }
    }
}

/// System power and lock states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerState {
    /// Initial boot splash sequence.
    Booting,
    /// Normal idle standby screen.
    Idle,
    /// Active menu or application.
    Active,
    /// Keypad locked (`Menu + *` to unlock).
    KeyLocked,
    /// Low-power backlight-off sleep.
    Sleeping,
}

/// Alarm clock configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlarmState {
    /// Whether the alarm is enabled.
    pub enabled: bool,
    /// Alarm hour (`0..=23`).
    pub hour: u8,
    /// Alarm minute (`0..=59`).
    pub minute: u8,
}

impl Default for AlarmState {
    fn default() -> Self {
        Self {
            enabled: false,
            hour: 7,
            minute: 0,
        }
    }
}

/// Motorola C300 OS kernel holding hardware, storage, and system state.
#[derive(Debug, Clone)]
pub struct Kernel<H: HardwarePlatform> {
    /// Underlying hardware abstraction.
    pub hw: H,
    /// Fixed-capacity non-volatile storage.
    pub store: NvStorage,
    /// Current power state.
    pub power: PowerState,
    /// Alarm clock state.
    pub alarm: AlarmState,
    /// Monotonic OS tick counter (1 tick ≈ 1 second in simulator).
    pub ticks: u32,
    /// Pending unlock prompt (`Menu` pressed while locked).
    pub unlock_armed: bool,
    /// Active LCD backlight color theme.
    pub backlight_color: BacklightColor,
    /// Active idle screen wallpaper.
    pub wallpaper: Wallpaper,
    /// Whether the 30s idle screensaver is enabled.
    pub screensaver_enabled: bool,
    /// Whether the screensaver is currently displayed.
    pub screensaver_active: bool,
    /// Whether the alarm clock is currently ringing.
    pub alarm_ringing: bool,
    /// Transient status toast message.
    pub toast: FixedStr<24>,
    toast_ttl: u8,
    idle_secs: u16,
}

impl<H: HardwarePlatform> Kernel<H> {
    /// Creates a new kernel instance in [`PowerState::Booting`].
    #[must_use]
    pub fn new(hw: H) -> Self {
        Self {
            hw,
            store: NvStorage::with_defaults(),
            power: PowerState::Booting,
            alarm: AlarmState::default(),
            ticks: 0,
            unlock_armed: false,
            backlight_color: BacklightColor::default(),
            wallpaper: Wallpaper::default(),
            screensaver_enabled: true,
            screensaver_active: false,
            alarm_ringing: false,
            toast: FixedStr::new(),
            toast_ttl: 0,
            idle_secs: 0,
        }
    }

    /// Shows a short transient banner for `ttl_ticks`.
    pub fn show_toast(&mut self, msg: &str, ttl_ticks: u8) {
        self.toast.set(msg);
        self.toast_ttl = ttl_ticks;
    }

    /// Advances kernel timers, clock, battery, and GSM call timer by 1 second.
    pub fn tick_second(&mut self) {
        self.ticks = self.ticks.saturating_add(1);
        self.hw.clock_mut().advance_seconds(1);
        let in_call = matches!(self.hw.gsm().call_state, CallState::Connected { .. });
        self.hw.battery_mut().tick_seconds(1, in_call);
        self.hw.gsm_mut().tick_seconds(1);

        if self.power == PowerState::Booting && self.ticks >= 2 {
            self.power = PowerState::Idle;
        }
        let clk = *self.hw.clock();
        if self.alarm.enabled
            && !self.alarm_ringing
            && clk.hour == self.alarm.hour
            && clk.minute == self.alarm.minute
            && clk.second == 0
        {
            self.alarm_ringing = true;
            self.hw.audio_mut().buzzer_hz = 880;
            self.hw.audio_mut().vibra_active = true;
            self.show_toast("ALARM!", 5);
        }
        if self.power == PowerState::Idle && self.screensaver_enabled {
            self.idle_secs = self.idle_secs.saturating_add(1);
            if self.idle_secs >= 30 {
                self.screensaver_active = true;
            }
        } else {
            self.idle_secs = 0;
            self.screensaver_active = false;
        }
        if self.toast_ttl > 0 {
            self.toast_ttl -= 1;
            if self.toast_ttl == 0 {
                self.toast.clear();
            }
        }
    }

    /// Handles global hardware keys (long `#` ring toggle, keypad lock, `End` hangup).
    /// Returns `true` if the kernel consumed the event.
    pub fn handle_global_key(&mut self, ev: KeyEvent) -> bool {
        self.idle_secs = 0;
        self.screensaver_active = false;

        if self.alarm_ringing {
            self.alarm_ringing = false;
            self.hw.audio_mut().buzzer_hz = 0;
            self.hw.audio_mut().vibra_active = false;
            self.show_toast("Alarm Dismissed", 2);
            return true;
        }

        if self.power == PowerState::Booting {
            self.power = PowerState::Idle;
            return true;
        }

        if self.power == PowerState::KeyLocked {
            match ev.key {
                Key::Menu => {
                    self.unlock_armed = true;
                    self.show_toast("Press * to unlock", 3);
                }
                Key::Star if self.unlock_armed => {
                    self.power = PowerState::Idle;
                    self.unlock_armed = false;
                    self.hw.set_backlight(true);
                    self.show_toast("Keypad Unlocked", 2);
                }
                _ => {
                    self.unlock_armed = false;
                    self.show_toast("Keys Locked", 2);
                }
            }
            return true;
        }

        if ev.key == Key::Hash && ev.kind == KeyKind::LongPress {
            let next = match self.hw.audio().ring_style {
                RingStyle::Vibrate => RingStyle::Loud,
                _ => RingStyle::Vibrate,
            };
            self.hw.audio_mut().ring_style = next;
            self.show_toast(next.label(), 2);
            return true;
        }

        if ev.key == Key::End && self.hw.gsm().call_state != CallState::Idle {
            let num = FixedStr::<20>::from_str_trunc(self.hw.gsm().active_number());
            let dur = match self.hw.gsm().call_state {
                CallState::Connected { duration_secs } => {
                    duration_secs.min(u32::from(u16::MAX)) as u16
                }
                _ => 0,
            };
            self.hw.gsm_mut().hangup();
            self.store.add_call_log(CallKind::Dialed, num.as_str(), dur);
            self.show_toast("Call Ended", 2);
            return true;
        }

        false
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use c300_hal::VirtualHardware;

    #[test]
    fn kernel_boot_lock_unlock_and_ring_toggle() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        assert_eq!(kernel.power, PowerState::Booting);
        kernel.tick_second();
        kernel.tick_second();
        assert_eq!(kernel.power, PowerState::Idle);

        // Long press # toggles Vibrate <-> Loud
        assert!(kernel.handle_global_key(KeyEvent::long_press(Key::Hash)));
        assert_eq!(kernel.hw.audio().ring_style, RingStyle::Vibrate);
        assert!(kernel.handle_global_key(KeyEvent::long_press(Key::Hash)));
        assert_eq!(kernel.hw.audio().ring_style, RingStyle::Loud);

        // Keypad lock + Menu -> * unlock
        kernel.power = PowerState::KeyLocked;
        assert!(kernel.handle_global_key(KeyEvent::press(Key::Digit5)));
        assert_eq!(kernel.power, PowerState::KeyLocked);
        assert!(kernel.handle_global_key(KeyEvent::press(Key::Menu)));
        assert!(kernel.unlock_armed);
        assert!(kernel.handle_global_key(KeyEvent::press(Key::Star)));
        assert_eq!(kernel.power, PowerState::Idle);
    }

    #[test]
    fn kernel_end_key_hangs_up_and_logs_dialed_call() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        kernel.power = PowerState::Active;
        assert!(kernel.hw.gsm_mut().dial("5550199"));
        kernel.hw.gsm_mut().connect();
        kernel.tick_second();
        let before = kernel.store.call_logs().len();
        assert!(kernel.handle_global_key(KeyEvent::press(Key::End)));
        assert_eq!(kernel.hw.gsm().call_state, CallState::Idle);
        assert_eq!(kernel.store.call_logs().len(), before + 1);
    }

    #[test]
    fn kernel_alarm_triggers_and_dismisses_and_screensaver_activates() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        kernel.tick_second();
        kernel.tick_second();
        assert_eq!(kernel.power, PowerState::Idle);

        let clk = *kernel.hw.clock();
        kernel.alarm.enabled = true;
        kernel.alarm.hour = clk.hour;
        kernel.alarm.minute = (clk.minute + 1) % 60;

        for _ in 0..60 {
            kernel.tick_second();
        }
        assert!(kernel.alarm_ringing);
        assert!(kernel.screensaver_active);
        assert_eq!(kernel.hw.audio().buzzer_hz, 880);
        assert!(kernel.hw.audio().vibra_active);

        assert!(kernel.handle_global_key(KeyEvent::press(Key::SoftRight)));
        assert!(!kernel.alarm_ringing);
        assert!(!kernel.screensaver_active);
        assert_eq!(kernel.hw.audio().buzzer_hz, 0);
        assert!(!kernel.hw.audio().vibra_active);
    }
}
