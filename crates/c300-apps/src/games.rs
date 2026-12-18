//! Built-in Motorola C300 games: *Numbers*, *Answer*, *Snake*, and *Paddle*.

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
    /// Classic monochrome *Snake* game.
    Snake,
    /// Classic *Paddle* ball bounce game.
    Paddle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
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
    snake_body: [(u8, u8); 64],
    snake_len: usize,
    snake_dir: Dir,
    food: (u8, u8),
    snake_score: u16,
    snake_over: bool,
    ball_x: i8,
    ball_y: i8,
    ball_vx: i8,
    ball_vy: i8,
    paddle_x: u8,
    paddle_score: u16,
    paddle_over: bool,
}

impl Default for GamesApp {
    fn default() -> Self {
        let mut snake_body = [(0u8, 0u8); 64];
        snake_body[0] = (10, 4);
        snake_body[1] = (9, 4);
        snake_body[2] = (8, 4);
        Self {
            view: GamesView::Menu,
            selected: 0,
            secret: 42,
            guess_buf: FixedStr::new(),
            hint: "Guess 1-99",
            answer_idx: 0,
            snake_body,
            snake_len: 3,
            snake_dir: Dir::Right,
            food: (15, 4),
            snake_score: 0,
            snake_over: false,
            ball_x: 48,
            ball_y: 28,
            ball_vx: 3,
            ball_vy: -2,
            paddle_x: 38,
            paddle_score: 0,
            paddle_over: false,
        }
    }
}

impl GamesApp {
    /// Resets to Games menu.
    pub fn reset(&mut self) {
        self.view = GamesView::Menu;
        self.selected = 0;
    }

    /// Advances active arcade game (*Snake* or *Paddle*) by one step.
    pub fn tick_second(&mut self) {
        match self.view {
            GamesView::Snake => self.step_snake(),
            GamesView::Paddle => self.step_paddle(),
            _ => {}
        }
    }

    fn reset_snake(&mut self) {
        self.snake_body = [(0u8, 0u8); 64];
        self.snake_body[0] = (10, 4);
        self.snake_body[1] = (9, 4);
        self.snake_body[2] = (8, 4);
        self.snake_len = 3;
        self.snake_dir = Dir::Right;
        self.food = (15, 4);
        self.snake_score = 0;
        self.snake_over = false;
    }

    fn reset_paddle(&mut self) {
        self.ball_x = 48;
        self.ball_y = 28;
        self.ball_vx = 3;
        self.ball_vy = -2;
        self.paddle_x = 38;
        self.paddle_score = 0;
        self.paddle_over = false;
    }

    fn step_snake(&mut self) {
        if self.snake_over {
            return;
        }
        let (hx, hy) = self.snake_body[0];
        let nx = match self.snake_dir {
            Dir::Left => {
                if hx == 0 {
                    self.snake_over = true;
                    return;
                }
                hx - 1
            }
            Dir::Right => {
                if hx + 1 >= 20 {
                    self.snake_over = true;
                    return;
                }
                hx + 1
            }
            _ => hx,
        };
        let ny = match self.snake_dir {
            Dir::Up => {
                if hy == 0 {
                    self.snake_over = true;
                    return;
                }
                hy - 1
            }
            Dir::Down => {
                if hy + 1 >= 8 {
                    self.snake_over = true;
                    return;
                }
                hy + 1
            }
            _ => hy,
        };
        for i in 0..self.snake_len {
            if self.snake_body[i] == (nx, ny) {
                self.snake_over = true;
                return;
            }
        }
        let ate = (nx, ny) == self.food;
        let new_len = if ate && self.snake_len < 64 {
            self.snake_len + 1
        } else {
            self.snake_len
        };
        for i in (1..new_len).rev() {
            self.snake_body[i] = self.snake_body[i - 1];
        }
        self.snake_body[0] = (nx, ny);
        self.snake_len = new_len;
        if ate {
            self.snake_score += 1;
            self.food = (((nx + 7) % 18) + 1, ((ny + 3) % 6) + 1);
        }
    }

    fn step_paddle(&mut self) {
        if self.paddle_over {
            return;
        }
        let mut nx = self.ball_x + self.ball_vx;
        let mut ny = self.ball_y + self.ball_vy;
        if nx <= 4 || nx >= 90 {
            self.ball_vx = -self.ball_vx;
            nx = nx.clamp(4, 90);
        }
        if ny <= 18 {
            self.ball_vy = -self.ball_vy;
            ny = 18;
        }
        if ny >= 47 {
            let px = i8::try_from(self.paddle_x).unwrap_or(38);
            if nx >= px - 2 && nx <= px + 20 {
                self.ball_vy = -self.ball_vy.abs();
                ny = 46;
                self.paddle_score += 1;
            } else {
                self.paddle_over = true;
            }
        }
        self.ball_x = nx;
        self.ball_y = ny;
    }

