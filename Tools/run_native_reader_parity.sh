#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright (C) 2026 Logos Hub Ltd
#
# Builds and runs Tools/native_reader_parity.cpp on the Mac: the C layer (Core/sword_flat_ext.cpp, with the reader built for the
# Mac from Reader/) linked against a Mac build of the same SWORD, which compares every read with the reader off and on.
#
# Needs cargo, and a Mac build of SWORD (libsword.dylib) from the same upstream commit as Vendor/sword (Vendor/UPSTREAM-sword.txt):
# its folder as SWORD_MAC_LIB (default ~/swordbuild). The SWORD headers are Vendor/sword's.
#
# Usage: Tools/run_native_reader_parity.sh <module folder> <Module> [<module folder> <Module> ...]

set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
LIB=${SWORD_MAC_LIB:-$HOME/swordbuild}
[ -f "$LIB/libsword.dylib" ] || { echo "no libsword.dylib in $LIB: set SWORD_MAC_LIB to a Mac build of SWORD" >&2; exit 1; }
OUT="$ROOT/build/native-reader-parity"
mkdir -p "$OUT"
(cd "$ROOT/Reader" && cargo build --release --quiet)
clang++ -O1 -std=c++14 -w \
	-I "$ROOT/Vendor/sword/include" -I "$ROOT/Core" \
	"$ROOT/Tools/native_reader_parity.cpp" "$ROOT/Core/sword_flat_ext.cpp" \
	"$ROOT/Reader/target/release/libswordreader.a" \
	-L "$LIB" -lsword -Wl,-rpath,"$LIB" -lz \
	-o "$OUT/native_reader_parity"
exec "$OUT/native_reader_parity" "$@"
