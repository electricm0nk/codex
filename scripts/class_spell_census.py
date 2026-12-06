#!/usr/bin/env python3
"""The class spell list census: for every spellcasting class in our data, the spells PCGen gives the class
and the spells our engine accepts for it, one row per (class, spell, PCGen grant).

  class_spell_census.py --out FILE [--corpus-root DIR] [--repo DIR] [--check]

PCGen side (read from $PCGEN_CORPUS_ROOT/pathfinder, every publisher; `_pfs` overlay folders are skipped):
  * `CLASSES:<List>=<level>[<PRE…>]` on spell lines (base, `.MOD` and `.COPY=` lines; `.CLEAR*` is not
    replayed, it is counted), and `SPELLLEVEL:CLASS|<List>=<level>|<spells>` on any line (an ability or
    archetype adding to a list).
  * A class reads its own name's list plus every list its PCGen `CLASS:` line names in `SPELLLIST:`.
Our side (read from the repo, the same data the engine loads):
  * our_level   = a mirror of `class_spell_levels::class_spell_level` (the static table, then the ARG
                  supplement; Hunter = the Druid/Ranger union up to its ceiling).
  * rule/rule_level = the class's `unmet_<class>_{known_spell,prepared_spell,spellbook,extract}_conditions`
                  and the lookup that rule calls, found by reading the Rust source (a bare `<t>_spell_level`
                  table, or `class_spell_level` through `resolve_prepared_spell_level` /
                  `class_spell_membership_refusal`, followed through one `parse_*` helper).
A spellcasting class is a `data/sheet_rules/*/class/*.json` whose head record declares a `SpellType` fact.

Columns: class spell pcgen_level our_level rule_level rule book our_book base via condition
  book      the PCGen folder of the grant (relative to the corpus root); our_book is our folder for it by
            the mapping table `supersession_register_gate.FileFinder.BOOK_DIRS`, or `none`.
  base      `yes` for an unconditional `CLASSES:`/`.MOD` grant; `no` for a `[PRE…]`, `SPELLLEVEL` or `.COPY` one.
A spell our engine accepts and PCGen never gives the class is a row with pcgen_level `absent` and `-` sides.
Each class ends with a `# count` line carrying the awk command that re-derives it from this file.

--check regenerates and exits 1 when FILE differs (stale), 0 when it is current.
"""

from __future__ import annotations

import argparse
import glob
import json
import os
import re
import sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from supersession_register_gate import FileFinder  # noqa: E402  (the book mapping table)

COLUMNS = ["class", "spell", "pcgen_level", "our_level", "rule_level", "rule", "book", "our_book", "base",
           "via", "condition"]
GROUP = re.compile(r"^(?P<names>[^=\[]+)=(?P<level>\d+)(?:\[(?P<cond>.*)\])?$")
RULE_FN = re.compile(r"\bfn (unmet_([a-z0-9_]+?)_(?:known_spell|prepared_spell|spellbook|extract)_conditions)\s*\(")
CALL = re.compile(r"\b([a-z_][a-z0-9_]*)\s*\(")
VIA_CLASS_SPELL_LEVEL = {"class_spell_membership_refusal", "resolve_prepared_spell_level"}


def split_top(text: str, seps: str) -> list[str]:
    """Split on any of `seps` outside square brackets."""
    out, depth, cur = [], 0, []
    for ch in text:
        if ch == "[":
            depth += 1
        elif ch == "]":
            depth -= 1
        if ch in seps and depth == 0:
            out.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    out.append("".join(cur))
    return out


# ---------------------------------------------------------------- PCGen side
def lst_files(corpus: Path):
    base = corpus / "pathfinder"
    for root, dirs, names in os.walk(base):
        dirs[:] = sorted(d for d in dirs if d != "_pfs")
        for n in sorted(names):
            if n.endswith(".lst"):
                yield Path(root) / n


