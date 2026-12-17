#!/bin/sh
set -eu
cd "$(dirname "$0")"
python3 params.py
sh engine.sh
mkdir -p target/engine
find target/linux -name '*.cpp.o' -o -name '*.c.o' | grep -v CMakeScratch | LC_ALL=C sort >target/objects
zig ar rcs target/engine/libnodal.a @target/objects
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$PWD/zigcc"
cargo build --locked --release --target x86_64-unknown-linux-gnu --lib --example probe
dest="SD/Native Instruments/VST/NODALRED2X.vst3/Contents"
mkdir -p "$dest/x86_64-linux" "$dest/Resources/roms" "$dest/Resources/banks"
cp target/x86_64-unknown-linux-gnu/release/libnodalred2x.so "$dest/x86_64-linux/NODALRED2X.so"
