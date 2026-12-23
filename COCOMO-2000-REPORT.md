# Motorola C300 Rust OS (`c300`) — COCOMO II.2000 Cost, Effort & Progress Report

> **Project:** `c300` (`v0.1.0` — `#![no_std]` Motorola C300 OS, Terminal Simulator & WASM Emulator)  
> **Repository:** [`Mr-Kumar-Abhishek/c300`](https://github.com/Mr-Kumar-Abhishek/c300)  
> **Measured Snapshot:** `main` @ `d35cdfc` (2026-12-18)  
> **Models Applied:** COCOMO II.2000 Post-Architecture (5 Scale Factors + 17 Effort Multipliers) & Basic COCOMO-81 (Organic, Semi-Detached, Embedded)  
> **Interactive Dashboard:** [`cocomo.html`](https://mr-kumar-abhishek.github.io/c300/cocomo.html) (GitHub Pages)  
> **Hardware Reference:** [Motorola C300 User Manual (ManualsLib #354781)](https://www.manualslib.com/manual/354781/Motorola-C300.html)  

---

## 1. Executive Summary

This report presents a reproducible **COCOMO II.2000 Post-Architecture** and **Basic COCOMO-81** cost, effort, schedule, and total progress analysis of the **`c300`** codebase — a zero-dependency `#![no_std]` Rust operating system, terminal simulator, and WebAssembly emulator modeled after the **Motorola C300** (ARM7TDMI / 98×64 monochrome LCD / 128 KB RAM / 100-entry phonebook / iTAP predictive text).

At the measured baseline (`main @ d35cdfc`), the primary executable codebase comprises **3,787 Source Lines of Code (3.787 KSLOC)** across **23 source files** (20 Rust `.rs` files and 3 Web frontend `.html`/`.css`/`.js` files), excluding blank lines, comment-only lines, `Cargo.lock`, `LICENSE`, Markdown documentation, and self-referential COCOMO report files. Including TOML manifests and GitHub Actions YAML workflows (`205` SLOC), the full engineering scope is **3,992 SLOC (3.992 KSLOC)**.

| Model (Primary Scope: **3.787 KSLOC**) | Effort ($E$, PM) | Schedule ($T_{\text{dev}}$, Months) | Avg. Staff ($P$, FTE) | Productivity (SLOC/PM) | Est. Cost @ `$56,286/yr` (`scc`) | Est. Cost @ `$120k/yr` (Loaded) | Est. Cost @ `$180k/yr` (Senior Rust) |
|---|---:|---:|---:|---:|---:|---:|---:|
| **Basic COCOMO-81 — Organic** | 9.71 | 5.93 | 1.64 | 389.8 | $45,566 | $97,145 | $145,718 |
| **Basic COCOMO-81 — Semi-Detached** | 13.33 | 6.19 | 2.15 | 284.1 | $62,522 | $133,294 | $199,942 |
| **Basic COCOMO-81 — Embedded** | 17.79 | 6.28 | 2.83 | 212.8 | $83,460 | $177,933 | $266,900 |
| **COCOMO II.2000 — Nominal** ($B = 1.0997$, `EAF = 1.000000`) | 12.71 | 8.24 | 1.54 | 297.8 | $59,637 | $127,145 | $190,717 |
| **COCOMO II.2000 — Calibrated** ($B = 1.0270$, `EAF = 0.312177`) | **3.60** | **5.41** | **0.67** | **1,051.1** | **$16,900** | **$36,029** | **$54,044** |
| **COCOMO II.2000 — Calibrated (Full Eng. `3.992 KSLOC`)** | 3.80 | 5.50 | 0.69 | 1,049.6 | $17,840 | $38,034 | $57,051 |

**Key Takeaways:**
- Under **COCOMO II.2000 Post-Architecture (Nominal)**, `c300` represents **12.71 Person-Months** over **8.24 calendar months** with **1.54 FTE** (`$59.6k`–`$190.7k`).
- Under **COCOMO II.2000 Post-Architecture (Calibrated)** for a tight, high-cohesion `#![no_std]` Rust + WASM team with zero external crate dependencies (`RESL = Very High`, `TEAM = Very High`, `TOOL = High`, `SITE = Very High`), estimated classical effort is **3.60 Person-Months** over **5.41 months** (`$16.9k`–`$54.0k`).
- All 6 workspace crates (`c300-hal`, `c300-kernel`, `c300-ui`, `c300-apps`, `c300-sim`, `c300-wasm`), 25 TDD unit tests, ARM7TDMI (`armv4t-none-eabi` / `thumbv4t-none-eabi`) CI builds, and the live GitHub Pages WASM emulator are **100% delivered and verified**.

---

## 2. Measurement Methodology & Codebase Inventory

### 2.1 Language Breakdown (`main` @ `d35cdfc`)

| Language | Files | Total Lines | Blank Lines | Comment Lines | Executable SLOC | Share of Primary SLOC |
|---|---:|---:|---:|---:|---:|---:|
| **Rust** (`.rs`) | 20 | 4,220 | 345 | 512 | **3,363** | 88.80% |
| **CSS** (`.css`) | 1 | 218 | 28 | 2 | **188** | 4.96% |
| **HTML** (`.html`) | 1 | 137 | 5 | 3 | **129** | 3.41% |
| **JavaScript** (`.js`) | 1 | 119 | 12 | 0 | **107** | 2.83% |
| **Primary Codebase Subtotal** | **23** | **4,694** | **390** | **517** | **3,787** | **100.00%** |
| TOML (`Cargo.toml` manifests) | 7 | 128 | 16 | 0 | 112 | *(Full Eng. only)* |
| YAML (GitHub Actions CI/Pages) | 2 | 100 | 7 | 0 | 93 | *(Full Eng. only)* |
| **Full Engineering Subtotal** | **32** | **4,922** | **413** | **517** | **3,992** | — |

### 2.2 Per-Component SLOC & Proportional Effort Allocation

| Component | Files | Total Lines | Executable SLOC | Share | COCOMO II Nom. (PM) | COCOMO II Cal. (PM) |
|---|---:|---:|---:|---:|---:|---:|
| `c300-apps` (`#![no_std]`) | 9 | 1,862 | **1,588** | 41.93% | 5.33 | 1.51 |
| `c300-hal` (`#![no_std]`) | 5 | 970 | **717** | 18.93% | 2.41 | 0.68 |
| `c300-kernel` (`#![no_std]`) | 3 | 942 | **714** | 18.85% | 2.40 | 0.68 |
| `web` (HTML/CSS/JS) | 3 | 474 | **424** | 11.20% | 1.42 | 0.40 |
| `c300-sim` (`std` CLI) | 1 | 162 | **139** | 3.67% | 0.47 | 0.13 |
| `c300-ui` (`#![no_std]`) | 1 | 148 | **112** | 2.96% | 0.38 | 0.11 |
| `c300-wasm` (`no_std` on `wasm32`) | 1 | 136 | **93** | 2.46% | 0.31 | 0.09 |
| **Total (Primary Scope)** | **23** | **4,694** | **3,787** | **100.00%** | **12.71** | **3.60** |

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
| **M1 — `#![no_std]` HAL** | `c300-hal`: 98×64 FB, 5×7 font, keypad, GSM 900/1800, i-Melody, RTC, 600 mAh battery | 8 unit tests passing | **100%** |
| **M2 — `#![no_std]` Kernel** | `c300-kernel`: Power/keylock states, zero-heap NV store (100 contacts), Multi-tap + iTAP | 5 unit tests passing | **100%** |
| **M3 — UI & 8 Built-in Apps** | `c300-ui` + `c300-apps`: Phonebook, Calls, Messages, Ring Styles, Games, Tools, WAP, Settings | 10 unit tests passing | **100%** |
| **M4 — Host Terminal Simulator** | `c300-sim`: Unicode half-block LCD renderer (`--demo` + interactive mode) | 1 unit test + `--demo` exit 0 | **100%** |
| **M5 — WASM & GitHub Pages** | `c300-wasm` + `web/` figure-8 Motorola C300 handset, 3× LCD, contrast, `gh-pages` branch | 1 unit test + live headless Chromium verified | **100%** |
| **M6 — ARM7TDMI CI & Docs** | `armv4t-none-eabi` + `thumbv4t-none-eabi` bare-metal CI + `COCOMO-2000-REPORT.md` | `CI` & `Pages` workflows green | **100%** |
| **Overall Project Completion** | **6 / 6 Milestones · 3.787 KSLOC · 25 / 25 TDD Tests Passing** | **All checks green** | **100%** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **7** attributed AI session(s) and enriched via `gh` for `Mr-Kumar-Abhishek/c300`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`Mr-Kumar-Abhishek/c300`](https://github.com/Mr-Kumar-Abhishek/c300) (Public, `1,963 KB` on GitHub) |
| **Primary Language (`gh`)** | `Rust` |
| **Attributed AI Sessions** | **7** |
| **Deduplicated Brain Data** | **2.34 MB** (`2,393.3 KB`) |
| **Raw Brain On-Disk Footprint** | 5.33 MB (`5,462.1 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **174,672** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.46 KB/SLOC` (`33.6 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `1.22x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$33,194** (`28,21,466 INR`, `2.95 PM`) |
| **Brain-Weighted Pro LLM Allocation (2.75% share)** | **$10** (`824 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 1,205.4 KB | 1.18 MB | 50.4% |
| Steps, Tasks & Messages | 727.7 KB | 0.71 MB | 30.4% |
| Scratch Scripts (`scratch/`) | 459.6 KB | 0.45 MB | 19.2% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 0.6 KB | 0.00 MB | 0.0% |

<!-- END_BRAIN_DATA_ADDENDUM -->
