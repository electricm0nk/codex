#!/bin/sh
# Compiler wrapper set by scripts/compile-cache.sh: runs rustc through sccache.
# sccache puts every CARGO_* variable into a compile's cache key. CARGO_TARGET_DIR differs per build
# folder (one per lane per tree), so with it set no two build folders ever share an entry. rustc does
# not read it (cargo passes --out-dir and -L), so it is dropped here.
unset CARGO_TARGET_DIR
exec sccache "$@"
