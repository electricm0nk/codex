#!/usr/bin/env python3
"""E2.1 independent re-count and record draw for the ten added books.

Own method, not scripts/book_census.py:
  pcgen side  every .lst row of the book folder, kind by CONTENT where the census goes by
              file name: a CATEGORY:FEAT row of any ability/feat file is a feat; a non-FEAT
              row of an `*abilities_class*` file is a class_feature; `.MOD`/`.FORGET` rows
              are edits, `.COPY=` rows are new records (counted apart).
  held side   every corpus JSON of the book, joined row by row to the PCGen line it names
              (`source.path` + `source.line`), so a count that agrees by luck is caught.
  draw        20 held records per book, random.Random(SEED); name, description, numbers and
              Product Identity read against the PCGen line.

    python3 E2.1-recount.py counts        # one TSV row per book and kind
    python3 E2.1-recount.py join          # held records whose source line does not match
    python3 E2.1-recount.py draw          # the 20-record draw per book
    python3 E2.1-recount.py pi            # every NAMEISPI/DESCISPI row held: redacted?
    python3 E2.1-recount.py pilabels [book ...]   # finding 1
    python3 E2.1-recount.py modrescue     # finding 2
    python3 E2.1-recount.py unresolved    # finding 4
Needs $PCGEN_CORPUS_ROOT (default ~/workspace/repos/pcgen/data) at the pinned oracle.
"""
import json, os, random, re, sys
from collections import Counter, defaultdict

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), *[".."] * 5))
PC = os.environ.get("PCGEN_CORPUS_ROOT", os.path.expanduser("~/workspace/repos/pcgen/data"))
SEED = 20261216
BOOKS = [  # (corpus id, PCGen folder under data/)
    ("adventurers_armory", "pathfinder/paizo/player_companion/adventurers_armory"),
    ("technology_guide", "pathfinder/paizo/campaign_setting/technology_guide"),
    ("monster_hunters_handbook", "pathfinder/paizo/player_companion/monster_hunters_handbook"),
    ("animal_archive", "pathfinder/paizo/player_companion/animal_archive"),
    ("martial_arts_handbook", "pathfinder/paizo/player_companion/martial_arts_handbook"),
    ("advanced_class_origins", "pathfinder/paizo/player_companion/advanced_class_origins"),
    ("occult_origins", "pathfinder/paizo/player_companion/occult_origins"),
    ("haunted_heroes_handbook", "pathfinder/paizo/player_companion/haunted_heroes_handbook"),
    ("heroes_of_golarion", "pathfinder/paizo/player_companion/heroes_of_golarion"),
    ("blood_of_the_beast", "pathfinder/paizo/player_companion/blood_of_the_beast"),
]
KINDS = ("equipment", "feat", "spell", "class", "race", "class_feature")


def rows(folder):
    """Yield (relpath, lineno, first, tokens) for every record row of the book."""
    base = os.path.join(PC, folder)
    for dp, _d, fs in os.walk(base):
        for fn in sorted(fs):
            if not fn.endswith(".lst"):
                continue
            p = os.path.join(dp, fn)
            rel = os.path.relpath(p, PC)
            with open(p, encoding="utf-8", errors="replace") as fh:
                for n, line in enumerate(fh, 1):
                    line = line.rstrip("\r\n")
                    if not line.strip() or line.lstrip().startswith("#"):
                        continue
                    parts = [t for t in line.split("\t") if t != ""]
                    first = parts[0].strip()
                    if re.match(r"^(SOURCE[A-Z]*|CAMPAIGN|GAMEMODE|BOOKTYPE):", first):
                        continue
                    tok = {}
                    for t in parts[1:]:
                        if ":" in t:
                            k, v = t.split(":", 1)
                            tok.setdefault(k.strip(), v)
                    yield rel, n, first, tok


def kind_of(rel, first, tok):
    fn = os.path.basename(rel)
    if "equipmod" in fn:
        return None
    if "equip" in fn:
        return "equipment"
    if "spell" in fn:
        return "spell"
    if "classes" in fn:
        return "class" if first.upper().startswith("CLASS:") else None
    if "races" in fn:
        return None if "companion" in fn else "race"
    if "abilit" in fn or "feat" in fn:
        if "categor" in fn:
            return None
        if tok.get("CATEGORY", "").upper() == "FEAT":
            return "feat"
        if "abilities_class" in fn:
            return "class_feature"
    return None