    /// Handles keypad input. Returns `true` to exit back to Main Menu.
    pub fn handle_key<H: HardwarePlatform>(&mut self, kernel: &mut Kernel<H>, key: Key) -> bool {
        match self.view {
            GamesView::Menu => match key {
                Key::Up => {
                    self.selected = if self.selected == 0 {
                        3
                    } else {
                        self.selected - 1
                    };
                }
                Key::Down => self.selected = (self.selected + 1) % 4,
                Key::SoftLeft | Key::Menu => match self.selected {
                    0 => {
                        self.secret = ((kernel.ticks % 98) as u8) + 1;
                        self.guess_buf.clear();
                        self.hint = "Guess 1-99";
                        self.view = GamesView::Numbers;
                    }
                    1 => {
                        self.answer_idx = (kernel.ticks as usize) % ANSWERS.len();
                        self.view = GamesView::Answer;
                    }
                    2 => {
                        self.reset_snake();
                        self.view = GamesView::Snake;
                    }
                    _ => {
                        self.reset_paddle();
                        self.view = GamesView::Paddle;
                    }
                },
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
            GamesView::Snake => match key {
                Key::Up | Key::Digit2 => {
                    self.snake_dir = Dir::Up;
                    self.step_snake();
                }
                Key::Down | Key::Digit8 => {
                    self.snake_dir = Dir::Down;
                    self.step_snake();
                }
                Key::Left | Key::Digit4 => {
                    self.snake_dir = Dir::Left;
                    self.step_snake();
                }
                Key::Right | Key::Digit6 => {
                    self.snake_dir = Dir::Right;
                    self.step_snake();
                }
                Key::SoftLeft | Key::Menu => {
                    if self.snake_over {
                        self.reset_snake();
                    } else {
                        self.step_snake();
                    }
                }
                Key::SoftRight | Key::End => self.view = GamesView::Menu,
                _ => {}
            },
            GamesView::Paddle => match key {
                Key::Left | Key::Digit4 => {
                    self.paddle_x = self.paddle_x.saturating_sub(8).max(4);
                    self.step_paddle();
                }
                Key::Right | Key::Digit6 => {
                    self.paddle_x = (self.paddle_x + 8).min(74);
                    self.step_paddle();
                }
                Key::SoftLeft | Key::Menu => {
                    if self.paddle_over {
                        self.reset_paddle();
                    } else {
                        self.step_paddle();
                    }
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
                draw_menu_list(
                    fb,
                    &["Numbers", "Answer", "Snake", "Paddle"],
                    self.selected,
                );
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
            GamesView::Snake => {
                draw_header(fb, "Snake");
                fb.draw_rect(8, 17, 82, 34, true);
                if self.snake_over {
                    fb.draw_str(22, 28, "GAME OVER", true);
                } else {
                    fb.fill_rect(
                        9 + usize::from(self.food.0) * 4,
                        18 + usize::from(self.food.1) * 4,
                        3,
                        3,
                        true,
                    );
                    for i in 0..self.snake_len {
                        let (sx, sy) = self.snake_body[i];
                        fb.fill_rect(9 + usize::from(sx) * 4, 18 + usize::from(sy) * 4, 4, 4, true);
                    }
                }
                draw_soft_keys(fb, "Step", "", "Back");
            }
            GamesView::Paddle => {
                draw_header(fb, "Paddle");
                fb.draw_rect(3, 17, 92, 34, true);
                if self.paddle_over {
                    fb.draw_str(22, 28, "GAME OVER", true);
                } else {
                    let bx = usize::try_from(self.ball_x).unwrap_or(48);
                    let by = usize::try_from(self.ball_y).unwrap_or(28);
                    fb.fill_rect(bx, by, 3, 3, true);
                    fb.fill_rect(usize::from(self.paddle_x), 48, 18, 2, true);
                }
                draw_soft_keys(fb, "Step", "4/6:Move", "Back");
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

    #[test]
    fn games_app_snake_and_paddle_step_and_render() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = GamesApp::default();
        let mut fb = Framebuffer::new();

        // Open Snake (index 2)
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, GamesView::Snake);
        let head_before = app.snake_body[0];
        assert!(!app.handle_key(&mut kernel, Key::Right));
        assert_eq!(app.snake_body[0].0, head_before.0 + 1);
        app.render(&mut fb);
        assert!(!app.handle_key(&mut kernel, Key::SoftRight));

        // Open Paddle (index 3)
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, GamesView::Paddle);
        let px_before = app.paddle_x;
        assert!(!app.handle_key(&mut kernel, Key::Right));
        assert!(app.paddle_x > px_before);
        app.render(&mut fb);
    }
}
