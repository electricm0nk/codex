#!/usr/bin/env bash
# E1.2 evidence tool: rustc's linker driver, timed. Runs `cc` with rustc's arguments (so
# `-fuse-ld=mold` from .cargo/config.toml still applies) and appends one line per link to
# $LINK_LOG: start, end, seconds, exit code, output file.
out=-
prev=
for a in "$@"; do [ "$prev" = -o ] && out=$a; prev=$a; done
start=$(date +%s.%N)
cc "$@"
rc=$?
end=$(date +%s.%N)
printf '%s\t%s\t%.3f\t%s\t%s\n' "$start" "$end" "$(echo "$end - $start" | bc)" "$rc" "$(basename -- "$out")" >>"$LINK_LOG"
exit $rc
