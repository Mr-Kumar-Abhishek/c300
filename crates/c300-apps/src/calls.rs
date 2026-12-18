//! Recent Calls application (Dialed, Received, Missed) and active Call screen.

use c300_hal::{CallState, Framebuffer, HardwarePlatform, Key};
use c300_kernel::{CallKind, FixedStr, Kernel};
use c300_ui::{draw_header, draw_menu_list, draw_soft_keys};

/// Recent Calls application state.
#[derive(Debug, Default, Clone)]
pub struct CallsApp {
    /// Selected entry index.
    pub selected: usize,
}

impl CallsApp {
    /// Handles key events in Recent Calls. Returns `true` to return to Main Menu.
    pub fn handle_key<H: HardwarePlatform>(&mut self, kernel: &mut Kernel<H>, key: Key) -> bool {
        let count = kernel.store.call_logs().len();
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
            Key::Call | Key::SoftLeft => {
                if let Some(entry) = kernel.store.call_logs().get(self.selected) {
                    let peer = entry.peer;
                    kernel.hw.gsm_mut().dial(peer.as_str());
                }
            }
            Key::SoftRight | Key::End => return true,
            _ => {}
        }
        false
    }

    /// Renders Recent Calls list.
    pub fn render<H: HardwarePlatform>(&self, kernel: &Kernel<H>, fb: &mut Framebuffer) {
        draw_header(fb, "Recent Calls");
        let logs = kernel.store.call_logs();
        if logs.is_empty() {
            fb.draw_str(4, 24, "No recent calls", true);
        } else {
            let mut bufs = [FixedStr::<16>::new(); 20];
            let mut refs = [""; 20];
            let len = logs.len().min(20);
            for i in 0..len {
                let tag = match logs[i].kind {
                    CallKind::Dialed => "> ",
                    CallKind::Received => "< ",
                    CallKind::Missed => "! ",
                };
                bufs[i].set(tag);
                for ch in logs[i].peer.as_str().chars() {
                    bufs[i].push(ch);
                }
            }
            for i in 0..len {
                refs[i] = bufs[i].as_str();
            }
            draw_menu_list(fb, &refs[..len], self.selected.min(len - 1));
        }
        draw_soft_keys(fb, "Call", "", "Back");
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
}