def pcgen_units(folder):
    out = defaultdict(list)  # kind -> [(rel, n, name, tok)]
    edits = Counter()
    other = Counter()
    for rel, n, first, tok in rows(folder):
        up = first.upper()
        k = kind_of(rel, first, tok)
        if ".MOD" in up or ".FORGET" in up:
            edits[k or "other"] += 1
            continue
        name = first
        if ".COPY=" in up:
            name = first.split("=", 1)[1]
        if k == "class":
            name = first.split(":", 1)[1]
        if k is None:
            other[os.path.basename(rel)] += 1
            continue
        out[k].append((rel, n, name, tok))
    out["class"] = list({u[2]: u for u in reversed(out["class"])}.values())  # distinct CLASS: names
    return out, edits, other


def held(book):
    out = defaultdict(list)
    root = os.path.join(REPO, "data/corpus", book)
    for k in KINDS:
        d = os.path.join(root, k)
        for dp, _ds, fs in os.walk(d):
            if k == "equipment" and "equipmods" in dp.split(os.sep):
                continue
            for fn in fs:
                if fn.endswith(".json"):
                    with open(os.path.join(dp, fn), encoding="utf-8") as fh:
                        out[k].append((os.path.join(dp, fn), json.load(fh)))
    return out


def line_of(rel, n):
    with open(os.path.join(PC, rel), encoding="utf-8", errors="replace") as fh:
        for i, line in enumerate(fh, 1):
            if i == n:
                return line.rstrip("\r\n")
    return None


def cmd_counts():
    print("book\tkind\tpcgen_own\tpcgen_copy\theld_files\theld_joined_to_book_row\theld_from_other_folder")
    for book, folder in BOOKS:
        units, _e, _o = pcgen_units(folder)
        h = held(book)
        keys = {(u[0], u[1]) for k in KINDS for u in units[k]}
        for k in KINDS:
            copies = sum(1 for u in units[k] if ".COPY=" in line_of(u[0], u[1]).split("\t")[0].upper()) if k != "class" else 0
            joined = sum(1 for _p, r in h[k] if (r["source"]["path"], r["source"]["line"]) in keys)
            other = sum(1 for _p, r in h[k] if not r["source"]["path"].startswith(folder + "/"))
            print(f"{book}\t{k}\t{len(units[k]) - copies}\t{copies}\t{len(h[k])}\t{joined}\t{other}")


def cmd_join():
    for book, folder in BOOKS:
        h = held(book)
        bad = []
        for k in KINDS:
            for p, r in h[k]:
                s = r["source"]
                ln = line_of(s["path"], s["line"])
                first = (ln or "").split("\t")[0].strip()
                first = first.split("=", 1)[1] if ".COPY=" in first.upper() else first
                first = first.split(":", 1)[1] if first.upper().startswith("CLASS:") else first
                key = s.get("record_key", "")
                if r.get("codex_generated_name") or key.startswith("Codex-Named Unit"):
                    ok = ln is not None
                else:
                    kt = re.search(r"\tKEY:([^\t]*)", ln or "")
                    ok = key in (first, first.split(".MOD")[0], kt.group(1).strip() if kt else None)
                if not ok:
                    bad.append((k, os.path.relpath(p, REPO), s["path"], s["line"], key, first))
        print(f"## {book}: {len(bad)} held records whose source line names another record")
        for b in bad:
            print("\t".join(map(str, b)))


def desc_of(tok):
    return " ".join(x for x in (tok.get("DESC"), tok.get("BENEFIT"), tok.get("SPROP")) if x)


def norm(s):
    return re.sub(r"[^a-z0-9]+", " ", (s or "").lower()).strip()


