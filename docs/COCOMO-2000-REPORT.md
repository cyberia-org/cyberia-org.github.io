# COCOMO II.2000 & AI Tools Cost Report — `cyberia-org.github.io` & 19-Repo Portfolio

- **Portal Repository:** https://github.com/cyberia-org/cyberia-org.github.io
- **Web Report (`gh-pages`):** https://cyberia-org.github.io/cocomo.html
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **AI Tools & Hardware Basis:** Pro LLM Tooling `$353` (`30,000 INR`) + 2-Laptop 3-Year Straight-Line Depreciation (`$941` / `80,000 INR` CapEx → `$26.14/mo` / `2,222 INR/mo`)

---

## 1. Standalone SLOC Breakdown (`cyberia-org.github.io`)

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 6 | 429 | 16 | 2 | **411** |
| Rust (`crates/*`) | 4 | 395 | 25 | 4 | **366** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 72 | 14 | 0 | **58** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **13** | — | — | — | **837** |
| **All Tracked Text Total** | **20** | — | — | — | **916** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. `cyberia-org.github.io` Standalone — Code & Configs ($K = 0.837$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.837 | 1.99 | 302.6 | 3.25 | 0.61 | **$22,413** | **19,05,120** |
| Basic COCOMO 81 — Semi-Detached | 0.837 | 2.46 | 373.6 | 3.42 | 0.72 | **$27,670** | **23,51,923** |
| COCOMO II.2000 — Nominal | 0.837 | 2.42 | 367.5 | 4.86 | 0.50 | **$27,214** | **23,13,225** |
| COCOMO II.2000 — Classical Calibrated | 0.837 | 1.14 | 172.8 | 3.82 | 0.30 | **$12,798** | **10,87,804** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.837 | 0.51 | 77.4 | 3.02 | 0.17 | **$5,732** | **4,87,243** |

### B. Combined 19-Repo `cyberia-org` Portfolio — Code & Configs ($K = 14.079$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 14.079 | 38.57 | 5,862.1 | 10.02 | 3.85 | **$434,152** | **3,69,02,938** |
| Basic COCOMO 81 — Semi-Detached | 14.079 | 58.01 | 8,817.9 | 10.36 | 5.60 | **$653,058** | **5,55,09,969** |
| COCOMO II.2000 — Nominal | 14.079 | 53.88 | 8,189.8 | 13.04 | 4.13 | **$606,544** | **5,15,56,219** |
| COCOMO II.2000 — Classical Calibrated | 14.079 | 20.56 | 3,124.4 | 9.18 | 2.24 | **$231,398** | **1,96,68,841** |
| COCOMO II.2000 — AI-Tools Calibrated | 14.079 | 7.70 | 1,170.2 | 6.64 | 1.16 | **$86,663** | **73,66,397** |

### C. Combined 19-Repo `cyberia-org` Portfolio — All Tracked Text ($K = 15.575$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 15.575 | 42.88 | 6,517.8 | 10.43 | 4.11 | **$482,715** | **4,10,30,802** |
| Basic COCOMO 81 — Semi-Detached | 15.575 | 64.96 | 9,873.8 | 10.77 | 6.03 | **$731,259** | **6,21,56,991** |
| COCOMO II.2000 — Nominal | 15.575 | 60.21 | 9,151.7 | 13.50 | 4.46 | **$677,783** | **5,76,11,578** |
| COCOMO II.2000 — Classical Calibrated | 15.575 | 22.80 | 3,465.4 | 9.47 | 2.41 | **$256,649** | **2,18,15,127** |
| COCOMO II.2000 — AI-Tools Calibrated | 15.575 | 8.48 | 1,289.6 | 6.83 | 1.24 | **$95,507** | **81,18,085** |

---

## 3. AI Tools (Pro LLM) & Hardware Depreciation Direct Cost Analysis (USD & INR)

### A. `cyberia-org.github.io` Standalone (5.9% Pro-Rata Portfolio Share)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (5.9% pro-rata HW) | $21 / 1,784 | $2 / 132 | **$23** | **1,916** | **568x** | **254x** | 99.61% |
| COCOMO II.2000 AI-Tools (3.02 mo, full 2 laptops) | $21 / 1,784 | $79 / 6,704 | **$100** | **8,487** | **128x** | **57x** | 98.26% |
| COCOMO II.2000 Classical (3.82 mo, full 2 laptops) | $21 / 1,784 | $100 / 8,479 | **$121** | **10,262** | **106x** | **47x** | 97.89% |
| Full 100% CapEx Upper Bound (5.9% of $941 / 80,000 INR) | $21 / 1,784 | $56 / 4,756 | **$77** | **6,540** | **166x** | **75x** | 98.66% |

### B. Combined 19-Repo `cyberia-org` Portfolio (100% Pro LLM & 2-Laptop CapEx)

| Cost Scenario | LLM Total (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (100.0% pro-rata HW) | $353 / 30,000 | $26 / 2,222 | **$379** | **32,222** | **610x** | **229x** | 99.56% |
| COCOMO II.2000 AI-Tools (6.64 mo, full 2 laptops) | $353 / 30,000 | $174 / 14,754 | **$527** | **44,754** | **439x** | **165x** | 99.39% |
| COCOMO II.2000 Classical (9.18 mo, full 2 laptops) | $353 / 30,000 | $240 / 20,391 | **$593** | **50,391** | **390x** | **146x** | 99.32% |
| Full 100% CapEx Upper Bound (100.0% of $941 / 80,000 INR) | $353 / 30,000 | $941 / 80,000 | **$1,294** | **1,10,000** | **179x** | **67x** | 98.51% |

---

## 4. All 19 `cyberia-org` Projects Breakdown (Code & Configs)

| Repository | Code SLOC | All SLOC | Nominal (USD / INR) | Classical (USD / INR) | AI-Tools (USD / INR) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `cyberia-org.github.io` | 837 | 916 | $27,214 (`23,13,225 INR`) | $12,798 (`10,87,804 INR`) | **$5,732** (`4,87,243 INR`) |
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
| **Combined 19-Repo Total** | **14,079** | **15,575** | **$606,544** (`5,15,56,219 INR`) | **$231,398** (`1,96,68,841 INR`) | **$86,663** (`73,66,397 INR`) |
