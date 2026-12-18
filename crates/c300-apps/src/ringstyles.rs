//! Ring Styles application (Loud, Soft, Vibrate, Vibe & Ring, Silent + i-Melody preview).

use c300_hal::{Framebuffer, HardwarePlatform, Key, RingStyle, parse_imelody_preview};
use c300_kernel::{FixedStr, Kernel, RINGTONE_PRESETS};
use c300_ui::{draw_header, draw_menu_list, draw_soft_keys};

/// Ring Styles sub-views.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RingStylesView {
    /// Ring style selector.
    #[default]
    Styles,
    /// Built-in i-Melody composer ("My Tone").
    Composer,
}

/// Ring Styles application state.
#[derive(Debug, Default, Clone)]
pub struct RingStylesApp {
    /// Active sub-view.
    pub view: RingStylesView,
    /// Selected ring style index (`0..=4`).
    pub selected: usize,
    melody_buf: FixedStr<64>,
}

const TOTAL_TONES: usize = RINGTONE_PRESETS.len() + 1;

impl RingStylesApp {
    /// Resets to Ring Styles list.
    pub fn reset(&mut self) {
        self.view = RingStylesView::Styles;
        self.selected = 0;
    }

    /// Handles keypad input. Returns `true` to exit back to Main Menu.
    pub fn handle_key<H: HardwarePlatform>(&mut self, kernel: &mut Kernel<H>, key: Key) -> bool {
        match self.view {
            RingStylesView::Styles => match key {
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
                    let tone_idx = kernel.hw.audio().selected_tone;
                    let mut imelody_buf = FixedStr::<96>::new();
                    let melody_str = if tone_idx < RINGTONE_PRESETS.len() {
                        RINGTONE_PRESETS[tone_idx].imelody
                    } else {
                        imelody_buf.set("BEGIN:IMELODY\nMELODY:");
                        for ch in kernel.store.custom_melody().chars() {
                            imelody_buf.push(ch);
                        }
                        imelody_buf.set_append_newline_end();
                        imelody_buf.as_str()
                    };
                    let (notes, count) = parse_imelody_preview::<8>(melody_str);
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
                    let next_tone = (kernel.hw.audio().selected_tone + 1) % TOTAL_TONES;
                    kernel.hw.audio_mut().selected_tone = next_tone;
                    let name = if next_tone < RINGTONE_PRESETS.len() {
                        RINGTONE_PRESETS[next_tone].name
                    } else {
                        "My Tone"
                    };
                    kernel.show_toast(name, 2);
                }
                Key::Hash => {
                    self.melody_buf.set(kernel.store.custom_melody());
                    self.view = RingStylesView::Composer;
                }
                Key::SoftRight | Key::End => return true,
                _ => {}
            },
            RingStylesView::Composer => match key {
                Key::Digit1 => push_note(&mut self.melody_buf, "c2"),
                Key::Digit2 => push_note(&mut self.melody_buf, "d2"),
                Key::Digit3 => push_note(&mut self.melody_buf, "e2"),
                Key::Digit4 => push_note(&mut self.melody_buf, "f2"),
                Key::Digit5 => push_note(&mut self.melody_buf, "g2"),
                Key::Digit6 => push_note(&mut self.melody_buf, "a2"),
                Key::Digit7 => push_note(&mut self.melody_buf, "b2"),
                Key::Digit0 => push_note(&mut self.melody_buf, "r2"),
                Key::Clear => {
                    self.melody_buf.pop();
                    self.melody_buf.pop();
                }
                Key::SoftLeft | Key::Menu => {
                    kernel.store.set_custom_melody(self.melody_buf.as_str());
                    kernel.hw.audio_mut().selected_tone = RINGTONE_PRESETS.len();
                    let mut imelody_buf = FixedStr::<96>::new();
                    imelody_buf.set("BEGIN:IMELODY\nMELODY:");
                    for ch in self.melody_buf.as_str().chars() {
                        imelody_buf.push(ch);
                    }
                    imelody_buf.set_append_newline_end();
                    let (notes, count) = parse_imelody_preview::<8>(imelody_buf.as_str());
                    if count > 0 {
                        kernel.hw.audio_mut().buzzer_hz = notes[0].freq_hz;
                    }
                    kernel.show_toast("Tone Saved", 2);
                    self.view = RingStylesView::Styles;
                }
                Key::SoftRight | Key::End => {
                    self.view = RingStylesView::Styles;
                }
                _ => {}
            },
        }
        false
    }

    /// Renders Ring Styles UI.
    pub fn render<H: HardwarePlatform>(&self, kernel: &Kernel<H>, fb: &mut Framebuffer) {
        match self.view {
            RingStylesView::Styles => {
                draw_header(fb, "Ring Styles");
                let labels = [
                    RingStyle::ALL[0].label(),
                    RingStyle::ALL[1].label(),
                    RingStyle::ALL[2].label(),
                    RingStyle::ALL[3].label(),
                    RingStyle::ALL[4].label(),
                ];
                draw_menu_list(fb, &labels, self.selected);
                let tone_idx = kernel.hw.audio().selected_tone;
                let tone_name = if tone_idx < RINGTONE_PRESETS.len() {
                    RINGTONE_PRESETS[tone_idx].name
                } else {
                    "My Tone"
                };
                draw_soft_keys(fb, "Apply", tone_name, "Back");
            }
            RingStylesView::Composer => {
                draw_header(fb, "My Tone");
                fb.draw_str(2, 20, "1-7:Notes 0:Rest", true);
                let shown = if self.melody_buf.is_empty() {
                    "(empty)"
                } else {
                    self.melody_buf.as_str()
                };
                fb.draw_str(2, 34, shown, true);
                draw_soft_keys(fb, "Save", "Clear:Del", "Back");
            }
        }
    }
}

fn push_note<const N: usize>(buf: &mut FixedStr<N>, note: &str) {
    for ch in note.chars() {
        buf.push(ch);
    }
}

trait ImelodyExt {
    fn set_append_newline_end(&mut self);
}

impl<const N: usize> ImelodyExt for FixedStr<N> {
    fn set_append_newline_end(&mut self) {
        for ch in "\nEND:IMELODY".chars() {
            self.push(ch);
        }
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

    #[test]
    fn ringstyles_composer_edits_and_saves_custom_tone() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = RingStylesApp::default();
        let mut fb = Framebuffer::new();

        assert!(!app.handle_key(&mut kernel, Key::Hash));
        assert_eq!(app.view, RingStylesView::Composer);
        assert!(!app.handle_key(&mut kernel, Key::Clear));
        assert!(!app.handle_key(&mut kernel, Key::Digit5));
        app.render(&kernel, &mut fb);
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, RingStylesView::Styles);
        assert_eq!(kernel.hw.audio().selected_tone, RINGTONE_PRESETS.len());
        assert!(kernel.store.custom_melody().ends_with("g2"));
    }
}