def read_grants(corpus: Path, stats: dict):
    """-> {list_name_lower: [(spell, level, book, via_kind, cond)]}"""
    grants = defaultdict(list)
    for path in lst_files(corpus):
        book = path.parent.relative_to(corpus).as_posix()
        for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
            if not line or line.startswith("#") or "\t" not in line:
                continue
            cols = line.split("\t")
            head = cols[0].strip()
            for tok in cols[1:]:
                tok = tok.strip()
                if tok.startswith("SPELLLEVEL:CLASS|"):
                    read_spelllevel(tok[len("SPELLLEVEL:CLASS|"):], book, grants, stats)
            if ":" in head:
                continue  # a SOURCE*/ header line, not an object
            kind = "CLASSES"
            spell = head
            if head.endswith(".MOD"):
                kind, spell = "CLASSES.MOD", head[:-4]
            elif ".COPY=" in head:
                kind, spell = "CLASSES.COPY", head.split(".COPY=", 1)[1]
            elif ".FORGET" in head:
                continue
            for tok in cols[1:]:
                tok = tok.strip()
                if not tok.startswith("CLASSES:"):
                    continue
                for group in split_top(tok[len("CLASSES:"):], "|"):
                    if group.startswith(".CLEAR"):
                        stats["clear_tokens_not_replayed"] += 1
                        continue
                    m = GROUP.match(group)
                    if not m:
                        stats["classes_groups_unparsed"] += 1
                        continue
                    for name in split_top(m["names"], ","):
                        grants[name.strip().lower()].append(
                            (spell, int(m["level"]), book, kind, m["cond"] or ""))
                        stats["classes_grants"] += 1
    return grants


def read_spelllevel(body: str, book: str, grants, stats) -> None:
    parts = split_top(body, "|")
    conds = [p for p in parts if p.startswith(("PRE", "!PRE"))]
    items = [p for p in parts if not p.startswith(("PRE", "!PRE"))]
    for i in range(0, len(items) - 1, 2):
        m = GROUP.match(items[i])
        if not m or "." in m["names"]:  # SPELLCASTER.Arcane=1 names no class list
            stats["spelllevel_groups_skipped"] += 1
            continue
        for spell in split_top(items[i + 1], ","):
            if spell.strip():
                grants[m["names"].strip().lower()].append(
                    (spell.strip(), int(m["level"]), book, "SPELLLEVEL", ";".join(conds)))
                stats["spelllevel_grants"] += 1


def pcgen_class_lists(corpus: Path, closure_rows: list[str]) -> list[str]:
    """The PCGen list names a class reads: its own name plus its `SPELLLIST:` names."""
    for ref in closure_rows:
        rel, _, num = ref.rpartition(":")
        path = corpus / rel
        if not path.is_file():
            continue
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        first = lines[int(num) - 1].split("\t")[0] if 0 < int(num) <= len(lines) else ""
        if not first.startswith("CLASS:") or first.endswith(".MOD"):
            continue
        name = first[len("CLASS:"):].strip()
        lists = [name]
        for line in lines:
            cols = line.split("\t")
            if cols[0].strip() != first:
                continue
            for tok in cols[1:]:
                if tok.strip().startswith("SPELLLIST:"):
                    lists += [p.strip() for p in tok.strip().split("|")[1:] if p.strip()]
        return list(dict.fromkeys(lists))
    return []


# ---------------------------------------------------------------- our side
def load_rows(repo: Path, table: str):
    return json.loads((repo / "data/rules_tables" / f"{table}.json").read_text(encoding="utf-8"))["rows"]


def spellcasting_classes(repo: Path, corpus: Path) -> dict[str, list[str]]:
    out: dict[str, list[str]] = {}
    for f in sorted(glob.glob(str(repo / "data/sheet_rules/*/class/*.json"))):
        if "/_" in f.replace(str(repo), ""):
            continue
        data = json.loads(Path(f).read_text(encoding="utf-8"))
        head = data[0] if isinstance(data, list) else data
        facts = [g["FactDeclare"] for g in head.get("grants", []) if isinstance(g, dict) and "FactDeclare" in g]
        if not any(fd.get("name") == "SpellType" for fd in facts):
            continue
        cid = "class:" + Path(f).stem
        lists = pcgen_class_lists(corpus, head.get("provenance", {}).get("closure_rows", []))
        out[cid] = list(dict.fromkeys(out.get(cid, []) + lists))
    return out


