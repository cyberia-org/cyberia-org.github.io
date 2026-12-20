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
| Web Frontend (`web/`) | 6 | 420 | 16 | 2 | **402** |
| Rust (`crates/*`) | 4 | 362 | 25 | 4 | **333** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 72 | 14 | 0 | **58** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **13** | — | — | — | **795** |
| **All Tracked Text Total** | **20** | — | — | — | **874** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. `cyberia-org.github.io` Standalone — Code & Configs ($K = 0.795$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.795 | 1.89 | 286.7 | 3.18 | 0.59 | **$21,234** | **18,04,870** |
| Basic COCOMO 81 — Semi-Detached | 0.795 | 2.32 | 352.7 | 3.36 | 0.69 | **$26,119** | **22,20,147** |
| COCOMO II.2000 — Nominal | 0.795 | 2.28 | 347.2 | 4.77 | 0.48 | **$25,716** | **21,85,900** |
| COCOMO II.2000 — Classical Calibrated | 0.795 | 1.08 | 163.9 | 3.75 | 0.29 | **$12,140** | **10,31,858** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.795 | 0.48 | 73.7 | 2.97 | 0.16 | **$5,455** | **4,63,695** |

### B. Combined 16-Repo `cyberia-org` Portfolio — Code & Configs ($K = 10.993$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 10.993 | 29.74 | 4,520.9 | 9.07 | 3.28 | **$334,822** | **2,84,59,849** |
| Basic COCOMO 81 — Semi-Detached | 10.993 | 43.97 | 6,683.7 | 9.40 | 4.68 | **$494,996** | **4,20,74,672** |
| COCOMO II.2000 — Nominal | 10.993 | 41.05 | 6,238.9 | 11.96 | 3.43 | **$462,055** | **3,92,74,635** |
| COCOMO II.2000 — Classical Calibrated | 10.993 | 15.95 | 2,424.2 | 8.50 | 1.88 | **$179,537** | **1,52,60,625** |
| COCOMO II.2000 — AI-Tools Calibrated | 10.993 | 6.07 | 922.3 | 6.20 | 0.98 | **$68,303** | **58,05,791** |

### C. Combined 16-Repo `cyberia-org` Portfolio — All Tracked Text ($K = 12.379$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 12.379 | 33.69 | 5,121.2 | 9.51 | 3.54 | **$379,281** | **3,22,38,913** |
| Basic COCOMO 81 — Semi-Detached | 12.379 | 50.23 | 7,634.4 | 9.85 | 5.10 | **$565,405** | **4,80,59,405** |
| COCOMO II.2000 — Nominal | 12.379 | 46.77 | 7,109.1 | 12.46 | 3.75 | **$526,507** | **4,47,53,082** |
| COCOMO II.2000 — Classical Calibrated | 12.379 | 18.01 | 2,738.1 | 8.82 | 2.04 | **$202,788** | **1,72,37,006** |
| COCOMO II.2000 — AI-Tools Calibrated | 12.379 | 6.80 | 1,033.9 | 6.40 | 1.06 | **$76,571** | **65,08,507** |

---

## 3. AI Tools (Pro LLM) & Hardware Depreciation Direct Cost Analysis (USD & INR)

### A. `cyberia-org.github.io` Standalone (7.2% Pro-Rata Portfolio Share)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (7.2% pro-rata HW) | $26 / 2,170 | $2 / 161 | **$27** | **2,330** | **443x** | **199x** | 99.50% |
| COCOMO II.2000 AI-Tools (2.97 mo, full 2 laptops) | $26 / 2,170 | $78 / 6,608 | **$103** | **8,778** | **118x** | **53x** | 98.11% |
| COCOMO II.2000 Classical (3.75 mo, full 2 laptops) | $26 / 2,170 | $98 / 8,344 | **$124** | **10,514** | **98x** | **44x** | 97.73% |
| Full 100% CapEx Upper Bound (7.2% of $941 / 80,000 INR) | $26 / 2,170 | $68 / 5,785 | **$94** | **7,955** | **130x** | **58x** | 98.28% |

### B. Combined 16-Repo `cyberia-org` Portfolio (100% Pro LLM & 2-Laptop CapEx)

| Cost Scenario | LLM Total (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (100.0% pro-rata HW) | $353 / 30,000 | $26 / 2,222 | **$379** | **32,222** | **474x** | **180x** | 99.44% |
| COCOMO II.2000 AI-Tools (6.20 mo, full 2 laptops) | $353 / 30,000 | $162 / 13,768 | **$515** | **43,768** | **349x** | **133x** | 99.25% |
| COCOMO II.2000 Classical (8.50 mo, full 2 laptops) | $353 / 30,000 | $222 / 18,881 | **$575** | **48,881** | **312x** | **119x** | 99.16% |
| Full 100% CapEx Upper Bound (100.0% of $941 / 80,000 INR) | $353 / 30,000 | $941 / 80,000 | **$1,294** | **1,10,000** | **139x** | **53x** | 98.11% |

---

## 4. All 16 `cyberia-org` Projects Breakdown (Code & Configs)

| Repository | Code SLOC | All SLOC | Nominal (USD / INR) | Classical (USD / INR) | AI-Tools (USD / INR) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `cyberia-org.github.io` | 795 | 874 | $25,716 (`21,85,900 INR`) | $12,140 (`10,31,858 INR`) | **$5,455** (`4,63,695 INR`) |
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
| **Combined 16-Repo Total** | **10,993** | **12,379** | **$462,055** (`3,92,74,635 INR`) | **$179,537** (`1,52,60,625 INR`) | **$68,303** (`58,05,791 INR`) |
