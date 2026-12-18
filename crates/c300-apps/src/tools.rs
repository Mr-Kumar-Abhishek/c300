//! Built-in tools: Calculator (`+`, `-`, `*`, `/`), Alarm Clock, Stopwatch, Currency Converter, and Clock/Date.

use c300_hal::{Framebuffer, HardwarePlatform, Key};
use c300_kernel::{FixedStr, Kernel};
use c300_ui::{draw_header, draw_menu_list, draw_soft_keys};

/// Tools sub-screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolsView {
    /// Tools menu.
    Menu,
    /// Integer calculator.
    Calculator,
    /// Alarm clock toggle/hour/minute.
    Alarm,
    /// Stopwatch with lap timer.
    Stopwatch,
    /// Currency converter (`amount * rate`).
    Currency,
    /// Clock & Date viewer.
    Clock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CalcOp {
    Add,
    Sub,
    Mul,
    Div,
}

impl CalcOp {
    const fn symbol(self) -> char {
        match self {
            Self::Add => '+',
            Self::Sub => '-',
            Self::Mul => '*',
            Self::Div => '/',
        }
    }

    const fn next(self) -> Self {
        match self {
            Self::Add => Self::Sub,
            Self::Sub => Self::Mul,
            Self::Mul => Self::Div,
            Self::Div => Self::Add,
        }
    }
}

/// Tools application state.
#[derive(Debug, Clone)]
pub struct ToolsApp {
    /// Active view.
    pub view: ToolsView,
    /// Selected menu item.
    pub selected: usize,
    lhs: i64,
    rhs: FixedStr<10>,
    op: CalcOp,
    has_lhs: bool,
    sw_running: bool,
    sw_secs: u32,
    sw_lap: Option<u32>,
    rate_x100: u32,
    amount_buf: FixedStr<8>,
}

impl Default for ToolsApp {
    fn default() -> Self {
        Self {
            view: ToolsView::Menu,
            selected: 0,
            lhs: 0,
            rhs: FixedStr::new(),
            op: CalcOp::Add,
            has_lhs: false,
            sw_running: false,
            sw_secs: 0,
            sw_lap: None,
            rate_x100: 8400,
            amount_buf: FixedStr::new(),
        }
    }
}

impl ToolsApp {
    /// Resets to Tools menu.
    pub fn reset(&mut self) {
        self.view = ToolsView::Menu;
        self.selected = 0;
    }

    /// Advances stopwatch if running (called once per second).
    pub fn tick_second(&mut self) {
        if self.sw_running {
            self.sw_secs = self.sw_secs.saturating_add(1);
        }
    }

