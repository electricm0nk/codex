#!/usr/bin/env python3
"""Generate workflow.js from kanban.md, epic-breakdown.md and workflow-instruction.md.

Run from the repo root before EVERY run (workflow-instruction.md §2.2):
    python3 -I docs/stc/stc-44-test-and-package-hygiene/artifacts/cycle_0/gen_workflow.py
Self-check: the card count in the script equals the board's row count, and every
card has an epic-breakdown section.
"""
import json
import pathlib
import re
import sys

PKG = pathlib.Path("docs/stc/stc-44-test-and-package-hygiene")
OUT = PKG / "artifacts/cycle_0/workflow.js"

PHASES = {
    "C": "C — package and chores",
    "E0": "E0 — measure, guards first",
    "E1": "E1 — faster test and release process",
    "E2": "E2 — operator samples",
    "E3": "E3 — evaluate, prune, rename, inventory",
    "E4": "E4 — code does not name packages",
    "E5": "E5 — closure",
}


def cards():
    out = []
    for line in (PKG / "kanban.md").read_text().splitlines():
        if not re.match(r"\| (C|E)[0-9]", line):
            continue
        c = [x.strip() for x in line.split("|")]
        cid = c[1]
        epic = "C" if cid.startswith("C") else cid.split(".")[0]
        out.append({
            "id": cid, "title": c[2], "tier": c[3], "status": c[4],
            "deps": [] if c[5] == "—" else [d.strip() for d in c[5].split(",")],
            "lane": c[6], "cargo": c[7], "gate": c[8] == "gate",
            "phase": PHASES[epic], "row": line,
        })
    return out


def sections():
    text = (PKG / "epic-breakdown.md").read_text()
    parts = re.split(r"^### ", text, flags=re.M)[1:]
    sec = {}
    for p in parts:
        cid = p.split(" ", 1)[0]
        body = re.split(r"^## ", p, flags=re.M)[0]
        sec[cid] = "### " + body.strip()
    return sec


def instruction_blocks():
    wi = (PKG / "workflow-instruction.md").read_text()
    prefix = re.search(r"```text\n(ENVIRONMENT.*?)```", wi, flags=re.S).group(1)
    proc = re.search(r"^## 6\. Per-cycle procedure.*?(?=^## 7\. )", wi, flags=re.S | re.M).group(0)
    return prefix, proc


def main():
    cs = cards()
    sec = sections()
    missing = [c["id"] for c in cs if c["id"] not in sec]
    if missing:
        sys.exit(f"cards with no epic-breakdown section: {missing}")
    for c in cs:
        c["section"] = sec[c["id"]]
    prefix, proc = instruction_blocks()
    receipt = (PKG / "receipts.md").read_text().split("## 2. Per-cycle receipt", 1)[1]
    tmpl = (PKG / "artifacts/cycle_0/workflow.template.js").read_text()
    phases = ",\n".join(f"    {{ title: {json.dumps(t)} }}" for t in PHASES.values())
    js = (tmpl.replace("/*PHASES*/", phases)
              .replace("/*CARDS*/", json.dumps(cs, indent=1, ensure_ascii=False))
              .replace("/*PREFIX*/", json.dumps(prefix))
              .replace("/*PROCEDURE*/", json.dumps(proc))
              .replace("/*RECEIPT*/", json.dumps(receipt)))
    OUT.write_text(js)
    n = len(cs)
    print(f"wrote {OUT}: {n} cards")


if __name__ == "__main__":
    main()
