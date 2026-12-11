#!/usr/bin/env python3
"""Record-level compare of a pack's src/ at two git refs. Prints counts, kinds and field names only.
usage: packdiff.py <repo> <before-ref> <after-ref> [--show]"""
import collections, json, re, subprocess, sys
repo, A, B = sys.argv[1:4]
SHOW = "--show" in sys.argv

def git(*a):
    return subprocess.run(["git", "-C", repo, *a], check=True, capture_output=True, text=True).stdout

def load(ref):
    out = {}
    for f in git("ls-tree", "-r", "--name-only", ref, "src/").split():
        if f.endswith(".json"):
            out[f[4:-5]] = json.loads(git("show", f"{ref}:{f}"))
    return out

a, b = load(A), load(B)
ma, mb = a.pop("MANIFEST"), b.pop("MANIFEST")
layout = b.pop("layout/sheet")
amap = json.loads(git("show", f"{B}:rules-1.0-map.json"))
NAMES = amap["value_names"]

print("== 1. records per kind (file lengths; the manifest's own counts must agree)")
assert {k: len(v) for k, v in a.items()} == ma["kinds"], "before manifest != files"
assert {k: len(v) for k, v in b.items()} == mb["kinds"], "after manifest != files"
print(f"kinds {len(a)} -> {len(b)}; records {sum(map(len, a.values()))} -> {sum(map(len, b.values()))}")
for k in sorted(set(a) | set(b)):
    if len(a.get(k, [])) != len(b.get(k, [])):
        print(f"  {k}: {len(a.get(k, []))} -> {len(b.get(k, []))}")
print("manifest keys removed:", sorted(set(ma) - set(mb)), "added:", sorted(set(mb) - set(ma)),
      "changed:", sorted(k for k in set(ma) & set(mb) if ma[k] != mb[k]))

print("== 2. match every after record to a before record")
pairs, added = [], []
used = collections.defaultdict(set)
for kind, recs in b.items():
    for i, r in enumerate(recs):
        ok = r.get("kind_draft0", kind)
        old = a.get(ok, [])
        pn = r.get("printed_name", r["name"])
        if ok == kind and len(old) == len(recs) and old[i]["name"] == pn:
            j = i
        else:
            c = [j for j, o in enumerate(old) if o["name"] == pn and j not in used[ok]]
            j = c[0] if len(c) == 1 else None
        if j is None:
            added.append((kind, r))
        else:
            used[ok].add(j)
            pairs.append((ok, kind, old[j], r))
removed = [(k, i) for k, v in a.items() for i in range(len(v)) if i not in used[k]]
print(f"matched {len(pairs)}; added {len(added)}: {collections.Counter(k for k, _ in added)}; removed {len(removed)}")
print("moved kind:", collections.Counter((x, y) for x, y, _, _ in pairs if x != y))
print("added records' keys:", [(k, sorted(r)) for k, r in added])

def leaves(o, path=""):
    if isinstance(o, dict):
        for k, v in o.items():
            yield from leaves(v, f"{path}/{k}")
    elif isinstance(o, list):
        for v in o:
            yield from leaves(v, path + "[]")
    else:
        yield path, o

NAME_RE = re.compile(r"[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z0-9_]+)*")
def renamed(s):
    return {NAME_RE.sub(lambda m: NAMES.get(m.group(0), m.group(0)), s)} | set(NAMES.get(s, [])) | ({NAMES[s]} if s in NAMES else set())

# every name any record carried before, and the renamed names (old -> set of new)
before_names = {r["name"] for v in a.values() for r in v}
new_name = collections.defaultdict(set)
for ok, kind, o, n in pairs:
    if o["name"] != n["name"]:
        new_name[o["name"]].add(n["name"])
all_before = collections.Counter(type(v).__name__ + ":" + str(v) for rs in a.values() for r in rs for _, v in leaves(r))
kinds_all = set(a) | set(b)

