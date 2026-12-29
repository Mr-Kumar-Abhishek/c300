# Motorola C300 Rust OS (`c300`) — COCOMO II.2000 & COCOMO 81 Engineering Report

- **Repository:** `https://github.com/Mr-Kumar-Abhishek/c300`
- **Live Site:** `https://mr-kumar-abhishek.github.io/c300/`
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated) & Basic COCOMO 81
- **Cost Rate:** `$11,257.20 / PM` (`152 hrs / PM`, USD only)
- **Measured Primary SLOC:** `3,787` (`3.7870 KSLOC` across 23 Rust & Web files)

## COCOMO II.2000 & COCOMO 81 Estimates (USD)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 3.787 | 9.71 | 1,476.6 | 5.93 | 1.64 | **$109,358** |
| Basic COCOMO 81 — Semi-Detached | 3.787 | 13.33 | 2,026.1 | 6.19 | 2.15 | **$150,052** |
| COCOMO II.2000 — Nominal | 3.787 | 12.71 | 1,932.6 | 8.24 | 1.54 | **$143,129** |
| COCOMO II.2000 — Classical Calibrated | 3.787 | 5.35 | 812.6 | 6.10 | 0.88 | **$60,184** |

## Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
