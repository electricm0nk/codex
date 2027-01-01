#!/usr/bin/env bash
# User tester, cwd = the repo checkout (/opt/src/codex), which is deleted afterwards. Warms the caches CI would fill.
set -Eeuo pipefail
cd "$(dirname "$0")/.."
. /etc/profile.d/codex-test-image.sh

# The pinned PCGen oracle: test input only, kept outside the repo so it survives.
scripts/fetch-pcgen-oracle.sh --dest "$PCGEN_REPO_DIR" --quiet

# Registry fetch and a dependency build in the test profile that .cargo/config.toml sets for CI and local runs.
# shortcut: workspace crates are rebuilt on the first real run (path-keyed); the registry dependencies are not.
export CARGO_TARGET_DIR=/opt/warm/codex/target
cargo fetch --locked
cargo test --no-run --locked --workspace
(cd apps/desktop/src-tauri && CARGO_TARGET_DIR=/opt/warm/codex/desktop-target cargo fetch --locked \
  && CARGO_TARGET_DIR=/opt/warm/codex/desktop-target cargo test --no-run --locked)

# npm ci leaves the package cache in ~/.npm; node_modules goes away with /opt/src.
(cd apps/desktop && npm ci)

sccache --show-stats
