#!/usr/bin/env python3
"""Print the STC-50 book table (one row per lane) from the pinned PCGen data and the book table.

Run from the repo root: python3 docs/stc/stc-50-remaining-pf-books-in-lanes/artifacts/book_table.py
Reads $PCGEN_CORPUS_ROOT (default ~/workspace/repos/pcgen/data) and BOOK_DIRS in
crates/codex-ingest/src/pcgen_import/system_books.rs. Prints the markdown rows on stdout and the totals on stderr.
A lane is a folder <kind>/<book> under pathfinder/paizo not in BOOK_DIRS; an adventure path folder gives one lane
per part sub-folder (never _pfs); gamemastery_cards is out (intake ruling 9). Sizes count .lst lines, _pfs left out.
"needs" are the PRECAMPAIGN INCLUDES= names that resolve to another lane. Batches: player and setting books first,
then adventure path parts, ordered by dependency level, then path; 10 per batch, the last adventure batch takes 11.
"""
import glob, os, re, sys

D = os.environ.get("PCGEN_CORPUS_ROOT", os.path.expanduser("~/workspace/repos/pcgen/data"))
src = open("crates/codex-ingest/src/pcgen_import/system_books.rs").read()
table = src[src.index("pub const BOOK_DIRS"):]
table = table[: table.index("]);")]
held = set(re.findall(r'"(pathfinder/[^"]+)"', table))
folders = sorted(os.path.relpath(p, D) for p in glob.glob(D + "/pathfinder/paizo/*/*") if os.path.isdir(p))
untouched = [f for f in folders if f not in held]

units = []
for f in untouched:
    kind = f.split("/")[2]
    if kind == "gamemastery_cards":
        continue
    if kind == "adventure_path":
        for p in sorted(os.listdir(os.path.join(D, f))):
            if p != "_pfs" and os.path.isdir(os.path.join(D, f, p)):
                units.append((f + "/" + p, "adventure path part", f.split("/")[3] + "_" + p))
    else:
        units.append((f, "player" if kind == "player_companion" else "setting", f.split("/")[3]))

def lst_lines(u):
    n = 0
    for r, ds, fs in os.walk(os.path.join(D, u)):
        ds[:] = [d for d in ds if d != "_pfs"]
        n += sum(sum(1 for _ in open(os.path.join(r, x), errors="replace")) for x in fs if x.endswith(".lst"))
    return n

campaign = {}
for p in glob.glob(D + "/pathfinder/**/*.pcc", recursive=True):
    if "/_pfs/" not in p:
        for line in open(p, errors="replace"):
            if line.startswith("CAMPAIGN:"):
                campaign[line[9:].strip()] = os.path.relpath(os.path.dirname(p), D)

paths = {u for u, _, _ in units}
rows = {}
for u, kind, bid in units:
    inc = set()
    for p in glob.glob(os.path.join(D, u, "*.pcc")):
        for line in open(p, errors="replace"):
            if line.startswith("PRECAMPAIGN:"):
                inc |= {i.strip() for i in re.findall(r"INCLUDES=([^,|\]]+)", line)}
    rows[u] = dict(u=u, kind=kind, id=bid, n=lst_lines(u), needs=sorted(campaign[i] for i in inc if campaign.get(i) in paths))

level = {}
def lvl(u):
    if u not in level:
        level[u] = 1 + max((lvl(d) for d in rows[u]["needs"]), default=-1)
    return level[u]

ps = sorted((r for r in rows.values() if r["kind"] != "adventure path part"), key=lambda r: (lvl(r["u"]), r["u"]))
ap = sorted((r for r in rows.values() if r["kind"] == "adventure path part"), key=lambda r: (lvl(r["u"]), r["u"]))
for i, r in enumerate(ps):
    r["b"] = i // 10 + 1
last = max(r["b"] for r in ps)
for i, r in enumerate(ap):
    r["b"] = last + 1 + min(i // 10, 3)

ids = [r["id"] for r in rows.values()]
assert len(ids) == len(set(ids)), "two lanes share an id"
assert not set(ids) & set(os.listdir("data/corpus")), "a lane id is a held corpus folder"
assert all(rows[d]["b"] <= r["b"] for r in rows.values() for d in r["needs"]), "a book needs one from a later batch"

for i, r in enumerate(ps + ap, 1):
    needs = ", ".join(rows[d]["id"] for d in r["needs"]) or "-"
    print(f"| {i} | {r['id']} | `{r['u']}` | {r['kind']} | {r['n']} | {needs} | {r['b']} |")
print(f"untouched folders {len(untouched)}; lanes {len(rows)} = player and setting {len(ps)} + adventure path parts {len(ap)}; "
      f"batches {max(r['b'] for r in rows.values())}; .lst lines {sum(r['n'] for r in rows.values())}", file=sys.stderr)
