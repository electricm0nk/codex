#!/usr/bin/env python3
"""Make our own test characters in PCGen: one `.pcg` per row of `tests/fixtures/pcg_characters/builds.tsv`,
loaded in the pinned PCGen, with PCGen's value export and PCGen's PDF sheet beside it.

    make_build_characters.py write  [--only SLUG ...]   write <out>/<slug>/<slug>.pcg; exit 1 on a name PCGen lacks
    make_build_characters.py export [--only SLUG ...]   write, then run PCGen: <slug>.values.txt (the totals template plus
                                                        the gear lines, as pcg_import_parity/run.sh) and <slug>.pdf
    make_build_characters.py books                      per PCGen campaign key, the slugs whose .pcg loads it

Names in builds.tsv are plain names. Each is found in PCGen's own data (classes, races, feats, equipment and
equipment modifiers, read from the .lst files the book's .pcc lists), by name or KEY, case and punctuation
aside; a name PCGen spells differently is looked up in `pcgen-names.tsv` beside builds.tsv (kind, our name,
PCGen's key). A magic weapon, armour or shield (`+2 keen cold iron kama`) is PCGen's base item with its
equipment modifiers: enhancement, special abilities and material. A row loads exactly the books its names come
from, plus the books those books require (`PRECAMPAIGN:1,INCLUDES=`).

A PCGen load that reports a warning or an error ("The following warnings were encountered while loading") fails
the export: a build PCGen refuses is fixed in builds.tsv or pcgen-names.tsv, never left out.
Every ability score is 14 (the charbuild_remainder_generate.py pattern); builds.tsv carries none.

A named character taken from a printing is a row of `named-builds.tsv` beside builds.tsv: builds.tsv's columns plus
`scores` (`STR=13;DEX=18;...`, the .pcg's base scores), `align` (PCGen's key, `CG`) and `custom` (`;`-separated
things Pathfinder has no record of; they stay out of the .pcg and are added through the app's Custom tab). Its
folder holds `conversion-notes.md`, one `- <choice>: ...` line per choice (`named_choices`).
"""

import argparse
import concurrent.futures
import csv
import os
import re
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import check_builds  # noqa: E402

FIXTURES = os.path.join(REPO, "tests", "fixtures", "pcg_characters")
NAMES_TSV = os.path.join(FIXTURES, "pcgen-names.tsv")
NAMED_TSV = os.path.join(FIXTURES, "named-builds.tsv")
NAMED_COLUMNS = check_builds.COLUMNS + ["scores", "align", "custom"]

# The PCGen books searched, in the order a name found in two books is taken from.
BOOK_ORDER = [
    "paizo/roleplaying_game/core_rulebook", "paizo/roleplaying_game/advanced_players_guide",
    "paizo/roleplaying_game/ultimate_equipment", "paizo/roleplaying_game/ultimate_combat",
    "paizo/roleplaying_game/ultimate_magic", "paizo/roleplaying_game/advanced_class_guide",
    "paizo/roleplaying_game/advanced_race_guide", "paizo/roleplaying_game/occult_adventures",
    "paizo/roleplaying_game/pathfinder_unchained", "paizo/roleplaying_game/ultimate_intrigue",
    "paizo/roleplaying_game/ultimate_wilderness", "dreamscarred_press/ultimate_psionics",
    "paizo/campaign_setting/inner_sea_world_guide",
]
KINDS = ("CLASS", "RACE", "ABILITY", "EQUIPMENT", "EQUIPMOD")

