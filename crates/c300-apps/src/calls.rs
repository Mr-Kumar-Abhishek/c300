//! Recent Calls application (Dialed, Received, Missed) and active Call screen.

use c300_hal::{CallState, Framebuffer, HardwarePlatform, Key};
use c300_kernel::{CallKind, FixedStr, Kernel};
use c300_ui::{draw_header, draw_menu_list, draw_soft_keys};

/// Recent Calls sub-views.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CallsView {
    /// Scrollable call history list.
    #[default]
    List,
    /// Call timers summary (Last Call & All Calls).
    Timers,
}

/// Recent Calls application state.
#[derive(Debug, Default, Clone)]
pub struct CallsApp {
    /// Active sub-view.
    pub view: CallsView,
    /// Selected entry index.
    pub selected: usize,
    /// Optional category filter (`None` = All).
    pub filter: Option<CallKind>,
}

impl CallsApp {
    /// Handles key events in Recent Calls. Returns `true` to return to Main Menu.
    pub fn handle_key<H: HardwarePlatform>(&mut self, kernel: &mut Kernel<H>, key: Key) -> bool {
        if self.view == CallsView::Timers {
            match key {
                Key::Clear => {
                    kernel.store.clear_call_logs();
                    kernel.show_toast("Logs Cleared", 2);
                }
                Key::SoftRight | Key::End => self.view = CallsView::List,
                _ => {}
            }
            return false;
        }

        let count = kernel
            .store
            .call_logs()
            .iter()
            .filter(|e| self.filter.is_none_or(|k| e.kind == k))
            .count();
        match key {
            Key::Up => {
                if count > 0 {
                    self.selected = if self.selected == 0 {
                        count - 1
                    } else {
                        self.selected - 1
                    };
                }
            }
            Key::Down => {
                if count > 0 {
                    self.selected = (self.selected + 1) % count;
                }
            }
            Key::Star => {
                self.filter = match self.filter {
                    None => Some(CallKind::Dialed),
                    Some(CallKind::Dialed) => Some(CallKind::Received),
                    Some(CallKind::Received) => Some(CallKind::Missed),
                    Some(CallKind::Missed) => None,
                };
                self.selected = 0;
            }
            Key::Hash => {
                self.view = CallsView::Timers;
            }
            Key::Call | Key::SoftLeft => {
                if let Some(entry) = kernel
                    .store
                    .call_logs()
                    .iter()
                    .filter(|e| self.filter.is_none_or(|k| e.kind == k))
                    .nth(self.selected)
                {
                    let peer = entry.peer;
                    kernel.hw.gsm_mut().dial(peer.as_str());
                }
            }
            Key::SoftRight | Key::End => return true,
            _ => {}
        }
        false
    }

    /// Renders Recent Calls list or Call Timers.
    pub fn render<H: HardwarePlatform>(&self, kernel: &Kernel<H>, fb: &mut Framebuffer) {
        if self.view == CallsView::Timers {
            draw_header(fb, "Call Timers");
            let mut l1 = FixedStr::<16>::new();
            l1.set("Last:  ");
            let last = u32::from(kernel.store.last_call_secs());
            push_two_digits(&mut l1, last / 60);
            l1.push(':');
            push_two_digits(&mut l1, last % 60);
            fb.draw_str(4, 22, l1.as_str(), true);

            let mut l2 = FixedStr::<16>::new();
            l2.set("Total: ");
            let tot = kernel.store.total_call_secs();
            push_two_digits(&mut l2, tot / 60);
            l2.push(':');
            push_two_digits(&mut l2, tot % 60);
            fb.draw_str(4, 34, l2.as_str(), true);
            draw_soft_keys(fb, "", "C:Clear", "Back");
            return;
        }

        let title = match self.filter {
            None => "Recent Calls",
            Some(CallKind::Dialed) => "Dialed Calls",
            Some(CallKind::Received) => "Received",
            Some(CallKind::Missed) => "Missed Calls",
        };
        draw_header(fb, title);
        let logs = kernel.store.call_logs();
        let mut bufs = [FixedStr::<16>::new(); 20];
        let mut refs = [""; 20];
        let mut len = 0usize;
        for entry in logs {
            if self.filter.is_some_and(|k| entry.kind != k) || len >= 20 {
                continue;
            }
            let tag = match entry.kind {
                CallKind::Dialed => "> ",
                CallKind::Received => "< ",
                CallKind::Missed => "! ",
            };
            bufs[len].set(tag);
            for ch in entry.peer.as_str().chars() {
                bufs[len].push(ch);
            }
            len += 1;
        }
        for i in 0..len {
            refs[i] = bufs[i].as_str();
        }
        if len == 0 {
            fb.draw_str(4, 24, "No recent calls", true);
        } else {
            draw_menu_list(fb, &refs[..len], self.selected.min(len - 1));
        }
        draw_soft_keys(fb, "Call", "*:Filt #:Tmr", "Back");
    }
}

