//! Simulated WAP 2.0 / WML microbrowser for the Motorola C300.

use c300_hal::{Framebuffer, Key};
use c300_ui::{draw_header, draw_menu_list, draw_soft_keys};

/// Built-in local WML decks.
const WAP_PAGES: [(&str, &str, &str); 3] = [
    ("Moto Portal", "Welcome to", "MOTO WAP 2.0"),
    ("News", "Rust 1.96 on", "Motorola C300!"),
    ("Weather", "Sunny 24C", "GSM 900/1800"),
];

/// WAP microbrowser state.
#[derive(Debug, Default, Clone)]
pub struct WapApp {
    /// Selected bookmark index.
    pub selected: usize,
    /// Viewing page body (`true`) vs bookmarks (`false`).
    pub viewing: bool,
}

impl WapApp {
    /// Resets to WAP bookmarks.
    pub fn reset(&mut self) {
        self.viewing = false;
        self.selected = 0;
    }

    /// Handles keypad input. Returns `true` to exit back to Main Menu.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.viewing {
            if matches!(key, Key::SoftRight | Key::End) {
                self.viewing = false;
            }
            return false;
        }
        match key {
            Key::Up => {
                self.selected = if self.selected == 0 {
                    2
                } else {
                    self.selected - 1
                }
            }
            Key::Down => self.selected = (self.selected + 1) % 3,
            Key::SoftLeft | Key::Menu => self.viewing = true,
            Key::SoftRight | Key::End => return true,
            _ => {}
        }
        false
    }

    /// Renders WAP microbrowser UI.
    pub fn render(&self, fb: &mut Framebuffer) {
        if self.viewing {
            let (title, l1, l2) = WAP_PAGES[self.selected];
            draw_header(fb, title);
            fb.draw_str(4, 23, l1, true);
            fb.draw_str(4, 34, l2, true);
            draw_soft_keys(fb, "", "WAP 2.0", "Back");
        } else {
            draw_header(fb, "WAP Browser");
            draw_menu_list(
                fb,
                &[WAP_PAGES[0].0, WAP_PAGES[1].0, WAP_PAGES[2].0],
                self.selected,
            );
            draw_soft_keys(fb, "Open", "", "Back");
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wap_app_navigates_opens_and_renders() {
        let mut app = WapApp::default();
        let mut fb = Framebuffer::new();

        app.render(&mut fb);
        assert!(!app.handle_key(Key::Down));
        assert_eq!(app.selected, 1);
        assert!(!app.handle_key(Key::SoftLeft));
        assert!(app.viewing);
        app.render(&mut fb);

        assert!(!app.handle_key(Key::SoftRight));
        assert!(!app.viewing);
        assert!(app.handle_key(Key::SoftRight));
    }
}
