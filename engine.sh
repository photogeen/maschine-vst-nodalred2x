#!/bin/sh
set -eu
cmake -S . -B target/linux -DCMAKE_SYSTEM_NAME=Linux -DCMAKE_SYSTEM_PROCESSOR=x86_64 -DCMAKE_C_COMPILER="$PWD/zigc" -DCMAKE_CXX_COMPILER="$PWD/zigcc" -DCMAKE_POLICY_VERSION_MINIMUM=3.5 -DCMAKE_CXX_FLAGS="-fconstexpr-steps=20000000 -Wno-error" -DCMAKE_AR="$(command -v llvm-ar || echo "$PWD/zigar")" -DCMAKE_RANLIB=/usr/bin/true
cmake --build target/linux --target nodalred2x_dsp -j 5
