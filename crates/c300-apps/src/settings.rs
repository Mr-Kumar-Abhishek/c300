//! Settings & Phone Status application (Keypad Lock, Contrast, Backlight, C300 Specs).

use c300_hal::{Framebuffer, HardwarePlatform, Key};
use c300_kernel::{FixedStr, Kernel, PowerState};
use c300_ui::{draw_header, draw_menu_list, draw_soft_keys};

/// Settings sub-screens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SettingsView {
    /// Settings menu.
    #[default]
    Menu,
    /// Phone hardware & OS status.
    PhoneStatus,
}

/// Settings application state.
#[derive(Debug, Default, Clone)]
pub struct SettingsApp {
    /// Active view.
    pub view: SettingsView,
    /// Selected menu item.
    pub selected: usize,
}

impl SettingsApp {
    /// Resets to Settings menu.
    pub fn reset(&mut self) {
        self.view = SettingsView::Menu;
        self.selected = 0;
    }

    /// Handles keypad input. Returns `true` to exit back to Main Menu.
    pub fn handle_key<H: HardwarePlatform>(&mut self, kernel: &mut Kernel<H>, key: Key) -> bool {
        match self.view {
            SettingsView::Menu => match key {
                Key::Up => {
                    self.selected = if self.selected == 0 {
                        6
                    } else {
                        self.selected - 1
                    }
                }
                Key::Down => self.selected = (self.selected + 1) % 7,
                Key::SoftLeft | Key::Menu => match self.selected {
                    0 => {
                        kernel.power = PowerState::KeyLocked;
                        kernel.show_toast("Keys Locked", 2);
                        return true;
                    }
                    1 => {
                        let next = !kernel.hw.backlight();
                        kernel.hw.set_backlight(next);
                        kernel.show_toast(if next { "Light On" } else { "Light Off" }, 2);
                    }
                    2 => {
                        let next = (kernel.hw.contrast() + 2) % 16;
                        kernel.hw.set_contrast(next);
                        kernel.show_toast("Contrast Set", 2);
                    }
                    3 => {
                        kernel.backlight_color = kernel.backlight_color.next();
                        kernel.show_toast(kernel.backlight_color.label(), 2);
                    }
                    4 => {
                        kernel.wallpaper = kernel.wallpaper.next();
                        kernel.show_toast(kernel.wallpaper.label(), 2);
                    }
                    5 => {
                        kernel.screensaver_enabled = !kernel.screensaver_enabled;
                        kernel.show_toast(
                            if kernel.screensaver_enabled {
                                "Saver: ON"
                            } else {
                                "Saver: OFF"
                            },
                            2,
                        );
                    }
                    _ => self.view = SettingsView::PhoneStatus,
                },
                Key::SoftRight | Key::End => return true,
                _ => {}
            },
            SettingsView::PhoneStatus => {
                if matches!(key, Key::SoftRight | Key::End) {
                    self.view = SettingsView::Menu;
                }
            }
        }
        false
    }

    /// Renders Settings UI.
    pub fn render<H: HardwarePlatform>(&self, kernel: &Kernel<H>, fb: &mut Framebuffer) {
        match self.view {
            SettingsView::Menu => {
                draw_header(fb, "Settings");
                draw_menu_list(
                    fb,
                    &[
                        "Lock Keypad",
                        "Toggle Backlight",
                        "Contrast Level",
                        "Backlight Color",
                        "Wallpaper",
                        "Screensaver",
                        "Phone Status",
                    ],
                    self.selected,
                );
                draw_soft_keys(fb, "Select", "", "Back");
            }
            SettingsView::PhoneStatus => {
                draw_header(fb, "Motorola C300");
                fb.draw_str(2, 20, "LCD: 98x64 Mono", true);
                fb.draw_str(2, 30, "Mem: 128KB / 100", true);
                let mut bat = FixedStr::<16>::new();
                bat.set("Bat: ");
                let p = kernel.hw.battery().percent;
                if p >= 100 {
                    bat.push('1');
                    bat.push('0');
                    bat.push('0');
                } else {
                    if p >= 10 {
                        bat.push(char::from(b'0' + (p / 10)));
                    }
                    bat.push(char::from(b'0' + (p % 10)));
                }
                bat.push('%');
                fb.draw_str(2, 40, bat.as_str(), true);
                draw_soft_keys(fb, "", "C300 OS", "Back");
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use c300_hal::VirtualHardware;

    #[test]
    fn settings_app_toggles_backlight_contrast_and_status() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = SettingsApp::default();
        let mut fb = Framebuffer::new();

        app.render(&kernel, &mut fb);
        // Backlight toggle (item 1)
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert!(!kernel.hw.backlight());

        // Contrast level (item 2)
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(kernel.hw.contrast(), 10);

        // Backlight color (item 3)
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));

        // Wallpaper (item 4)
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));

        // Screensaver (item 5)
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert!(!kernel.screensaver_enabled);

        // Phone Status (item 6)
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, SettingsView::PhoneStatus);
        app.render(&kernel, &mut fb);
        assert!(!app.handle_key(&mut kernel, Key::SoftRight));
        assert!(app.handle_key(&mut kernel, Key::SoftRight));
    }
}
