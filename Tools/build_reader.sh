#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright (C) 2026 Logos Hub Ltd
#
# Builds the reader (Reader/, Rust; plan D264) as a static library for a platform, which the SwordCore build links in:
# Reader/target/<rust target>/release/libswordreader.a. Prints the library's path.
#
# Needs cargo (rustup) with the target installed: rustup target add aarch64-apple-ios aarch64-apple-ios-sim
# aarch64-linux-android x86_64-linux-android. The library needs no C compiler or linker of its own (pure Rust).
#
# Usage: Tools/build_reader.sh ios | ios-simulator | arm64-v8a | x86_64

set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
case "${1:-}" in
	ios) TARGET=aarch64-apple-ios ;;
	ios-simulator) TARGET=aarch64-apple-ios-sim ;;
	arm64-v8a) TARGET=aarch64-linux-android ;;
	x86_64) TARGET=x86_64-linux-android ;;
	*) echo "usage: Tools/build_reader.sh ios | ios-simulator | arm64-v8a | x86_64" >&2; exit 2 ;;
esac
command -v cargo >/dev/null || { echo "cargo is needed (https://rustup.rs)" >&2; exit 1; }
rustup target list --installed 2>/dev/null | grep -qx "$TARGET" || { echo "the Rust target $TARGET is not installed: rustup target add $TARGET" >&2; exit 1; }
# the same deployment target as SwordCore's (Tools/build_sword_xcframework.sh)
export IPHONEOS_DEPLOYMENT_TARGET=17.6
(cd "$ROOT/Reader" && cargo build --release --locked --quiet --lib --target "$TARGET")
echo "$ROOT/Reader/target/$TARGET/release/libswordreader.a"
