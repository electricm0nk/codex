#!/usr/bin/env python3
"""Write workflow.js from kanban.md (the source of truth), workflow.template.js and workflow-instruction.md.

    python3 -I artifacts/cycle_0/gen_workflow.py            (from the package folder, or by any path)
    git show origin/tranche-47:<package>/kanban.md | python3 -I gen_workflow.py --rows

Default: read the board, cross-check it against spine.json (the planner's handoff), bind the §2.1 prefix
(<base>), take the stage texts of §6 and §6.1, and write workflow.js with EXPECT, the generated card list.
`--rows`: read a board from stdin and print the JSON the board stage returns (workflow-instruction.md §6.1);
it needs no other file, so the board agent runs it from its handoff folder.
Both modes exit non-zero on a tier, lane, cargo, token or plan value outside its list, a duplicate id, a
dependency that is not a board row, or a dependency cycle.
"""
import json
import pathlib
import re
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
PKG = HERE.parent.parent
OUT = HERE / "workflow.js"
TIERS = ["lead", "fable", "opus", "sonnet", "haiku"]
LANES = ["main", "inst-a", "inst-b", "cmp", "spells", "mix", "hubimport", "ingest", "names", "books", "monster",
         "sf-sheet", "sf-drone", "skills", "traits", "engine", "builds"]
CARGO = ["none", "root", "desktop", "all"]
CARD_TOKENS = ["hub", "adapter", "sheet", "map", "classcore", "data", "print", "builds", "gate"]
FOLD_TOKENS = ["diff", "sfcensus"]
PLAN = {"—": None, "fable": "fable"}
# tranche-47's first commit past origin/develop (workflow-instruction.md §9 (b)):
#   git rev-list --reverse origin/develop..origin/tranche-47 | head -1
BASE = "b7de7a56a51e1f9c04460459fa655881eff0f9f6"


def fail(msg):
    sys.exit("gen_workflow: " + msg)


def parse(board_text):
    """The board rows, checked. Same parse for --rows and for EXPECT, so the two compare field for field."""
    rows = []
    for line in board_text.splitlines():
        if not re.match(r"\| (C|E)[0-9]", line):
            continue
        c = [x.strip() for x in line.split("|")]
        if len(c) != 13:
            fail(f"row {c[1]} has {len(c) - 2} columns, not 11")
        cid, tier, status, deps, lane, cargo, toks, run, plan = c[1], c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10]
        held, fold = [], None
        for t in ([] if toks == "—" else [x.strip() for x in toks.split(",")]):
            if t.endswith("(fold)") and t[:-6].strip() in FOLD_TOKENS and fold is None:
                fold = t[:-6].strip()
            elif t in CARD_TOKENS:
                held.append(t)
            else:
                fail(f"row {cid}: token {t!r} is not in {CARD_TOKENS} or a fold token {FOLD_TOKENS}")
        if tier not in TIERS:
            fail(f"row {cid}: tier {tier!r} is not in {TIERS}")
        if lane not in LANES:
            fail(f"row {cid}: lane {lane!r} is not in the 17 lanes")
        if cargo not in CARGO:
            fail(f"row {cid}: cargo {cargo!r} is not in {CARGO}")
        if plan not in PLAN:
            fail(f"row {cid}: plan {plan!r} is not '—' or 'fable'")
        rows.append({
            "id": cid, "tier": tier, "status": status, "lane": lane, "cargo": cargo,
            "tokens": [t for t in CARD_TOKENS if t in held],  # TOKEN_ORDER, the script's lock order
            "deps": [] if deps == "—" else [d.strip() for d in deps.split(",")],
            "fold": fold, "run": run, "planTier": PLAN[plan], "row": line,
        })
    ids = [r["id"] for r in rows]
    dup = sorted({i for i in ids if ids.count(i) > 1})
    if dup:
        fail(f"duplicate ids: {dup}")
    missing = [(r["id"], d) for r in rows for d in r["deps"] if d not in ids]
    if missing:
        fail(f"dependencies that are not board rows: {missing}")
    deps = {r["id"]: r["deps"] for r in rows}
    state = {}

    def visit(i, path):
        if state.get(i) == 1:
            fail("dependency cycle: " + " -> ".join(path + [i]))
        if state.get(i) == 2:
            return
        state[i] = 1
        for d in deps[i]:
            visit(d, path + [i])
        state[i] = 2

    for i in ids:
        visit(i, [])
    return rows


def rows_mode():
    rows = parse(sys.stdin.read())
    out = [{k: r[k] for k in ("id", "tier", "lane", "cargo", "tokens", "deps", "status", "row")} for r in rows]
    print(json.dumps({"rowCount": len(out), "rows": out}, ensure_ascii=False))