# builds.tsv slot -> PCGen equipment-set location (system/gameModes/Pathfinder/equipmentslots.lst; the hand
# locations are pcgen.cdom.base.Constants). A hand slot holding no weapon (a wand) is carried.
SLOT_LOCATION = {
    "Armor": "Armor", "Shield": "Shield", "Belt": "Belt", "Body": "Body", "Chest": "Chest", "Eyes": "Eyes",
    "Feet": "Feet", "Hands": "Hands", "Head": "Head", "Headband": "Headband", "Neck": "Neck", "Ring": "Ring",
    "Shoulders": "Shoulders", "Wrist": "Wrist", "WieldMain": "Primary Hand", "WieldOff": "Secondary Hand",
}
ABILITY_SCORE = 14
# A class's hit die is its CLASS line's HD:, except where a template sets it (`HITDIE:N|CLASS=X`; the only two in
# the searched books): PCGen's Monk class says HD:10, its "Monk HD d8" template makes the core monk d8 and
# "Monk ~ Unchained HD" makes the unchained monk d10. A roll above the die is a load warning ("Fixed illegal value
# in hit points").
CLASS_HIT_DIE = {"Monk": 8}
UNCHAINED_HIT_DIE = {"Monk": 10}
# PCGen's WIELD values that take both hands; a light crossbow is fired with both.
TWO_HANDED = {"TwoHanded", "TwoHandsOnly", "LightCrossbow1"}


def norm(name):
    return re.sub(r"[^a-z0-9+]+", " ", name.lower()).strip()


# ---------------------------------------------------------------- PCGen's data


class Book:
    def __init__(self, folder, pcc):
        self.folder, self.pcc = folder, pcc
        self.key = self.name = None
        self.requires = []  # campaign keys or names, PRECAMPAIGN:1,INCLUDES=
        self.files = {k: [] for k in KINDS}


def _resolve(data_root, pcc_dir, ref):
    ref = ref.replace("\\", "/")
    if ref.startswith("@/") or ref.startswith("*/"):
        return os.path.join(data_root, ref[2:])
    return os.path.normpath(os.path.join(pcc_dir, ref))


def read_pcc(data_root, folder, pcc, book=None, seen=None):
    """A book's .pcc and every .pcc it pulls in with `PCC:` (the races live in core_essentials/races/*/)."""
    top = book is None
    book = book or Book(folder, pcc)
    seen = seen if seen is not None else set()
    if pcc in seen or not os.path.isfile(pcc):
        return book
    seen.add(pcc)
    d = os.path.dirname(pcc)
    with open(pcc, encoding="utf-8", errors="replace") as f:
        for line in f:
            line = line.rstrip("\n")
            if top and line.startswith("CAMPAIGN:"):
                book.name = line[9:].strip()
            elif top and line.startswith("KEY:"):
                book.key = line[4:].strip()
            elif top and line.startswith("PRECAMPAIGN:1,INCLUDES="):
                book.requires += line[len("PRECAMPAIGN:1,INCLUDES="):].split(",")
            elif top and line.startswith("PRECAMPAIGN:1,INCLUDESBOOKTYPE=Core Rules"):
                book.requires.append("Core Rulebook")
            elif line.startswith("PCC:"):
                read_pcc(data_root, folder, _resolve(data_root, d, line[4:].strip()), book, seen)
            kind = line.split(":", 1)[0]
            if kind in KINDS:
                parts = line.split(":", 1)[1].split("|")
                # a file loaded only with another book (`|PRECAMPAIGN:`) does not count as this book's
                if any(p.startswith("PRECAMPAIGN") or p.startswith("!PRECAMPAIGN") for p in parts):
                    continue
                only = None
                for p in parts:
                    m = re.match(r"^\(INCLUDE:(.*)\)$", p)
                    if m:
                        only = set(m.group(1).split("|"))
                for p in parts:
                    if p.endswith(".lst"):
                        book.files[kind].append((_resolve(data_root, d, p), only))
    book.key = book.key or book.name
    return book


def _tokens(fields):
    out = {}
    for t in fields[1:]:
        if ":" in t:
            k, v = t.split(":", 1)
            out.setdefault(k, v)
    return out


def read_records(path, kind):
    """(name, tokens) per object in a .lst; .MOD/.FORGET rows skipped; `X.COPY=Y` yields Y with X as `_copy`."""
    if not os.path.isfile(path):
        return
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            if not line.strip() or line.startswith("#"):
                continue
            fields = line.rstrip("\n").split("\t")
            head = fields[0]
            if kind == "CLASS":
                if not head.startswith("CLASS:"):
                    continue
                head = head[6:]
            elif ":" in head and ".COPY=" not in head:
                continue
            if head.endswith(".MOD") or head.endswith(".FORGET") or ".MOD" in head.split("|")[-1:]:
                continue
            tok = _tokens(fields)
            if ".COPY=" in head:
                src, head = head.split(".COPY=", 1)
                tok["_copy"] = src
            if "|" in head:  # CATEGORY=X|Name.MOD rows and the like
                continue
            yield head.strip(), tok


