# COCOMO II.2000 & AI Tools Cost Report — `cyberia-org.github.io` & 14-Repo Portfolio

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

### B. Combined 14-Repo `cyberia-org` Portfolio — Code & Configs ($K = 10.145$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 10.145 | 27.34 | 4,155.5 | 8.79 | 3.11 | **$307,756** | **2,61,59,245** |
| Basic COCOMO 81 — Semi-Detached | 10.145 | 40.19 | 6,109.0 | 9.11 | 4.41 | **$452,433** | **3,84,56,775** |
| COCOMO II.2000 — Nominal | 10.145 | 37.58 | 5,711.7 | 11.63 | 3.23 | **$423,012** | **3,59,56,054** |
| COCOMO II.2000 — Classical Calibrated | 10.145 | 14.69 | 2,232.6 | 8.29 | 1.77 | **$165,347** | **1,40,54,507** |
| COCOMO II.2000 — AI-Tools Calibrated | 10.145 | 5.62 | 853.7 | 6.06 | 0.93 | **$63,226** | **53,74,215** |

### C. Combined 14-Repo `cyberia-org` Portfolio — All Tracked Text ($K = 11.429$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 11.429 | 30.98 | 4,709.4 | 9.22 | 3.36 | **$348,779** | **2,96,46,211** |
| Basic COCOMO 81 — Semi-Detached | 11.429 | 45.93 | 6,981.3 | 9.54 | 4.81 | **$517,036** | **4,39,48,068** |
| COCOMO II.2000 — Nominal | 11.429 | 42.84 | 6,511.5 | 12.12 | 3.53 | **$482,247** | **4,09,90,979** |
| COCOMO II.2000 — Classical Calibrated | 11.429 | 16.60 | 2,522.8 | 8.60 | 1.93 | **$186,843** | **1,58,81,692** |
| COCOMO II.2000 — AI-Tools Calibrated | 11.429 | 6.30 | 957.4 | 6.26 | 1.01 | **$70,908** | **60,27,190** |

---

## 3. AI Tools (Pro LLM) & Hardware Depreciation Direct Cost Analysis (USD & INR)

### A. `cyberia-org.github.io` Standalone (7.6% Pro-Rata Portfolio Share)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (7.6% pro-rata HW) | $27 / 2,280 | $2 / 169 | **$29** | **2,449** | **408x** | **184x** | 99.46% |
| COCOMO II.2000 AI-Tools (2.95 mo, full 2 laptops) | $27 / 2,280 | $77 / 6,552 | **$104** | **8,832** | **113x** | **51x** | 98.04% |
| COCOMO II.2000 Classical (3.72 mo, full 2 laptops) | $27 / 2,280 | $97 / 8,265 | **$124** | **10,545** | **95x** | **43x** | 97.66% |
| Full 100% CapEx Upper Bound (7.6% of $941 / 80,000 INR) | $27 / 2,280 | $72 / 6,080 | **$98** | **8,360** | **120x** | **54x** | 98.14% |

### B. Combined 14-Repo `cyberia-org` Portfolio (100% Pro LLM & 2-Laptop CapEx)

| Cost Scenario | LLM Total (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (100.0% pro-rata HW) | $353 / 30,000 | $26 / 2,222 | **$379** | **32,222** | **436x** | **167x** | 99.40% |
| COCOMO II.2000 AI-Tools (6.06 mo, full 2 laptops) | $353 / 30,000 | $158 / 13,463 | **$511** | **43,463** | **323x** | **124x** | 99.19% |
| COCOMO II.2000 Classical (8.29 mo, full 2 laptops) | $353 / 30,000 | $217 / 18,416 | **$570** | **48,416** | **290x** | **111x** | 99.10% |
| Full 100% CapEx Upper Bound (100.0% of $941 / 80,000 INR) | $353 / 30,000 | $941 / 80,000 | **$1,294** | **1,10,000** | **128x** | **49x** | 97.95% |

---

## 4. All 14 `cyberia-org` Projects Breakdown (Code & Configs)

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
| **Combined 14-Repo Total** | **10,145** | **11,429** | **$423,012** (`3,59,56,054 INR`) | **$165,347** (`1,40,54,507 INR`) | **$63,226** (`53,74,215 INR`) |
