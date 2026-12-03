#!/usr/bin/env python3
"""Generate workflow.js from kanban.md, epic-breakdown.md, workflow-instruction.md and receipts.md.

Run from the repo root before EVERY run (workflow-instruction.md §2.2):
    python3 -I docs/stc/stc-45-abilities-feedback/artifacts/cycle_0/gen_workflow.py [--shards <file in cycle_0>]
The lead's REDs (reds.json, from run_reds.py) and the named shard file are written into the script,
because a script cannot read a file.
Self-check: every board row has an epic-breakdown section, a known tier, lane and cargo value,
and the printed card count is the board's row count.
"""
import json
import pathlib
import re
import sys

PKG = pathlib.Path("docs/stc/stc-45-abilities-feedback")
OUT = PKG / "artifacts/cycle_0/workflow.js"

PHASES = {
    "C": "C — package and chores",
    "E0": "E0 — instruments and censuses",
    "E1": "E1 — test set and comparison",
    "E2": "E2 — counts, adds, picks",
    "E3": "E3 — gear and weapons",
    "E4": "E4 — the import",
    "E5": "E5 — one editor",
    "E6": "E6 — Starfinder, Cyberpunk RED",
    "E8": "E8 — spells",
    "E7": "E7 — closure",
}
TIERS = {"lead", "fable", "opus", "sonnet"}
LANES = {"main", "tests", "engine", "gear", "import", "editor", "systems", "spells"}
TOKENS = {"gate", "hub", "sheet"}
# workflow-instruction.md §2: the cards that write data/ (one at a time).
DATA_CARDS = {"E2.1", "E3.6", "E4.1", "E4.7", "E4.11", "E8.3", "E8.5"}


def cards():
    out = []
    for line in (PKG / "kanban.md").read_text().splitlines():
        if not re.match(r"\| (C|E)[0-9]", line):
            continue
        c = [x.strip() for x in line.split("|")]
        cid = c[1]
        epic = "C" if cid.startswith("C") else cid.split(".")[0]
        tokens = [] if c[8] == "—" else [t.strip() for t in c[8].split(",")]
        bad = (c[3] not in TIERS, c[6] not in LANES, c[7] not in {"no", "1", "all"}, set(tokens) - TOKENS)
        if any(bad):
            sys.exit(f"bad board row {cid}: tier/lane/cargo/gate = {c[3]}/{c[6]}/{c[7]}/{c[8]}")
        out.append({
            "id": cid, "title": c[2], "tier": c[3], "status": c[4],
            "deps": [] if c[5] == "—" else [d.strip() for d in c[5].split(",")],
            "lane": c[6], "cargo": c[7], "tokens": tokens, "data": cid in DATA_CARDS or bool(re.match(r"E4\.13.", cid)),
            "run": c[9], "phase": PHASES[epic], "row": line,
        })
    return out


def sections():
    text = (PKG / "epic-breakdown.md").read_text()
    sec = {}
    for p in re.split(r"^### ", text, flags=re.M)[1:]:
        cid = p.split(" ", 1)[0]
        sec[cid] = "### " + re.split(r"^## ", p, flags=re.M)[0].strip()
    return sec


def instruction_blocks():
    wi = (PKG / "workflow-instruction.md").read_text()
    prefix = re.search(r"```text\n(ENVIRONMENT.*?)```", wi, flags=re.S).group(1)
    proc = re.search(r"^## 6\. Per-cycle procedure.*?(?=^## 7\. )", wi, flags=re.S | re.M).group(0)
    return prefix, proc


def main():
    cs = cards()
    sec = sections()
    ids = {c["id"] for c in cs}
    missing = [c["id"] for c in cs if c["id"] not in sec]
    if missing:
        sys.exit(f"cards with no epic-breakdown section: {missing}")
    unknown = [(c["id"], d) for c in cs for d in c["deps"] if d not in ids]
    if unknown:
        sys.exit(f"dependencies that are not board rows: {unknown}")
    for c in cs:
        c["section"] = sec[c["id"]]
    prefix, proc = instruction_blocks()
    receipt = (PKG / "receipts.md").read_text().split("## 2. Per-cycle receipt", 1)[1]
    if "<!-- end of schema -->" not in receipt:
        sys.exit("receipts.md: the 'end of schema' marker is missing")
    receipt = receipt.split("<!-- end of schema -->", 1)[0]
    tmpl = (PKG / "artifacts/cycle_0/workflow.template.js").read_text()
    phases = ",\n".join(f"    {{ title: {json.dumps(t)} }}" for t in PHASES.values())
    here = PKG / "artifacts/cycle_0"
    reds = json.loads((here / "reds.json").read_text()) if (here / "reds.json").exists() else {}
    shards = json.loads((here / sys.argv[sys.argv.index("--shards") + 1]).read_text()) if "--shards" in sys.argv else {}
    js = (tmpl.replace("/*PHASES*/", phases)
              .replace("/*REDS*/", json.dumps(reds, indent=1))
              .replace("/*SHARDS*/", json.dumps(shards, indent=1, ensure_ascii=False))
              .replace("/*CARDS*/", json.dumps(cs, indent=1, ensure_ascii=False))
              .replace("/*PREFIX*/", json.dumps(prefix))
              .replace("/*PROCEDURE*/", json.dumps(proc))
              .replace("/*RECEIPT*/", json.dumps(receipt)))
    OUT.write_text(js)
    print(f"wrote {OUT}: {len(cs)} cards, {len(reds)} REDs, {sum(len(v['items']) for v in shards.values())} shards")


if __name__ == "__main__":
    main()