class Index:
    """Every class, race, feat, item and equipment modifier of the searched books: norm(name or KEY) ->
    [(book, key, tokens)] in BOOK_ORDER."""

    def __init__(self, data_root):
        self.data_root = data_root
        self.books = {}
        self.by_kind = {k: {} for k in ("CLASS", "RACE", "FEAT", "EQUIPMENT", "EQUIPMOD")}
        self.equip_by_key = {}
        self.default_subrace = {}  # norm(race name) -> the key of its `<Race> ~ Default` subrace ability
        root = os.path.join(data_root, "pathfinder")
        for folder in BOOK_ORDER:
            book_dir = os.path.join(root, folder)
            for fn in sorted(os.listdir(book_dir)):
                if fn.endswith(".pcc"):
                    b = read_pcc(data_root, folder, os.path.join(book_dir, fn))
                    if b.name:
                        self.books[b.key] = b
                        self._load(b)
        by_name = {b.name: b.key for b in self.books.values()}
        for b in self.books.values():
            b.requires = [by_name.get(r, r) for r in b.requires]

    def _add(self, kind, name, key, book, tok):
        for n in {norm(name), norm(key)}:
            lst = self.by_kind[kind].setdefault(n, [])
            if all(e[1] != key for e in lst):
                lst.append((book, key, tok))

    def _load(self, book):
        for kind in KINDS:
            for path, only in book.files[kind]:
                for name, tok in read_records(path, kind):
                    key = tok.get("KEY", name)
                    if only is not None and name not in only and key not in only:
                        continue
                    if kind == "ABILITY":
                        if tok.get("CATEGORY") == "FEAT":
                            self._add("FEAT", name, key, book.key, tok)
                        elif key.endswith(" ~ Default") and "Subrace" in tok.get("TYPE", ""):
                            self.default_subrace[norm(name)] = key
                        continue
                    if kind == "EQUIPMENT":
                        if "_copy" in tok and tok["_copy"] in self.equip_by_key:
                            base = dict(self.equip_by_key[tok["_copy"]])
                            base.update(tok)
                            tok = base
                        self.equip_by_key.setdefault(key, tok)
                        self.equip_by_key.setdefault(name, tok)
                        if tok.get("VISIBLE", "YES").startswith("NO"):
                            continue
                        tok = dict(tok, _name=name)
                    self._add(kind, name, key, book.key, tok)

    def find(self, kind, name):
        hits = self.by_kind[kind].get(norm(name), [])
        rank = {f: i for i, f in enumerate(BOOK_ORDER)}
        hits = sorted(hits, key=lambda h: rank.get(self.books[h[0]].folder, 99))
        return hits[0] if hits else None

    def closure(self, keys):
        out, todo = [], list(keys)
        while todo:
            k = todo.pop(0)
            if k in out or k not in self.books:
                continue
            out.append(k)
            todo += self.books[k].requires
        return out


# ---------------------------------------------------------------- our names -> PCGen


def read_names(path=NAMES_TSV):
    names = {}
    if os.path.isfile(path):
        with open(path, encoding="utf-8") as f:
            for line in f:
                if line.startswith("#") or not line.strip():
                    continue
                kind, ours, theirs = line.rstrip("\n").split("\t")[:3]
                if kind != "kind":
                    names[(kind, norm(ours))] = theirs
    return names


_ENH = re.compile(r"^\+(\d)\s+")
_QTY = re.compile(r"^(.*?)\s+x(\d+)$")
_STR = re.compile(r"^(.*?)\s+\(\+(\d) Str\)$")
MATERIALS = ["mithral", "adamantine", "cold iron", "darkwood", "dragonhide"]
SPECIALS = ["keen", "holy", "flaming", "frost", "defending", "bane", "glamered", "shadow"]


