#!/usr/bin/env python3
"""Run the lead's cheap RED checks on the current tree (read-only) and write reds.json.

    python3 -I docs/stc/stc-45-abilities-feedback/artifacts/cycle_0/run_reds.py [card ...]
Each row of red_checks.tsv is `card<TAB>command`. A check must exit non-zero BEFORE its card is dispatched
(workflow-instruction.md §2.2); the run script refuses a card whose recorded exit is 0. These are cheap
checks of the pre-change tree; the dispatched agent still runs the card's full acceptance command first.
Prints a Markdown table for progress.md `## Dispatch log`, and exits 1 if any check exited 0.
"""
import json
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).parent
want = set(sys.argv[1:])
reds, zero = (json.loads((HERE / "reds.json").read_text()) if want else {}), []  # named cards: merge into the file
for row in (HERE / "red_checks.tsv").read_text().splitlines():
    card, cmd = row.split("\t", 1)
    if want and card not in want:
        continue
    p = subprocess.run(["bash", "-c", cmd], capture_output=True, text=True)
    out = (p.stdout + p.stderr).strip().splitlines()
    line = out[-1][:160] if out else "(no output: the thing the check looks for is absent)"
    reds[card] = {"cmd": cmd, "exit": p.returncode, "line": line}
    if p.returncode == 0:
        zero.append(card)
    print(f"| {card} | `{cmd.replace('|', chr(92) + '|')}` | {p.returncode} | {line.replace('|', chr(92) + '|')} |")
(HERE / "reds.json").write_text(json.dumps(reds, indent=1) + "\n")
print(f"{len(want) or len(reds)} checks run, {len(zero)} exited 0: {zero}; reds.json holds {len(reds)}", file=sys.stderr)
sys.exit(1 if zero else 0)