def cross_check(rows, spine):
    """kanban.md wins; any difference from spine.json stops generation, naming the row and the field."""
    cards = {c["id"]: c for c in spine["cards"]}
    if [r["id"] for r in rows] != [c["id"] for c in spine["cards"]]:
        fail("kanban.md and spine.json list different ids or a different order")
    for r in rows:
        s = cards[r["id"]]
        stoks = [t for t in s["tokens"] if t not in FOLD_TOKENS]
        sfold = [t for t in s["tokens"] if t in FOLD_TOKENS]
        pairs = {"tier": (r["tier"], s["tier"]), "lane": (r["lane"], s["lane"]), "cargo": (r["cargo"], s["cargo"]),
                 "run": (r["run"], s["run"]), "deps": (r["deps"], s["depends_on"]),
                 "tokens": (sorted(r["tokens"]), sorted(stoks)), "fold": ([r["fold"]] if r["fold"] else [], sfold),
                 "plan": (r["planTier"], s.get("plan_tier"))}
        for k, (a, b) in pairs.items():
            if a != b:
                fail(f"row {r['id']}: {k} is {a!r} on the board and {b!r} in spine.json")
    for lane, order in spine["lanes"].items():
        if [r["id"] for r in rows if r["lane"] == lane] != order:
            fail(f"lane {lane}: board order differs from spine.json lanes")
    if len(rows) != spine["conventions"]["card_count"]:
        fail(f"{len(rows)} board rows, spine says {spine['conventions']['card_count']}")


def instruction():
    wi = (PKG / "workflow-instruction.md").read_text()
    m = re.search(r"### 2\.1 .*?```text\n(ENVIRONMENT.*?)```", wi, flags=re.S)
    if not m or "<base>" not in m.group(1):
        fail("workflow-instruction.md §2.1: no prefix block with <base>")
    prefix = m.group(1).rstrip("\n").replace("<base>", BASE)
    six = re.search(r"^(## 6\. Per-cycle procedure.*?)^### 6\.1 ", wi, flags=re.S | re.M)
    other = re.search(r"^### 6\.1 The other stages\n(.*?)^## 7\. ", wi, flags=re.S | re.M)
    if not six or not other:
        fail("workflow-instruction.md: §6 or §6.1 not found")
    proc = six.group(1).rstrip()
    stages = {
        "build": proc,
        # §6: "The fix stage runs the same nine steps on the refuted points."
        "fix": "YOUR STAGE IS fix: run the nine steps below on the refuted points this prompt names, and return "
               "pointsRead, the number of points you read.\n\n" + proc,
    }
    for b in re.split(r"^- (?=\*\*)", other.group(1), flags=re.M)[1:]:
        names = re.findall(r"\*\*([a-z-]+)\*\*", b.split("(", 1)[0])
        for n in names:
            stages[n] = "- " + b.rstrip()
    want = ["board", "scout", "plan", "refute-criterion", "refute-damage", "fold", "close", "build", "fix"]
    if sorted(stages) != sorted(want):
        fail(f"stage texts found: {sorted(stages)}; wanted {sorted(want)}")
    return prefix, stages


def main():
    if "--rows" in sys.argv:
        return rows_mode()
    rows = parse((PKG / "kanban.md").read_text())
    spine = json.loads((PKG / "spine.json").read_text())
    cross_check(rows, spine)
    got = subprocess.run(["git", "-C", str(PKG), "rev-list", "--reverse", "origin/develop..origin/tranche-47"],
                         capture_output=True, text=True, check=True).stdout.split()
    if not got or got[0] != BASE:
        fail(f"<base> is {BASE[:10]}, but the first commit past origin/develop is {(got or ['none'])[0][:10]}")
    sections = set(re.findall(r"^### ((?:C|E)[0-9][^ ]*) ", (PKG / "epic-breakdown.md").read_text(), flags=re.M))
    nosec = [r["id"] for r in rows if r["id"] not in sections]
    if nosec:
        fail(f"cards with no epic-breakdown.md section: {nosec}")
    prefix, stages = instruction()
    prio = spine["token_priority"]
    order = {r["id"]: n for n, r in enumerate(rows)}
    expect = {}
    for r in rows:
        expect[r["id"]] = {
            "tier": r["tier"], "planTier": r["planTier"], "deps": r["deps"], "lane": r["lane"],
            "laneRank": order[r["id"]],  # lane rank = board order
            "epicDir": "cycle_0" if r["id"].startswith("C") else "epic_" + r["id"][1:].split(".")[0],
            "cargo": r["cargo"], "tokens": r["tokens"],
            # token rank = spine.json token_priority, then board order
            "tokenRank": {t: (prio[t].index(r["id"]) if r["id"] in prio.get(t, []) else 1000 + order[r["id"]])
                          for t in r["tokens"]},
            "fold": r["fold"],
        }
    tmpl = (HERE / "workflow.template.js").read_text()
    marks = ["'/*PREFIX*/'", "{ /*STAGES*/ }", "{ /*BOARD*/ }"]
    for mk in marks:
        if tmpl.count(mk) != 1:
            fail(f"workflow.template.js: {mk} must occur once")
    js = (tmpl.replace(marks[0], json.dumps(prefix, ensure_ascii=False))
              .replace(marks[1], json.dumps(stages, ensure_ascii=False))
              .replace(marks[2], json.dumps(expect, ensure_ascii=False)))
    OUT.write_text(js)
    lead = [r["id"] for r in rows if r["tier"] == "lead"]
    print(f"cross-check: kanban.md equals spine.json on ids, order, tier, lane, cargo, run, deps, tokens, fold, plan, lanes")
    print(f"stages: {len(stages)} texts ({', '.join(sorted(stages))}); <base> = {BASE[:10]}")
    print(f"wrote {OUT.relative_to(PKG)}: {len(rows)} cards, {len(rows) - len(lead)} dispatched, lead {lead}")


if __name__ == "__main__":
    main()