class Missing(Exception):
    pass


class Resolver:
    def __init__(self, index, names):
        self.ix, self.names = index, names
        self.books = set()

    def _find(self, kind, name):
        alias = self.names.get((kind, norm(name)))
        hit = self.ix.find(kind, alias or name)
        if not hit:
            raise Missing(f"{kind} {name!r}" + (f" (pcgen-names.tsv: {alias!r})" if alias else ""))
        self.books.add(hit[0])
        return hit

    def klass(self, slug):
        """our class slug -> (PCGen CLASS key, its hit die, extra .pcg lines)"""
        if slug.startswith("unchained_"):
            base = slug[len("unchained_"):].replace("_", " ").title()
            hit = self._find("CLASS", base)
            self.books.add("Pathfinder Unchained")
            hd = UNCHAINED_HIT_DIE.get(hit[1], int(hit[2].get("HD", "8")))
            return hit[1], hd, [f"ABILITY:Class|TYPE:NORMAL|CATEGORY:Class|KEY:{base} ~ Unchained Class"]
        hit = self._find("CLASS", slug.replace("_", " "))
        return hit[1], CLASS_HIT_DIE.get(hit[1], int(hit[2].get("HD", "8"))), []

    def race(self, name):
        return self._find("RACE", name)[1]

    def subrace(self, name):
        """the `ABILITY:` line selecting the race's default subrace (PCGen's planetouched races hold their ability
        scores and traits on it; a .pcg that omits it applies none), or None for a race with no subrace choice"""
        key = self.ix.default_subrace.get(norm(self._find("RACE", name)[1]))
        return key and f"ABILITY:Special Ability|TYPE:NORMAL|CATEGORY:Special Ability|KEY:{key}"

    def small(self, name):
        return self._find("RACE", name)[2].get("FACT", "").startswith("BaseSize|S")

    def feat(self, text):
        m = re.match(r"^(.*?) \((.*)\)$", text)
        whole = self.ix.find("FEAT", self.names.get(("FEAT", norm(text)), text))
        if whole or not m:
            hit = self._find("FEAT", text)
            choice = None
        else:
            hit = self._find("FEAT", m.group(1))
            choice = self.names.get(("CHOICE", norm(m.group(2))), m.group(2))
        line = f"ABILITY:FEAT|TYPE:NORMAL|CATEGORY:FEAT|KEY:{hit[1]}"
        if hit[2].get("MULT", "NO").startswith("Y"):  # PCGen writes APPLIEDTO for every multiple feat and drops one without it
            if choice is None and hit[2].get("CHOOSE", "").startswith("NOCHOICE"):
                choice = ""
            if choice is None:
                choice = self.names.get(("DEFAULTCHOICE", norm(hit[1])))
            if choice is None:
                raise Missing(f"a choice for feat {text!r} (name one in builds.tsv, or a DEFAULTCHOICE row in pcgen-names.tsv)")
            return f"{line}|APPLIEDTO:{choice}"
        return line

    def _eqmod(self, name, item_tok):
        """the modifier `name` (Keen, Mithral, +2 ...) that fits this item's TYPE"""
        types = set(item_tok.get("TYPE", "").split("."))
        cands = self.ix.by_kind["EQUIPMOD"].get(norm(name), [])
        alias = self.names.get(("EQUIPMOD", norm(name)))
        if alias:
            cands = self.ix.by_kind["EQUIPMOD"].get(norm(alias), [])
        for book, key, tok in cands:
            if " ~ Amulet of Mighty Fists" in key:
                continue
            mtypes = set(tok.get("TYPE", "").split("."))
            weight = re.search(r"Armor / (Light|Medium|Heavy)", key)
            if weight and weight.group(1) not in types:
                continue
            if mtypes & types & {"Weapon", "Armor", "Shield", "Ammunition"} or (
                    "Shield" in types and key.endswith("~ Shield")):
                self.books.add(book)
                return key
        raise Missing(f"EQUIPMOD {name!r} for an item of TYPE {item_tok.get('TYPE')}")

    def item(self, text, size=None):
        """-> (the item's name in PCGen, the EQUIPNAME line body, tokens, quantity); `size` (PCGen's size key, `S`)
        makes a customized item that size"""
        qty = 1
        m = _QTY.match(text)
        if m:
            text, qty = m.group(1), int(m.group(2))
        alias = self.names.get(("EQUIPMENT", norm(text)))
        whole = self.ix.find("EQUIPMENT", alias or text)
        if whole:
            self.books.add(whole[0])
            if size:
                raise Missing(f"EQUIPMENT {text!r}: a standard item cannot be sized {size}")
            # the .pcg names a standard item by KEY; PCGen then holds it under its name, which VALUE: matches
            return whole[2]["_name"], whole[1], whole[2], qty
        rest, mods = text, []
        m = _ENH.match(rest)
        enh = int(m.group(1)) if m else 0
        if m:
            rest = rest[m.end():]
        words = []
        changed = True
        while changed:
            changed = False
            for w in SPECIALS + MATERIALS + ["masterwork"]:
                if rest.lower().startswith(w + " "):
                    words.append(w)
                    rest = rest[len(w) + 1:]
                    changed = True
        if not words and not enh:
            raise Missing(f"EQUIPMENT {text!r}")
        m = _STR.match(rest)
        strength = int(m.group(2)) if m else (0 if "composite" in rest.lower() else None)
        if m:
            rest = m.group(1)
        alias = self.names.get(("EQUIPMENT", norm(rest)))
        hit = self._find("EQUIPMENT", alias or rest)
        tok = hit[2]
        types = set(tok.get("TYPE", "").split("."))
        if not types & {"Weapon", "Armor", "Shield"}:
            raise Missing(f"EQUIPMENT {text!r}: {rest!r} is not a weapon, armour or shield")
        base_mods = [x for x in tok.get("EQMOD", "").split(".") if x]
        material = [w for w in words if w in MATERIALS]
        if material:
            base_mods = [x for x in base_mods if not x.startswith("Material ~")]
        mods = base_mods + [self._eqmod(w.title(), tok) for w in material]
        if enh:
            target = "Shield" if "Shield" in types else ("Armor" if "Armor" in types else "Weapon")
            mods.append(f"Special Ability ~ +{enh} ~ {target}")
        elif "masterwork" in words:
            mods.append("Special Quality ~ Masterwork ~ " + ("Weapon" if "Weapon" in types else "Armor"))
        if strength is not None:
            mods = [x for x in mods if "Composite Bow Strength Rating" not in x]
            mods.append(f"Special Quality ~ Composite Bow Strength Rating|{strength}")
        for w in words:
            if w in SPECIALS:
                key = self._eqmod(w.title(), tok)
                mods.append(key + ("|" + self.names.get(("CHOICE", "bane"), "Undead") if w == "bane" else ""))
        for x in mods:  # every modifier, the base item's own included, is one PCGen holds in a loaded book
            k = x.split("|")[0]
            hit_mod = [e for e in self.ix.by_kind["EQUIPMOD"].get(norm(k), []) if e[1] == k]
            if not hit_mod:
                raise Missing(f"EQUIPMOD {k!r} (in {text!r})")
            self.books.add(hit_mod[0][0])
        # a .pcg field is PCGen-entity-encoded (pcgen.io.EntityEncoder): `|` inside a field is `&pipe;`
        data = f"NAME={text}{'$SIZE=' + size if size else ''}$EQMOD={'.'.join(mods)}".replace("&", "&amp;").replace("|", "&pipe;")
        line = f"{text}|CUSTOMIZATION:[BASEITEM:{hit[1]}|DATA:{data}]"
        return text, line, tok, qty


