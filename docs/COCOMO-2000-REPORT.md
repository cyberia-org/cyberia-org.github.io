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

### B. Combined 16-Repo `cyberia-org` Portfolio — Code & Configs ($K = 10.958$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 10.958 | 29.64 | 4,505.8 | 9.06 | 3.27 | **$333,703** | **2,83,64,714** |
| Basic COCOMO 81 — Semi-Detached | 10.958 | 43.81 | 6,659.8 | 9.39 | 4.67 | **$493,231** | **4,19,24,666** |
| COCOMO II.2000 — Nominal | 10.958 | 40.90 | 6,217.0 | 11.94 | 3.42 | **$460,437** | **3,91,37,145** |
| COCOMO II.2000 — Classical Calibrated | 10.958 | 15.90 | 2,416.3 | 8.49 | 1.87 | **$178,951** | **1,52,10,796** |
| COCOMO II.2000 — AI-Tools Calibrated | 10.958 | 6.05 | 919.4 | 6.19 | 0.98 | **$68,094** | **57,88,003** |

### C. Combined 16-Repo `cyberia-org` Portfolio — All Tracked Text ($K = 12.344$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 12.344 | 33.59 | 5,106.0 | 9.50 | 3.53 | **$378,155** | **3,21,43,211** |
| Basic COCOMO 81 — Semi-Detached | 12.344 | 50.07 | 7,610.2 | 9.84 | 5.09 | **$563,615** | **4,79,07,244** |
| COCOMO II.2000 — Nominal | 12.344 | 46.63 | 7,087.0 | 12.45 | 3.74 | **$524,870** | **4,46,13,953** |
| COCOMO II.2000 — Classical Calibrated | 12.344 | 17.96 | 2,730.2 | 8.81 | 2.04 | **$202,200** | **1,71,87,025** |
| COCOMO II.2000 — AI-Tools Calibrated | 12.344 | 6.78 | 1,031.1 | 6.40 | 1.06 | **$76,362** | **64,90,800** |

---

## 3. AI Tools (Pro LLM) & Hardware Depreciation Direct Cost Analysis (USD & INR)

### A. `cyberia-org.github.io` Standalone (7.0% Pro-Rata Portfolio Share)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (7.0% pro-rata HW) | $25 / 2,111 | $2 / 156 | **$27** | **2,267** | **441x** | **199x** | 99.50% |
| COCOMO II.2000 AI-Tools (2.95 mo, full 2 laptops) | $25 / 2,111 | $77 / 6,552 | **$102** | **8,663** | **115x** | **52x** | 98.08% |
| COCOMO II.2000 Classical (3.72 mo, full 2 laptops) | $25 / 2,111 | $97 / 8,265 | **$122** | **10,376** | **96x** | **43x** | 97.70% |
| Full 100% CapEx Upper Bound (7.0% of $941 / 80,000 INR) | $25 / 2,111 | $66 / 5,629 | **$91** | **7,740** | **129x** | **58x** | 98.28% |

### B. Combined 16-Repo `cyberia-org` Portfolio (100% Pro LLM & 2-Laptop CapEx)

| Cost Scenario | LLM Total (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (100.0% pro-rata HW) | $353 / 30,000 | $26 / 2,222 | **$379** | **32,222** | **472x** | **180x** | 99.44% |
| COCOMO II.2000 AI-Tools (6.19 mo, full 2 laptops) | $353 / 30,000 | $162 / 13,756 | **$515** | **43,756** | **348x** | **132x** | 99.24% |
| COCOMO II.2000 Classical (8.49 mo, full 2 laptops) | $353 / 30,000 | $222 / 18,862 | **$575** | **48,862** | **311x** | **118x** | 99.16% |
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
| `rs-pharamaceuticals` | 400 | 451 | $12,083 (`10,27,027 INR`) | $6,001 (`5,10,125 INR`) | **$2,817** (`2,39,443 INR`) |
| `rx-pharmacy` | 413 | 464 | $12,515 (`10,63,792 INR`) | $6,202 (`5,27,135 INR`) | **$2,905** (`2,46,926 INR`) |
| **Combined 16-Repo Total** | **10,958** | **12,344** | **$460,437** (`3,91,37,145 INR`) | **$178,951** (`1,52,10,796 INR`) | **$68,094** (`57,88,003 INR`) |