class Engine:
    """A mirror of `class_spell_levels::class_spell_level` and of each class rule's lookup."""

    def __init__(self, repo: Path):
        self.static = {}
        self.tables = {}
        for row in load_rows(repo, "class_spell_levels/STATIC_CLASS_SPELL_LISTS"):
            t = row["list"].split("/")[1].removesuffix("_spell_list")
            self.tables.setdefault(t, dict(load_rows(repo, row["list"])))
            self.static[row["class_id"]] = (t, row["corpus_class_id"])
        self.arg = {cid: dict(lst) for cid, lst in
                    load_rows(repo, "advanced_race_guide/class_spell_levels/ARG_CLASS_SPELL_LEVELS")}
        hunter = repo / "src/rules_core/rules_catalog/acg/hunter_spell_list.rs"
        m = re.search(r"HUNTER_SPELL_CEILING: u8 = (\d+)", hunter.read_text()) if hunter.is_file() else None
        self.hunter_ceiling = int(m[1]) if m else None
        self.rules = self._read_rules(repo)

    @staticmethod
    def _union(a, b, ceiling):
        vals = [v for v in (a, b) if v is not None]
        return min(vals) if vals and min(vals) <= ceiling else None

    def bare(self, t: str, spell: str):
        if t == "hunter":
            if self.hunter_ceiling is None:
                return None
            return self._union(self.tables.get("druid", {}).get(spell), self.tables.get("ranger", {}).get(spell),
                               self.hunter_ceiling)
        return self.tables.get(t, {}).get(spell)

    def class_spell_level(self, cid: str, spell: str):
        if cid == "class:hunter":
            if self.hunter_ceiling is None:
                return None
            v = self.bare("hunter", spell)
            return v if v is not None else self._union(self.arg.get("class:druid", {}).get(spell),
                                                       self.arg.get("class:ranger", {}).get(spell),
                                                       self.hunter_ceiling)
        if cid not in self.static:
            return None
        t, corpus_cid = self.static[cid]
        v = self.tables[t].get(spell)
        return v if v is not None else self.arg.get(corpus_cid, {}).get(spell)

    def accepted(self, cid: str) -> set[str]:
        if cid == "class:hunter":
            keys = set()
            for src in ("druid", "ranger"):
                keys |= set(self.tables.get(src, {})) | set(self.arg.get(f"class:{src}", {}))
        elif cid in self.static:
            t, corpus_cid = self.static[cid]
            keys = set(self.tables[t]) | set(self.arg.get(corpus_cid, {}))
        else:
            return set()
        return {k for k in keys if self.class_spell_level(cid, k) is not None}

    def _read_rules(self, repo: Path) -> dict[str, tuple[str, tuple]]:
        bodies = {}
        for f in sorted(glob.glob(str(repo / "src/rules_core/pilot_compute/*.rs"))):
            text = Path(f).read_text(encoding="utf-8")
            for m in re.finditer(r"\bfn ([a-z_][a-z0-9_]*)\s*\(", text):
                end = text.find("\n}\n", m.start())
                bodies.setdefault(m[1], text[m.start():end if end > 0 else len(text)])
        names = set(self.tables) | {"hunter"}
        rules = {}
        for fn, body in bodies.items():
            m = RULE_FN.match("fn " + fn + "(")
            if not m:
                continue
            cid = "class:" + m[2]
            found = self._lookups(body, cid, names, bodies, depth=1)
            if len(found) > 1:
                raise SystemExit(f"rule {fn} calls more than one spell lookup: {sorted(found)}")
            rules[cid] = (fn, next(iter(found)) if found else ("none",))
        return rules

    def _lookups(self, body, cid, names, bodies, depth) -> set:
        found = set()
        for call in CALL.findall(body.split("{", 1)[1] if "{" in body else ""):
            if call in VIA_CLASS_SPELL_LEVEL:
                found.add(("class_spell_level", cid))
            elif call.endswith("_spell_level") and call.removesuffix("_spell_level") in names:
                found.add(("table", call.removesuffix("_spell_level")))
            elif call.startswith("parse_") and call != "parse_synthetic_spell_id" and depth and call in bodies:
                found |= self._lookups(bodies[call], cid, names, bodies, depth - 1)
        return found

    def rule_level(self, cid: str, spell: str) -> tuple[str, str]:
        if cid not in self.rules:
            return "-", "no-rule"
        fn, lookup = self.rules[cid]
        if lookup[0] == "class_spell_level":
            v = self.class_spell_level(lookup[1], spell)
        elif lookup[0] == "table":
            v = self.bare(lookup[1], spell)
        else:
            return fn, "no-lookup"
        return fn, "absent" if v is None else str(v)


# ---------------------------------------------------------------- the census
def our_book(book: str) -> str:
    best = ""
    for ours, rel in FileFinder.BOOK_DIRS.items():
        if (book == rel or book.startswith(rel + "/")) and len(rel) > len(FileFinder.BOOK_DIRS.get(best, "")):
            best = ours
    return best or "none"


