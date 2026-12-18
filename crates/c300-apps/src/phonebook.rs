//! Phonebook application (100 entries, browse/call/add/delete, speed dial).

use c300_hal::{Framebuffer, HardwarePlatform, Key};
use c300_kernel::{FixedStr, InputMode, Kernel, TextInput};
use c300_ui::{draw_header, draw_menu_list, draw_soft_keys};

/// Phonebook sub-screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhonebookView {
    /// Scrollable list of contacts.
    List,
    /// Selected contact detail.
    Detail,
    /// Enter new contact name.
    AddName,
    /// Enter new contact number.
    AddNumber,
}

/// Phonebook application state.
#[derive(Debug, Clone)]
pub struct PhonebookApp {
    /// Active view.
    pub view: PhonebookView,
    /// Selected contact index.
    pub selected: usize,
    name_input: TextInput<16>,
    number_input: TextInput<20>,
}

impl Default for PhonebookApp {
    fn default() -> Self {
        Self {
            view: PhonebookView::List,
            selected: 0,
            name_input: TextInput::new(InputMode::MultiTap),
            number_input: TextInput::new(InputMode::Numeric),
        }
    }
}

impl PhonebookApp {
    /// Resets view to contact list.
    pub fn reset(&mut self) {
        self.view = PhonebookView::List;
        self.selected = 0;
    }

    /// Handles keypad input. Returns `true` to exit back to Main Menu.
    pub fn handle_key<H: HardwarePlatform>(&mut self, kernel: &mut Kernel<H>, key: Key) -> bool {
        let count = kernel.store.contacts().len();
        match self.view {
            PhonebookView::List => match key {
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
                Key::SoftLeft | Key::Menu => {
                    if count > 0 {
                        self.view = PhonebookView::Detail;
                    }
                }
                Key::Call => {
                    if let Some(c) = kernel.store.contacts().get(self.selected) {
                        let num = c.number;
                        kernel.hw.gsm_mut().dial(num.as_str());
                    }
                }
                Key::Star => {
                    self.name_input.clear();
                    self.number_input.clear();
                    self.view = PhonebookView::AddName;
                }
                Key::SoftRight | Key::End => return true,
                _ => {}
            },
            PhonebookView::Detail => match key {
                Key::Call => {
                    if let Some(c) = kernel.store.contacts().get(self.selected) {
                        let num = c.number;
                        kernel.hw.gsm_mut().dial(num.as_str());
                    }
                }
                Key::SoftLeft | Key::Clear => {
                    if kernel.store.delete_contact(self.selected) {
                        kernel.show_toast("Deleted", 2);
                        if self.selected > 0 && self.selected >= kernel.store.contacts().len() {
                            self.selected -= 1;
                        }
                    }
                    self.view = PhonebookView::List;
                }
                Key::Digit1
                | Key::Digit2
                | Key::Digit3
                | Key::Digit4
                | Key::Digit5
                | Key::Digit6
                | Key::Digit7
                | Key::Digit8
                | Key::Digit9 => {
                    if let Some(d) = key_digit(key)
                        && kernel.store.set_contact_speed_dial(self.selected, d)
                    {
                        kernel.show_toast("Speed Dial Set", 2);
                    }
                }
                Key::SoftRight | Key::End => self.view = PhonebookView::List,
                _ => {}
            },
            PhonebookView::AddName => match key {
                Key::SoftLeft | Key::Menu => {
                    self.name_input.commit_itap();
                    if !self.name_input.buffer.is_empty() {
                        self.view = PhonebookView::AddNumber;
                    }
                }
                Key::SoftRight | Key::End => self.view = PhonebookView::List,
                _ => {
                    self.name_input.handle_key(key, kernel.ticks);
                }
            },
            PhonebookView::AddNumber => match key {
                Key::SoftLeft | Key::Menu => {
                    if kernel.store.add_contact(
                        self.name_input.buffer.as_str(),
                        self.number_input.buffer.as_str(),
                        0,
                    ) {
                        kernel.show_toast("Saved", 2);
                    } else {
                        kernel.show_toast("Memory Full", 2);
                    }
                    self.view = PhonebookView::List;
                }
                Key::SoftRight | Key::End => self.view = PhonebookView::AddName,
                _ => {
                    self.number_input.handle_key(key, kernel.ticks);
                }
            },
        }
        false
    }

