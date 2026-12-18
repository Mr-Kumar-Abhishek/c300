//! 98×64 1-bit monochrome LCD framebuffer and 5×7 bitmap font.

/// Motorola C300 horizontal LCD resolution in pixels.
pub const LCD_WIDTH: usize = 98;
/// Motorola C300 vertical LCD resolution in pixels (~5 text lines + status/softkeys).
pub const LCD_HEIGHT: usize = 64;
/// Total framebuffer size in bytes (`98 * 64 / 8 = 784` bytes).
pub const FB_BYTES: usize = (LCD_WIDTH * LCD_HEIGHT) / 8;

/// 1-bit packed monochrome framebuffer (784 bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Framebuffer {
    buf: [u8; FB_BYTES],
}

impl Default for Framebuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl Framebuffer {
    /// Creates a cleared (all-off) 98×64 framebuffer.
    #[must_use]
    pub const fn new() -> Self {
        Self { buf: [0; FB_BYTES] }
    }

    /// Clears the entire screen (`on = false` clears to blank, `true` fills all pixels).
    pub fn clear(&mut self, on: bool) {
        let fill = if on { 0xFF } else { 0x00 };
        self.buf.fill(fill);
    }

    /// Returns the raw 784-byte packed pixel buffer.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; FB_BYTES] {
        &self.buf
    }

    /// Sets or clears a pixel at `(x, y)` if within bounds.
    pub fn set_pixel(&mut self, x: usize, y: usize, on: bool) {
        if x >= LCD_WIDTH || y >= LCD_HEIGHT {
            return;
        }
        let bit_index = y * LCD_WIDTH + x;
        let byte_idx = bit_index / 8;
        let bit_mask = 1u8 << (7 - (bit_index % 8));
        if on {
            self.buf[byte_idx] |= bit_mask;
        } else {
            self.buf[byte_idx] &= !bit_mask;
        }
    }

    /// Reads a pixel at `(x, y)`. Returns `false` if out of bounds.
    #[must_use]
    pub fn get_pixel(&self, x: usize, y: usize) -> bool {
        if x >= LCD_WIDTH || y >= LCD_HEIGHT {
            return false;
        }
        let bit_index = y * LCD_WIDTH + x;
        let byte_idx = bit_index / 8;
        let bit_mask = 1u8 << (7 - (bit_index % 8));
        (self.buf[byte_idx] & bit_mask) != 0
    }

    /// Draws a horizontal line starting at `(x, y)` of width `w`.
    pub fn draw_hline(&mut self, x: usize, y: usize, w: usize, on: bool) {
        for dx in 0..w {
            self.set_pixel(x + dx, y, on);
        }
    }

    /// Draws a vertical line starting at `(x, y)` of height `h`.
    pub fn draw_vline(&mut self, x: usize, y: usize, h: usize, on: bool) {
        for dy in 0..h {
            self.set_pixel(x, y + dy, on);
        }
    }

    /// Draws a 1px outline rectangle.
    pub fn draw_rect(&mut self, x: usize, y: usize, w: usize, h: usize, on: bool) {
        if w == 0 || h == 0 {
            return;
        }
        self.draw_hline(x, y, w, on);
        self.draw_hline(x, y + h - 1, w, on);
        self.draw_vline(x, y, h, on);
        self.draw_vline(x + w - 1, y, h, on);
    }

    /// Draws a filled rectangle.
    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, on: bool) {
        for dy in 0..h {
            for dx in 0..w {
                self.set_pixel(x + dx, y + dy, on);
            }
        }
    }

    /// Inverts all pixels in a rectangle (used for menu selection highlight).
    pub fn invert_rect(&mut self, x: usize, y: usize, w: usize, h: usize) {
        for dy in 0..h {
            for dx in 0..w {
                let px = x + dx;
                let py = y + dy;
                if px < LCD_WIDTH && py < LCD_HEIGHT {
                    let cur = self.get_pixel(px, py);
                    self.set_pixel(px, py, !cur);
                }
            }
        }
    }

    /// Draws an MSB-first 8×8 monochrome bitmap sprite at `(x, y)`.
    pub fn draw_bitmap_8x8(&mut self, x: usize, y: usize, rows: &[u8; 8], on: bool) {
        for (dy, &row_bits) in rows.iter().enumerate() {
            for dx in 0..8 {
                if (row_bits >> (7 - dx)) & 1 != 0 {
                    self.set_pixel(x + dx, y + dy, on);
                }
            }
        }
    }

    /// Draws a single 5×7 ASCII glyph at `(x, y)` and returns the advance width (`6`).
    pub fn draw_char(&mut self, x: usize, y: usize, ch: char, on: bool) -> usize {
        let glyph = glyph_5x7(ch);
        for (col, &bits) in glyph.iter().enumerate() {
            for row in 0..7 {
                if (bits >> row) & 1 != 0 {
                    self.set_pixel(x + col, y + row, on);
                }
            }
        }
        6
    }

    /// Draws an ASCII/UTF-8 string (non-ASCII mapped to `?`) at `(x, y)`.
    pub fn draw_str(&mut self, mut x: usize, y: usize, text: &str, on: bool) {
        for ch in text.chars() {
            if x + 5 > LCD_WIDTH {
                break;
            }
            x += self.draw_char(x, y, ch, on);
        }
    }
}

