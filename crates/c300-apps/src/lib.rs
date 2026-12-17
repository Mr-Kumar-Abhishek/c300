//! `#![no_std]` Motorola C300 OS application suite and top-level state machine.

#![no_std]

pub mod calls;
pub mod games;
pub mod messages;
pub mod phonebook;
pub mod ringstyles;
pub mod settings;
pub mod tools;
pub mod wap;

use c300_hal::{CallState, Framebuffer, HardwarePlatform, Key, KeyEvent};
use c300_kernel::{FixedStr, Kernel, PowerState};
use c300_ui::{draw_dialog, draw_header, draw_menu_list, draw_soft_keys, draw_status_bar};

use calls::{CallsApp, render_active_call};
use games::GamesApp;
use messages::MessagesApp;
use phonebook::PhonebookApp;
use ringstyles::RingStylesApp;
use settings::SettingsApp;
use tools::ToolsApp;
use wap::WapApp;

/// Top-level screen in the Motorola C300 OS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Standby / Idle screen.
    Idle,
    /// 8-item Main Menu.
    MainMenu,
    /// Phonebook application.
    Phonebook,
    /// Recent Calls application.
    Calls,
    /// Messages application.
    Messages,
    /// Ring Styles application.
    RingStyles,
    /// Built-in Games (*Numbers*, *Answer*).
    Games,
    /// Tools (Calculator, Alarm, Clock).
    Tools,
    /// WAP 2.0 microbrowser.
    Wap,
    /// Settings & Phone Status.
    Settings,
}

const MAIN_MENU_ITEMS: [&str; 8] = [
    "Phonebook",
    "Recent Calls",
    "Messages",
    "Ring Styles",
    "Games",
    "Tools",
    "WAP Browser",
    "Settings",
];

/// Complete Motorola C300 OS instance.
#[derive(Debug, Clone)]
pub struct C300Os<H: HardwarePlatform> {
    /// OS kernel (hardware, storage, timers, power state).
    pub kernel: Kernel<H>,
    /// Current active screen.
    pub screen: Screen,
    /// Selected index on the Main Menu.
    pub menu_idx: usize,
    /// Idle quick-dial buffer.
    pub dial_buf: FixedStr<20>,
    phonebook: PhonebookApp,
    calls: CallsApp,
    messages: MessagesApp,
    ringstyles: RingStylesApp,
    games: GamesApp,
    tools: ToolsApp,
    wap: WapApp,
    settings: SettingsApp,
}

impl<H: HardwarePlatform> C300Os<H> {
    /// Boots a new Motorola C300 OS instance.
    #[must_use]
    pub fn new(hw: H) -> Self {
        Self {
            kernel: Kernel::new(hw),
            screen: Screen::Idle,
            menu_idx: 0,
            dial_buf: FixedStr::new(),
            phonebook: PhonebookApp::default(),
            calls: CallsApp::default(),
            messages: MessagesApp::default(),
            ringstyles: RingStylesApp::default(),
            games: GamesApp::default(),
            tools: ToolsApp::default(),
            wap: WapApp::default(),
            settings: SettingsApp::default(),
        }
    }

    /// Advances the OS by 1 second.
    pub fn tick_second(&mut self) {
        self.kernel.tick_second();
    }

    /// Dispatches a keypad event through the kernel and active app.
    pub fn handle_key(&mut self, ev: KeyEvent) {
        if self.kernel.handle_global_key(ev) {
            return;
        }

        // Active GSM call intercepts Call/SoftLeft (Answer) while dialing/ringing.
        if self.kernel.hw.gsm().call_state != CallState::Idle {
            if matches!(ev.key, Key::Call | Key::SoftLeft) {
                self.kernel.hw.gsm_mut().connect();
            }
            return;
        }

        let key = ev.key;
        match self.screen {
            Screen::Idle => self.handle_idle_key(key),
            Screen::MainMenu => self.handle_main_menu_key(key),
            Screen::Phonebook => {
                if self.phonebook.handle_key(&mut self.kernel, key) {
                    self.screen = Screen::MainMenu;
                }
            }
            Screen::Calls => {
                if self.calls.handle_key(&mut self.kernel, key) {
                    self.screen = Screen::MainMenu;
                }
            }
            Screen::Messages => {
                if self.messages.handle_key(&mut self.kernel, key) {
                    self.screen = Screen::MainMenu;
                }
            }
            Screen::RingStyles => {
                if self.ringstyles.handle_key(&mut self.kernel, key) {
                    self.screen = Screen::MainMenu;
                }
            }
            Screen::Games => {
                if self.games.handle_key(&mut self.kernel, key) {
                    self.screen = Screen::MainMenu;
                }
            }
            Screen::Tools => {
                if self.tools.handle_key(&mut self.kernel, key) {
                    self.screen = Screen::MainMenu;
                }
            }
            Screen::Wap => {
                if self.wap.handle_key(key) {
                    self.screen = Screen::MainMenu;
                }
            }
            Screen::Settings => {
                if self.settings.handle_key(&mut self.kernel, key) {
                    self.screen = Screen::MainMenu;
                }
            }
        }
    }

    fn handle_idle_key(&mut self, key: Key) {
        if let Some(ch) = key.as_dial_char() {
            self.dial_buf.push(ch);
            return;
        }
        match key {
            Key::Clear => {
                self.dial_buf.pop();
            }
            Key::Call => {
                if !self.dial_buf.is_empty() {
                    let num = self.dial_buf;
                    self.kernel.hw.gsm_mut().dial(num.as_str());
                    self.dial_buf.clear();
                }
            }
            Key::Menu => {
                self.dial_buf.clear();
                self.screen = Screen::MainMenu;
                self.kernel.power = PowerState::Active;
            }
            Key::SoftLeft => {
                self.messages.reset();
                self.screen = Screen::Messages;
                self.kernel.power = PowerState::Active;
            }
            Key::SoftRight => {
                self.phonebook.reset();
                self.screen = Screen::Phonebook;
                self.kernel.power = PowerState::Active;
            }
            Key::End => self.dial_buf.clear(),
            _ => {}
        }
    }

