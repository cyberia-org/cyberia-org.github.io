# COCOMO II.2000 & AI Tools Cost Report — `cyberia-org.github.io` & 18-Repo Portfolio

- **Portal Repository:** https://github.com/cyberia-org/cyberia-org.github.io
- **Web Report (`gh-pages`):** https://cyberia-org.github.io/cocomo.html
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **AI Tools & Hardware Basis:** Pro LLM Tooling `$353` (`30,000 INR`) + 2-Laptop 3-Year Straight-Line Depreciation (`$941` / `80,000 INR` CapEx → `$26.14/mo` / `2,222 INR/mo`)

---

## 1. Standalone SLOC Breakdown (`cyberia-org.github.io`)

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 6 | 426 | 16 | 2 | **408** |
| Rust (`crates/*`) | 4 | 384 | 25 | 4 | **355** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 72 | 14 | 0 | **58** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **13** | — | — | — | **823** |
| **All Tracked Text Total** | **20** | — | — | — | **902** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. `cyberia-org.github.io` Standalone — Code & Configs ($K = 0.823$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.823 | 1.96 | 297.3 | 3.23 | 0.61 | **$22,020** | **18,71,675** |
| Basic COCOMO 81 — Semi-Detached | 0.823 | 2.41 | 366.6 | 3.40 | 0.71 | **$27,152** | **23,07,907** |
| COCOMO II.2000 — Nominal | 0.823 | 2.37 | 360.7 | 4.83 | 0.49 | **$26,714** | **22,70,711** |
| COCOMO II.2000 — Classical Calibrated | 0.823 | 1.12 | 169.8 | 3.80 | 0.29 | **$12,578** | **10,69,147** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.823 | 0.50 | 76.2 | 3.00 | 0.17 | **$5,640** | **4,79,399** |

### B. Combined 18-Repo `cyberia-org` Portfolio — Code & Configs ($K = 13.107$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 13.107 | 35.78 | 5,437.9 | 9.73 | 3.68 | **$402,736** | **3,42,32,531** |
| Basic COCOMO 81 — Semi-Detached | 13.107 | 53.55 | 8,139.0 | 10.07 | 5.32 | **$602,775** | **5,12,35,887** |
| COCOMO II.2000 — Nominal | 13.107 | 49.80 | 7,570.2 | 12.71 | 3.92 | **$560,656** | **4,76,55,718** |
| COCOMO II.2000 — Classical Calibrated | 13.107 | 19.10 | 2,903.4 | 8.97 | 2.13 | **$215,028** | **1,82,77,421** |
| COCOMO II.2000 — AI-Tools Calibrated | 13.107 | 7.19 | 1,092.3 | 6.51 | 1.10 | **$80,899** | **68,76,398** |

### C. Combined 18-Repo `cyberia-org` Portfolio — All Tracked Text ($K = 14.566$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 14.566 | 39.97 | 6,075.2 | 10.15 | 3.94 | **$449,934** | **3,82,44,402** |
| Basic COCOMO 81 — Semi-Detached | 14.566 | 60.26 | 9,160.2 | 10.49 | 5.74 | **$678,411** | **5,76,64,921** |
| COCOMO II.2000 — Nominal | 14.566 | 55.93 | 8,501.9 | 13.19 | 4.24 | **$629,656** | **5,35,20,723** |
| COCOMO II.2000 — Classical Calibrated | 14.566 | 21.29 | 3,235.3 | 9.27 | 2.30 | **$239,611** | **2,03,66,919** |
| COCOMO II.2000 — AI-Tools Calibrated | 14.566 | 7.95 | 1,209.1 | 6.70 | 1.19 | **$89,546** | **76,11,414** |

---

## 3. AI Tools (Pro LLM) & Hardware Depreciation Direct Cost Analysis (USD & INR)

### A. `cyberia-org.github.io` Standalone (6.3% Pro-Rata Portfolio Share)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (6.3% pro-rata HW) | $22 / 1,884 | $2 / 140 | **$24** | **2,023** | **528x** | **237x** | 99.58% |
| COCOMO II.2000 AI-Tools (3.00 mo, full 2 laptops) | $22 / 1,884 | $78 / 6,672 | **$101** | **8,556** | **125x** | **56x** | 98.22% |
| COCOMO II.2000 Classical (3.80 mo, full 2 laptops) | $22 / 1,884 | $99 / 8,435 | **$121** | **10,318** | **104x** | **46x** | 97.85% |
| Full 100% CapEx Upper Bound (6.3% of $941 / 80,000 INR) | $22 / 1,884 | $59 / 5,023 | **$81** | **6,907** | **155x** | **69x** | 98.56% |

### B. Combined 18-Repo `cyberia-org` Portfolio (100% Pro LLM & 2-Laptop CapEx)

| Cost Scenario | LLM Total (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (100.0% pro-rata HW) | $353 / 30,000 | $26 / 2,222 | **$379** | **32,222** | **567x** | **213x** | 99.53% |
| COCOMO II.2000 AI-Tools (6.51 mo, full 2 laptops) | $353 / 30,000 | $170 / 14,462 | **$523** | **44,462** | **411x** | **155x** | 99.35% |
| COCOMO II.2000 Classical (8.97 mo, full 2 laptops) | $353 / 30,000 | $235 / 19,942 | **$588** | **49,942** | **366x** | **138x** | 99.27% |
| Full 100% CapEx Upper Bound (100.0% of $941 / 80,000 INR) | $353 / 30,000 | $941 / 80,000 | **$1,294** | **1,10,000** | **166x** | **63x** | 98.40% |

---

## 4. All 18 `cyberia-org` Projects Breakdown (Code & Configs)

| Repository | Code SLOC | All SLOC | Nominal (USD / INR) | Classical (USD / INR) | AI-Tools (USD / INR) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `cyberia-org.github.io` | 823 | 902 | $26,714 (`22,70,711 INR`) | $12,578 (`10,69,147 INR`) | **$5,640** (`4,79,399 INR`) |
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
| **Combined 18-Repo Total** | **13,107** | **14,566** | **$560,656** (`4,76,55,718 INR`) | **$215,028** (`1,82,77,421 INR`) | **$80,899** (`68,76,398 INR`) |
