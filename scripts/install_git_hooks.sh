#!/bin/bash
# Install the name-guard pre-push hook into the hooks folder shared by every worktree.
# Usage: install_git_hooks.sh 'refs/heads/a refs/heads/b/*'  (the ref globs to guard; stored in git config codex.guardedRefs).
# Refuses (exit 1) when core.hooksPath is set or any other non-sample hook exists. Idempotent.
set -u
refs="${1:?usage: install_git_hooks.sh '<ref globs>'}"
src="$(cd "$(dirname "$0")" && pwd)/git-hooks/pre-push"
common=$(git rev-parse --git-common-dir) || exit 1
hooks="$(cd "$common" && pwd)/hooks"
if [ -n "$(git config --get core.hooksPath)" ]; then echo "install_git_hooks: core.hooksPath is set; not touching it" >&2; exit 1; fi
mkdir -p "$hooks"
other=$(ls "$hooks" | grep -v '\.sample$' | grep -vx pre-push)
if [ -n "$other" ]; then echo "install_git_hooks: foreign hook(s) present: $other" >&2; exit 1; fi
if [ -f "$hooks/pre-push" ] && ! grep -q '^# name-guard pre-push hook' "$hooks/pre-push"; then
  echo "install_git_hooks: a foreign pre-push exists; not replacing it" >&2; exit 1
fi
git config --local codex.guardedRefs "$refs" && install -m 755 "$src" "$hooks/pre-push" && echo "installed $hooks/pre-push"
