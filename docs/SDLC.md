# SDLC: cyberia-org.github.io

Model: Iterative Agile delivery within structured engineering phases.

| Phase | Activities | Output |
|---|---|---|
| Requirements | Define org positioning, showcase live `cyberia-org` deployments, Rust+WASM stack | [SDD](SDD.md) |
| Design | Core/WASM/web split, dark engineering UI, data model | [SDD](SDD.md), [GDD](GDD.md) |
| Implementation | `cyberia-core` with TDD, `cyberia-wasm` bindings, static `web/` | `crates/`, `web/` |
| Testing | `cargo fmt`, `cargo clippy`, `cargo test`, `wasm32` check, headless Chromium verification | CI results |
| Deployment | GitHub Actions `wasm-pack` build + publish to `gh-pages` | `https://cyberia-org.github.io/` |
| Maintenance | Add new org repositories and case studies to `PROJECTS` | [Agile Sprints](AGILE-SPRINTS.md) |