def cmd_draw():
    rng = random.Random(SEED)
    for book, folder in BOOKS:
        h = held(book)
        pool = sorted((k, p, r) for k in KINDS for p, r in h[k])
        pick = rng.sample(pool, min(20, len(pool)))
        print(f"## {book} (pool {len(pool)}, seed {SEED})")
        for k, p, r in pick:
            s, d = r["source"], r["data"]
            ln = line_of(s["path"], s["line"]) or ""
            tok = {}
            for t in ln.split("\t")[1:]:
                if ":" in t:
                    a, b = t.split(":", 1)
                    tok.setdefault(a.strip(), b)
            name_pi = tok.get("NAMEISPI", "").upper() == "YES"
            desc_pi = tok.get("DESCISPI", "").upper() == "YES"
            name = d.get("name") or d.get("key")
            first = ln.split("\t")[0].strip()
            name_ok = "redacted" if r.get("codex_generated_name") else ("ok" if norm(first).endswith(norm(name)) or norm(name) in norm(first) else "DIFF")
            pdesc, cdesc = norm(desc_of(tok)), norm(d.get("description"))
            if not pdesc and not cdesc:
                desc_ok = "none-both"
            elif not cdesc:
                desc_ok = "MISSING" if pdesc and not desc_pi else "dropped-pi" if desc_pi else "none"
            elif pdesc and (cdesc[:60] in pdesc or pdesc[:60] in cdesc):
                desc_ok = "ok"
            else:
                desc_ok = "DIFF"
            nums = []
            if k == "equipment":
                c, w = tok.get("COST"), tok.get("WT")
                nums.append(f"COST {c}->{d.get('cost_gp')}")
                nums.append(f"WT {w}->{d.get('weight_lbs')}")
            if k == "spell":
                nums.append(f"level {d.get('level')}")
            pi = f"NAMEISPI={name_pi} DESCISPI={desc_pi} license={r.get('license')} pi_field={r.get('pi_field')} pi_marker={r.get('pi_marker')}"
            pi_ok = "ok"
            if name_pi and not r.get("codex_generated_name"):
                pi_ok = "LEAK-name"
            if desc_pi and cdesc and cdesc != "redacted pi":
                pi_ok = "LEAK-desc"
            if desc_pi and cdesc == "redacted pi":
                desc_ok = "redacted"
            if "%" in (d.get("description") or ""):
                desc_ok += "+placeholder"
            print("\t".join([k, s["path"].split("/")[-1] + ":" + str(s["line"]), name or "", "name:" + name_ok, "desc:" + desc_ok, " ".join(nums), "pi:" + pi_ok, pi]))


def cmd_pi():
    """Every held record whose PCGen line says NAMEISPI/DESCISPI: is the field redacted?"""
    for book, _folder in BOOKS:
        h = held(book)
        n = nl = d = dl = 0
        for k in KINDS:
            for p, r in h[k]:
                ln = (line_of(r["source"]["path"], r["source"]["line"]) or "").upper()
                if "NAMEISPI:YES" in ln:
                    n += 1
                    if not r.get("codex_generated_name"):
                        nl += 1
                        print("NAME-LEAK", os.path.relpath(p, REPO))
                if "DESCISPI:YES" in ln:
                    d += 1
                    desc = (r["data"].get("description") or "")
                    if desc and desc != "[redacted PI]":
                        dl += 1
                        print("DESC-LEAK", os.path.relpath(p, REPO))
        print(f"{book}\tNAMEISPI rows held {n}, not renamed {nl}\tDESCISPI rows held {d}, words kept {dl}")


def _rules(book):
    import glob
    for f in glob.glob(os.path.join(REPO, "data/sheet_rules", book, "**/*.json"), recursive=True):
        try:
            d = json.load(open(f, encoding="utf-8"))
        except Exception:
            continue
        for r in d if isinstance(d, list) else [d]:
            if isinstance(r, dict) and (r.get("provenance") or {}).get("closure_rows"):
                yield f, r


def cmd_pilabels():
    """Finding 1: shipped sheet rules from a NAMEISPI:YES row whose label keeps the PCGen name.
    Pass book ids as extra args to scan other books (default: the ten)."""
    books = sys.argv[2:] or [b for b, _ in BOOKS]
    for book in books:
        pi = leak = 0
        for f, r in _rules(book):
            p, n = r["provenance"]["closure_rows"][0].rsplit(":", 1)
            ln = line_of(p, int(n)) or ""
            if "NAMEISPI:YES" in ln.upper():
                pi += 1
                name = ln.split("\t")[0].strip()
                if name and name.lower() in (r.get("label") or "").lower():
                    leak += 1
                    print("  LEAK", r["id"], "|", r.get("label"), "|", p.split("/")[-1] + ":" + n)
        print(f"{book}\tNAMEISPI-sourced rules {pi}\tlabel keeps the name {leak}")