    fn handle_main_menu_key(&mut self, key: Key) {
        match key {
            Key::Up => {
                self.menu_idx = if self.menu_idx == 0 {
                    MAIN_MENU_ITEMS.len() - 1
                } else {
                    self.menu_idx - 1
                };
            }
            Key::Down => {
                self.menu_idx = (self.menu_idx + 1) % MAIN_MENU_ITEMS.len();
            }
            Key::SoftLeft | Key::Menu => match self.menu_idx {
                0 => {
                    self.phonebook.reset();
                    self.screen = Screen::Phonebook;
                }
                1 => self.screen = Screen::Calls,
                2 => {
                    self.messages.reset();
                    self.screen = Screen::Messages;
                }
                3 => self.screen = Screen::RingStyles,
                4 => {
                    self.games.reset();
                    self.screen = Screen::Games;
                }
                5 => {
                    self.tools.reset();
                    self.screen = Screen::Tools;
                }
                6 => {
                    self.wap.reset();
                    self.screen = Screen::Wap;
                }
                _ => {
                    self.settings.reset();
                    self.screen = Screen::Settings;
                }
            },
            Key::SoftRight | Key::End => {
                self.screen = Screen::Idle;
                self.kernel.power = PowerState::Idle;
            }
            _ => {}
        }
    }

    /// Renders the current OS frame into the 98×64 hardware framebuffer.
    pub fn render(&mut self) {
        let locked = self.kernel.power == PowerState::KeyLocked;
        let booting = self.kernel.power == PowerState::Booting;
        let signal = self.kernel.hw.gsm().signal_bars;
        let battery = *self.kernel.hw.battery();
        let ring_style = self.kernel.hw.audio().ring_style;
        let unread = self.kernel.store.unread_sms_count();

        let mut fb = Framebuffer::new();
        if booting {
            fb.draw_rect(1, 1, 96, 62, true);
            fb.draw_str(12, 16, "MOTOROLA C300", true);
            fb.draw_str(18, 30, "Rust no_std", true);
            fb.draw_str(24, 42, "OS v0.1.0", true);
            *self.kernel.hw.framebuffer_mut() = fb;
            return;
        }

        draw_status_bar(&mut fb, signal, battery, ring_style, unread, locked);

        if self.kernel.hw.gsm().call_state != CallState::Idle {
            render_active_call(&self.kernel, &mut fb);
        } else {
            match self.screen {
                Screen::Idle => self.render_idle(&mut fb, locked),
                Screen::MainMenu => {
                    draw_header(&mut fb, "Main Menu");
                    draw_menu_list(&mut fb, &MAIN_MENU_ITEMS, self.menu_idx);
                    draw_soft_keys(&mut fb, "Select", "", "Exit");
                }
                Screen::Phonebook => self.phonebook.render(&self.kernel, &mut fb),
                Screen::Calls => self.calls.render(&self.kernel, &mut fb),
                Screen::Messages => self.messages.render(&self.kernel, &mut fb),
                Screen::RingStyles => self.ringstyles.render(&self.kernel, &mut fb),
                Screen::Games => self.games.render(&mut fb),
                Screen::Tools => self.tools.render(&self.kernel, &mut fb),
                Screen::Wap => self.wap.render(&mut fb),
                Screen::Settings => self.settings.render(&self.kernel, &mut fb),
            }
        }

        if !self.kernel.toast.is_empty() {
            draw_dialog(&mut fb, self.kernel.toast.as_str(), "");
        }

        *self.kernel.hw.framebuffer_mut() = fb;
    }

    fn render_idle(&self, fb: &mut Framebuffer, locked: bool) {
        if !self.dial_buf.is_empty() {
            draw_header(fb, "Dial");
            fb.draw_str(4, 26, self.dial_buf.as_str(), true);
            draw_soft_keys(fb, "Clear", "Call", "Back");
            return;
        }

        fb.draw_str(24, 16, self.kernel.hw.gsm().operator, true);
        let clk = self.kernel.hw.clock();
        let mut time_buf = FixedStr::<8>::new();
        time_buf.push(char::from(b'0' + (clk.hour / 10) % 10));
        time_buf.push(char::from(b'0' + (clk.hour % 10)));
        time_buf.push(':');
        time_buf.push(char::from(b'0' + (clk.minute / 10) % 10));
        time_buf.push(char::from(b'0' + (clk.minute % 10)));
        fb.draw_str(34, 29, time_buf.as_str(), true);

        if locked {
            draw_soft_keys(fb, "", "Menu+*", "Unlock");
        } else {
            draw_soft_keys(fb, "Msg", "Menu", "Names");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use c300_hal::VirtualHardware;

    #[test]
    fn boot_and_navigate_menu() {
        let mut os = C300Os::new(VirtualHardware::default());
        assert_eq!(os.kernel.power, PowerState::Booting);
        os.tick_second();
        os.tick_second();
        assert_eq!(os.kernel.power, PowerState::Idle);
        os.handle_key(KeyEvent::press(Key::Menu));
        assert_eq!(os.screen, Screen::MainMenu);
        os.render();
        assert!(
            os.kernel
                .hw
                .framebuffer()
                .as_bytes()
                .iter()
                .any(|&b| b != 0)
        );
    }
}