/// Compact 5×7 column-major bitmap font for printable ASCII (`0x20..=0x7E`).
#[must_use]
const fn glyph_5x7(ch: char) -> [u8; 5] {
    let code = ch as u32;
    if code < 0x20 || code > 0x7E {
        return [0x02, 0x01, 0x51, 0x09, 0x06]; // '?'
    }
    FONT_5X7[(code - 0x20) as usize]
}

const FONT_5X7: [[u8; 5]; 95] = [
    [0x00, 0x00, 0x00, 0x00, 0x00], // ' '
    [0x00, 0x00, 0x5F, 0x00, 0x00], // '!'
    [0x00, 0x07, 0x00, 0x07, 0x00], // '"'
    [0x14, 0x7F, 0x14, 0x7F, 0x14], // '#'
    [0x24, 0x2A, 0x7F, 0x2A, 0x12], // '$'
    [0x23, 0x13, 0x08, 0x64, 0x62], // '%'
    [0x36, 0x49, 0x55, 0x22, 0x50], // '&'
    [0x00, 0x05, 0x03, 0x00, 0x00], // '''
    [0x00, 0x1C, 0x22, 0x41, 0x00], // '('
    [0x00, 0x41, 0x22, 0x1C, 0x00], // ')'
    [0x14, 0x08, 0x3E, 0x08, 0x14], // '*'
    [0x08, 0x08, 0x3E, 0x08, 0x08], // '+'
    [0x00, 0x50, 0x30, 0x00, 0x00], // ','
    [0x08, 0x08, 0x08, 0x08, 0x08], // '-'
    [0x00, 0x60, 0x60, 0x00, 0x00], // '.'
    [0x20, 0x10, 0x08, 0x04, 0x02], // '/'
    [0x3E, 0x51, 0x49, 0x45, 0x3E], // '0'
    [0x00, 0x42, 0x7F, 0x40, 0x00], // '1'
    [0x42, 0x61, 0x51, 0x49, 0x46], // '2'
    [0x21, 0x41, 0x45, 0x4B, 0x31], // '3'
    [0x18, 0x14, 0x12, 0x7F, 0x10], // '4'
    [0x27, 0x45, 0x45, 0x45, 0x39], // '5'
    [0x3C, 0x4A, 0x49, 0x49, 0x30], // '6'
    [0x01, 0x71, 0x09, 0x05, 0x03], // '7'
    [0x36, 0x49, 0x49, 0x49, 0x36], // '8'
    [0x06, 0x49, 0x49, 0x29, 0x1E], // '9'
    [0x00, 0x36, 0x36, 0x00, 0x00], // ':'
    [0x00, 0x56, 0x36, 0x00, 0x00], // ';'
    [0x08, 0x14, 0x22, 0x41, 0x00], // '<'
    [0x14, 0x14, 0x14, 0x14, 0x14], // '='
    [0x00, 0x41, 0x22, 0x14, 0x08], // '>'
    [0x02, 0x01, 0x51, 0x09, 0x06], // '?'
    [0x32, 0x49, 0x79, 0x41, 0x3E], // '@'
    [0x7E, 0x11, 0x11, 0x11, 0x7E], // 'A'
    [0x7F, 0x49, 0x49, 0x49, 0x36], // 'B'
    [0x3E, 0x41, 0x41, 0x41, 0x22], // 'C'
    [0x7F, 0x41, 0x41, 0x22, 0x1C], // 'D'
    [0x7F, 0x49, 0x49, 0x49, 0x41], // 'E'
    [0x7F, 0x09, 0x09, 0x09, 0x01], // 'F'
    [0x3E, 0x41, 0x49, 0x49, 0x7A], // 'G'
    [0x7F, 0x08, 0x08, 0x08, 0x7F], // 'H'
    [0x00, 0x41, 0x7F, 0x41, 0x00], // 'I'
    [0x20, 0x40, 0x41, 0x3F, 0x01], // 'J'
    [0x7F, 0x08, 0x14, 0x22, 0x41], // 'K'
    [0x7F, 0x40, 0x40, 0x40, 0x40], // 'L'
    [0x7F, 0x02, 0x0C, 0x02, 0x7F], // 'M'
    [0x7F, 0x04, 0x08, 0x10, 0x7F], // 'N'
    [0x3E, 0x41, 0x41, 0x41, 0x3E], // 'O'
    [0x7F, 0x09, 0x09, 0x09, 0x06], // 'P'
    [0x3E, 0x41, 0x51, 0x21, 0x5E], // 'Q'
    [0x7F, 0x09, 0x19, 0x29, 0x46], // 'R'
    [0x46, 0x49, 0x49, 0x49, 0x31], // 'S'
    [0x01, 0x01, 0x7F, 0x01, 0x01], // 'T'
    [0x3F, 0x40, 0x40, 0x40, 0x3F], // 'U'
    [0x1F, 0x20, 0x40, 0x20, 0x1F], // 'V'
    [0x3F, 0x40, 0x38, 0x40, 0x3F], // 'W'
    [0x63, 0x14, 0x08, 0x14, 0x63], // 'X'
    [0x07, 0x08, 0x70, 0x08, 0x07], // 'Y'
    [0x61, 0x51, 0x49, 0x45, 0x43], // 'Z'
    [0x00, 0x7F, 0x41, 0x41, 0x00], // '['
    [0x02, 0x04, 0x08, 0x10, 0x20], // '\'
    [0x00, 0x41, 0x41, 0x7F, 0x00], // ']'
    [0x04, 0x02, 0x01, 0x02, 0x04], // '^'
    [0x40, 0x40, 0x40, 0x40, 0x40], // '_'
    [0x00, 0x01, 0x02, 0x04, 0x00], // '`'
    [0x20, 0x54, 0x54, 0x54, 0x78], // 'a'
    [0x7F, 0x48, 0x44, 0x44, 0x38], // 'b'
    [0x38, 0x44, 0x44, 0x44, 0x20], // 'c'
    [0x38, 0x44, 0x44, 0x48, 0x7F], // 'd'
    [0x38, 0x54, 0x54, 0x54, 0x18], // 'e'
    [0x08, 0x7E, 0x09, 0x01, 0x02], // 'f'
    [0x0C, 0x52, 0x52, 0x52, 0x3E], // 'g'
    [0x7F, 0x08, 0x04, 0x04, 0x78], // 'h'
    [0x00, 0x44, 0x7D, 0x40, 0x00], // 'i'
    [0x20, 0x40, 0x44, 0x3D, 0x00], // 'j'
    [0x7F, 0x10, 0x28, 0x44, 0x00], // 'k'
    [0x00, 0x41, 0x7F, 0x40, 0x00], // 'l'
    [0x7C, 0x04, 0x18, 0x04, 0x78], // 'm'
    [0x7C, 0x08, 0x04, 0x04, 0x78], // 'n'
    [0x38, 0x44, 0x44, 0x44, 0x38], // 'o'
    [0x7C, 0x14, 0x14, 0x14, 0x08], // 'p'
    [0x08, 0x14, 0x14, 0x18, 0x7C], // 'q'
    [0x7C, 0x08, 0x04, 0x04, 0x08], // 'r'
    [0x48, 0x54, 0x54, 0x54, 0x20], // 's'
    [0x04, 0x3F, 0x44, 0x40, 0x20], // 't'
    [0x3C, 0x40, 0x40, 0x20, 0x7C], // 'u'
    [0x1C, 0x20, 0x40, 0x20, 0x1C], // 'v'
    [0x3C, 0x40, 0x30, 0x40, 0x3C], // 'w'
    [0x44, 0x28, 0x10, 0x28, 0x44], // 'x'
    [0x0C, 0x50, 0x50, 0x50, 0x3C], // 'y'
    [0x44, 0x64, 0x54, 0x4C, 0x44], // 'z'
    [0x00, 0x08, 0x36, 0x41, 0x00], // '{'
    [0x00, 0x00, 0x7F, 0x00, 0x00], // '|'
    [0x00, 0x41, 0x36, 0x08, 0x00], // '}'
    [0x08, 0x04, 0x08, 0x10, 0x08], // '~'
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_set_get_and_invert() {
        let mut fb = Framebuffer::new();
        assert!(!fb.get_pixel(10, 10));
        fb.set_pixel(10, 10, true);
        assert!(fb.get_pixel(10, 10));
        fb.invert_rect(10, 10, 1, 1);
        assert!(!fb.get_pixel(10, 10));
    }

    #[test]
    fn draw_text_sets_pixels() {
        let mut fb = Framebuffer::new();
        fb.draw_str(0, 0, "C300", true);
        assert!(fb.as_bytes().iter().any(|&b| b != 0));
    }

    #[test]
    fn draw_bitmap_8x8_sets_expected_pixels() {
        let mut fb = Framebuffer::new();
        let sprite = [0x81, 0x42, 0x00, 0x00, 0x00, 0x00, 0x42, 0x81];
        fb.draw_bitmap_8x8(4, 8, &sprite, true);
        assert!(fb.get_pixel(4, 8));
        assert!(fb.get_pixel(11, 8));
        assert!(!fb.get_pixel(5, 8));
        assert!(fb.get_pixel(5, 9));
        assert!(fb.get_pixel(10, 9));
        assert!(fb.get_pixel(4, 15));
        assert!(fb.get_pixel(11, 15));
    }
}
