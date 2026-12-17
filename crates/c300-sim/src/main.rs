//! Terminal simulator for the Motorola C300 `#![no_std]` Rust OS.

use std::io::{self, BufRead, Write};

use c300_apps::C300Os;
use c300_hal::{
    Framebuffer, HardwarePlatform, Key, KeyEvent, LCD_HEIGHT, LCD_WIDTH, VirtualHardware,
};

fn render_lcd_to_string(fb: &Framebuffer) -> String {
    let mut out = String::new();
    out.push('+');
    for _ in 0..LCD_WIDTH {
        out.push('-');
    }
    out.push_str("+\n");

    let mut y = 0;
    while y < LCD_HEIGHT {
        out.push('|');
        for x in 0..LCD_WIDTH {
            let top = fb.get_pixel(x, y);
            let bot = fb.get_pixel(x, y + 1);
            let ch = match (top, bot) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            };
            out.push(ch);
        }
        out.push_str("|\n");
        y += 2;
    }

    out.push('+');
    for _ in 0..LCD_WIDTH {
        out.push('-');
    }
    out.push_str("+\n");
    out
}

fn map_char_to_key(ch: char) -> Option<KeyEvent> {
    let key = match ch {
        '0' => Key::Digit0,
        '1' => Key::Digit1,
        '2' => Key::Digit2,
        '3' => Key::Digit3,
        '4' => Key::Digit4,
        '5' => Key::Digit5,
        '6' => Key::Digit6,
        '7' => Key::Digit7,
        '8' => Key::Digit8,
        '9' => Key::Digit9,
        '*' => Key::Star,
        '#' => Key::Hash,
        'm' | 'M' => Key::Menu,
        'q' | 'Q' => Key::SoftLeft,
        'e' | 'E' => Key::SoftRight,
        'w' | 'W' => Key::Up,
        's' | 'S' => Key::Down,
        'a' | 'A' => Key::Left,
        'd' | 'D' => Key::Right,
        'c' | 'C' => Key::Call,
        'x' | 'X' => Key::End,
        'b' | 'B' => Key::Clear,
        _ => return None,
    };
    Some(KeyEvent::press(key))
}

fn run_demo() {
    let mut os = C300Os::new(VirtualHardware::default());
    os.render();
    println!("=== [1] BOOT SPLASH ===");
    print!("{}", render_lcd_to_string(os.kernel.hw.framebuffer()));

    os.tick_second();
    os.tick_second();
    os.render();
    println!("=== [2] IDLE SCREEN ===");
    print!("{}", render_lcd_to_string(os.kernel.hw.framebuffer()));

    os.handle_key(KeyEvent::press(Key::Menu));
    os.render();
    println!("=== [3] MAIN MENU ===");
    print!("{}", render_lcd_to_string(os.kernel.hw.framebuffer()));

    // Open Phonebook (index 0)
    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.render();
    println!("=== [4] PHONEBOOK ===");
    print!("{}", render_lcd_to_string(os.kernel.hw.framebuffer()));

    // Back to Main Menu, navigate to Settings (index 7 -> Up once wraps to 7)
    os.handle_key(KeyEvent::press(Key::SoftRight));
    os.handle_key(KeyEvent::press(Key::Up));
    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.handle_key(KeyEvent::press(Key::Up));
    os.handle_key(KeyEvent::press(Key::SoftLeft));
    os.render();
    println!("=== [5] SETTINGS -> PHONE STATUS ===");
    print!("{}", render_lcd_to_string(os.kernel.hw.framebuffer()));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--demo") {
        run_demo();
        return;
    }

    let mut os = C300Os::new(VirtualHardware::default());
    os.tick_second();
    os.tick_second();

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    println!("Motorola C300 Rust OS Simulator (type keys + Enter, '!' to quit)");
    println!("Keys: m=Menu q=SoftL e=SoftR w/s=Up/Dn c=Call x=End b=Clear 0-9 * #");

    loop {
        os.render();
        print!("{}", render_lcd_to_string(os.kernel.hw.framebuffer()));
        print!("> ");
        let _ = stdout.flush();

        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let trimmed = line.trim();
        if trimmed == "!" || trimmed == "quit" {
            break;
        }
        if trimmed.is_empty() {
            os.tick_second();
            continue;
        }
        for ch in trimmed.chars() {
            if let Some(ev) = map_char_to_key(ch) {
                os.handle_key(ev);
            }
        }
        os.tick_second();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_renders_non_empty_lcd() {
        let mut os = C300Os::new(VirtualHardware::default());
        os.render();
        let rendered = render_lcd_to_string(os.kernel.hw.framebuffer());
        assert!(rendered.contains('█') || rendered.contains('▀') || rendered.contains('▄'));
    }
}
