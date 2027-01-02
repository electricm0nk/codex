#!/usr/bin/env python3
"""Check card-plan.json against the repo, or print its tables. Run from the repo root.

usage: plan_check.py check            exit 1 on a fault: an unknown wait, a wait cycle, a one-sided collision,
                                      an owned file that does not exist, a file held by two cards with no order
       plan_check.py map              the parallel and serial map, as a markdown table
       plan_check.py cards            every card, as markdown
       plan_check.py breakdown-check  exit 1 when epic-breakdown.md does not hold the text of `map` and `cards`
"""
import json, os, sys, glob

HERE = os.path.dirname(__file__)
P = json.load(open(os.path.join(HERE, "card-plan.json")))
CARDS = [c for e in P["epics"] for c in e["cards"]]
BY = {c["id"]: c for c in CARDS}


def waits_all(cid, seen=()):
    out = set()
    for w in BY[cid]["depends_on"]:
        if w in seen: raise SystemExit(f"wait cycle at {cid} -> {w}")
        out |= {w} | waits_all(w, seen + (cid,))
    return out


def check():
    bad = []
    serial = {s["file"].split(" ")[0]: s["cards"] for s in P["serial_files"]}
    made = {f for c in CARDS for f in c["new_files"]}
    package = "docs/stc/" + P["package"] + "/"
    owners = {}
    for c in CARDS:
        for w in c["depends_on"] + c["collides_with"]:
            if w not in BY: bad.append(f"{c['id']}: unknown card {w}")
        for w in c["collides_with"]:
            if w in BY and c["id"] not in BY[w]["collides_with"] and c["id"] not in waits_all(w) and w not in waits_all(c["id"]):
                bad.append(f"{c['id']}: collision with {w} is one-sided and no wait orders them")
        for f in c["owned_files"]:
            path = f.split(" ")[0]
            # a file another card makes, or a package doc the package build writes, may not exist yet
            if not (glob.glob(path) or path in made or path.startswith(package)):
                bad.append(f"{c['id']}: owned file not in the repo: {path}")
            owners.setdefault(path, []).append(c["id"])
        for f in c["new_files"]:
            if os.path.exists(f): bad.append(f"{c['id']}: new file exists already: {f}")
    for path, ids in owners.items():
        listed = serial.get(path, [])
        if len(ids) > 1 and not (set(ids) <= set(listed) or any(x.startswith(("every", "the lead")) for x in listed)):
            bad.append(f"{path}: held by {ids}, with no serial_files order for all of them")
    for c in CARDS: waits_all(c["id"])
    for o in P["open_for_operator"]:
        if len(o["options"]) > 3: bad.append(f"{o['id']}: more than 3 options")
        for c in o["cards"]:
            if c not in BY: bad.append(f"{o['id']}: unknown card {c}")
    n = P["card_count"]["all"]
    if n != len(CARDS): bad.append(f"card_count.all {n} is not {len(CARDS)}")
    print("\n".join(bad) or f"ok: {len(CARDS)} cards, {len(P['serial_files'])} serial files, {len(P['open_for_operator'])} operator questions")
    return 1 if bad else 0


def parallel(c):
    if c["collides_with"] and not c["depends_on"]: return "yes, but one at a time with " + ", ".join(c["collides_with"])
    if not c["depends_on"]: return "yes-always"
    return "yes-after-" + c["depends_on"][-1] if not c["collides_with"] else "no: after " + c["depends_on"][-1] + ", one at a time with " + ", ".join(c["collides_with"])


def table():
    out = ["| Epic / Cycle | Parallel? | Tier | Notes |", "|---|---|---|---|"]
    for e in P["epics"]:
        out.append(f"| **{e['id']}: {e['title']}** ({e['goal']}) | | | |")
        for c in e["cards"]:
            waits = ", ".join(c["depends_on"]) or "nothing"
            out.append(f"| {c['id']} {c['title']} | {parallel(c)} | {c['tier']} | {c['size']}; waits for {waits}; serves {', '.join(c['serves'])} |")
    return "\n".join(out)


def cards_md():
    out = []
    for e in P["epics"]:
        out += [f"### {e['id']}: {e['title']}", ""]
        for c in e["cards"]:
            out += [f"#### {c['id']} {c['title']}", "",
                    f"- **Serves:** {', '.join(c['serves'])}. **Size:** {c['size']}. **Tier:** {c['tier']}. **Group:** {c['group']}.",
                    f"- **Waits for:** {', '.join(c['depends_on']) or 'nothing'}. **Never at the same time as:** {', '.join(c['collides_with']) or 'no card'}.",
                    "- **Done when:**"]
            out += [f"  {i}. {x}" for i, x in enumerate(c["done_when"], 1)]
            out += ["- **Owned files:**"] + [f"  - `{f.split(' ')[0]}`" + (" " + f.split(" ", 1)[1] if " " in f else "") for f in c["owned_files"]]
            out += [f"  - `{f}` (new)" for f in c["new_files"]]
            out += ["- **Tests:**"] + [f"  - {t}" for t in c["tests"]]
            if c["must_not_touch"]: out.append("- **Must not touch:** " + "; ".join(c["must_not_touch"]) + ".")
            if c["notes"]: out.append("- **Notes:** " + c["notes"])
            out.append("")
    return "\n".join(out)


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else "check"
    if cmd == "check": sys.exit(check())
    if cmd == "map": print(table())
    if cmd == "cards": print(cards_md())
    if cmd == "breakdown-check":
        text = open(os.path.join(HERE, "..", "..", "epic-breakdown.md")).read()
        miss = [n for n, part in (("map", table()), ("cards", cards_md())) if part.strip() not in text]
        print("stale: " + ", ".join(miss) if miss else "ok: epic-breakdown.md holds the map and the cards of card-plan.json")
        sys.exit(1 if miss else 0)