    /// Handles keypad input. Returns `true` to exit back to Main Menu.
    pub fn handle_key<H: HardwarePlatform>(&mut self, kernel: &mut Kernel<H>, key: Key) -> bool {
        match self.view {
            ToolsView::Menu => match key {
                Key::Up => {
                    self.selected = if self.selected == 0 {
                        4
                    } else {
                        self.selected - 1
                    }
                }
                Key::Down => self.selected = (self.selected + 1) % 5,
                Key::SoftLeft | Key::Menu => match self.selected {
                    0 => {
                        self.lhs = 0;
                        self.rhs.clear();
                        self.has_lhs = false;
                        self.view = ToolsView::Calculator;
                    }
                    1 => self.view = ToolsView::Alarm,
                    2 => self.view = ToolsView::Stopwatch,
                    3 => {
                        self.amount_buf.clear();
                        self.view = ToolsView::Currency;
                    }
                    _ => self.view = ToolsView::Clock,
                },
                Key::SoftRight | Key::End => return true,
                _ => {}
            },
            ToolsView::Calculator => match key {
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
                    if let Some(ch) = key.as_dial_char() {
                        self.rhs.push(ch);
                    }
                }
                Key::Clear => {
                    self.rhs.pop();
                }
                Key::Star => {
                    if !self.has_lhs {
                        self.lhs = self.rhs.as_str().parse::<i64>().unwrap_or(0);
                        self.rhs.clear();
                        self.has_lhs = true;
                    } else {
                        self.op = self.op.next();
                    }
                }
                Key::SoftLeft | Key::Menu | Key::Hash => {
                    if self.has_lhs {
                        let r = self.rhs.as_str().parse::<i64>().unwrap_or(0);
                        let res = match self.op {
                            CalcOp::Add => self.lhs.saturating_add(r),
                            CalcOp::Sub => self.lhs.saturating_sub(r),
                            CalcOp::Mul => self.lhs.saturating_mul(r),
                            CalcOp::Div => self.lhs.checked_div(r).unwrap_or(0),
                        };
                        self.lhs = res;
                        self.rhs.clear();
                        write_i64(&mut self.rhs, res);
                        self.has_lhs = false;
                    }
                }
                Key::SoftRight | Key::End => self.view = ToolsView::Menu,
                _ => {}
            },
            ToolsView::Alarm => match key {
                Key::SoftLeft | Key::Menu => {
                    kernel.alarm.enabled = !kernel.alarm.enabled;
                    kernel.show_toast(
                        if kernel.alarm.enabled {
                            "Alarm On"
                        } else {
                            "Alarm Off"
                        },
                        2,
                    );
                }
                Key::Up => kernel.alarm.hour = (kernel.alarm.hour + 1) % 24,
                Key::Down => {
                    kernel.alarm.hour = if kernel.alarm.hour == 0 {
                        23
                    } else {
                        kernel.alarm.hour - 1
                    };
                }
                Key::Right => kernel.alarm.minute = (kernel.alarm.minute + 1) % 60,
                Key::Left => {
                    kernel.alarm.minute = if kernel.alarm.minute == 0 {
                        59
                    } else {
                        kernel.alarm.minute - 1
                    };
                }
                Key::SoftRight | Key::End => self.view = ToolsView::Menu,
                _ => {}
            },
            ToolsView::Stopwatch => match key {
                Key::SoftLeft | Key::Menu => {
                    self.sw_running = !self.sw_running;
                }
                Key::Star => {
                    self.sw_lap = Some(self.sw_secs);
                }
                Key::Clear => {
                    self.sw_running = false;
                    self.sw_secs = 0;
                    self.sw_lap = None;
                }
                Key::SoftRight | Key::End => self.view = ToolsView::Menu,
                _ => {}
            },
            ToolsView::Currency => match key {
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
                    if let Some(ch) = key.as_dial_char() {
                        self.amount_buf.push(ch);
                    }
                }
                Key::Clear => {
                    self.amount_buf.pop();
                }
                Key::Up => self.rate_x100 = self.rate_x100.saturating_add(100),
                Key::Down => self.rate_x100 = self.rate_x100.saturating_sub(100).max(100),
                Key::SoftRight | Key::End => self.view = ToolsView::Menu,
                _ => {}
            },
            ToolsView::Clock => match key {
                Key::SoftRight | Key::End => self.view = ToolsView::Menu,
                _ => {}
            },
        }
        false
    }

    /// Renders Tools UI.
    pub fn render<H: HardwarePlatform>(&self, kernel: &Kernel<H>, fb: &mut Framebuffer) {
        match self.view {
            ToolsView::Menu => {
                draw_header(fb, "Tools");
                draw_menu_list(
                    fb,
                    &[
                        "Calculator",
                        "Alarm",
                        "Stopwatch",
                        "Currency",
                        "Date & Time",
                    ],
                    self.selected,
                );
                draw_soft_keys(fb, "Open", "", "Back");
            }
            ToolsView::Calculator => {
                draw_header(fb, "Calculator");
                let mut expr = FixedStr::<16>::new();
                if self.has_lhs {
                    write_i64(&mut expr, self.lhs);
                    expr.push(' ');
                    expr.push(self.op.symbol());
                } else {
                    expr.set("*:Op  #:=");
                }
                fb.draw_str(4, 22, expr.as_str(), true);
                let val = if self.rhs.is_empty() {
                    "0"
                } else {
                    self.rhs.as_str()
                };
                fb.draw_str(4, 34, val, true);
                draw_soft_keys(fb, "=", "*:Op", "Back");
            }
            ToolsView::Alarm => {
                draw_header(fb, "Alarm Clock");
                let mut t = FixedStr::<16>::new();
                t.set("Time: ");
                push_2d(&mut t, kernel.alarm.hour);
                t.push(':');
                push_2d(&mut t, kernel.alarm.minute);
                fb.draw_str(4, 22, t.as_str(), true);
                fb.draw_str(
                    4,
                    34,
                    if kernel.alarm.enabled {
                        "Status: ON"
                    } else {
                        "Status: OFF"
                    },
                    true,
                );
                draw_soft_keys(fb, "Toggle", "Up/Dn", "Back");
            }
            ToolsView::Stopwatch => {
                draw_header(fb, "Stopwatch");
                let mut t = FixedStr::<16>::new();
                push_2d(&mut t, ((self.sw_secs / 60) % 100) as u8);
                t.push(':');
                push_2d(&mut t, (self.sw_secs % 60) as u8);
                fb.draw_str(4, 22, t.as_str(), true);
                if let Some(lap) = self.sw_lap {
                    let mut l = FixedStr::<16>::new();
                    l.set("Lap: ");
                    push_2d(&mut l, ((lap / 60) % 100) as u8);
                    l.push(':');
                    push_2d(&mut l, (lap % 60) as u8);
                    fb.draw_str(4, 34, l.as_str(), true);
                }
                let left = if self.sw_running { "Stop" } else { "Start" };
                draw_soft_keys(fb, left, "*:Lap", "Back");
            }
            ToolsView::Currency => {
                draw_header(fb, "Currency");
                let mut r_line = FixedStr::<16>::new();
                r_line.set("Rate: ");
                write_i64(&mut r_line, i64::from(self.rate_x100 / 100));
                r_line.push('.');
                push_2d(&mut r_line, (self.rate_x100 % 100) as u8);
                fb.draw_str(4, 20, r_line.as_str(), true);

                let amt = self.amount_buf.as_str().parse::<u64>().unwrap_or(0);
                let conv = (amt.saturating_mul(u64::from(self.rate_x100))) / 100;
                let mut c_line = FixedStr::<16>::new();
                write_i64(&mut c_line, amt as i64);
                c_line.set_append_arrow();
                write_i64(&mut c_line, conv as i64);
                fb.draw_str(4, 34, c_line.as_str(), true);
                draw_soft_keys(fb, "", "Up/Dn", "Back");
            }
            ToolsView::Clock => {
                draw_header(fb, "Date & Time");
                let c = kernel.hw.clock();
                let mut d = FixedStr::<16>::new();
                push_2d(&mut d, c.day);
                d.push('/');
                push_2d(&mut d, c.month);
                d.push('/');
                write_i64(&mut d, i64::from(c.year));
                fb.draw_str(4, 22, d.as_str(), true);

                let mut t = FixedStr::<16>::new();
                push_2d(&mut t, c.hour);
                t.push(':');
                push_2d(&mut t, c.minute);
                t.push(':');
                push_2d(&mut t, c.second);
                fb.draw_str(4, 34, t.as_str(), true);
                draw_soft_keys(fb, "", "", "Back");
            }
        }
    }
}

