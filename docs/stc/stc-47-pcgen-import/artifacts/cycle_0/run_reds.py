#!/usr/bin/env python3
"""Run the lead's RED checks on the current tree (read-only) and write reds.json.

    python3 -I <package>/artifacts/cycle_0/run_reds.py [card ...]     (from any folder; rows run at the repo root)
Each row of red_checks.tsv is `card<TAB>kind<TAB>command<TAB>note`; `#` lines are comments. A check must exit
non-zero BEFORE its card is dispatched (workflow-instruction.md §2.2); the wave script refuses a card whose
recorded exit is 0 and a card with no recorded RED. As in STC-46, these are cheap checks: no row runs cargo or a
long run. kind `proxy` checks the RED's cause without its cargo test; kind `precondition` needs an earlier card's
output and fails today for that reason. The dispatched agent still runs the card's full acceptance command first.
reds.json is what the lead passes to the script as `args.reds`. Prints a Markdown table for progress.md
`## Dispatch log`; exits 1 if any check exited 0 or ran past its 120 s limit.
"""
import json
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[4]  # <repo>/docs/stc/<package>/artifacts/cycle_0
want = set(sys.argv[1:])
reds = json.loads((HERE / "reds.json").read_text()) if want and (HERE / "reds.json").exists() else {}
zero, slow, kinds = [], [], {}
for row in (HERE / "red_checks.tsv").read_text().splitlines():
    if not row or row.startswith("#"):
        continue
    card, kind, cmd, note = row.split("\t")
    if want and card not in want:
        continue
    try:
        p = subprocess.run(["bash", "-c", cmd], cwd=ROOT, capture_output=True, text=True, timeout=120)
        code, out = p.returncode, (p.stdout + p.stderr).strip().splitlines()
    except subprocess.TimeoutExpired:
        code, out = None, ["timed out after 120 s: not a RED"]
        slow.append(card)
    line = out[-1][:160] if out else "(no output: the thing the check looks for is absent)"
    reds[card] = {"cmd": cmd, "exit": code, "line": line, "kind": kind}
    kinds[kind] = kinds.get(kind, 0) + 1
    if code == 0:
        zero.append(card)
    print(f"| {card} | {kind} | `{cmd.replace('|', chr(92) + '|')}` | {code} | {line.replace('|', chr(92) + '|')} |")
(HERE / "reds.json").write_text(json.dumps(reds, indent=1, ensure_ascii=False) + "\n")
ran = len(want) or len(reds)
print(f"{ran} checks run ({', '.join(f'{v} {k}' for k, v in sorted(kinds.items()))}); {ran - len(zero) - len(slow)} non-zero, "
      f"{len(zero)} exited 0: {zero}; {len(slow)} timed out: {slow}; reds.json holds {len(reds)}", file=sys.stderr)
sys.exit(1 if zero or slow else 0)
