//! Messages application (Inbox, Outbox, Compose with Multi-tap/iTAP, Quick Notes).

use c300_hal::{Framebuffer, HardwarePlatform, Key};
use c300_kernel::{EmsIcon, FixedStr, InputMode, Kernel, SmsFolder, TextInput};
use c300_ui::{draw_header, draw_menu_list, draw_soft_keys};

/// Messages sub-screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessagesView {
    /// Messages hub menu.
    Menu,
    /// Inbox / Outbox list.
    List(SmsFolder),
    /// Reading a selected SMS.
    Read,
    /// Composing a new SMS (with iTAP/Multi-tap).
    Compose,
    /// Pre-written Quick Notes list.
    QuickNotes,
}

/// Messages application state.
#[derive(Debug, Clone)]
pub struct MessagesApp {
    /// Active view.
    pub view: MessagesView,
    /// Selected row index.
    pub selected: usize,
    read_index: usize,
    composer: TextInput<160>,
    ems: EmsIcon,
}

impl Default for MessagesApp {
    fn default() -> Self {
        Self {
            view: MessagesView::Menu,
            selected: 0,
            read_index: 0,
            composer: TextInput::new(InputMode::ITap),
            ems: EmsIcon::None,
        }
    }
}

impl MessagesApp {
    /// Resets to Messages menu.
    pub fn reset(&mut self) {
        self.view = MessagesView::Menu;
        self.selected = 0;
    }

    /// Handles keypad input. Returns `true` to exit back to Main Menu.
    pub fn handle_key<H: HardwarePlatform>(&mut self, kernel: &mut Kernel<H>, key: Key) -> bool {
        match self.view {
            MessagesView::Menu => match key {
                Key::Up => {
                    self.selected = if self.selected == 0 {
                        3
                    } else {
                        self.selected - 1
                    }
                }
                Key::Down => self.selected = (self.selected + 1) % 4,
                Key::SoftLeft | Key::Menu => match self.selected {
                    0 => {
                        self.view = MessagesView::List(SmsFolder::Inbox);
                        self.selected = 0;
                    }
                    1 => {
                        self.composer.clear();
                        self.ems = EmsIcon::None;
                        self.view = MessagesView::Compose;
                    }
                    2 => {
                        self.view = MessagesView::List(SmsFolder::Outbox);
                        self.selected = 0;
                    }
                    _ => {
                        self.view = MessagesView::QuickNotes;
                        self.selected = 0;
                    }
                },
                Key::SoftRight | Key::End => return true,
                _ => {}
            },
            MessagesView::List(folder) => {
                let matching: usize = kernel
                    .store
                    .messages()
                    .iter()
                    .filter(|m| m.folder == folder)
                    .count();
                match key {
                    Key::Up if matching > 0 => {
                        self.selected = if self.selected == 0 {
                            matching - 1
                        } else {
                            self.selected - 1
                        };
                    }
                    Key::Down if matching > 0 => {
                        self.selected = (self.selected + 1) % matching;
                    }
                    Key::SoftLeft | Key::Menu if matching > 0 => {
                        if let Some(real_idx) = nth_folder_index(kernel, folder, self.selected) {
                            kernel.store.mark_sms_read(real_idx);
                            self.read_index = real_idx;
                            self.view = MessagesView::Read;
                        }
                    }
                    Key::SoftRight | Key::End => {
                        self.view = MessagesView::Menu;
                        self.selected = 0;
                    }
                    _ => {}
                }
            }
            MessagesView::Read => match key {
                Key::SoftLeft | Key::Clear => {
                    let folder = kernel
                        .store
                        .messages()
                        .get(self.read_index)
                        .map_or(SmsFolder::Inbox, |m| m.folder);
                    kernel.store.delete_sms(self.read_index);
                    kernel.show_toast("SMS Deleted", 2);
                    self.view = MessagesView::List(folder);
                    self.selected = 0;
                }
                Key::SoftRight | Key::End => {
                    let folder = kernel
                        .store
                        .messages()
                        .get(self.read_index)
                        .map_or(SmsFolder::Inbox, |m| m.folder);
                    self.view = MessagesView::List(folder);
                }
                _ => {}
            },
            MessagesView::Compose => match key {
                Key::Star => {
                    self.ems = self.ems.next();
                    kernel.show_toast(self.ems.label(), 2);
                }
                Key::SoftLeft | Key::Menu => {
                    self.composer.commit_itap();
                    if !self.composer.buffer.is_empty() || self.ems != EmsIcon::None {
                        kernel.store.add_ems(
                            SmsFolder::Outbox,
                            "Abhishek",
                            self.composer.buffer.as_str(),
                            self.ems,
                            true,
                        );
                        kernel.show_toast("SMS Sent!", 2);
                        self.view = MessagesView::Menu;
                        self.selected = 0;
                    }
                }
                Key::SoftRight | Key::End => {
                    self.view = MessagesView::Menu;
                    self.selected = 0;
                }
                _ => {
                    self.composer.handle_key(key, kernel.ticks);
                }
            },
            MessagesView::QuickNotes => match key {
                Key::Up => {
                    self.selected = if self.selected == 0 {
                        4
                    } else {
                        self.selected - 1
                    }
                }
                Key::Down => self.selected = (self.selected + 1) % 5,
                Key::SoftLeft | Key::Menu => {
                    let note = kernel.store.quick_notes()[self.selected];
                    self.composer.clear();
                    self.composer.buffer.set(note.as_str());
                    self.view = MessagesView::Compose;
                }
                Key::SoftRight | Key::End => {
                    self.view = MessagesView::Menu;
                    self.selected = 0;
                }
                _ => {}
            },
        }
        false
    }

