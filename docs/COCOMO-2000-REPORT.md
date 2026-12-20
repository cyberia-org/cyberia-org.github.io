# COCOMO II.2000 & AI Tools Cost Report — `cyberia-org.github.io` & 16-Repo Portfolio

- **Portal Repository:** https://github.com/cyberia-org/cyberia-org.github.io
- **Web Report (`gh-pages`):** https://cyberia-org.github.io/cocomo.html
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **AI Tools & Hardware Basis:** Pro LLM Tooling `$353` (`30,000 INR`) + 2-Laptop 3-Year Straight-Line Depreciation (`$941` / `80,000 INR` CapEx → `$26.14/mo` / `2,222 INR/mo`)

---

## 1. Standalone SLOC Breakdown (`cyberia-org.github.io`)

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 6 | 416 | 16 | 2 | **398** |
| Rust (`crates/*`) | 4 | 342 | 25 | 4 | **313** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 72 | 14 | 0 | **58** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **13** | — | — | — | **771** |
| **All Tracked Text Total** | **20** | — | — | — | **850** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. `cyberia-org.github.io` Standalone — Code & Configs ($K = 0.771$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.771 | 1.83 | 277.6 | 3.14 | 0.58 | **$20,561** | **17,47,703** |
| Basic COCOMO 81 — Semi-Detached | 0.771 | 2.24 | 340.8 | 3.32 | 0.68 | **$25,238** | **21,45,218** |
| COCOMO II.2000 — Nominal | 0.771 | 2.21 | 335.7 | 4.72 | 0.47 | **$24,864** | **21,13,442** |
| COCOMO II.2000 — Classical Calibrated | 0.771 | 1.05 | 158.8 | 3.72 | 0.28 | **$11,764** | **9,99,923** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.771 | 0.47 | 71.5 | 2.95 | 0.16 | **$5,297** | **4,50,218** |

### B. Combined 16-Repo `cyberia-org` Portfolio — Code & Configs ($K = 10.969$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 10.969 | 29.67 | 4,510.6 | 9.07 | 3.27 | **$334,054** | **2,83,94,612** |
| Basic COCOMO 81 — Semi-Detached | 10.969 | 43.86 | 6,667.3 | 9.39 | 4.67 | **$493,786** | **4,19,71,805** |
| COCOMO II.2000 — Nominal | 10.969 | 40.95 | 6,223.9 | 11.95 | 3.43 | **$460,945** | **3,91,80,352** |
| COCOMO II.2000 — Classical Calibrated | 10.969 | 15.91 | 2,418.8 | 8.49 | 1.87 | **$179,135** | **1,52,26,456** |
| COCOMO II.2000 — AI-Tools Calibrated | 10.969 | 6.05 | 920.3 | 6.19 | 0.98 | **$68,160** | **57,93,594** |

### C. Combined 16-Repo `cyberia-org` Portfolio — All Tracked Text ($K = 12.355$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 12.355 | 33.62 | 5,110.8 | 9.51 | 3.54 | **$378,509** | **3,21,73,287** |
| Basic COCOMO 81 — Semi-Detached | 12.355 | 50.12 | 7,617.8 | 9.84 | 5.09 | **$564,177** | **4,79,55,060** |
| COCOMO II.2000 — Nominal | 12.355 | 46.67 | 7,094.0 | 12.45 | 3.75 | **$525,384** | **4,46,57,675** |
| COCOMO II.2000 — Classical Calibrated | 12.355 | 17.98 | 2,732.7 | 8.81 | 2.04 | **$202,385** | **1,72,02,733** |
| COCOMO II.2000 — AI-Tools Calibrated | 12.355 | 6.79 | 1,032.0 | 6.40 | 1.06 | **$76,428** | **64,96,365** |

---

## 3. AI Tools (Pro LLM) & Hardware Depreciation Direct Cost Analysis (USD & INR)

### A. `cyberia-org.github.io` Standalone (7.0% Pro-Rata Portfolio Share)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (7.0% pro-rata HW) | $25 / 2,109 | $2 / 156 | **$27** | **2,265** | **441x** | **199x** | 99.50% |
| COCOMO II.2000 AI-Tools (2.95 mo, full 2 laptops) | $25 / 2,109 | $77 / 6,552 | **$102** | **8,660** | **115x** | **52x** | 98.08% |
| COCOMO II.2000 Classical (3.72 mo, full 2 laptops) | $25 / 2,109 | $97 / 8,265 | **$122** | **10,374** | **96x** | **43x** | 97.70% |
| Full 100% CapEx Upper Bound (7.0% of $941 / 80,000 INR) | $25 / 2,109 | $66 / 5,623 | **$91** | **7,732** | **129x** | **58x** | 98.28% |

### B. Combined 16-Repo `cyberia-org` Portfolio (100% Pro LLM & 2-Laptop CapEx)

| Cost Scenario | LLM Total (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (100.0% pro-rata HW) | $353 / 30,000 | $26 / 2,222 | **$379** | **32,222** | **473x** | **180x** | 99.44% |
| COCOMO II.2000 AI-Tools (6.19 mo, full 2 laptops) | $353 / 30,000 | $162 / 13,760 | **$515** | **43,760** | **348x** | **132x** | 99.24% |
| COCOMO II.2000 Classical (8.49 mo, full 2 laptops) | $353 / 30,000 | $222 / 18,868 | **$575** | **48,868** | **312x** | **119x** | 99.16% |
| Full 100% CapEx Upper Bound (100.0% of $941 / 80,000 INR) | $353 / 30,000 | $941 / 80,000 | **$1,294** | **1,10,000** | **138x** | **53x** | 98.10% |

---

## 4. All 16 `cyberia-org` Projects Breakdown (Code & Configs)

| Repository | Code SLOC | All SLOC | Nominal (USD / INR) | Classical (USD / INR) | AI-Tools (USD / INR) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `cyberia-org.github.io` | 771 | 850 | $24,864 (`21,13,442 INR`) | $11,764 (`9,99,923 INR`) | **$5,297** (`4,50,218 INR`) |
| `iq-city-md-4` | 428 | 501 | $13,016 (`11,06,357 INR`) | $6,433 (`5,46,780 INR`) | **$3,006** (`2,55,549 INR`) |
| `iq-city-badminton-court` | 456 | 529 | $13,955 (`11,86,206 INR`) | $6,865 (`5,83,496 INR`) | **$3,195** (`2,71,616 INR`) |
| `iq-city-complex` | 420 | 492 | $12,749 (`10,83,637 INR`) | $6,309 (`5,36,300 INR`) | **$2,952** (`2,50,952 INR`) |
| `md7-iq-city` | 416 | 488 | $12,615 (`10,72,293 INR`) | $6,248 (`5,31,063 INR`) | **$2,925** (`2,48,651 INR`) |
| `iq-city-facility-office` | 427 | 499 | $12,983 (`11,03,515 INR`) | $6,417 (`5,45,469 INR`) | **$3,000** (`2,54,975 INR`) |
| `tinku-ambulance` | 403 | 475 | $12,182 (`10,35,501 INR`) | $6,048 (`5,14,049 INR`) | **$2,837** (`2,41,170 INR`) |
| `health-in-a-cup` | 378 | 452 | $11,354 (`9,65,082 INR`) | $5,663 (`4,81,370 INR`) | **$2,668** (`2,26,758 INR`) |
| `saffron-grill` | 379 | 453 | $11,387 (`9,67,890 INR`) | $5,679 (`4,82,676 INR`) | **$2,675** (`2,27,335 INR`) |
| `11-11-bistro` | 380 | 454 | $11,420 (`9,70,699 INR`) | $5,694 (`4,83,982 INR`) | **$2,681** (`2,27,912 INR`) |
| `friedwala-durgapur` | 369 | 443 | $11,057 (`9,39,843 INR`) | $5,525 (`4,69,619 INR`) | **$2,607** (`2,21,560 INR`) |
| `studio-kshitij` | 1,347 | 1,405 | $45,924 (`39,03,572 INR`) | $20,848 (`17,72,078 INR`) | **$9,061** (`7,70,153 INR`) |
| `jinnytty` | 2,163 | 2,485 | $77,311 (`65,71,406 INR`) | $33,886 (`28,80,298 INR`) | **$14,291** (`12,14,761 INR`) |
| `pillowdear` | 1,808 | 1,903 | $63,477 (`53,95,575 INR`) | $28,195 (`23,96,549 INR`) | **$12,027** (`10,22,294 INR`) |
| `rs-pharamaceuticals` | 411 | 462 | $12,449 (`10,58,129 INR`) | $6,171 (`5,24,517 INR`) | **$2,891** (`2,45,775 INR`) |
| `rx-pharmacy` | 413 | 464 | $12,515 (`10,63,792 INR`) | $6,202 (`5,27,135 INR`) | **$2,905** (`2,46,926 INR`) |
| **Combined 16-Repo Total** | **10,969** | **12,355** | **$460,945** (`3,91,80,352 INR`) | **$179,135** (`1,52,26,456 INR`) | **$68,160** (`57,93,594 INR`) |
