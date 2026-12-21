# COCOMO II.2000 & AI Tools Cost Report — `cyberia-org.github.io` & 17-Repo Portfolio

- **Portal Repository:** https://github.com/cyberia-org/cyberia-org.github.io
- **Web Report (`gh-pages`):** https://cyberia-org.github.io/cocomo.html
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **AI Tools & Hardware Basis:** Pro LLM Tooling `$353` (`30,000 INR`) + 2-Laptop 3-Year Straight-Line Depreciation (`$941` / `80,000 INR` CapEx → `$26.14/mo` / `2,222 INR/mo`)

---

## 1. Standalone SLOC Breakdown (`cyberia-org.github.io`)

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 6 | 423 | 16 | 2 | **405** |
| Rust (`crates/*`) | 4 | 373 | 25 | 4 | **344** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 72 | 14 | 0 | **58** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **13** | — | — | — | **809** |
| **All Tracked Text Total** | **20** | — | — | — | **888** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. `cyberia-org.github.io` Standalone — Code & Configs ($K = 0.809$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.809 | 1.92 | 292.0 | 3.20 | 0.60 | **$21,627** | **18,38,258** |
| Basic COCOMO 81 — Semi-Detached | 0.809 | 2.37 | 359.6 | 3.38 | 0.70 | **$26,635** | **22,63,982** |
| COCOMO II.2000 — Nominal | 0.809 | 2.33 | 354.0 | 4.80 | 0.48 | **$26,215** | **22,28,269** |
| COCOMO II.2000 — Classical Calibrated | 0.809 | 1.10 | 166.9 | 3.78 | 0.29 | **$12,359** | **10,50,499** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.809 | 0.49 | 74.9 | 2.99 | 0.16 | **$5,548** | **4,71,550** |

### B. Combined 17-Repo `cyberia-org` Portfolio — Code & Configs ($K = 12.126$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 12.126 | 32.97 | 5,011.4 | 9.44 | 3.49 | **$371,146** | **3,15,47,430** |
| Basic COCOMO 81 — Semi-Detached | 12.126 | 49.08 | 7,459.8 | 9.77 | 5.02 | **$552,478** | **4,69,60,665** |
| COCOMO II.2000 — Nominal | 12.126 | 45.72 | 6,949.5 | 12.37 | 3.70 | **$514,685** | **4,37,48,266** |
| COCOMO II.2000 — Classical Calibrated | 12.126 | 17.64 | 2,680.8 | 8.76 | 2.01 | **$198,539** | **1,68,75,796** |
| COCOMO II.2000 — AI-Tools Calibrated | 12.126 | 6.67 | 1,013.6 | 6.37 | 1.05 | **$75,064** | **63,80,466** |

### C. Combined 17-Repo `cyberia-org` Portfolio — All Tracked Text ($K = 13.548$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 13.548 | 37.04 | 5,630.2 | 9.86 | 3.76 | **$416,976** | **3,54,42,920** |
| Basic COCOMO 81 — Semi-Detached | 13.548 | 55.57 | 8,446.3 | 10.20 | 5.45 | **$625,535** | **5,31,70,504** |
| COCOMO II.2000 — Nominal | 13.548 | 51.65 | 7,850.8 | 12.86 | 4.02 | **$581,435** | **4,94,21,939** |
| COCOMO II.2000 — Classical Calibrated | 13.548 | 19.76 | 3,003.6 | 9.07 | 2.18 | **$222,452** | **1,89,08,397** |
| COCOMO II.2000 — AI-Tools Calibrated | 13.548 | 7.42 | 1,127.7 | 6.57 | 1.13 | **$83,516** | **70,98,877** |

---

## 3. AI Tools (Pro LLM) & Hardware Depreciation Direct Cost Analysis (USD & INR)

### A. `cyberia-org.github.io` Standalone (6.7% Pro-Rata Portfolio Share)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (6.7% pro-rata HW) | $24 / 2,001 | $2 / 148 | **$25** | **2,150** | **489x** | **219x** | 99.54% |
| COCOMO II.2000 AI-Tools (2.99 mo, full 2 laptops) | $24 / 2,001 | $78 / 6,640 | **$102** | **8,642** | **122x** | **55x** | 98.17% |
| COCOMO II.2000 Classical (3.78 mo, full 2 laptops) | $24 / 2,001 | $99 / 8,390 | **$122** | **10,391** | **101x** | **45x** | 97.80% |
| Full 100% CapEx Upper Bound (6.7% of $941 / 80,000 INR) | $24 / 2,001 | $63 / 5,337 | **$86** | **7,339** | **143x** | **64x** | 98.44% |

### B. Combined 17-Repo `cyberia-org` Portfolio (100% Pro LLM & 2-Laptop CapEx)

| Cost Scenario | LLM Total (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (100.0% pro-rata HW) | $353 / 30,000 | $26 / 2,222 | **$379** | **32,222** | **524x** | **198x** | 99.49% |
| COCOMO II.2000 AI-Tools (6.37 mo, full 2 laptops) | $353 / 30,000 | $166 / 14,151 | **$519** | **44,151** | **382x** | **145x** | 99.31% |
| COCOMO II.2000 Classical (8.76 mo, full 2 laptops) | $353 / 30,000 | $229 / 19,466 | **$582** | **49,466** | **341x** | **129x** | 99.22% |
| Full 100% CapEx Upper Bound (100.0% of $941 / 80,000 INR) | $353 / 30,000 | $941 / 80,000 | **$1,294** | **1,10,000** | **153x** | **58x** | 98.28% |

---

## 4. All 17 `cyberia-org` Projects Breakdown (Code & Configs)

| Repository | Code SLOC | All SLOC | Nominal (USD / INR) | Classical (USD / INR) | AI-Tools (USD / INR) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `cyberia-org.github.io` | 809 | 888 | $26,215 (`22,28,269 INR`) | $12,359 (`10,50,499 INR`) | **$5,548** (`4,71,550 INR`) |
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
| `savoolii` | 1,119 | 1,155 | $37,452 (`31,83,428 INR`) | $17,237 (`14,65,155 INR`) | **$7,580** (`6,44,293 INR`) |
| **Combined 17-Repo Total** | **12,126** | **13,548** | **$514,685** (`4,37,48,266 INR`) | **$198,539** (`1,68,75,796 INR`) | **$75,064** (`63,80,466 INR`) |