fn push_2d<const N: usize>(out: &mut FixedStr<N>, v: u8) {
    out.push(char::from(b'0' + (v / 10) % 10));
    out.push(char::from(b'0' + (v % 10)));
}

trait ArrowExt {
    fn set_append_arrow(&mut self);
}

impl<const N: usize> ArrowExt for FixedStr<N> {
    fn set_append_arrow(&mut self) {
        self.push(' ');
        self.push('=');
        self.push(' ');
    }
}

fn write_i64<const N: usize>(out: &mut FixedStr<N>, mut v: i64) {
    if v == 0 {
        out.push('0');
        return;
    }
    if v < 0 {
        out.push('-');
        v = v.saturating_abs();
    }
    let mut digits = [0u8; 20];
    let mut len = 0usize;
    while v > 0 && len < 20 {
        digits[len] = b'0' + (v % 10) as u8;
        v /= 10;
        len += 1;
    }
    for i in (0..len).rev() {
        out.push(char::from(digits[i]));
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use c300_hal::VirtualHardware;

    #[test]
    fn tools_app_calculator_alarm_and_clock() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = ToolsApp::default();
        let mut fb = Framebuffer::new();

        // Open Calculator: 12 + 3 = 15
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, ToolsView::Calculator);
        assert!(!app.handle_key(&mut kernel, Key::Digit1));
        assert!(!app.handle_key(&mut kernel, Key::Digit2));
        assert!(!app.handle_key(&mut kernel, Key::Star));
        assert!(!app.handle_key(&mut kernel, Key::Digit3));
        assert!(!app.handle_key(&mut kernel, Key::Hash));
        assert_eq!(app.lhs, 15);
        app.render(&kernel, &mut fb);
        assert!(!app.handle_key(&mut kernel, Key::SoftRight));

        // Open Alarm and toggle
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, ToolsView::Alarm);
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert!(kernel.alarm.enabled);
        app.render(&kernel, &mut fb);
        assert!(!app.handle_key(&mut kernel, Key::SoftRight));

        // Open Clock (index 4)
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, ToolsView::Clock);
        app.render(&kernel, &mut fb);
        assert!(!app.handle_key(&mut kernel, Key::SoftRight));
        assert!(app.handle_key(&mut kernel, Key::SoftRight));
    }

    #[test]
    fn tools_app_stopwatch_and_currency() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = ToolsApp::default();
        let mut fb = Framebuffer::new();

        // Stopwatch (index 2)
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, ToolsView::Stopwatch);
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        app.tick_second();
        app.tick_second();
        assert_eq!(app.sw_secs, 2);
        assert!(!app.handle_key(&mut kernel, Key::Star));
        assert_eq!(app.sw_lap, Some(2));
        app.render(&kernel, &mut fb);
        assert!(!app.handle_key(&mut kernel, Key::Clear));
        assert_eq!(app.sw_secs, 0);
        assert!(!app.handle_key(&mut kernel, Key::SoftRight));

        // Currency (index 3)
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, ToolsView::Currency);
        assert!(!app.handle_key(&mut kernel, Key::Digit1));
        assert!(!app.handle_key(&mut kernel, Key::Digit0));
        assert!(!app.handle_key(&mut kernel, Key::Up));
        assert_eq!(app.rate_x100, 8500);
        app.render(&kernel, &mut fb);
    }
}
