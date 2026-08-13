#!/bin/sh

set -eu

cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo test --doc
cargo build --release --locked
./scripts/check-release-assets.sh
