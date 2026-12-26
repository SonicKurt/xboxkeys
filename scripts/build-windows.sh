#!/usr/bin/env bash
# Builds the Windows installer (-setup.exe) on a Mac.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/windows-tools.sh

(cd src-tauri/driver && shasum -a 256 -c ViGEmBus.sha256)

pnpm tauri build --runner cargo-xwin --target "$target"

echo
echo "Windows installer:"
ls -lh "src-tauri/target/$target/release/bundle/nsis/"*-setup.exe
