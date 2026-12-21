# COCOMO II.2000 & AI Tools Cost Report — `cyberia-org.github.io` & 20-Repo Portfolio

- **Portal Repository:** https://github.com/cyberia-org/cyberia-org.github.io
- **Web Report (`gh-pages`):** https://cyberia-org.github.io/cocomo.html
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **AI Tools & Hardware Basis:** Pro LLM Tooling `$353` (`30,000 INR`) + 2-Laptop 3-Year Straight-Line Depreciation (`$941` / `80,000 INR` CapEx → `$26.14/mo` / `2,222 INR/mo`)

---

## 1. Standalone SLOC Breakdown (`cyberia-org.github.io`)

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 6 | 432 | 16 | 2 | **414** |
| Rust (`crates/*`) | 4 | 406 | 25 | 4 | **377** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 72 | 14 | 0 | **58** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **13** | — | — | — | **851** |
| **All Tracked Text Total** | **20** | — | — | — | **930** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. `cyberia-org.github.io` Standalone — Code & Configs ($K = 0.851$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.851 | 2.03 | 308.0 | 3.27 | 0.62 | **$22,807** | **19,38,593** |
| Basic COCOMO 81 — Semi-Detached | 0.851 | 2.50 | 380.6 | 3.45 | 0.73 | **$28,189** | **23,96,027** |
| COCOMO II.2000 — Nominal | 0.851 | 2.46 | 374.2 | 4.89 | 0.50 | **$27,715** | **23,55,810** |
| COCOMO II.2000 — Classical Calibrated | 0.851 | 1.16 | 175.8 | 3.84 | 0.30 | **$13,017** | **11,06,469** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.851 | 0.52 | 78.6 | 3.03 | 0.17 | **$5,824** | **4,95,082** |

### B. Combined 20-Repo `cyberia-org` Portfolio — Code & Configs ($K = 15.150$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 15.150 | 41.65 | 6,331.2 | 10.31 | 4.04 | **$468,894** | **3,98,56,010** |
| Basic COCOMO 81 — Semi-Detached | 15.150 | 62.98 | 9,572.5 | 10.66 | 5.91 | **$708,947** | **6,02,60,497** |
| COCOMO II.2000 — Nominal | 15.150 | 58.40 | 8,877.5 | 13.37 | 4.37 | **$657,472** | **5,58,85,149** |
| COCOMO II.2000 — Classical Calibrated | 15.150 | 22.16 | 3,368.4 | 9.39 | 2.36 | **$249,469** | **2,12,04,827** |
| COCOMO II.2000 — AI-Tools Calibrated | 15.150 | 8.26 | 1,255.7 | 6.78 | 1.22 | **$92,998** | **79,04,827** |

### C. Combined 20-Repo `cyberia-org` Portfolio — All Tracked Text ($K = 16.683$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 16.683 | 46.09 | 7,005.6 | 10.72 | 4.30 | **$518,835** | **4,41,00,997** |
| Basic COCOMO 81 — Semi-Detached | 16.683 | 70.16 | 10,663.8 | 11.07 | 6.34 | **$789,766** | **6,71,30,149** |
| COCOMO II.2000 — Nominal | 16.683 | 64.94 | 9,870.2 | 13.83 | 4.69 | **$730,992** | **6,21,34,316** |
| COCOMO II.2000 — Classical Calibrated | 16.683 | 24.46 | 3,718.5 | 9.67 | 2.53 | **$275,391** | **2,34,08,193** |
| COCOMO II.2000 — AI-Tools Calibrated | 16.683 | 9.06 | 1,377.7 | 6.96 | 1.30 | **$102,036** | **86,73,043** |

---

## 3. AI Tools (Pro LLM) & Hardware Depreciation Direct Cost Analysis (USD & INR)

### A. `cyberia-org.github.io` Standalone (5.6% Pro-Rata Portfolio Share)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (5.6% pro-rata HW) | $20 / 1,685 | $1 / 125 | **$21** | **1,810** | **611x** | **274x** | 99.63% |
| COCOMO II.2000 AI-Tools (3.03 mo, full 2 laptops) | $20 / 1,685 | $79 / 6,735 | **$99** | **8,420** | **131x** | **59x** | 98.30% |
| COCOMO II.2000 Classical (3.84 mo, full 2 laptops) | $20 / 1,685 | $100 / 8,523 | **$120** | **10,208** | **108x** | **49x** | 97.94% |
| Full 100% CapEx Upper Bound (5.6% of $941 / 80,000 INR) | $20 / 1,685 | $53 / 4,494 | **$73** | **6,179** | **179x** | **80x** | 98.75% |

### B. Combined 20-Repo `cyberia-org` Portfolio (100% Pro LLM & 2-Laptop CapEx)

| Cost Scenario | LLM Total (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (100.0% pro-rata HW) | $353 / 30,000 | $26 / 2,222 | **$379** | **32,222** | **658x** | **245x** | 99.59% |
| COCOMO II.2000 AI-Tools (6.78 mo, full 2 laptops) | $353 / 30,000 | $177 / 15,059 | **$530** | **45,059** | **471x** | **175x** | 99.43% |
| COCOMO II.2000 Classical (9.39 mo, full 2 laptops) | $353 / 30,000 | $245 / 20,861 | **$598** | **50,861** | **417x** | **155x** | 99.36% |
| Full 100% CapEx Upper Bound (100.0% of $941 / 80,000 INR) | $353 / 30,000 | $941 / 80,000 | **$1,294** | **1,10,000** | **193x** | **72x** | 98.61% |

---

## 4. All 20 `cyberia-org` Projects Breakdown (Code & Configs)

| Repository | Code SLOC | All SLOC | Nominal (USD / INR) | Classical (USD / INR) | AI-Tools (USD / INR) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `cyberia-org.github.io` | 851 | 930 | $27,715 (`23,55,810 INR`) | $13,017 (`11,06,469 INR`) | **$5,824** (`4,95,082 INR`) |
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
| `seckoohtv` | 967 | 1,004 | $31,897 (`27,11,254 INR`) | $14,840 (`12,61,412 INR`) | **$6,587** (`5,59,856 INR`) |
| `chiochompi` | 958 | 995 | $31,571 (`26,83,517 INR`) | $14,699 (`12,49,373 INR`) | **$6,528** (`5,54,842 INR`) |
| `lxwstxr` | 1,057 | 1,094 | $35,177 (`29,90,005 INR`) | $16,258 (`13,81,958 INR`) | **$7,175** (`6,09,908 INR`) |
| **Combined 20-Repo Total** | **15,150** | **16,683** | **$657,472** (`5,58,85,149 INR`) | **$249,469** (`2,12,04,827 INR`) | **$92,998** (`79,04,827 INR`) |
