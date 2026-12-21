# COCOMO II.2000 & AI Tools Cost Report — `cyberia-org.github.io` & 22-Repo Portfolio

- **Portal Repository:** https://github.com/cyberia-org/cyberia-org.github.io
- **Web Report (`gh-pages`):** https://cyberia-org.github.io/cocomo.html
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **AI Tools & Hardware Basis:** Pro LLM Tooling `$353` (`30,000 INR`) + 2-Laptop 3-Year Straight-Line Depreciation (`$941` / `80,000 INR` CapEx → `$26.14/mo` / `2,222 INR/mo`)

---

## 1. Standalone SLOC Breakdown (`cyberia-org.github.io`)

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 6 | 417 | 14 | 2 | **401** |
| Rust (`crates/*`) | 4 | 459 | 31 | 6 | **422** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs | 5 | 72 | 14 | 0 | **58** |
| Other Config | 2 | 25 | 4 | 0 | **21** |
| **Code, Configs & Build Subtotal** | **13** | — | — | — | **883** |
| **All Tracked Text Total** | **20** | — | — | — | **962** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. `cyberia-org.github.io` Standalone — Code & Configs ($K = 0.883$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.883 | 2.11 | 320.1 | 3.32 | 0.63 | **$23,708** | **20,15,205** |
| Basic COCOMO 81 — Semi-Detached | 0.883 | 2.61 | 396.7 | 3.50 | 0.75 | **$29,378** | **24,97,161** |
| COCOMO II.2000 — Nominal | 0.883 | 2.56 | 389.7 | 4.95 | 0.52 | **$28,864** | **24,53,407** |
| COCOMO II.2000 — Classical Calibrated | 0.883 | 1.20 | 182.5 | 3.88 | 0.31 | **$13,520** | **11,49,161** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.883 | 0.54 | 81.5 | 3.06 | 0.18 | **$6,035** | **5,12,983** |

### B. Combined 22-Repo `cyberia-org` Portfolio — Code & Configs ($K = 16.814$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 16.814 | 46.47 | 7,063.3 | 10.75 | 4.32 | **$523,114** | **4,44,64,677** |
| Basic COCOMO 81 — Semi-Detached | 16.814 | 70.77 | 10,757.6 | 11.10 | 6.37 | **$796,715** | **6,77,20,808** |
| COCOMO II.2000 — Nominal | 16.814 | 65.50 | 9,955.5 | 13.87 | 4.72 | **$737,307** | **6,26,71,066** |
| COCOMO II.2000 — Classical Calibrated | 16.814 | 24.75 | 3,762.6 | 10.18 | 2.43 | **$278,661** | **2,36,86,163** |
| COCOMO II.2000 — AI-Tools Calibrated | 16.814 | 9.20 | 1,398.0 | 7.43 | 1.24 | **$103,537** | **88,00,648** |

### C. Combined 22-Repo `cyberia-org` Portfolio — All Tracked Text ($K = 18.415$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 18.415 | 51.13 | 7,771.1 | 11.15 | 4.59 | **$575,535** | **4,89,20,497** |
| Basic COCOMO 81 — Semi-Detached | 18.415 | 78.36 | 11,911.2 | 11.50 | 6.81 | **$882,153** | **7,49,83,014** |
| COCOMO II.2000 — Nominal | 18.415 | 72.39 | 11,002.7 | 14.32 | 5.06 | **$814,868** | **6,92,63,747** |
| COCOMO II.2000 — Classical Calibrated | 18.415 | 27.36 | 4,158.4 | 10.51 | 2.60 | **$307,974** | **2,61,77,828** |
| COCOMO II.2000 — AI-Tools Calibrated | 18.415 | 10.16 | 1,545.1 | 7.67 | 1.33 | **$114,429** | **97,26,432** |

---

## 3. AI Tools (Pro LLM) & Hardware Depreciation Direct Cost Analysis (USD & INR)

### A. `cyberia-org.github.io` Standalone (5.5% Pro-Rata Portfolio Share)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (5.5% pro-rata HW) | $20 / 1,659 | $1 / 123 | **$21** | **1,781** | **645x** | **288x** | 99.65% |
| COCOMO II.2000 AI-Tools (3.06 mo, full 2 laptops) | $20 / 1,659 | $80 / 6,805 | **$100** | **8,463** | **136x** | **61x** | 98.35% |
| COCOMO II.2000 Classical (3.88 mo, full 2 laptops) | $20 / 1,659 | $101 / 8,621 | **$121** | **10,280** | **112x** | **50x** | 98.00% |
| Full 100% CapEx Upper Bound (5.5% of $941 / 80,000 INR) | $20 / 1,659 | $52 / 4,423 | **$72** | **6,082** | **189x** | **84x** | 98.81% |

### B. Combined 22-Repo `cyberia-org` Portfolio (100% Pro LLM & 2-Laptop CapEx)

| Cost Scenario | LLM Total (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings (vs. AI-Tools) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (100.0% pro-rata HW) | $353 / 30,000 | $26 / 2,222 | **$379** | **32,222** | **695x** | **258x** | 99.61% |
| COCOMO II.2000 AI-Tools (6.88 mo, full 2 laptops) | $353 / 30,000 | $180 / 15,283 | **$533** | **45,283** | **494x** | **184x** | 99.46% |
| COCOMO II.2000 Classical (9.54 mo, full 2 laptops) | $353 / 30,000 | $249 / 21,206 | **$602** | **51,206** | **437x** | **162x** | 99.38% |
| Full 100% CapEx Upper Bound (100.0% of $941 / 80,000 INR) | $353 / 30,000 | $941 / 80,000 | **$1,294** | **1,10,000** | **203x** | **76x** | 98.68% |

---

## 4. All 22 `cyberia-org` Projects Breakdown (Code & Configs)

| Repository | Code SLOC | All SLOC | Nominal (USD / INR) | Classical (USD / INR) | AI-Tools (USD / INR) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `cyberia-org.github.io` | 883 | 962 | $28,864 (`24,53,407 INR`) | $13,520 (`11,49,161 INR`) | **$6,035** (`5,12,983 INR`) |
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
| `e-medicine-world` | 789 | 827 | $25,503 (`21,67,765 INR`) | $12,046 (`10,23,872 INR`) | **$5,416** (`4,60,327 INR`) |
| `mahua-bagan-kali-mandir` | 843 | 873 | $27,411 (`23,29,976 INR`) | $12,946 (`11,00,447 INR`) | **$5,822** (`4,94,887 INR`) |
| **Combined 22-Repo Total** | **16,814** | **18,415** | **$737,307** (`6,26,71,066 INR`) | **$278,661** (`2,36,86,163 INR`) | **$103,537** (`88,00,648 INR`) |
