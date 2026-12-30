# keep-together

Whenever writing a new feature, look at documentation/ first.
Run cargo fmt --all -- --check, cargo clippy --all-targets -- -D warnings and cargo test --locked.
Keep fixtures readable, with separate good and warning cases.
Every pull request raises the version in Cargo.toml and Cargo.lock, because
merging it [publishes a release](documentation/designs/releases.md).
