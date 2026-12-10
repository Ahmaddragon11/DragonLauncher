#!/usr/bin/env bash
# DragonLauncher — one-step fast Windows build (Linux/Colab -> Windows EXE).
# Requires: rustup target x86_64-pc-windows-gnu, gcc-mingw-w64-x86-64.
# Usage: bash scripts/build-fast-one-step.sh
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
rustup target add x86_64-pc-windows-gnu >/dev/null 2>&1 || true
# Fast build: no LTO (the slow part), opt-level 3, many codegen units.
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_RELEASE_OPT_LEVEL=3
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
cargo build --release --target x86_64-pc-windows-gnu -p dragon_launcher -p dragon_installer
mkdir -p dist-windows
cp -f target/x86_64-pc-windows-gnu/release/dragon_launcher.exe dist-windows/
cp -f target/x86_64-pc-windows-gnu/release/dragon_installer.exe dist-windows/ 2>/dev/null || true
ls -lh dist-windows/
echo "DONE: dist-windows/dragon_launcher.exe"
