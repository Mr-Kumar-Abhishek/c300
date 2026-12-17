//! `#![cfg_attr(target_arch = "wasm32", no_std)]` WebAssembly C-ABI bindings for the Motorola C300 Rust OS.

#![cfg_attr(target_arch = "wasm32", no_std)]

use core::cell::UnsafeCell;

use c300_apps::C300Os;
use c300_hal::{HardwarePlatform, Key, KeyEvent, VirtualHardware, display::FB_BYTES};

struct OsCell(UnsafeCell<Option<C300Os<VirtualHardware>>>);

// SAFETY: WebAssembly execution is single-threaded in this module.
unsafe impl Sync for OsCell {}

static OS: OsCell = OsCell(UnsafeCell::new(None));

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

fn with_os<R>(f: impl FnOnce(&mut C300Os<VirtualHardware>) -> R) -> Option<R> {
    // SAFETY: Single-threaded WASM / synchronized test access.
    let slot = unsafe { &mut *OS.0.get() };
    slot.as_mut().map(f)
}

const fn decode_key(code: u32) -> Option<Key> {
    match code {
        0 => Some(Key::Digit0),
        1 => Some(Key::Digit1),
        2 => Some(Key::Digit2),
        3 => Some(Key::Digit3),
        4 => Some(Key::Digit4),
        5 => Some(Key::Digit5),
        6 => Some(Key::Digit6),
        7 => Some(Key::Digit7),
        8 => Some(Key::Digit8),
        9 => Some(Key::Digit9),
        10 => Some(Key::Star),
        11 => Some(Key::Hash),
        12 => Some(Key::Menu),
        13 => Some(Key::SoftLeft),
        14 => Some(Key::SoftRight),
        15 => Some(Key::Up),
        16 => Some(Key::Down),
        17 => Some(Key::Left),
        18 => Some(Key::Right),
        19 => Some(Key::Call),
        20 => Some(Key::End),
        21 => Some(Key::Clear),
        _ => None,
    }
}

/// Boots the Motorola C300 OS and renders the initial frame.
#[unsafe(no_mangle)]
pub extern "C" fn c300_init() {
    let mut os = C300Os::new(VirtualHardware::default());
    os.render();
    // SAFETY: Single-threaded WASM initialization.
    unsafe {
        *OS.0.get() = Some(os);
    }
}

/// Advances the OS clock/timers by 1 second and re-renders.
#[unsafe(no_mangle)]
pub extern "C" fn c300_tick() {
    let _ = with_os(|os| {
        os.tick_second();
        os.render();
    });
}

/// Dispatches a keypad event (`code: 0..=21`, `long_press != 0` for long press) and re-renders.
#[unsafe(no_mangle)]
pub extern "C" fn c300_key(code: u32, long_press: u32) {
    if let Some(key) = decode_key(code) {
        let ev = if long_press != 0 {
            KeyEvent::long_press(key)
        } else {
            KeyEvent::press(key)
        };
        let _ = with_os(|os| {
            os.handle_key(ev);
            os.render();
        });
    }
}

/// Returns a pointer to the 784-byte 98×64 1-bit monochrome framebuffer.
#[unsafe(no_mangle)]
pub extern "C" fn c300_fb_ptr() -> *const u8 {
    with_os(|os| os.kernel.hw.framebuffer().as_bytes().as_ptr()).unwrap_or(core::ptr::null())
}

/// Returns the framebuffer size in bytes (`784`).
#[unsafe(no_mangle)]
pub extern "C" fn c300_fb_len() -> usize {
    FB_BYTES
}

/// Returns `1` if the LCD backlight is on, `0` otherwise.
#[unsafe(no_mangle)]
pub extern "C" fn c300_backlight() -> u32 {
    with_os(|os| u32::from(os.kernel.hw.backlight())).unwrap_or(1)
}

/// Returns the LCD contrast level (`0..=15`).
#[unsafe(no_mangle)]
pub extern "C" fn c300_contrast() -> u32 {
    with_os(|os| u32::from(os.kernel.hw.contrast())).unwrap_or(8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_ffi_boots_and_renders() {
        c300_init();
        assert_eq!(c300_fb_len(), 784);
        let ptr = c300_fb_ptr();
        assert!(!ptr.is_null());
        c300_tick();
        c300_tick();
        c300_key(12, 0); // Menu
        // SAFETY: ptr points to static 784-byte framebuffer inside OS.
        let bytes = unsafe { core::slice::from_raw_parts(ptr, c300_fb_len()) };
        assert!(bytes.iter().any(|&b| b != 0));
    }
}
