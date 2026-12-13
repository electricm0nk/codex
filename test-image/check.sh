#!/usr/bin/env bash
# On the builder, cwd = test-image/. Compares versions.env with the repo's CI and build config; exit 1 on a mismatch.
set -Eeuo pipefail
cd "$(dirname "$0")"
. ./versions.env
wf=../.github/workflows; rc=0
bad() { echo "MISMATCH: $*" >&2; rc=1; }

# Node: every setup-node pin is the major of NODE_VERSION, and there is at least one.
pins=$(grep -rhoE "node-version: *'?[0-9][0-9.]*'?" "$wf" | grep -oE "[0-9][0-9.]*" | sort -u)
[ -n "$pins" ] || bad "CI pins no node-version"
for p in $pins; do case "${NODE_VERSION}." in "$p".*) ;; *) bad "CI node-version $p, versions.env NODE_VERSION=$NODE_VERSION" ;; esac; done

# Rust: CI tracks `stable` and there is no toolchain file, so 1.96.0 is the image's own pin (owner approves a bump).
# Any other toolchain pin in CI or a toolchain file must equal RUST_VERSION.
for p in $(grep -rhoE "rust-toolchain@[A-Za-z0-9._-]+" "$wf" | sort -u | sed 's/.*@//'); do
  [ "$p" = stable ] || [ "$p" = "$RUST_VERSION" ] || bad "CI rust-toolchain@$p, versions.env RUST_VERSION=$RUST_VERSION"
done
for f in ../rust-toolchain ../rust-toolchain.toml ../apps/desktop/src-tauri/rust-toolchain.toml; do
  [ -f "$f" ] && ! grep -q "$RUST_VERSION" "$f" && bad "$f does not name $RUST_VERSION"
done

# mold: CI installs it and .cargo/config.toml links with it. sccache: CI does not use it; image only.
grep -rq "mold" "$wf" || bad "CI does not install mold"
grep -q "fuse-ld=mold" ../.cargo/config.toml || bad ".cargo/config.toml does not link with mold"
exit $rc