    /// Renders Phonebook UI.
    pub fn render<H: HardwarePlatform>(&self, kernel: &Kernel<H>, fb: &mut Framebuffer) {
        let contacts = kernel.store.contacts();
        match self.view {
            PhonebookView::List => {
                draw_header(fb, "Phonebook");
                if contacts.is_empty() {
                    fb.draw_str(4, 24, "(Empty)", true);
                } else {
                    let mut labels = [""; 100];
                    let len = contacts.len().min(100);
                    for i in 0..len {
                        labels[i] = contacts[i].name.as_str();
                    }
                    draw_menu_list(fb, &labels[..len], self.selected.min(len - 1));
                }
                draw_soft_keys(fb, "View", "*:New", "Back");
            }
            PhonebookView::Detail => {
                draw_header(fb, "Contact");
                if let Some(c) = contacts.get(self.selected) {
                    fb.draw_str(4, 21, c.name.as_str(), true);
                    fb.draw_str(4, 32, c.number.as_str(), true);
                    if c.speed_dial > 0 {
                        let mut buf = FixedStr::<16>::new();
                        buf.set("Speed: ");
                        let ch = char::from(b'0' + c.speed_dial);
                        buf.push(ch);
                        fb.draw_str(4, 43, buf.as_str(), true);
                    }
                }
                draw_soft_keys(fb, "Del", "Call", "Back");
            }
            PhonebookView::AddName => {
                draw_header(fb, "New Name (abc)");
                fb.draw_str(4, 24, self.name_input.buffer.as_str(), true);
                draw_soft_keys(fb, "Next", "", "Cancel");
            }
            PhonebookView::AddNumber => {
                draw_header(fb, "Number (123)");
                fb.draw_str(4, 24, self.number_input.buffer.as_str(), true);
                draw_soft_keys(fb, "Save", "", "Back");
            }
        }
    }
}


const fn key_digit(key: Key) -> Option<u8> {
    match key {
        Key::Digit1 => Some(1),
        Key::Digit2 => Some(2),
        Key::Digit3 => Some(3),
        Key::Digit4 => Some(4),
        Key::Digit5 => Some(5),
        Key::Digit6 => Some(6),
        Key::Digit7 => Some(7),
        Key::Digit8 => Some(8),
        Key::Digit9 => Some(9),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use c300_hal::VirtualHardware;

    #[test]
    fn phonebook_app_browse_detail_add_and_render() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = PhonebookApp::default();
        let mut fb = Framebuffer::new();

        app.render(&kernel, &mut fb);
        assert!(!app.handle_key(&mut kernel, Key::Down));
        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, PhonebookView::Detail);
        app.render(&kernel, &mut fb);
        assert!(!app.handle_key(&mut kernel, Key::SoftRight));
        assert_eq!(app.view, PhonebookView::List);

        assert!(!app.handle_key(&mut kernel, Key::Star));
        assert_eq!(app.view, PhonebookView::AddName);
        app.reset();
        assert_eq!(app.view, PhonebookView::List);
        assert!(app.handle_key(&mut kernel, Key::SoftRight));
    }

    #[test]
    fn phonebook_detail_assigns_speed_dial() {
        let mut kernel = Kernel::new(VirtualHardware::default());
        let mut app = PhonebookApp::default();

        assert!(!app.handle_key(&mut kernel, Key::SoftLeft));
        assert_eq!(app.view, PhonebookView::Detail);
        assert!(!app.handle_key(&mut kernel, Key::Digit5));
        assert_eq!(kernel.store.contacts()[0].speed_dial, 5);
    }
}