    /// Renders Messages UI.
    pub fn render<H: HardwarePlatform>(&self, kernel: &Kernel<H>, fb: &mut Framebuffer) {
        match self.view {
            MessagesView::Menu => {
                draw_header(fb, "Messages");
                draw_menu_list(
                    fb,
                    &["Inbox", "Create Message", "Outbox", "Quick Notes"],
                    self.selected,
                );
                draw_soft_keys(fb, "Select", "", "Back");
            }
            MessagesView::List(folder) => {
                let title = match folder {
                    SmsFolder::Inbox => "Inbox",
                    SmsFolder::Outbox => "Outbox",
                };
                draw_header(fb, title);
                let mut labels = [FixedStr::<16>::new(); 20];
                let mut refs = [""; 20];
                let mut count = 0usize;
                for m in kernel.store.messages() {
                    if m.folder == folder && count < 20 {
                        let prefix = if !m.read { "* " } else { "  " };
                        labels[count].set(prefix);
                        for ch in m.peer.as_str().chars() {
                            labels[count].push(ch);
                        }
                        count += 1;
                    }
                }
                for i in 0..count {
                    refs[i] = labels[i].as_str();
                }
                if count == 0 {
                    fb.draw_str(4, 24, "(No messages)", true);
                } else {
                    draw_menu_list(fb, &refs[..count], self.selected.min(count - 1));
                }
                draw_soft_keys(fb, "Read", "", "Back");
            }
            MessagesView::Read => {
                draw_header(fb, "Read SMS");
                if let Some(m) = kernel.store.messages().get(self.read_index) {
                    fb.draw_str(2, 20, m.peer.as_str(), true);
                    if let Some(bmp) = m.ems.bitmap() {
                        fb.draw_bitmap_8x8(84, 20, bmp, true);
                    }
                    let body = m.body.as_str();
                    let line1 = &body[..body.len().min(15)];
                    fb.draw_str(2, 31, line1, true);
                    if body.len() > 15 {
                        let line2 = &body[15..body.len().min(30)];
                        fb.draw_str(2, 41, line2, true);
                    }
                }
                draw_soft_keys(fb, "Del", "", "Back");
            }
            MessagesView::Compose => {
                let mut hdr = FixedStr::<16>::new();
                hdr.set("SMS [");
                for ch in self.composer.mode.label().chars() {
                    hdr.push(ch);
                }
                hdr.push(']');
                draw_header(fb, hdr.as_str());

                fb.draw_str(2, 22, self.composer.buffer.as_str(), true);
                if let Some(cand) = self.composer.itap_candidate() {
                    let mut p = FixedStr::<16>::new();
                    p.set("iTAP:");
                    for ch in cand.chars() {
                        p.push(ch);
                    }
                    fb.draw_str(2, 40, p.as_str(), true);
                } else if self.ems != EmsIcon::None {
                    fb.draw_str(2, 40, self.ems.label(), true);
                }
                draw_soft_keys(fb, "Send", "*:EMS", "Back");
            }
            MessagesView::QuickNotes => {
                draw_header(fb, "Quick Notes");
                let notes = kernel.store.quick_notes();
                let refs = [
                    notes[0].as_str(),
                    notes[1].as_str(),
                    notes[2].as_str(),
                    notes[3].as_str(),
                    notes[4].as_str(),
                ];
                draw_menu_list(fb, &refs, self.selected.min(4));
                draw_soft_keys(fb, "Use", "", "Back");
            }
        }
    }
}

fn nth_folder_index<H: HardwarePlatform>(
    kernel: &Kernel<H>,
    folder: SmsFolder,
    target: usize,
) -> Option<usize> {
    let mut seen = 0usize;
    for (idx, m) in kernel.store.messages().iter().enumerate() {
        if m.folder == folder {
            if seen == target {
                return Some(idx);
            }
            seen += 1;
        }
    }
    None
}


#[cfg(test)]
mod tests {
    use super::*;
    use c300_hal::VirtualHardware;

    #[test]
    fn messages_app_navigates_all_views_and_renders() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = MessagesApp::default();
        let mut fb = Framebuffer::new();

        app.render(&kernel, &mut fb);
        // Open Inbox
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, MessagesView::List(SmsFolder::Inbox));
        app.render(&kernel, &mut fb);
        assert!(!app.handle_key(&mut kernel, Key::SoftRight));
        assert_eq!(app.view, MessagesView::Menu);

        // Open Compose
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, MessagesView::Compose);
        app.render(&kernel, &mut fb);
        app.reset();
        assert_eq!(app.view, MessagesView::Menu);
        assert!(app.handle_key(&mut kernel, Key::SoftRight));
    }

    #[test]
    fn messages_app_attaches_ems_and_renders_bitmap() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = MessagesApp::default();
        let mut fb = Framebuffer::new();

        // Enter Compose
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, MessagesView::Compose);

        // Cycle EMS to Smiley and send
        assert!(!app.handle_key(&mut kernel, Key::Star));
        assert_eq!(app.ems, EmsIcon::Smiley);
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, MessagesView::Menu);

        let last = kernel.store.messages().last().unwrap();
        assert_eq!(last.ems, EmsIcon::Smiley);

        // Open Outbox and read newest message
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, MessagesView::Read);
        app.render(&kernel, &mut fb);
        assert!(fb.get_pixel(86, 20));
    }
}
