#!/usr/bin/env bash
# Runs the checks that GitHub runs on every push, except the coverage, package and secret checks.
set -euo pipefail
cd "$(dirname "$0")/.."

scripts/check-ignored-tests.sh
scripts/check-instructions.py
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
npm run types:check
npm run check
npm run build
scripts/check-migrations.sh
cargo test --locked
