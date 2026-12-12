#!/usr/bin/env bash
# Root, Ubuntu 24.04 on top of the base. Installs codex's test tools at the versions in versions.env.
set -Eeuo pipefail
cd "$(dirname "$0")"
. ./versions.env
export DEBIAN_FRONTEND=noninteractive

# Tauri system libraries as in .github/workflows (xvfb comes with the base).
apt-get update -y
apt-get install -y --no-install-recommends \
  libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libdbus-1-dev \
  xauth xz-utils ca-certificates curl

arch=$(uname -m)   # x86_64 or aarch64; the same names appear in the upstream archives
case "$arch" in x86_64) node_arch=x64 ;; aarch64) node_arch=arm64 ;; *) echo "unsupported arch $arch" >&2; exit 1 ;; esac

# Rust through rustup, system-wide.
export RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo
if ! /opt/cargo/bin/rustc --version 2>/dev/null | grep -q "^rustc ${RUST_VERSION} "; then
  curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain "$RUST_VERSION" \
    -c clippy -c rustfmt --no-modify-path
fi
for b in /opt/cargo/bin/*; do ln -sf "$b" "/usr/local/bin/$(basename "$b")"; done

# Node, from the official archive, checked against the published SHASUMS.
if ! node --version 2>/dev/null | grep -qx "v${NODE_VERSION}"; then
  t=$(mktemp -d); f="node-v${NODE_VERSION}-linux-${node_arch}.tar.xz"
  curl -fsSL -o "$t/$f" "https://nodejs.org/dist/v${NODE_VERSION}/$f"
  curl -fsSL -o "$t/SHASUMS256.txt" "https://nodejs.org/dist/v${NODE_VERSION}/SHASUMS256.txt"
  (cd "$t" && grep " $f\$" SHASUMS256.txt | sha256sum -c -)
  tar -xJf "$t/$f" -C /usr/local --strip-components=1 --exclude='*.md' --exclude=LICENSE
  rm -rf "$t"
fi

# sccache and mold from their GitHub release archives.
if ! sccache --version 2>/dev/null | grep -qx "sccache ${SCCACHE_VERSION}"; then
  t=$(mktemp -d); d="sccache-v${SCCACHE_VERSION}-${arch}-unknown-linux-musl"
  curl -fsSL "https://github.com/mozilla/sccache/releases/download/v${SCCACHE_VERSION}/$d.tar.gz" | tar -xz -C "$t"
  install -m 0755 "$t/$d/sccache" /usr/local/bin/sccache; rm -rf "$t"
fi
if ! mold --version 2>/dev/null | grep -q " ${MOLD_VERSION} "; then
  curl -fsSL "https://github.com/rui314/mold/releases/download/v${MOLD_VERSION}/mold-${MOLD_VERSION}-${arch}-linux.tar.gz" \
    | tar -xz -C /usr/local --strip-components=1
fi

# Warm-cache home, owned by tester. The oracle path and sccache are what the test runs expect.
install -d -o tester -g tester /opt/warm/codex
cat > /etc/profile.d/codex-test-image.sh <<'P'
export RUSTUP_HOME=/opt/rustup
export CARGO_HOME="$HOME/.cargo"
export PATH="/opt/cargo/bin:$PATH"
export RUSTC_WRAPPER=sccache
export SCCACHE_DIR="$HOME/.cache/sccache"
export PCGEN_REPO_DIR=/opt/warm/codex/pcgen
export PCGEN_CORPUS_ROOT=/opt/warm/codex/pcgen/data
P
grep -q '^RUSTUP_HOME=' /etc/environment || echo 'RUSTUP_HOME=/opt/rustup' >> /etc/environment