/// Renders the active GSM call overlay screen.
pub fn render_active_call<H: HardwarePlatform>(kernel: &Kernel<H>, fb: &mut Framebuffer) {
    let gsm = kernel.hw.gsm();
    let title = match gsm.call_state {
        CallState::Dialing => "Calling...",
        CallState::Ringing => "Incoming Call",
        CallState::Connected { .. } => "Connected",
        CallState::Idle => "Call",
    };
    draw_header(fb, title);
    fb.draw_str(4, 23, gsm.active_number(), true);
    if let CallState::Connected { duration_secs } = gsm.call_state {
        let mut t = FixedStr::<12>::new();
        let mins = duration_secs / 60;
        let secs = duration_secs % 60;
        push_two_digits(&mut t, mins);
        t.push(':');
        push_two_digits(&mut t, secs);
        fb.draw_str(4, 35, t.as_str(), true);
        draw_soft_keys(fb, "", "", "End");
    } else {
        draw_soft_keys(fb, "Answer", "", "End");
    }
}

fn push_two_digits<const N: usize>(out: &mut FixedStr<N>, val: u32) {
    let d1 = ((val / 10) % 10) as u8;
    let d2 = (val % 10) as u8;
    out.push(char::from(b'0' + d1));
    out.push(char::from(b'0' + d2));
}


#[cfg(test)]
mod tests {
    use super::*;
    use c300_hal::VirtualHardware;

    #[test]
    fn calls_app_navigate_dial_and_render() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        kernel.store.add_call_log(CallKind::Dialed, "5550101", 15);
        let mut app = CallsApp::default();
        let mut fb = Framebuffer::new();

        app.render(&kernel, &mut fb);
        let mut lit = false;
        for y in 0..64 {
            for x in 0..98 {
                if fb.get_pixel(x, y) {
                    lit = true;
                }
            }
        }
        assert!(lit);

        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::Call));
        assert_eq!(kernel.hw.gsm().call_state, CallState::Dialing);

        render_active_call(&kernel, &mut fb);
        assert!(app.handle_key(&mut kernel, Key::SoftRight));
    }

    #[test]
    fn calls_app_filters_timers_and_clears() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = CallsApp::default();
        let mut fb = Framebuffer::new();

        assert!(!app.handle_key(&mut kernel, Key::Star));
        assert_eq!(app.filter, Some(CallKind::Dialed));
        app.render(&kernel, &mut fb);

        assert!(!app.handle_key(&mut kernel, Key::Hash));
        assert_eq!(app.view, CallsView::Timers);
        app.render(&kernel, &mut fb);
        assert!(!app.handle_key(&mut kernel, Key::Clear));
        assert!(kernel.store.call_logs().is_empty());
        assert!(!app.handle_key(&mut kernel, Key::SoftRight));
        assert_eq!(app.view, CallsView::List);
    }
}