def read_named(path=NAMED_TSV):
    """the rows of `named-builds.tsv`; none when the file is absent"""
    if not os.path.isfile(path):
        return []
    with open(path, newline="") as f:
        reader = csv.DictReader([ln for ln in f if not ln.startswith("#")], delimiter="\t")
        if reader.fieldnames != NAMED_COLUMNS:
            raise SystemExit(f"{path}: columns {reader.fieldnames} differ from {NAMED_COLUMNS}")
        return list(reader)


def named_choices(row):
    """every choice a named row makes, each the head of one `conversion-notes.md` line"""
    out = [f"class {c}" for c, _ in check_builds.parse_classes(row["classes"])]
    out += [f"race {row['race']}", f"scores {row['scores']}", f"align {row['align']}"]
    out += [f"feat {x}" for x in row["feats"].split(";") if x]
    out += [f"{slot} {x}" for slot in check_builds.SLOTS for x in row[slot].split(";") if x]
    out += [f"custom {x}" for x in row["custom"].split(";") if x]
    return out


# ---------------------------------------------------------------- the .pcg


def build_pcg(row, resolver):
    resolver.books = {"Core Rulebook"}
    classes = check_builds.parse_classes(row["classes"])
    class_lines, hp_lines, extra = [], [], []
    for slug, level in classes:
        key, hd, more = resolver.klass(slug)
        class_lines.append(f"CLASS:{key}|LEVEL:{level}|SKILLPOOL:0")
        # hit points rolled per level: the die's maximum at the character's first level, then half the die plus
        # one (Pathfinder Society's fixed roll); PCGen adds the Constitution modifier itself
        for lv in range(1, level + 1):
            roll = hd if not hp_lines else hd // 2 + 1
            hp_lines.append(f"CLASSABILITIESLEVEL:{key}={lv}|HITPOINTS:{roll}")
        extra += more
    race = resolver.race(row["race"])
    subrace = resolver.subrace(row["race"])
    small = resolver.small(row["race"])
    feats = [resolver.feat(f) for f in row["feats"].split(";") if f]
    equip, sets, n = [], [], 0

    def add_equipment(name, line, qty):
        for i, (nm, ln, q) in enumerate(equip):
            if nm == name:
                equip[i] = (nm, ln, q + qty)
                return
        equip.append((name, line, qty))

    both_hands = False
    for slot in check_builds.SLOTS:
        for text in [t for t in row[slot].split(";") if t]:
            tok = resolver.item(text)[2]
            # a Medium one-handed weapon is two-handed in a Small wielder's hand: beside a shield PCGen prints no attack
            fit = small and slot == "WieldMain" and row["Shield"] and tok.get("WIELD") == "OneHanded" \
                and "Resizable" in tok.get("TYPE", "").split(".")
            name, line, tok, qty = resolver.item(text, "S" if fit else None)
            add_equipment(name, line, qty)
            loc = SLOT_LOCATION[slot]
            weapon = "Weapon" in tok.get("TYPE", "").split(".")
            if slot == "WieldMain" and weapon and tok.get("WIELD") in TWO_HANDED:
                loc, both_hands = "Both Hands", True
            elif slot in ("WieldMain", "WieldOff") and (not weapon or (slot == "WieldOff" and (
                    both_hands or tok.get("WIELD") in TWO_HANDED))):
                # a wand, or an off-hand item no free hand can wield (beside a two-handed weapon): carried
                loc = "Carried"
            n += 1
            sets.append(f"EQUIPSET:{loc}|ID:0.1.{n:02d}|VALUE:{name}|QUANTITY:{qty:.1f}|USETEMPMODS:Y")
    for cont in [c for c in row["containers"].split("|") if c]:
        m = re.match(r"^(.*?)\{(.*)\}$", cont)
        if not m:
            raise Missing(f"container {cont!r}")
        name, line, tok, qty = resolver.item(m.group(1))
        add_equipment(name, line, qty)
        n += 1
        cid = f"0.1.{n:02d}"
        sets.append(f"EQUIPSET:Equipped|ID:{cid}|VALUE:{name}|QUANTITY:1.0|USETEMPMODS:Y")
        for j, text in enumerate([t for t in m.group(2).split(";") if t], 1):
            iname, iline, _, iqty = resolver.item(text)
            add_equipment(iname, iline, iqty)
            sets.append(f"EQUIPSET:{name}|ID:{cid}.{j:02d}|VALUE:{iname}|QUANTITY:{iqty:.1f}|USETEMPMODS:Y")

    books = resolver.ix.closure(sorted(resolver.books, key=lambda k: _book_rank(resolver.ix, k)))
    lines = ["PCGVERSION:2.0", ""]
    lines += [f"CAMPAIGN:{b}" for b in books]
    lines += ["VERSION:6.09.08.RC1", "GAMEMODE:Pathfinder_RPG", "CHARACTERTYPE:PC", "PURCHASEPOINTS:N",
              "AUTOSPELLS:Y", f"CHARACTERNAME:{row['slug']}", "PLAYERNAME:make_build_characters", ""]
    scores = dict(p.split("=") for p in row.get("scores", "").split(";") if p)
    lines += [f"STAT:{s}|SCORE:{scores.get(s, ABILITY_SCORE)}" for s in ("STR", "DEX", "CON", "INT", "WIS", "CHA")]
    lines += [f"ALIGN:{row.get('align') or 'TN'}", f"RACE:{race}", ""] + class_lines + hp_lines
    lines += ["EXPERIENCE:0", "EXPERIENCETABLE:Medium", ""] + extra + ([subrace] if subrace else []) + feats + [""]
    lines += [f"EQUIPNAME:{ln}|OUTPUTORDER:{i}|QUANTITY:{q:.1f}" for i, (_, ln, q) in enumerate(equip)]
    lines += ["EQUIPSET:Default Set|ID:0.1|USETEMPMODS:Y"] + sets + ["CALCEQUIPSET:0.1", ""]
    return "\n".join(lines), books


