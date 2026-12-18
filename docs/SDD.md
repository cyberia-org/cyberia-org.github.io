# Software Design Document (SDD): cyberia-org.github.io

## 1. Purpose and Scope
Organization landing page and project catalog for **cyberia-org** (`https://cyberia-org.github.io/`), presenting its services, engineering standards, and live web deployments as an independent software and web development organization.

## 2. Architecture
```
web/ (HTML+CSS+JS) --imports--> web/pkg (wasm-bindgen) --calls--> cyberia-wasm --uses--> cyberia-core
```
- **cyberia-core**: Dependency-free Rust library holding `SERVICES`, `PROJECTS`, category filtering (`projects_by_category`), JSON serialization (`projects_json`, `services_json`), and 6 unit tests.
- **cyberia-wasm**: Thin `#[wasm_bindgen]` wrapper exposing `projects_json`, `services_json`, `org_name`, and `project_count`.
- **web/**: Static frontend with dark engineering theme, responsive CSS grid, and DOM-safe rendering with JS fallback when local WASM is not built.
- **CI/CD**: `ci.yml` validates formatting, clippy, unit tests, and `wasm32-unknown-unknown`; `pages.yml` builds WASM via `wasm-pack` and deploys `./web` to `gh-pages`.

## 3. UI Sections
- Sticky navigation bar (`Services`, `Work`, `Stack`, `Docs`, `GitHub`)
- Hero with organization emblem, tagline, and primary CTAs
- What We Build (`#services`) rendered from `services_json()`
- Shipped Work (`#work`) with interactive category filter tabs (`All`, `Local Business`, `Creator Web`)
- Engineering Standards (`#stack`)
- About & Maintainer (`#about`)
- Project Docs (`#docs`)

## 4. Quality Attributes
- Zero external CDN or runtime tracker dependencies.
- Mobile-first responsive layout using fluid typography and CSS Grid.
- Strict compiler and linter checks (`-D warnings`).
