# AGENTS.md — serversite

## What this is
Rust static site generator that produces a responsive server/service dashboard from a JSON config file, using Tera templates and Pico CSS.

## Stack
- Rust (edition 2021)
- Tera (templating)
- serde_json (JSON config)
- ureq (HTTP client for CouchDB mode)

## Build
```bash
make release
# or: cargo build --release
```

## Run
```bash
./target/release/serversite-gen
# or: ./serversite-gen /path/to/page.json
```
Serves generated `public/index.html` with any web server.

CouchDB mode: `-o <user>` fetches `<server>/userdb-<hex of user>/<doc>`, without login
(public readable database) or with Basic auth as `<user>` when `-p <password>` or env
`COUCHDB_PASSWORD` is set (`-p` wins; base64 done by `base64_encode`, no extra crate), `-d <doc>` (default `page`), `-u <server>`
(default `https://couchdb.tibellus.com`, the Tibellus CouchDB; was `cb.neriene.com`).
Keys starting with `_` plus `type` and `template_version` are dropped before saving `page.json`.

## Structure
- `src/main.rs` — generator logic
- `templates/index.html.tera` — HTML template
- `page.json` — site configuration
- `Cargo.toml` — Rust dependencies
- `Makefile` — build shortcuts
- `public/` — generated output
- `assets/` — service icons (PNG)
- `dockers/` — nginx docker setup

## Conventions
- No comments in code unless asked.
- Verify: `cargo check && cargo build`