def build(corpus: Path, repo: Path, stats: dict) -> list[tuple]:
    grants = read_grants(corpus, stats)
    engine = Engine(repo)
    rows = set()
    for cid, lists in spellcasting_classes(repo, corpus).items():
        seen = set()
        for lst in lists:
            for spell, level, book, kind, cond in grants.get(lst.lower(), []):
                ours = engine.class_spell_level(cid, spell)
                fn, rule_lv = engine.rule_level(cid, spell)
                base = "yes" if kind in ("CLASSES", "CLASSES.MOD") and not cond else "no"
                rows.add((cid, spell, str(level), "absent" if ours is None else str(ours), rule_lv, fn, book,
                          our_book(book), base, f"{kind}:{lst}", cond or "-"))
                seen.add(spell)
        for spell in engine.accepted(cid) - seen:
            fn, rule_lv = engine.rule_level(cid, spell)
            rows.add((cid, spell, "absent", str(engine.class_spell_level(cid, spell)), rule_lv, fn,
                      "-", "-", "-", "-", "-"))
    return sorted(rows, key=lambda r: (r[0], r[1], r[2], r[6], r[9], r[10]))


AWK = ("awk -F'\\t' '$1==\"{cid}\"{{r++; if($3!=\"absent\")p++; if($4==\"absent\")a++; "
       "if($4==\"absent\" && $8!=\"none\" && $9==\"yes\")h++; if($3==\"absent\")o++; "
       "if($4!=\"absent\" && $5==\"absent\")x++}} END{{printf \"rows=%d pcgen_rows=%d absent=%d "
       "absent_held_base=%d ours_only=%d rule_refuses=%d\\n\", r, p, a, h, o, x}}' {file}")


def counts(rows, cid=None) -> dict:
    sel = [r for r in rows if cid is None or r[0] == cid]
    return {
        "rows": len(sel),
        "pcgen_rows": sum(r[2] != "absent" for r in sel),
        "absent": sum(r[3] == "absent" for r in sel),
        "absent_held_base": sum(r[3] == "absent" and r[7] != "none" and r[8] == "yes" for r in sel),
        "ours_only": sum(r[2] == "absent" for r in sel),
        "rule_refuses": sum(r[3] != "absent" and r[4] == "absent" for r in sel),
    }


def render(rows, file_name: str) -> str:
    out = ["\t".join(COLUMNS)] + ["\t".join(r) for r in rows]
    for cid in sorted({r[0] for r in rows}):
        c = counts(rows, cid)
        out.append("\t".join(["# count", cid] + [f"{k}={v}" for k, v in c.items()]
                             + ["command: " + AWK.format(cid=cid, file=file_name)]))
    total = counts(rows)
    out.append("\t".join(["# total", f"classes={len({r[0] for r in rows})}"] + [f"{k}={v}" for k, v in total.items()]
                         + ["command: awk -F'\\t' '!/^#/ && NR>1{n++} END{print \"rows=\" n}' " + file_name]))
    return "\n".join(out) + "\n"


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", required=True)
    ap.add_argument("--corpus-root", default=os.environ.get("PCGEN_CORPUS_ROOT"))
    ap.add_argument("--repo", default=str(HERE.parent))
    ap.add_argument("--check", action="store_true")
    a = ap.parse_args(argv)
    if not a.corpus_root or not (Path(a.corpus_root) / "pathfinder").is_dir():
        print("PCGEN_CORPUS_ROOT is not set or has no pathfinder/ folder "
              "(eval \"$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)\")", file=sys.stderr)
        return 2
    stats = defaultdict(int)
    rows = build(Path(a.corpus_root), Path(a.repo), stats)
    text = render(rows, Path(a.out).name)
    for k in sorted(stats):
        print(f"{k}={stats[k]}")
    print(f"rows={len(rows)}")
    if a.check:
        cur = Path(a.out).read_text(encoding="utf-8") if Path(a.out).is_file() else ""
        if cur != text:
            old, new = cur.splitlines(), text.splitlines()
            first = next((i for i, (x, y) in enumerate(zip(old, new)) if x != y), min(len(old), len(new)))
            print(f"stale: {a.out} differs from a fresh run at line {first + 1}", file=sys.stderr)
            return 1
        print(f"current: {a.out}")
        return 0
    Path(a.out).write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
