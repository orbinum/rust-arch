#!/usr/bin/env bash
# What "ready to commit" means here, and what CI runs: formatting, Clippy with warnings as
# errors, every test, and the rules over this repository. Stops at the first failure.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== fmt"
cargo fmt --all -- --check

echo "== clippy"
cargo clippy --all-targets --locked -- -D warnings

echo "== tests"
cargo test --locked

echo "== arch"
cargo run --quiet --locked

echo "== ready"
