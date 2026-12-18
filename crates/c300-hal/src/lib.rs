//! `#![no_std]` Hardware Abstraction Layer for the Motorola C300.
//!
//! Models the C300's 98×64 monochrome graphic display, physical keypad,
//! dual-band GSM 900/1800 modem, monophonic buzzer + VibraCall motor,
//! 600 mAh Li-Ion battery, and real-time clock.

#![no_std]

pub mod audio;
pub mod display;
pub mod gsm;
pub mod keypad;

pub use audio::{AudioState, MelodyNote, RingStyle, parse_imelody_preview};
pub use display::{Framebuffer, LCD_HEIGHT, LCD_WIDTH};
pub use gsm::{CallState, GsmModem, SimStatus};
pub use keypad::{Key, KeyEvent, KeyKind};

/// Removable 600 mAh Li-Ion battery state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryState {
    /// Charge level in percent (`0..=100`).
    pub percent: u8,
    /// Whether an external charger is connected.
    pub charging: bool,
    /// Nominal capacity in mAh (Motorola C300: 600 mAh).
    pub capacity_mah: u16,
}

impl Default for BatteryState {
    fn default() -> Self {
        Self {
            percent: 85,
            charging: false,
            capacity_mah: 600,
        }
    }
}

impl BatteryState {
    /// Returns 0..=3 battery bars for the 98×64 status bar.
    #[must_use]
    pub const fn bars(self) -> u8 {
        if self.percent >= 75 {
            3
        } else if self.percent >= 40 {
            2
        } else if self.percent >= 15 {
            1
        } else {
            0
        }
    }

    /// Simulates battery drain or charge over `seconds`.
    pub fn tick_seconds(&mut self, seconds: u32, in_call: bool) {
        if self.charging {
            let gain = (seconds / 30).min(100) as u8;
            self.percent = self.percent.saturating_add(gain).min(100);
        } else if in_call {
            // ~5h talk time ≈ 1% every 180s
            let drain = (seconds / 180).min(100) as u8;
            self.percent = self.percent.saturating_sub(drain);
        } else {
            // ~120h standby ≈ 1% every 4320s
            let drain = (seconds / 4320).min(100) as u8;
            self.percent = self.percent.saturating_sub(drain);
        }
    }
}

/// Real-time clock date and time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockTime {
    /// Year (e.g. 2002 or 2026).
    pub year: u16,
    /// Month (`1..=12`).
    pub month: u8,
    /// Day of month (`1..=31`).
    pub day: u8,
    /// Hour (`0..=23`).
    pub hour: u8,
    /// Minute (`0..=59`).
    pub minute: u8,
    /// Second (`0..=59`).
    pub second: u8,
}

impl Default for ClockTime {
    fn default() -> Self {
        Self {
            year: 2002,
            month: 9,
            day: 15,
            hour: 12,
            minute: 0,
            second: 0,
        }
    }
}

impl ClockTime {
    /// Advances the clock by `delta_seconds`.
    pub fn advance_seconds(&mut self, delta_seconds: u32) {
        let total_secs = u32::from(self.second) + delta_seconds;
        self.second = (total_secs % 60) as u8;
        let total_mins = u32::from(self.minute) + total_secs / 60;
        self.minute = (total_mins % 60) as u8;
        let total_hours = u32::from(self.hour) + total_mins / 60;
        self.hour = (total_hours % 24) as u8;
        let extra_days = total_hours / 24;
        if extra_days > 0 {
            let new_day = u32::from(self.day) + extra_days;
            self.day = (((new_day - 1) % 30) + 1) as u8;
        }
    }
}

