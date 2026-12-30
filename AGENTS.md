# keep-together

Whenever writing a new feature, look at documentation/ first.
Run cargo fmt --all -- --check, cargo clippy --all-targets -- -D warnings and cargo test --locked.
Keep fixtures readable, with separate good and warning cases.
Merging to master [publishes a release](documentation/designs/releases.md).
CI raises the version on each pull request, so pull before your next push.
