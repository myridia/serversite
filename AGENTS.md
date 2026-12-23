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
before saving `page.json`. Sections are built in Rust (`build_sections`) and passed to the template as `sections`
(`{key, id, val}`); the menu (desktop and mobile, `nav_links`) and the page body both loop over
that one list. A section is every top-level key whose value is a list or object, except the
frame keys `header`, `contact`, `footer` and every key starting with `@` (generator settings;
`_` keys are refused by CouchDB); `groups` gives one section per group. Cards inside a section are sorted
A-Z by `name` (case-insensitive) by default (`sort_cards`). A section may instead be an object
`{"@order": [names...], "items": [cards...]}`: the cards named in its `@order` come first, in
that order, the rest A-Z (`groups` entries take an `@order` next to their `items` the same
way). One helper (`apply_order`) does both levels. Text/number/bool keys
such as `title` are skipped, list entries that are not objects are skipped, a card without
`link` points to `#`. Order: the names in `@order` (a list of exact key names) first, in that
order; unknown names are ignored; every section not listed follows A-Z (case-insensitive), so
the order does not depend on the stored key order (Tibellus re-sorts keys on save). The anchor
id is the key lowercased with spaces as `-`. After the sections the menu shows `Contact`
(`#contact`) if `contact` is set, then the `header.nav` entries whose `url` does not start with
`#`. Scrolling is smooth (`scroll-behavior`, off for reduced motion), `section {
scroll-margin-top }` keeps headings below the sticky header; without `-o` it reads `./page.json` (or the path given as first
argument). There is no built-in example any more: no `-o` and no page file, an unreadable
file or invalid JSON all exit with an error.

Search: `-s` / `--search` or `"@search": true` in the page file (either one switches it on,
default off). `plain_args` separates the page path from the options, so the path can stand
anywhere. The template gets `search`; box, CSS and script are only written when it is on. The
script filters the rendered cards in the browser (no index file, no library), ignores case and
accents, needs every typed word to match, and hides sections without a match.

## Structure
- `src/main.rs` — generator logic
- `templates/index.html.tera` — HTML template
- `page.json` — site configuration
- `Cargo.toml` — Rust dependencies
- `Makefile` — build shortcuts
- `public/` — generated output
- `pages/public/` — project page (static, written by hand)
- `assets/` — service icons (PNG)
- `dockers/` — nginx docker setup

## Conventions
- No comments in code unless asked.
- Verify: `cargo check && cargo build`