/// Abstraction over physical or simulated C300 hardware peripherals.
pub trait HardwarePlatform {
    /// Returns a mutable reference to the 98×64 monochrome framebuffer.
    fn framebuffer_mut(&mut self) -> &mut Framebuffer;
    /// Returns a shared reference to the 98×64 monochrome framebuffer.
    fn framebuffer(&self) -> &Framebuffer;
    /// Returns a mutable reference to the GSM modem.
    fn gsm_mut(&mut self) -> &mut GsmModem;
    /// Returns a shared reference to the GSM modem.
    fn gsm(&self) -> &GsmModem;
    /// Returns a mutable reference to the audio/VibraCall subsystem.
    fn audio_mut(&mut self) -> &mut AudioState;
    /// Returns a shared reference to the audio/VibraCall subsystem.
    fn audio(&self) -> &AudioState;
    /// Returns a mutable reference to the battery state.
    fn battery_mut(&mut self) -> &mut BatteryState;
    /// Returns a shared reference to the battery state.
    fn battery(&self) -> &BatteryState;
    /// Returns a mutable reference to the RTC.
    fn clock_mut(&mut self) -> &mut ClockTime;
    /// Returns a shared reference to the RTC.
    fn clock(&self) -> &ClockTime;
    /// Sets display backlight state (`true` = on).
    fn set_backlight(&mut self, on: bool);
    /// Returns whether display backlight is currently on.
    fn backlight(&self) -> bool;
    /// Sets display contrast (`0..=15`).
    fn set_contrast(&mut self, level: u8);
    /// Returns current display contrast (`0..=15`).
    fn contrast(&self) -> u8;
}

/// Default in-memory hardware implementation for `#![no_std]` targets and simulators.
#[derive(Debug, Clone)]
pub struct VirtualHardware {
    fb: Framebuffer,
    gsm: GsmModem,
    audio: AudioState,
    battery: BatteryState,
    clock: ClockTime,
    backlight: bool,
    contrast: u8,
}

impl Default for VirtualHardware {
    fn default() -> Self {
        Self {
            fb: Framebuffer::new(),
            gsm: GsmModem::default(),
            audio: AudioState::default(),
            battery: BatteryState::default(),
            clock: ClockTime::default(),
            backlight: true,
            contrast: 8,
        }
    }
}

impl HardwarePlatform for VirtualHardware {
    fn framebuffer_mut(&mut self) -> &mut Framebuffer {
        &mut self.fb
    }
    fn framebuffer(&self) -> &Framebuffer {
        &self.fb
    }
    fn gsm_mut(&mut self) -> &mut GsmModem {
        &mut self.gsm
    }
    fn gsm(&self) -> &GsmModem {
        &self.gsm
    }
    fn audio_mut(&mut self) -> &mut AudioState {
        &mut self.audio
    }
    fn audio(&self) -> &AudioState {
        &self.audio
    }
    fn battery_mut(&mut self) -> &mut BatteryState {
        &mut self.battery
    }
    fn battery(&self) -> &BatteryState {
        &self.battery
    }
    fn clock_mut(&mut self) -> &mut ClockTime {
        &mut self.clock
    }
    fn clock(&self) -> &ClockTime {
        &self.clock
    }
    fn set_backlight(&mut self, on: bool) {
        self.backlight = on;
    }
    fn backlight(&self) -> bool {
        self.backlight
    }
    fn set_contrast(&mut self, level: u8) {
        self.contrast = level.min(15);
    }
    fn contrast(&self) -> u8 {
        self.contrast
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_bars_drain_and_charge() {
        let mut bat = BatteryState::default();
        assert_eq!(bat.capacity_mah, 600);
        assert_eq!(bat.bars(), 3);

        bat.tick_seconds(1800, true); // 10% in-call drain
        assert_eq!(bat.percent, 75);
        assert_eq!(bat.bars(), 3);

        bat.tick_seconds(4320, false); // 1% standby drain
        assert_eq!(bat.percent, 74);
        assert_eq!(bat.bars(), 2);

        bat.charging = true;
        bat.tick_seconds(900, false);
        assert_eq!(bat.percent, 100);
    }

    #[test]
    fn clock_rollover_and_virtual_hardware_controls() {
        let mut clk = ClockTime {
            year: 2002,
            month: 9,
            day: 30,
            hour: 23,
            minute: 59,
            second: 50,
        };
        clk.advance_seconds(15);
        assert_eq!(clk.hour, 0);
        assert_eq!(clk.minute, 0);
        assert_eq!(clk.second, 5);
        assert_eq!(clk.day, 1);

        let mut hw = VirtualHardware::default();
        hw.set_backlight(false);
        assert!(!hw.backlight());
        hw.set_contrast(99);
        assert_eq!(hw.contrast(), 15);
    }
}
