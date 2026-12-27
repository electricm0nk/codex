#!/usr/bin/env bash
# SD-42 E1.7 (decisions.md §9): PCGen's own export of each import-proof file, through the REAL PCGen
# engine at the pinned oracle. Writes exports/<sample>.txt for PCGen's 7 sample characters, and PCGen's own
# PDF sheet exports/<sample>.pdf for its 4 Pathfinder ones (STC-45 E1.1)
# ($PCGEN_REPO_DIR/code/testsuite/PCGfiles); with --operator, every top-level .pcg of the operator's
# samples folder ($CODEX_OPERATOR_PCG alone when set) to $HOME/workspace/outbox/codex/samples/parity/<stem>.txt,
# never into the repo (decisions.md §10).
# The template is the game mode's totals template (sheet-totals.txt.ftl less its prose lines, or
# sf_parity.txt.ftl) followed by pcg-gear.txt.ftl. A companion file (sf_mechanic_drone) is exported
# alone; Codex refuses it by name (§21 Q-A), and the test reads only its class line.
# The test crates/codex-ingest/tests/pcg_import_parity.rs compares these with Codex's import.
# Usage (repo root): bash scripts/oracle_harness/pcg_import_parity/run.sh [--operator] [<sample> ...]
# ~45 s per file, and as much again for a PDF.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
harness="$(dirname "$here")"
repo="$(git -C "$here" rev-parse --show-toplevel)"
: "${PCGEN_REPO_DIR:=$HOME/workspace/repos/pcgen}"
export PCGEN_REPO_DIR
pin="$(awk -F= '$1=="PCGEN_ORACLE_SHA"{print $2}' "$repo/scripts/pcgen-oracle-pin.env")"
have="$(git -C "$PCGEN_REPO_DIR" rev-parse HEAD)"
[ "$pin" = "$have" ] || { echo "oracle off-pin: $have != $pin" >&2; exit 1; }
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
grep -v '\.DESC=' "$harness/sheet-totals.txt.ftl" | cat - "$here/pcg-gear.txt.ftl" > "$work/pf.ftl"
cat "$harness/sf_parity.txt.ftl" "$here/pcg-gear.txt.ftl" > "$work/sf.ftl"

export_one() { # <pcg> <out>
  local pcg="$1" out="$2" mode=pf
  grep -q '^GAMEMODE:Starfinder' "$pcg" && mode=sf
  bash "$repo/scripts/pcgen-run-character.sh" -c "$pcg" -e "$work/$mode.ftl" -o "$out" >"$work/log" 2>&1 \
    || { echo "$(basename "$pcg") FAILED" >&2; tail -20 "$work/log" >&2; exit 2; }
  grep -q '^pcg.classes=' "$out" || { echo "$out: no pcg.classes= line" >&2; exit 2; }
  echo "$(basename "$pcg") ok -> $out"
  # STC-45 E1.1: PCGen's own PDF sheet beside the export -- the game mode's OUTPUTSHEET DEFAULT.PDF.
  # shortcut: Pathfinder only; PCGen's Starfinder PDF sheet fails at the pin (an XSLT error in its
  # block_hp_defense.xslt), so a Starfinder character has no PDF until that sheet renders.
  [ "$mode" = pf ] || return 0
  local pdf="${out%.txt}.pdf" info="$PCGEN_REPO_DIR/system/gameModes/Pathfinder/miscinfo.lst"
  local sheet; sheet="outputsheets/$(awk -F'|' '/^OUTPUTSHEET:DIRECTORY\|/{print $2}' "$info")/pdf/$(awk -F'|' '/^OUTPUTSHEET:DEFAULT.PDF\|/{print $2}' "$info")"
  bash "$repo/scripts/pcgen-run-character.sh" -c "$pcg" -e "$sheet" -o "$pdf" >"$work/log" 2>&1 \
    || { echo "$(basename "$pcg") PDF FAILED" >&2; tail -20 "$work/log" >&2; exit 2; }
  [ "$(head -c 5 "$pdf")" = "%PDF-" ] || { echo "$pdf: not a PDF" >&2; exit 2; }
  echo "$(basename "$pcg") ok -> $pdf"
}

if [ "${1:-}" = --operator ]; then
  # $CODEX_OPERATOR_PCG, else every top-level .pcg in the samples folder (no name is written here); each
  # export stays beside its file, where crates/codex-ingest/tests/common/operator_samples.rs reads it.
  samples="$HOME/workspace/outbox/codex/samples"
  if [ -n "${CODEX_OPERATOR_PCG:-}" ]; then
    pcgs=("$CODEX_OPERATOR_PCG")
  else
    mapfile -d '' -t pcgs < <(find "$samples" -maxdepth 1 -type f -name '*.pcg' -print0 2>/dev/null | LC_ALL=C sort -z)
  fi
  [ ${#pcgs[@]} -gt 0 ] && [ -f "${pcgs[0]}" ] || { echo "SKIPPED: no operator .pcg at ${CODEX_OPERATOR_PCG:-$samples/*.pcg} (decisions.md §10)"; exit 0; }
  for pcg in "${pcgs[@]}"; do
    mkdir -p "$(dirname "$pcg")/parity"
    export_one "$pcg" "$(dirname "$pcg")/parity/$(basename "$pcg" .pcg).txt"
  done
  exit 0
fi
samples=("$@")
[ ${#samples[@]} -gt 0 ] || samples=(pf_Cleric pf_Paladin pf_Rogue pf_goldielocks sf_mechanic sf_mechanic_drone sf_soldier)
for s in "${samples[@]}"; do
  export_one "$PCGEN_REPO_DIR/code/testsuite/PCGfiles/$s.pcg" "$here/exports/$s.txt"
done
