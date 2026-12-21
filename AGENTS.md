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

## Release
A push to `main` runs `.github/workflows/release.yml`: builds Linux and FreeBSD binaries and uploads
`serversite-gen` / `serversite-gen_freebsd` to the GitHub release `main`
(https://github.com/myridia/serversite/releases/download/main/serversite-gen), which
`code/www` task 2 downloads. Until that run finishes, downloads still get the old binary.

## Run
```bash
./target/release/serversite-gen
# or: ./serversite-gen /path/to/page.json
```
Serves generated `public/index.html` with any web server.

CouchDB mode: `-o <user>` fetches `<server>/userdb-<hex of user>/<doc>`. No server is built in:
`-u <url>` or env `COUCHDB_URL` is required, otherwise it exits with an error. `-d <doc>`
(default `page`). Login: without a password it fetches anonymously (public readable
database); with `-p <password>` or env `COUCHDB_PASSWORD` (`-p` wins) it sends Basic auth as
`<user>` (`base64_encode`, no extra crate). A failed fetch exits with an error (no fallback to
the built-in example). Keys starting with `_` plus `type` and `template_version` are dropped
before saving `page.json`; without `-o` it reads `./page.json` (or the path given as first
argument). There is no built-in example any more: no `-o` and no page file, an unreadable
file or invalid JSON all exit with an error.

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