print("== 3. key-level change per matched record: (kind, key, what) -> records")
tally = collections.Counter()
for ok, kind, o, n in pairs:
    for k in set(o) | set(n):
        if o.get(k, KeyError) == n.get(k, KeyError):
            continue
        if k not in n:
            homes = [k2 for k2 in n if k2 not in o and n[k2] == o[k]]
            if homes:
                what = f"moved whole to {homes[0]}"
            elif k in ("text", "text_only") and not str(o.get("text", "")).strip() and o.get("text_only") is True:
                what = "dropped: text-only with empty text"
            elif o[k] is None:
                what = "dropped: was null"
            else:
                what = "GONE (see 4)"
        elif k not in o:
            froms = [k2 for k2 in o if k2 not in n and o[k2] == n[k]]
            what = f"new key, value moved whole from {froms[0]}" if froms else "new key (see 4 for its values)"
        else:
            what = "value changed (see 4)"
        tally[(kind if ok == kind else f"{ok}->{kind}", k, what)] += 1
for (kind, k, what), c in sorted(tally.items()):
    print(f"  {kind:22} {k:22} {what:45} {c}")
print("records with any change:", sum(1 for ok, kind, o, n in pairs if o != n or ok != kind), "of", len(pairs))

print("== 4. leaf provenance: every scalar in an after record, where did it come from")
prov = collections.Counter(); unexplained = []
for ok, kind, o, n in pairs:
    own = collections.Counter(type(v).__name__ + ":" + str(v) for _, v in leaves(o))
    own_strs = [v for _, v in leaves(o) if isinstance(v, str)]
    own_keys = {p.rsplit("/", 1)[-1].strip("[]") for p, _ in leaves(o)}
    quals = None
    for path, v in leaves(n):
        key = type(v).__name__ + ":" + str(v)
        if own[key]:
            c = "in the same record before"
        elif isinstance(v, str) and any(v in renamed(s) for s in own_strs):
            c = "a value name renamed by the map"
        elif isinstance(v, str) and any(v in new_name[s] for s in own_strs):
            c = "a pointer following a record renamed unique"
        elif path == "/name" and v in new_name[o["name"]] and v.startswith(o["name"] + " (") and \
                all(any(str(x) == q or q in str(x).split() for x in own_strs + [x for _, x in leaves(o)]) for q in v[len(o["name"]) + 2:-1].split()):
            c = "name made unique from the record's own fields"
        elif path == "/kind_draft0" and v == ok:
            c = "the old kind kept"
        elif isinstance(v, str) and (v in kinds_all or v in own_keys):
            c = "a kind or one of the record's own field names"
        elif all_before[key] and isinstance(v, str) and len(v) > 3:
            c = "in another record before"
        else:
            c = "NEW"
            unexplained.append((kind, path, v))
        prov[c] += 1
for c, k in prov.most_common():
    print(f"  {k:7} {c}")
print("NEW by kind and path:")
for (kind, path), c in sorted(collections.Counter((k, p) for k, p, _ in unexplained).items()):
    vals = collections.Counter(repr(v)[:60] for k, p, v in unexplained if (k, p) == (kind, path))
    print(f"  {kind:18} {path:55} {c:5} distinct {len(vals)}" + (f"  {list(vals.most_common(6))}" if SHOW else ""))

print("== 5. leaves lost: a scalar of a before record that is nowhere in its after record")
lost = collections.Counter()
for ok, kind, o, n in pairs:
    new = collections.Counter(type(v).__name__ + ":" + str(v) for _, v in leaves(n))
    new_strs = {v for _, v in leaves(n) if isinstance(v, str)}
    for path, v in leaves(o):
        if not new[type(v).__name__ + ":" + str(v)] and not (isinstance(v, str) and (renamed(v) & new_strs or new_name[v] & new_strs)):
            lost[(kind, path, repr(v)[:40] if SHOW else type(v).__name__)] += 1
for k, c in sorted(lost.items()):
    print("  ", *k, c)
print("lost total:", sum(lost.values()))

print("== 6. the layout: every string in layout/sheet.json")
sf_strs = {v for r in b["sheet_field"] for _, v in leaves(r) if isinstance(v, str)}
lc = collections.Counter()
for path, v in leaves(layout):
    if not isinstance(v, str):
        lc[(path, "number/bool")] += 1
    elif v in sf_strs:
        lc[(path, "a string of a sheet_field record")] += 1
    elif v in kinds_all:
        lc[(path, "a kind")] += 1
    elif any(v == r["name"] for rs in b.values() for r in rs):
        lc[(path, "a record name")] += 1
    else:
        lc[(path, "OTHER" + (": " + repr(v)[:50] if SHOW else ""))] += 1
for k, c in sorted(lc.items()):
    print("  ", *k, c)
