rm target -Rf
rm public -Rf
cargo build --release
COUCHDB_URL=https://couchdb.tibellus.com ./target/release/serversite-gen -o salamander -d page
firefox public/index.html
