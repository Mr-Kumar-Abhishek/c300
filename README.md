# Motorola C300 Rust OS (`c300`)

A `#![no_std]` Rust operating system and interactive terminal/WebAssembly simulator modeled after the **Motorola C300** classic GSM candybar phone ([ManualsLib #354781](https://www.manualslib.com/manual/354781/Motorola-C300.html)).

- **Live Web Emulator (GitHub Pages):** https://mr-kumar-abhishek.github.io/c300/
- **COCOMO II.2000 Progress Report:** [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) · [Interactive Dashboard](https://mr-kumar-abhishek.github.io/c300/cocomo.html)

## Motorola C300 Hardware & Feature Targets

- **CPU Architecture:** **ARM7TDMI** (32-bit ARMv4T / 16-bit Thumbv4T core, Motorola Neptune GSM baseband)
- **Display:** 98×64 1-bit monochrome graphic LCD (`784`-byte framebuffer + 5×7 bitmap font)
- **Memory & Storage:** Zero-heap `#![no_std]` fixed-capacity NV storage (100-entry Phonebook with speed dial `1..=9`, SMS/EMS Inbox/Outbox, Recent Calls with call timers, Quick Notes, and custom "My Tone" i-Melody)
- **Text Entry:** Multi-tap (`abc`) and Motorola **iTAP** predictive text engine
- **Radio & Battery:** Dual-band GSM 900/1800 state machine, Mini-SIM status, 600 mAh Li-Ion battery model
- **Audio & Alerts:** Ring Styles (`Loud`, `Soft`, `Vibrate`, `Vibe & Ring`, `Silent`), VibraCall, i-Melody parser, and built-in **My Tone** ringtone composer
- **Built-in Apps:** Phonebook (speed dial `1..=9`), Recent Calls (Dialed/Received/Missed filters & Call Timers), Messages (SMS + 8×8 EMS icon attachments), Ring Styles + Composer, Games (*Numbers*, *Answer*, *Snake*, *Paddle*), Tools (Calculator, Alarm Clock with active ringing, Stopwatch with lap, Currency Converter, Date & Time), WAP 2.0 microbrowser, Settings (Keypad Lock, Backlight toggle & color theme, Contrast, Idle Wallpapers & 30s Screensaver, Phone Status)

## Workspace Crates

| Crate | `no_std` | Purpose |
| :--- | :---: | :--- |
| `c300-hal` | Yes | 98×64 framebuffer, 5×7 font, keypad, GSM modem, i-Melody & VibraCall HAL |
| `c300-kernel` | Yes | Cooperative kernel, power/lock states, fixed-capacity NV storage, iTAP/multi-tap input |
| `c300-ui` | Yes | Status bar, soft-key bar, scrollable menus, dialogs |
| `c300-apps` | Yes | All 8 Motorola C300 applications and top-level `C300Os` state machine |
| `c300-sim` | Host (`std`) | Terminal LCD simulator (`--demo` and interactive modes) |

## Build, Test & Run

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p c300-sim -- --demo
```

For bare-metal Motorola C300 **ARM7TDMI** (`armv4t-none-eabi` / `thumbv4t-none-eabi`) `#![no_std]` builds (requires nightly + `rust-src`):

```sh
cargo +nightly build --release -Z build-std=core --target armv4t-none-eabi -p c300-hal -p c300-kernel -p c300-ui -p c300-apps
cargo +nightly build --release -Z build-std=core --target thumbv4t-none-eabi -p c300-hal -p c300-kernel -p c300-ui -p c300-apps
```

For interactive mode:

```sh
cargo run -p c300-sim
```

Controls: `m` = Menu, `q` = Soft Left, `e` = Soft Right, `w/s/a/d` = Up/Down/Left/Right, `c` = Call, `x` = End, `b` = Clear, `0-9`, `*`, `#`, `!` = quit.

## License

Licensed under **GNU General Public License v2.0** (`GPL-2.0-only`). See [LICENSE](LICENSE).

Author: **Abhishek Kumar** (`mr.kumar.abhishek@outlook.in`)
