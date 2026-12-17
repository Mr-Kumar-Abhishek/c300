//! `#![no_std]` 98×64 monochrome UI toolkit for the Motorola C300.
//!
//! Layout regions on the 98×64 LCD:
//! - `y = 0..=8`: Status bar (signal bars, ring style, SMS icon, lock icon, battery)
//! - `y = 9..=53`: Content area (up to 4–5 lines of 5×7 text or graphics)
//! - `y = 54..=63`: Soft-key bar (`SoftLeft`, `Menu`, `SoftRight`)

#![no_std]

use c300_hal::{BatteryState, Framebuffer, LCD_HEIGHT, LCD_WIDTH, RingStyle};

/// Top status bar height in pixels.
pub const STATUS_BAR_H: usize = 9;
/// Bottom soft-key bar Y coordinate.
pub const SOFT_KEY_Y: usize = LCD_HEIGHT - 9;

/// Draws the Motorola C300 top status bar (`y = 0..=8`).
pub fn draw_status_bar(
    fb: &mut Framebuffer,
    signal_bars: u8,
    battery: BatteryState,
    ring_style: RingStyle,
    unread_sms: usize,
    locked: bool,
) {
    // Signal antenna + 0..=5 bars on left (x = 1..=14)
    fb.draw_vline(2, 1, 7, true);
    fb.set_pixel(1, 2, true);
    fb.set_pixel(3, 2, true);
    for b in 0..5u8 {
        if b < signal_bars {
            let h = usize::from(b) + 2;
            let x = 5 + usize::from(b) * 2;
            fb.draw_vline(x, 8 - h, h, true);
        }
    }

    // Ring style tag (x = 22)
    fb.draw_str(20, 1, ring_style.short_tag(), true);

    // Unread SMS envelope icon (x = 42..=50)
    if unread_sms > 0 {
        fb.draw_rect(42, 2, 9, 6, true);
        fb.set_pixel(43, 3, true);
        fb.set_pixel(44, 4, true);
        fb.set_pixel(46, 5, true);
        fb.set_pixel(48, 4, true);
        fb.set_pixel(49, 3, true);
    }

    // Keylock icon (x = 60..=66)
    if locked {
        fb.draw_rect(61, 4, 5, 4, true);
        fb.draw_hline(62, 2, 3, true);
        fb.set_pixel(62, 3, true);
        fb.set_pixel(64, 3, true);
    }

    // Battery icon on right (x = 81..=95)
    fb.draw_rect(82, 2, 13, 6, true);
    fb.draw_vline(95, 4, 2, true);
    let bars = battery.bars();
    for i in 0..3u8 {
        if i < bars {
            fb.fill_rect(84 + usize::from(i) * 3, 3, 2, 4, true);
        }
    }

    fb.draw_hline(0, STATUS_BAR_H - 1, LCD_WIDTH, true);
}

/// Draws a section header at `y = 10..=18`.
pub fn draw_header(fb: &mut Framebuffer, title: &str) {
    fb.draw_str(2, 10, title, true);
    fb.draw_hline(0, 18, LCD_WIDTH, true);
}

/// Draws the bottom soft-key labels (`left`, `center`, `right`).
pub fn draw_soft_keys(fb: &mut Framebuffer, left: &str, center: &str, right: &str) {
    fb.draw_hline(0, SOFT_KEY_Y - 1, LCD_WIDTH, true);
    if !left.is_empty() {
        fb.draw_str(1, SOFT_KEY_Y + 1, left, true);
    }
    if !center.is_empty() {
        let w = center.len().min(6).saturating_mul(6).saturating_sub(1);
        let cx = (LCD_WIDTH.saturating_sub(w)) / 2;
        fb.draw_str(cx, SOFT_KEY_Y + 1, center, true);
    }
    if !right.is_empty() {
        let w = right.len().min(6).saturating_mul(6).saturating_sub(1);
        let rx = LCD_WIDTH.saturating_sub(w + 1);
        fb.draw_str(rx, SOFT_KEY_Y + 1, right, true);
    }
}

/// Draws a scrollable list of items starting at `y = 20` (up to 3 visible rows).
pub fn draw_menu_list(fb: &mut Framebuffer, items: &[&str], selected: usize) {
    let visible = 3usize;
    let start = if selected >= visible {
        selected + 1 - visible
    } else {
        0
    };
    for row in 0..visible {
        let idx = start + row;
        if idx >= items.len() {
            break;
        }
        let y = 20 + row * 11;
        let is_sel = idx == selected;
        if is_sel {
            fb.fill_rect(1, y - 1, LCD_WIDTH - 2, 10, true);
        }
        fb.draw_str(4, y + 1, items[idx], !is_sel);
    }
}

/// Draws a centered popup dialog box with up to two lines.
pub fn draw_dialog(fb: &mut Framebuffer, line1: &str, line2: &str) {
    fb.fill_rect(4, 18, LCD_WIDTH - 8, 28, false);
    fb.draw_rect(4, 18, LCD_WIDTH - 8, 28, true);
    fb.draw_str(8, 22, line1, true);
    if !line2.is_empty() {
        fb.draw_str(8, 33, line2, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_list_renders_without_panic() {
        let mut fb = Framebuffer::new();
        draw_status_bar(
            &mut fb,
            4,
            BatteryState::default(),
            RingStyle::Loud,
            1,
            false,
        );
        draw_header(&mut fb, "Main Menu");
        draw_menu_list(&mut fb, &["Phonebook", "Messages", "Recent Calls"], 1);
        draw_soft_keys(&mut fb, "Select", "Menu", "Back");
        assert!(fb.as_bytes().iter().any(|&b| b != 0));
    }
}
