# COCOMO II (2000) Report: cyberia-org.github.io

**Model:** COCOMO II.2000 Post-Architecture, nominal scale factors. Live Portal: [https://cyberia-org.github.io/](https://cyberia-org.github.io/).

## 1. Size (non-blank lines, measured)
| Module | Language | SLOC |
|---|---|---:|
| `crates/cyberia-core` (6 unit tests) | Rust | 219 |
| `crates/cyberia-wasm` | Rust | 17 |
| `web/` (`index.html`, `styles.css`, `app.js`) | HTML/CSS/JS | 358 |
| Cargo manifests and CI/CD workflows | TOML/YAML | 78 |
| **Total** | | **672 (0.672 KSLOC)** |

## 2. Scale Factors
Sum of SF = 18.97, so E = 0.91 + 0.01 x 18.97 = **1.0997**.

## 3. Effort & Schedule
- A = 2.94, C = 3.67, EAF = 0.92 (strong tooling, zero external runtime dependencies).
- Effort = 2.94 x 0.672^1.0997 x 0.92 = **1.75 person-months**.
- SE = 0.28 + 0.2 x (E - 0.91) = 0.3179. Schedule = 3.67 x 1.75^0.3179 = **4.38 months** (nominal).
- Average staffing = 0.40 FTE.

## 4. Summary
0.672 KSLOC, about 1.75 PM and 4.4 months nominal. Delivered in one AI-assisted sprint.
