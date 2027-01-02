#!/usr/bin/env bash
# cloud_setup.sh: install what this repo needs to build and test on a fresh Ubuntu 24.04 box (a cloud session).
#
#   bash scripts/cloud_setup.sh           install what is missing, then check
#   bash scripts/cloud_setup.sh --check   install nothing; exit 1 and name what is missing
#
# Installs: the compiler, the mold linker (.cargo/config.toml links with it), the desktop libraries, and Rust and
# Node when they are missing or older than test-image/versions.env. Needs root or sudo without a password.
# Not here: the PCGen data (scripts/fetch-pcgen-oracle.sh) and the screen-run tools (docs/architecture/getting-started.md).
set -Eeuo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
# shellcheck source=/dev/null
. test-image/versions.env
# A rustup that this script or the box installed must win over an older system cargo.
[ -d "$HOME/.cargo/bin" ] && PATH="$HOME/.cargo/bin:$PATH"

at_least() { [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | head -1)" = "$1" ]; }   # at_least <wanted> <have>
rust_ok() { command -v cargo >/dev/null && at_least "$RUST_VERSION" "$(rustc --version 2>/dev/null | awk '{print $2}')"; }
node_ok() { command -v npm >/dev/null && at_least "${NODE_VERSION%%.*}" "$(node --version 2>/dev/null | tr -d v)"; }
# GCC takes -fuse-ld=mold from 12.1 on.
gcc_ok() { command -v gcc >/dev/null && at_least 12.1 "$(gcc -dumpfullversion)"; }

check() {
  local rc=0
  need() { local what=$1; shift; if "$@" >/dev/null 2>&1; then echo "ok       $what"; else echo "MISSING  $what"; rc=1; fi; }
  need "git, curl, python3 3.11 or newer" eval 'command -v git && command -v curl && python3 -c "import tomllib"'
  need "gcc 12.1 or newer" gcc_ok
  need "mold linker" command -v ld.mold
  need "desktop libraries" pkg-config --exists webkit2gtk-4.1 ayatana-appindicator3-0.1 librsvg-2.0 dbus-1
  need "rust $RUST_VERSION or newer" rust_ok
  need "node ${NODE_VERSION%%.*} or newer, with npm" node_ok
  return "$rc"
}

case "${1:-}" in
  --check) check; exit ;;
  '') ;;
  *) sed -n '2,5p' "${BASH_SOURCE[0]}" >&2; exit 2 ;;
esac

root() { if [ "$(id -u)" = 0 ]; then "$@"; else sudo -n "$@"; fi; }
start=$SECONDS

# A broken extra package source on the box must not stop the setup: the install below is the real test.
root apt-get update -y || echo "cloud_setup.sh: apt-get update failed in part, going on" >&2
root env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
  build-essential mold pkg-config git curl ca-certificates xz-utils python3 python3-yaml file \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libdbus-1-dev patchelf
echo "cloud_setup.sh: packages done at $((SECONDS - start)) s"

if ! rust_ok; then
  if ! command -v rustup >/dev/null; then
    curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
    PATH="$HOME/.cargo/bin:$PATH"
  fi
  rustup toolchain install "$RUST_VERSION" --profile minimal -c clippy -c rustfmt
  rustup default "$RUST_VERSION"
  # The next shell of the session has no new PATH, so put the tools where every shell looks.
  for tool in cargo rustc rustup rustfmt cargo-clippy clippy-driver cargo-fmt; do
    root ln -sf "$(command -v "$tool")" "/usr/local/bin/$tool"
  done
fi
echo "cloud_setup.sh: rust done at $((SECONDS - start)) s"

if ! node_ok; then
  case "$(uname -m)" in x86_64) arch=x64 ;; aarch64) arch=arm64 ;; *) echo "cloud_setup.sh: no Node for $(uname -m)" >&2; exit 1 ;; esac
  dir=$(mktemp -d); trap 'rm -rf "$dir"' EXIT
  tar="node-v${NODE_VERSION}-linux-${arch}.tar.xz"
  curl -fsSL -o "$dir/$tar" "https://nodejs.org/dist/v${NODE_VERSION}/$tar"
  curl -fsSL -o "$dir/sums" "https://nodejs.org/dist/v${NODE_VERSION}/SHASUMS256.txt"
  (cd "$dir" && grep " $tar\$" sums | sha256sum -c -)
  root tar -xJf "$dir/$tar" -C /usr/local --strip-components=1 --no-same-owner --exclude='*.md' --exclude=LICENSE
  hash -r
fi
echo "cloud_setup.sh: node done at $((SECONDS - start)) s"

check
