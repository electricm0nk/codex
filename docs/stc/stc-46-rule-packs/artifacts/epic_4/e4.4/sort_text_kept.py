"""Sort Pack A's text-kept effects that target an engine value into: out of reach at creation, or in reach.

Usage: python3 sort_text_kept.py <pack repo dir>
Prints counts, kinds, extra-key sets and reason words only (no record name, text or number of the pack).

The population is the E4.MC count: every `effects_draft0` entry that the pack's own converter
(`scripts/to_rules_1.py` `rules_effect`) refuses and whose `target` is a key of the map's `value_names`.

A record is IN REACH at creation (D-14: the 7 creation steps, no growth) when any of:
  pick   - a creation step's `pick_list` piece names it in its `from` list;
  sheet  - a `sheet_field` record points at it (it is printed on every sheet);
  level1 - it is a `feature` or `mutation` of level <= the archetype level at creation, listed in an archetype's
           `features` (every archetype is on step 3's pick list) or, for a mutation, of that level.
Otherwise it is OUT OF REACH, with the reason: `node-not-on-pick-list` (a constellation node the 1-point
pick list does not name), `level-above-creation`, or `no-pointer` (no record and no step names it).
"""
import collections
import glob
import json
import os
import sys

ARCHETYPE_LEVEL_AT_CREATION = 1  # step 3 `archetype_level_ups`: the first one is at the start of the first threat level


def walk(x):
    if isinstance(x, dict):
        for v in x.values():
            yield from walk(v)
        yield x
    elif isinstance(x, list):
        for v in x:
            yield from walk(v)


def main(root):
    sys.path.insert(0, os.path.join(root, "scripts"))
    import to_rules_1

    names = json.load(open(os.path.join(root, "rules-1.0-map.json")))["value_names"]
    data = {}
    for f in glob.glob(os.path.join(root, "src", "*.json")):
        recs = json.load(open(f))
        if isinstance(recs, list):
            data[os.path.basename(f)[:-5]] = recs

    steps = data["creation_step"]
    assert len(steps) == 7, len(steps)
    picked = set()
    for s in steps:
        for p in s.get("pieces") or []:
            if p.get("piece") == "pick_list" and isinstance(p.get("from"), list):
                picked |= {(r["kind"], r["name"]) for r in p["from"]}
    cp = [s["budgets"]["constellation_points"] for s in steps if "constellation_points" in (s.get("budgets") or {})]
    sheet = {(f["record"]["kind"], f["record"]["name"]) for f in data["sheet_field"] if isinstance(f.get("record"), dict)}
    in_archetype = {("feature", f["name"]) for a in data["archetype"] for f in a.get("features") or [] if isinstance(f, dict)}
    named = collections.Counter()  # every string value of every record but its own name
    for recs in data.values():
        for r in recs:
            for d in walk(r):
                for key, v in d.items():
                    vals = v if isinstance(v, list) else [v]
                    for x in vals:
                        if isinstance(x, str) and not (d is r and key == "name"):
                            named[x] += 1

    rows = []
    held = set()
    for k, recs in sorted(data.items()):
        for r in recs:
            es = [e for e in r.get("effects_draft0") or []
                  if to_rules_1.rules_effect(e, names) is None and e.get("target") in names]
            if not es:
                continue
            key = (k, r["name"])
            held.add(key)
            lvl = r.get("level")
            if key in picked:
                outcome, why = "in-reach", "pick"
            elif key in sheet:
                outcome, why = "in-reach", "sheet"
            elif k in ("feature", "mutation") and isinstance(lvl, int) and lvl <= ARCHETYPE_LEVEL_AT_CREATION \
                    and (k == "mutation" or key in in_archetype):
                outcome, why = "in-reach", "level1"
            elif k == "constellation_node":
                outcome, why = "out-of-reach", "node-not-on-pick-list"
            elif isinstance(lvl, int) and lvl > ARCHETYPE_LEVEL_AT_CREATION:
                outcome, why = "out-of-reach", "level-above-creation"
            elif named[r["name"]] == 0:
                outcome, why = "out-of-reach", "no-pointer"
            else:
                outcome, why = "in-reach", "named-elsewhere"
            for e in es:
                extra = "+".join(sorted(set(e) - {"op", "target", "value"}))
                rows.append((outcome, why, k, extra))

    print(f"creation steps: {len(steps)}; constellation points at creation: {cp}; pick-list entries: {len(picked)}")
    print(f"entries: {len(rows)}; records: {len(held)}")
    print("records by kind:", dict(sorted(collections.Counter(k for k, _ in held).items())))
    for label, idx in (("by outcome", (0,)), ("by outcome, reason", (0, 1)),
                       ("by outcome, kind, extra key", (0, 2, 3)), ("by kind, extra key", (2, 3))):
        print(f"== {label}")
        for t, n in sorted(collections.Counter(tuple(r[i] for i in idx) for r in rows).items()):
            print("  " + " | ".join(t), n)


if __name__ == "__main__":
    main(sys.argv[1])
