//! Ring Styles application (Loud, Soft, Vibrate, Vibe & Ring, Silent + i-Melody preview).

use c300_hal::{Framebuffer, HardwarePlatform, Key, RingStyle, parse_imelody_preview};
use c300_kernel::{Kernel, RINGTONE_PRESETS};
use c300_ui::{draw_header, draw_menu_list, draw_soft_keys};

/// Ring Styles application state.
#[derive(Debug, Default, Clone)]
pub struct RingStylesApp {
    /// Selected ring style index (`0..=4`).
    pub selected: usize,
}

impl RingStylesApp {
    /// Handles keypad input. Returns `true` to exit back to Main Menu.
    pub fn handle_key<H: HardwarePlatform>(&mut self, kernel: &mut Kernel<H>, key: Key) -> bool {
        match key {
            Key::Up => {
                self.selected = if self.selected == 0 {
                    4
                } else {
                    self.selected - 1
                }
            }
            Key::Down => self.selected = (self.selected + 1) % 5,
            Key::SoftLeft | Key::Menu => {
                let style = RingStyle::ALL[self.selected];
                kernel.hw.audio_mut().ring_style = style;
                let preset = RINGTONE_PRESETS[kernel.hw.audio().selected_tone];
                let (notes, count) = parse_imelody_preview::<8>(preset.imelody);
                if count > 0 && !matches!(style, RingStyle::Silent | RingStyle::Vibrate) {
                    kernel.hw.audio_mut().buzzer_hz = notes[0].freq_hz;
                } else {
                    kernel.hw.audio_mut().buzzer_hz = 0;
                }
                kernel.hw.audio_mut().vibra_active =
                    matches!(style, RingStyle::Vibrate | RingStyle::VibeAndRing);
                kernel.show_toast(style.label(), 2);
                return true;
            }
            Key::Star => {
                let next_tone = (kernel.hw.audio().selected_tone + 1) % RINGTONE_PRESETS.len();
                kernel.hw.audio_mut().selected_tone = next_tone;
                kernel.show_toast(RINGTONE_PRESETS[next_tone].name, 2);
            }
            Key::SoftRight | Key::End => return true,
            _ => {}
        }
        false
    }

    /// Renders Ring Styles UI.
    pub fn render<H: HardwarePlatform>(&self, kernel: &Kernel<H>, fb: &mut Framebuffer) {
        draw_header(fb, "Ring Styles");
        let labels = [
            RingStyle::ALL[0].label(),
            RingStyle::ALL[1].label(),
            RingStyle::ALL[2].label(),
            RingStyle::ALL[3].label(),
            RingStyle::ALL[4].label(),
        ];
        draw_menu_list(fb, &labels, self.selected);
        let tone_name = RINGTONE_PRESETS[kernel.hw.audio().selected_tone].name;
        draw_soft_keys(fb, "Apply", tone_name, "Back");
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use c300_hal::VirtualHardware;

    #[test]
    fn ringstyles_app_selects_style_and_cycles_tone() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = RingStylesApp::default();
        let mut fb = Framebuffer::new();

        app.render(&kernel, &mut fb);
        assert!(!app.handle_key(&mut kernel, Key::Star));
        assert_eq!(kernel.hw.audio().selected_tone, 1);

        // Move down to index 2 (Vibrate) and apply
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(kernel.hw.audio().ring_style, RingStyle::Vibrate);
        assert!(kernel.hw.audio().vibra_active);
    }
}
