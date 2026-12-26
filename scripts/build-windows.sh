#!/usr/bin/env bash
# Builds the Windows installer (-setup.exe) on a Mac.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/windows-tools.sh

pnpm tauri build --runner cargo-xwin --target "$target"

echo
echo "Windows installer:"
ls -lh "src-tauri/target/$target/release/bundle/nsis/"*-setup.exe
