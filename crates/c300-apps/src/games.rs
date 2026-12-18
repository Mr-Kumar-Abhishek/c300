//! Built-in Motorola C300 games: *Numbers* and *Answer*.

use c300_hal::{Framebuffer, HardwarePlatform, Key};
use c300_kernel::{FixedStr, Kernel};
use c300_ui::{draw_header, draw_menu_list, draw_soft_keys};

/// Games sub-screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamesView {
    /// Game selector menu.
    Menu,
    /// Built-in *Numbers* guessing game (1..=99).
    Numbers,
    /// Built-in *Answer* yes/no oracle.
    Answer,
}

const ANSWERS: [&str; 6] = [
    "Yes, surely!",
    "No way!",
    "Ask later",
    "Most likely",
    "Doubtful",
    "100% Yes!",
];

/// Games application state.
#[derive(Debug, Clone)]
pub struct GamesApp {
    /// Active view.
    pub view: GamesView,
    /// Selected menu item.
    pub selected: usize,
    secret: u8,
    guess_buf: FixedStr<4>,
    hint: &'static str,
    answer_idx: usize,
}

impl Default for GamesApp {
    fn default() -> Self {
        Self {
            view: GamesView::Menu,
            selected: 0,
            secret: 42,
            guess_buf: FixedStr::new(),
            hint: "Guess 1-99",
            answer_idx: 0,
        }
    }
}

impl GamesApp {
    /// Resets to Games menu.
    pub fn reset(&mut self) {
        self.view = GamesView::Menu;
        self.selected = 0;
    }

    /// Handles keypad input. Returns `true` to exit back to Main Menu.
    pub fn handle_key<H: HardwarePlatform>(&mut self, kernel: &mut Kernel<H>, key: Key) -> bool {
        match self.view {
            GamesView::Menu => match key {
                Key::Up | Key::Down => self.selected = 1 - self.selected,
                Key::SoftLeft | Key::Menu => {
                    if self.selected == 0 {
                        self.secret = ((kernel.ticks % 98) as u8) + 1;
                        self.guess_buf.clear();
                        self.hint = "Guess 1-99";
                        self.view = GamesView::Numbers;
                    } else {
                        self.answer_idx = (kernel.ticks as usize) % ANSWERS.len();
                        self.view = GamesView::Answer;
                    }
                }
                Key::SoftRight | Key::End => return true,
                _ => {}
            },
            GamesView::Numbers => match key {
                Key::Digit0
                | Key::Digit1
                | Key::Digit2
                | Key::Digit3
                | Key::Digit4
                | Key::Digit5
                | Key::Digit6
                | Key::Digit7
                | Key::Digit8
                | Key::Digit9 => {
                    if self.guess_buf.len() < 2
                        && let Some(ch) = key.as_dial_char()
                    {
                        self.guess_buf.push(ch);
                    }
                }
                Key::Clear => {
                    self.guess_buf.pop();
                }
                Key::SoftLeft | Key::Menu => {
                    if let Ok(n) = self.guess_buf.as_str().parse::<u8>() {
                        if n == self.secret {
                            self.hint = "Correct! You win";
                        } else if n < self.secret {
                            self.hint = "Too Low!";
                        } else {
                            self.hint = "Too High!";
                        }
                        self.guess_buf.clear();
                    }
                }
                Key::SoftRight | Key::End => self.view = GamesView::Menu,
                _ => {}
            },
            GamesView::Answer => match key {
                Key::SoftLeft | Key::Menu | Key::Digit5 => {
                    self.answer_idx =
                        (self.answer_idx + (kernel.ticks as usize) + 1) % ANSWERS.len();
                }
                Key::SoftRight | Key::End => self.view = GamesView::Menu,
                _ => {}
            },
        }
        false
    }

    /// Renders Games UI.
    pub fn render(&self, fb: &mut Framebuffer) {
        match self.view {
            GamesView::Menu => {
                draw_header(fb, "Games");
                draw_menu_list(fb, &["Numbers", "Answer"], self.selected);
                draw_soft_keys(fb, "Play", "", "Back");
            }
            GamesView::Numbers => {
                draw_header(fb, "Numbers");
                fb.draw_str(4, 22, self.hint, true);
                let mut line = FixedStr::<16>::new();
                line.set("Try: ");
                for ch in self.guess_buf.as_str().chars() {
                    line.push(ch);
                }
                fb.draw_str(4, 34, line.as_str(), true);
                draw_soft_keys(fb, "Check", "", "Back");
            }
            GamesView::Answer => {
                draw_header(fb, "Answer Oracle");
                fb.draw_str(4, 22, "Ask a question:", true);
                fb.draw_str(4, 34, ANSWERS[self.answer_idx], true);
                draw_soft_keys(fb, "Ask", "", "Back");
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use c300_hal::VirtualHardware;

    #[test]
    fn games_app_switches_numbers_and_answer_views() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = GamesApp::default();
        let mut fb = Framebuffer::new();

        assert_eq!(app.view, GamesView::Menu);
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, GamesView::Numbers);
        app.render(&mut fb);
        assert!(!app.handle_key(&mut kernel, Key::SoftRight));
        assert_eq!(app.view, GamesView::Menu);

        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, GamesView::Answer);
        app.render(&mut fb);
        assert!(!app.handle_key(&mut kernel, Key::SoftRight));
        assert!(app.handle_key(&mut kernel, Key::SoftRight));
    }
}
