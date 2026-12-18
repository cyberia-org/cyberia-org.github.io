# cyberia-org.github.io

Organization portal for **cyberia-org** — an independent software and web development organization.

Live site: [https://cyberia-org.github.io/](https://cyberia-org.github.io/)

## Stack
- `crates/cyberia-core`: Pure Rust catalog of services, shipped web projects, and org metadata with unit tests.
- `crates/cyberia-wasm`: `wasm-bindgen` exports compiled to `wasm32-unknown-unknown`.
- `web/`: Responsive static frontend (`index.html`, `styles.css`, `app.js`, `assets/cyberia-org-logo.jpg`).
- `.github/workflows/`: Automated CI (`cargo fmt`, `cargo clippy -D warnings`, `cargo test`, `wasm32` check) and GitHub Pages deployment to `gh-pages`.

## Local Commands
```bash
cargo test --workspace
wasm-pack build crates/cyberia-wasm --release --target web --out-dir ../../web/pkg
python3 -m http.server -d web
```

Docs: [SDD](docs/SDD.md) · [GDD](docs/GDD.md) · [SDLC](docs/SDLC.md) · [Agile Sprints](docs/AGILE-SPRINTS.md) · [COCOMO II](docs/COCOMO-2000-REPORT.md)