def cmd_modrescue():
    """Finding 2: held records whose source row is a .MOD row; flags the ones whose target
    key the same book declares (a left-out base) and the ones whose target no PF row declares."""
    allkeys = set()
    for dp, _d, fs in os.walk(os.path.join(PC, "pathfinder")):
        for fn in fs:
            if fn.endswith(".lst"):
                for line in open(os.path.join(dp, fn), encoding="utf-8", errors="replace"):
                    parts = line.rstrip("\n").split("\t")
                    if parts[0] and ".MOD" not in parts[0].upper():
                        allkeys.add(parts[0].strip())
                        for t in parts[1:]:
                            if t.startswith("KEY:"):
                                allkeys.add(t[4:].strip())
    for book, folder in BOOKS:
        decl = {}
        for rel, n, first, tok in rows(folder):
            if ".MOD" not in first.upper() and ".FORGET" not in first.upper():
                decl.setdefault(tok.get("KEY", first).strip(), (os.path.basename(rel), n, tok.get("CATEGORY", "-")))
        for k in KINDS:
            for _p, x in held(book)[k]:
                f0 = (line_of(x["source"]["path"], x["source"]["line"]) or "").split("\t")[0]
                if ".MOD" in f0.upper():
                    key = re.sub(r"^CATEGORY=[^|]*\|", "", f0).rsplit(".MOD", 1)[0].strip()
                    why = "base-in-book " + str(decl[key]) if key in decl else ("TYPO-no-row-declares" if key not in allkeys else "base-in-other-book")
                    print(f"{book}\t{k}\t{x['source']['path'].split('/')[-1]}:{x['source']['line']}\t{key}\t{why}")


def cmd_unresolved():
    """Finding 4: entries the ten books added to _defects/unresolved-references.json since
    origin/develop, by target category, and those whose target key a corpus record holds."""
    import glob, subprocess
    path = "data/sheet_rules/_defects/unresolved-references.json"
    old = set(json.loads(subprocess.run(["git", "-C", REPO, "show", "origin/develop:" + path], capture_output=True, text=True, check=True).stdout))
    new = json.load(open(os.path.join(REPO, path), encoding="utf-8"))
    ten = {b for b, _ in BOOKS}
    added = [x for x in new if x not in old]
    mine = [x for x in added if x.split(":")[0] in ten]
    print(f"develop {len(old)} now {len(new)} added {len(added)} of the ten books {len(mine)}")
    keys = {}
    for f in glob.glob(os.path.join(REPO, "data/corpus/*/**/*.json"), recursive=True):
        if "/_settled/" in f:
            continue
        try:
            r = json.load(open(f, encoding="utf-8"))
        except Exception:
            continue
        if isinstance(r, dict):
            keys.setdefault(((r.get("data") or {}).get("key") or "").strip(), os.path.relpath(f, REPO))
    by = Counter()
    for x in mine:
        tgt = x.split(": ", 1)[1]
        cat, key = tgt.split("|", 1) if "|" in tgt else ("", tgt)
        by[x.split(":")[0], cat] += 1
        if key.strip() in keys:
            print("  HELD", x, "=>", keys[key.strip()])
    for (b, c), v in sorted(by.items()):
        print(f"{b}\t{c}\t{v}")


def cmd_blacklist():
    """Note N2: records whose description is redacted although their PCGen line has no DESCISPI."""
    import glob
    ten = {b for b, _ in BOOKS}
    c = Counter()
    for f in glob.glob(os.path.join(REPO, "data/corpus/*/**/*.json"), recursive=True):
        if "/_settled/" in f:
            continue
        try:
            d = json.load(open(f, encoding="utf-8"))
            s = d["source"]
            ln = line_of(s["path"], s["line"]) or ""
        except Exception:
            continue
        if d.get("pi_field") == "description" and "DESCISPI:YES" not in ln.upper():
            c["ten" if os.path.relpath(f, REPO).split(os.sep)[2] in ten else "other"] += 1
    print(dict(c))

if __name__ == "__main__":
    {"counts": cmd_counts, "join": cmd_join, "draw": cmd_draw, "pi": cmd_pi, "pilabels": cmd_pilabels, "modrescue": cmd_modrescue, "unresolved": cmd_unresolved, "blacklist": cmd_blacklist}[sys.argv[1]]()
