#!/bin/bash
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR=/home/ubuntu/cargo-target/stc44-speed
L=/home/ubuntu/cargo-target/stc44-speed-logs/e14
T=/home/ubuntu/workspace/repos/codex/.worktrees/stc44-speed
stampit() { while IFS= read -r l; do printf '%s %s\n' "$(date +%s.%N)" "$l"; done; }
run() { # name dir cmd...
  local n=$1 d=$2; shift 2
  echo "$n cargo_before=$(pgrep -x cargo | awk 'END{print NR}') target_empty=$( [ -z "$(ls -A $CARGO_TARGET_DIR 2>/dev/null)" ] && echo yes || echo no) sha=$(git -C $T rev-parse HEAD) start=$(date +%s.%N)" >> $L/meta.txt
  ( cd "$d" && "$@" ) 2>&1 | stampit > $L/$n.log
  echo "$n exit=${PIPESTATUS[0]} end=$(date +%s.%N)" >> $L/meta.txt
}
( while sleep 15; do echo "$(date +%s) $(pgrep -x cargo | awk 'END{print NR}')"; done ) > $L/cargo-samples.txt &
S=$!
run root $T cargo nextest run --locked --workspace --no-fail-fast --color never
run desktop $T/apps/desktop/src-tauri cargo nextest run --locked --no-fail-fast --color never
kill $S
echo done >> $L/meta.txt
