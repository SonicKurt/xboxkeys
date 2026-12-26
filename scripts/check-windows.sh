#!/usr/bin/env bash
# Checks the Rust code for Windows on a Mac, without building the app.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/windows-tools.sh

mkdir -p dist
cd src-tauri
cargo xwin clippy --workspace --all-targets --target "$target" -- -D warnings