def _book_rank(ix, key):
    b = ix.books.get(key)
    return BOOK_ORDER.index(b.folder) if b and b.folder in BOOK_ORDER else 99


# ---------------------------------------------------------------- PCGen


def run_pcgen(pcgen_dir, pcg, sheet, out, settings):
    """PCGen's batch export against its installed build (charbuild_remainder_run_one.sh's invocation)."""
    cmd = ["java", "--module-path", os.path.join(pcgen_dir, "mods", "lib"), "--add-modules",
           "javafx.base,javafx.controls,javafx.fxml,javafx.graphics,javafx.swing,javafx.web,javafx.media",
           "-cp", "lib/*", "pcgen.system.Main", "-c", pcg, "-E", sheet, "-o", out, "-s", settings]
    p = subprocess.run(cmd, cwd=os.path.join(pcgen_dir, "build", "install", "pcgen"), capture_output=True,
                       text=True, timeout=900)
    return p.returncode, p.stdout + p.stderr


def load_notices(log, pcg_name):
    """PCGen's own report on this character's load: the block of warnings or errors it logs after "The
    following ... were encountered while loading <file>", and every selection it could not apply ("Unable to
    apply Selection: 'X'", a feat's choice PCGen lacks) or modifier it could not find. Empty when the character loaded clean. The data-set
    lines PCGen logs for its own sample characters too (LSTERROR, "Attempt to fetch AbilityCategory", the empty
    *LANGBONUS selection) are not about the character and are not counted."""
    out, on = [], False
    for line in log.splitlines():
        if "encountered while loading" in line and pcg_name in line:
            on = True
            out.append(line)
            continue
        if on and re.search(r"\* ", line):
            out.append(line)
            continue
        on = False
        if re.search(r"Unable to apply Selection: '[^']|Could not find EquipmentModifier", line):
            out.append(line)
    return out


