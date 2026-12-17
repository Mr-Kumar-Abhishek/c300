# Motorola C300 Rust OS (`c300`) — COCOMO II.2000 Cost, Effort & Progress Report

> **Project:** `c300` (`v0.1.0` — `#![no_std]` Motorola C300 OS, Terminal Simulator & WASM Emulator)  
> **Repository:** [`Mr-Kumar-Abhishek/c300`](https://github.com/Mr-Kumar-Abhishek/c300)  
> **Measured Snapshot:** `main` @ `92f569e` (2026-12-18)  
> **Models Applied:** COCOMO II.2000 Post-Architecture (5 Scale Factors + 17 Effort Multipliers) & Basic COCOMO-81 (Organic, Semi-Detached, Embedded)  
> **Interactive Dashboard:** [`cocomo.html`](https://mr-kumar-abhishek.github.io/c300/cocomo.html) (GitHub Pages)  
> **Hardware Reference:** [Motorola C300 User Manual (ManualsLib #354781)](https://www.manualslib.com/manual/354781/Motorola-C300.html)  

---

## 1. Executive Summary

This report presents a reproducible **COCOMO II.2000 Post-Architecture** and **Basic COCOMO-81** cost, effort, schedule, and total progress analysis of the **`c300`** codebase — a zero-dependency `#![no_std]` Rust operating system, terminal simulator, and WebAssembly emulator modeled after the **Motorola C300** (ARM7TDMI / 98×64 monochrome LCD / 128 KB RAM / 100-entry phonebook / iTAP predictive text).

At the measured baseline (`main @ 92f569e`), the primary executable codebase comprises **3,499 Source Lines of Code (3.499 KSLOC)** across **23 source files** (20 Rust `.rs` files and 3 Web frontend `.html`/`.css`/`.js` files), excluding blank lines, comment-only lines, `Cargo.lock`, `LICENSE`, Markdown documentation, and self-referential COCOMO report files. Including TOML manifests and GitHub Actions YAML workflows (`190` SLOC), the full engineering scope is **3,689 SLOC (3.689 KSLOC)**.

| Model (Primary Scope: **3.499 KSLOC**) | Effort ($E$, PM) | Schedule ($T_{\text{dev}}$, Months) | Avg. Staff ($P$, FTE) | Productivity (SLOC/PM) | Est. Cost @ `$56,286/yr` (`scc`) | Est. Cost @ `$120k/yr` (Loaded) | Est. Cost @ `$180k/yr` (Senior Rust) |
|---|---:|---:|---:|---:|---:|---:|---:|
| **Basic COCOMO-81 — Organic** | 8.94 | 5.75 | 1.56 | 391.4 | $41,935 | $89,403 | $134,105 |
| **Basic COCOMO-81 — Semi-Detached** | 12.20 | 6.00 | 2.03 | 286.8 | $57,221 | $121,994 | $182,991 |
| **Basic COCOMO-81 — Embedded** | 16.18 | 6.09 | 2.66 | 216.2 | $75,902 | $161,821 | $242,732 |
| **COCOMO II.2000 — Nominal** ($B = 1.0997$, `EAF = 1.000000`) | 11.66 | 8.01 | 1.45 | 300.2 | $54,669 | $116,553 | $174,829 |
| **COCOMO II.2000 — Calibrated** ($B = 1.0270$, `EAF = 0.312177`) | **3.32** | **5.28** | **0.63** | **1,053.3** | **$15,581** | **$33,218** | **$49,828** |
| **COCOMO II.2000 — Calibrated (Full Eng. `3.689 KSLOC`)** | 3.51 | 5.37 | 0.65 | 1,051.8 | $16,451 | $35,072 | $52,608 |

**Key Takeaways:**
- Under **COCOMO II.2000 Post-Architecture (Nominal)**, `c300` represents **11.66 Person-Months** over **8.01 calendar months** with **1.45 FTE** (`$54.7k`–`$174.8k`).
- Under **COCOMO II.2000 Post-Architecture (Calibrated)** for a tight, high-cohesion `#![no_std]` Rust + WASM team with zero external crate dependencies (`RESL = Very High`, `TEAM = Very High`, `TOOL = High`, `SITE = Very High`), estimated classical effort is **3.32 Person-Months** over **5.28 months** (`$15.6k`–`$49.8k`).
- All 6 workspace crates (`c300-hal`, `c300-kernel`, `c300-ui`, `c300-apps`, `c300-sim`, `c300-wasm`), ARM7TDMI (`armv4t-none-eabi` / `thumbv4t-none-eabi`) CI builds, and the live GitHub Pages WASM emulator are **100% delivered and verified**.

---

## 2. Measurement Methodology & Codebase Inventory

### 2.1 Language Breakdown (`main` @ `92f569e`)

| Language | Files | Total Lines | Blank Lines | Comment Lines | Executable SLOC | Share of Primary SLOC |
|---|---:|---:|---:|---:|---:|---:|
| **Rust** (`.rs`) | 20 | 3,828 | 278 | 474 | **3,076** | 87.91% |
| **CSS** (`.css`) | 1 | 218 | 28 | 2 | **188** | 5.37% |
| **HTML** (`.html`) | 1 | 136 | 5 | 3 | **128** | 3.66% |
| **JavaScript** (`.js`) | 1 | 119 | 12 | 0 | **107** | 3.06% |
| **Primary Codebase Subtotal** | **23** | **4,301** | **323** | **479** | **3,499** | **100.00%** |
| TOML (`Cargo.toml` manifests) | 7 | 128 | 16 | 0 | 112 | *(Full Eng. only)* |
| YAML (GitHub Actions CI/Pages) | 2 | 85 | 7 | 0 | 78 | *(Full Eng. only)* |
| **Full Engineering Subtotal** | **32** | **4,514** | **346** | **479** | **3,689** | — |

### 2.2 Per-Component SLOC & Proportional Effort Allocation

| Component | Files | Total Lines | Executable SLOC | Share | COCOMO II Nom. (PM) | COCOMO II Cal. (PM) |
|---|---:|---:|---:|---:|---:|---:|
| `c300-apps` (`#![no_std]`) | 9 | 1,618 | **1,412** | 40.35% | 4.70 | 1.34 |
| `c300-kernel` (`#![no_std]`) | 3 | 898 | **681** | 19.46% | 2.27 | 0.65 |
| `c300-hal` (`#![no_std]`) | 5 | 866 | **639** | 18.26% | 2.13 | 0.61 |
| `web` (HTML/CSS/JS) | 3 | 473 | **423** | 12.09% | 1.41 | 0.40 |
| `c300-sim` (`std` CLI) | 1 | 162 | **139** | 3.97% | 0.46 | 0.13 |
| `c300-ui` (`#![no_std]`) | 1 | 148 | **112** | 3.20% | 0.37 | 0.11 |
| `c300-wasm` (`no_std` on `wasm32`) | 1 | 136 | **93** | 2.66% | 0.31 | 0.09 |
| **Total (Primary Scope)** | **23** | **4,301** | **3,499** | **100.00%** | **11.66** | **3.32** |

---

## 3. COCOMO II.2000 Post-Architecture Model

### 3.1 Governing Equations (Boehm et al., 2000)

$$B = 0.91 + 0.01 \sum_{j=1}^{5} SF_j$$

$$E = 2.94 \cdot (\text{KSLOC})^B \cdot \prod_{i=1}^{17} EM_i \quad [\text{Person-Months}]$$

$$T_{\text{dev}} = 3.67 \cdot E^{0.28 + 0.2 \cdot (B - 0.91)} \quad [\text{Calendar Months}]$$

### 3.2 Five Scale Factors ($SF_j$)

| Scale Factor | Rating | Value | Rationale for `c300` |
|---|---|---:|---|
| **PREC** (Precedentedness) | High | 2.48 | Well-defined Motorola C300 manual specification (`#354781`) |
| **FLEX** (Development Flexibility) | High | 2.03 | Clean Rust workspace architecture without legacy binary constraints |
| **RESL** (Architecture / Risk Resolution) | Very High | 1.41 | Strict `#![no_std]` HAL/Kernel/UI/Apps separation + zero external dependencies |
| **TEAM** (Team Cohesion) | Very High | 1.10 | Single-author + AI-assisted workflow with zero coordination friction |
| **PMAT** (Process Maturity) | Nominal | 4.68 | Automated `rustfmt`, `clippy`, unit tests, ARM7TDMI CI, and Pages CD |
| **Total $\sum SF_j$ / Exponent $B$** | — | **11.70** | **$B = 0.91 + 0.1170 = 1.0270$** *(Nominal: $\sum SF = 18.97, B = 1.0997$)* |

### 3.3 Seventeen Effort Multipliers ($EM_i$)

| Driver | Rating | Value | Rationale |
|---|---|---:|---|
| **RELY** | Nominal | 1.00 | Standard embedded handset reliability |
| **DATA** | Low | 0.90 | Fixed 100-contact / 20-SMS NV store (small data footprint) |
| **CPLX** | Nominal | 1.00 | 98×64 UI, iTAP, i-Melody, GSM state machine |
| **RUSE** | Nominal | 1.00 | Reusable HAL/UI traits across CLI, WASM, and ARM7TDMI |
| **DOCU** | Nominal | 1.00 | `missing_docs` enforced + `cargo doc` published |
| **TIME** | Nominal | 1.00 | 1 Hz cooperative tick loop |
| **STOR** | High | 1.05 | Strict 128 KB RAM / 784-byte LCD framebuffer budget (`#![no_std]`) |
| **PVOL** | Low | 0.87 | Stable Rust 2024 & `core` interfaces |
| **ACAP** | High | 0.85 | Strong systems & embedded architecture capability |
| **PCAP** | High | 0.88 | High Rust `#![no_std]` & WASM implementation proficiency |
| **PCON** | High | 0.90 | Continuous single-session delivery |
| **APEX** | High | 0.88 | Feature-phone UI & embedded OS domain familiarity |
| **PLEX** | High | 0.91 | Native Rust, WASM, and ARMv4T/Thumbv4T experience |
| **LTEX** | High | 0.91 | Rust 2024 + SVG/Canvas/WASM toolchain fluency |
| **TOOL** | High | 0.90 | `cargo`, `clippy`, `rustfmt`, `gh`, GitHub Actions |
| **SITE** | Very High | 0.86 | Colocated single-workstation + cloud CI |
| **SCED** | Nominal | 1.00 | Normal schedule |
| **Product $\text{EAF}$** | — | **0.312177** | Combined Effort Adjustment Factor |

---

## 4. Total Project Progress & Milestone Delivery

| Milestone | Scope / Deliverable | Verification | Progress |
|---|---|---|---:|
| **M1 — `#![no_std]` HAL** | `c300-hal`: 98×64 FB, 5×7 font, keypad, GSM 900/1800, i-Melody, RTC, 600 mAh battery | 3 unit tests passing | **100%** |
| **M2 — `#![no_std]` Kernel** | `c300-kernel`: Power/keylock states, zero-heap NV store (100 contacts), Multi-tap + iTAP | 3 unit tests passing | **100%** |
| **M3 — UI & 8 Built-in Apps** | `c300-ui` + `c300-apps`: Phonebook, Calls, Messages, Ring Styles, Games, Tools, WAP, Settings | 2 unit tests passing | **100%** |
| **M4 — Host Terminal Simulator** | `c300-sim`: Unicode half-block LCD renderer (`--demo` + interactive mode) | 1 unit test + `--demo` exit 0 | **100%** |
| **M5 — WASM & GitHub Pages** | `c300-wasm` + `web/` figure-8 Motorola C300 handset, 3× LCD, contrast, `gh-pages` branch | 1 unit test + live headless Chromium verified | **100%** |
| **M6 — ARM7TDMI CI & Docs** | `armv4t-none-eabi` + `thumbv4t-none-eabi` bare-metal CI + `COCOMO-2000-REPORT.md` | `CI` & `Pages` workflows green | **100%** |
| **Overall Project Completion** | **6 / 6 Milestones · 3.499 KSLOC · 10 / 10 Tests Passing** | **All checks green** | **100%** |
