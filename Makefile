.PHONY: api

dev:
	cargo watch -x run -w src -w Cargo.toml -w page.json 
release:
	git pull;\
	cargo build --release
test:
	COUCHDB_URL=https://couchdb.tibellus.com target/release/serversite-gen -o salamander -d page

default: dev