def export_one(slug, out_dir, pcgen_dir, template):
    d = os.path.join(out_dir, slug)
    pcg = os.path.join(d, f"{slug}.pcg")
    info = os.path.join(pcgen_dir, "system", "gameModes", "Pathfinder", "miscinfo.lst")
    with open(info) as f:
        txt = f.read()
    sheet = "outputsheets/{}/pdf/{}".format(re.search(r"^OUTPUTSHEET:DIRECTORY\|(.*)$", txt, re.M).group(1),
                                            re.search(r"^OUTPUTSHEET:DEFAULT\.PDF\|(.*)$", txt, re.M).group(1))
    faults = []
    with tempfile.TemporaryDirectory() as settings:
        for target, tmpl in ((f"{slug}.values.txt", template), (f"{slug}.pdf", sheet)):
            path = os.path.join(d, target)
            if os.path.exists(path):
                os.remove(path)
            rc, log = run_pcgen(pcgen_dir, pcg, tmpl, path, settings)
            notices = load_notices(log, f"{slug}.pcg")
            if rc != 0 or not os.path.isfile(path):
                faults.append(f"{slug}: PCGen exit {rc}, no {target}: {log[-600:]}")
            faults += [f"{slug}: {n.strip()}" for n in notices]
    if not faults:
        with open(os.path.join(d, f"{slug}.values.txt")) as f:
            if not re.search(r"^pcg\.classes=[1-9]", f.read(), re.M):
                faults.append(f"{slug}: the export has no pcg.classes= line")
        with open(os.path.join(d, f"{slug}.pdf"), "rb") as f:
            if f.read(5) != b"%PDF-":
                faults.append(f"{slug}: {slug}.pdf is not a PDF")
    return faults


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("action", choices=["write", "export", "books"])
    p.add_argument("--builds", default=os.path.join(FIXTURES, "builds.tsv"))
    p.add_argument("--named", default=NAMED_TSV, help="the named characters' rows; a missing file adds none")
    p.add_argument("--out", default=FIXTURES)
    p.add_argument("--only", nargs="*")
    p.add_argument("--jobs", type=int, default=4)
    p.add_argument("--pcgen-root", default=os.environ.get("PCGEN_CORPUS_ROOT"))
    a = p.parse_args(argv)
    if not a.pcgen_root or not os.path.isdir(os.path.join(a.pcgen_root, "pathfinder")):
        print('PCGEN_CORPUS_ROOT is unset; run: eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"',
              file=sys.stderr)
        return 2
    _, rows = check_builds.read_builds(a.builds)
    rows += read_named(a.named)
    if a.only:
        rows = [r for r in rows if r["slug"] in a.only]
    resolver = Resolver(Index(a.pcgen_root), read_names())
    faults, used = [], {}
    for row in rows:
        try:
            text, books = build_pcg(row, resolver)
        except Missing as e:
            faults.append(f"{row['slug']}: PCGen has no {e}")
            continue
        for b in books:
            used.setdefault(b, []).append(row["slug"])
        if a.action != "books":
            d = os.path.join(a.out, row["slug"])
            os.makedirs(d, exist_ok=True)
            with open(os.path.join(d, f"{row['slug']}.pcg"), "w", encoding="utf-8") as f:
                f.write(text)
    if a.action == "books":
        for b in sorted(used, key=lambda k: _book_rank(resolver.ix, k)):
            print(f"{b}\t{resolver.ix.books[b].folder}\t{len(used[b])}\t{','.join(used[b])}")
    if faults:
        print("\n".join(faults), file=sys.stderr)
        print(f"{len(rows)} rows: FAIL {len(faults)} names", file=sys.stderr)
        return 1
    if a.action == "export":
        pcgen_dir = os.path.dirname(a.pcgen_root.rstrip("/"))
        with tempfile.TemporaryDirectory() as w:
            template = os.path.join(w, "pf.ftl")
            with open(template, "w") as out:
                with open(os.path.join(HERE, "sheet-totals.txt.ftl")) as f:
                    out.writelines(ln for ln in f if ".DESC=" not in ln)
                with open(os.path.join(HERE, "pcg_import_parity", "pcg-gear.txt.ftl")) as f:
                    out.write(f.read())
            with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
                for slug, fl in zip([r["slug"] for r in rows],
                                    ex.map(lambda r: export_one(r["slug"], a.out, pcgen_dir, template), rows)):
                    print(f"{slug}: {'ok' if not fl else 'FAIL'}", flush=True)
                    faults += fl
        if faults:
            print("\n".join(faults), file=sys.stderr)
            print(f"{len(rows)} rows: FAIL {len(faults)} load or export faults", file=sys.stderr)
            return 1
    print(f"{len(rows)} rows: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
