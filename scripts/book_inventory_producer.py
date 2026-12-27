#!/usr/bin/env python3
"""The work inventory of Pathfinder books added after the frozen `docs/work-inventory.json`.

The frozen inventory holds the books it was made with and is never edited. A book that comes in later
gets its units here, in `docs/work-inventory.pathfinder-1e-added.json`, which the sheet-rule converter
reads after the frozen file (`read_inventory`, `crates/codex-ingest/src/pcgen_import/sheet_rule/mod.rs`).

Which books are "added" is the output's `books`: the books already in the file plus the `--book` arguments
(`--replace`: only the `--book` arguments); it is
never "the table minus the frozen file". A `--book` must be a row of the one book table
(`BOOK_DIRS` in `crates/codex-ingest/src/pcgen_import/system_books.rs`), must have no unit in the
frozen file, and is never the shared library.

The rules are the retired producer's enumeration, ported row for row (`git show
0aa1f77223^:src/bin/v06_work_inventory.rs`: `file_kind`, `enumerate_file`, `refine_kind`,
`has_classifying_token`, the `.MOD` rescue, the duplicate-identity filter, the two class-feature
disambiguations, the shared-library re-attribution, the Decision 17 removals and `unit_id`). It runs
over every book of the table at once, because the `.MOD` rescue and the class-name set are corpus-wide,
and keeps the units of the asked books. `--agreement <tsv>` compares the units it makes for the frozen
books with the frozen file, per kind, as (book, source_file, source_line), both ways; a kind is in
`KINDS_PROVEN` only when its row reads frozen_only=0 and produced_only=0. A book holding a unit of an
unproven kind is refused.

Every row of an asked book (a line of a `.lst` file whose first tab field is not blank) lands in
exactly one disposition; units = unit_row + mod_only_rescue - duplicate_identity per book, checked
here; then a unit of `THIRD_PARTY_LEFT_OUT` is taken out and listed in the book's `third_party_left_out`.
A `.lst` file the census classifier cannot name, or one that is not UTF-8, refuses the book
(`UNCLASSIFIED_FILES`); the retired producer skipped such a file without a word.

Usage:
  book_inventory_producer.py --out FILE [--book ID ...] [--replace]   add the books to the file
  book_inventory_producer.py --check --out FILE               make it again for its books; exit 1 on a difference
  book_inventory_producer.py --agreement TSV                  per-kind agreement with the frozen books
Exit: 0 ok; 1 refused (off pin, unknown file family, unproven kind, frozen book, difference); 2 usage/IO.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from collections import Counter, defaultdict

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, SCRIPTS)
import census_independent as CI  # noqa: E402
from supersession_register_gate import FileFinder  # noqa: E402

REPO = os.path.dirname(SCRIPTS)
FROZEN = "docs/work-inventory.json"
OUT_DEFAULT = "docs/work-inventory.pathfinder-1e-added.json"
SHARED_LIBRARY = "core_essentials"

# The retired producer's `Kind` order (its output sorts on it).
KINDS = ("class", "class_feature", "race", "race_trait", "feat", "spell", "equipment", "equipment_modifier",
         "monster", "monster_ability", "companion", "skill", "template", "deity", "power", "domain",
         "language", "ability", "trait")
# Re-derive: `python3 scripts/book_inventory_producer.py --agreement <tsv>`; a kind is proven when its
# row shows frozen_only=0, produced_only=0 and fields_differ=0. All 19 do over the 37 frozen books at the
# oracle pin, and every frozen book's trap counts equal the retired producer's.
KINDS_PROVEN: frozenset[str] = frozenset(KINDS)

DISPOSITIONS = ("unit_row", "comment_or_disabled", "directive_line", "internal_namespace", "forget_directive",
                "mod_record", "pfs_legality_only_row", "copy_template_row", "class_level_line",
                "race_favored_class_bonus_row", "race_choice_suboption_row",
                "race_trait_pure_ability_pointer_row", "race_trait_class_level_adjustment_row",
                "missing_classifying_token", "engine_config_file", "not_enumerated_file")


# Proficiency files spelled other than the census classifier's `profs_<kind>` (`_prof_weapon`,
# `weaponprofs`, `armorprofs`): the same engine wiring, no named record.
PROFICIENCY_FILE = re.compile(r"(prof|profs)_?(weapon|armor|shield)|(weapon|armor|shield)_?profs?")


class Refused(Exception):
    pass


# --- the retired producer's per-row rules ----------------------------------------------------------

def file_kind(basename: str):
    b = basename
    if "_abilities_class" in b:
        return "class_feature"
    if "_abilities_race" in b:
        return "companion" if ("companion" in b or "familiar" in b) else "race_trait"
    if "_abilities_companion" in b or "_abilities_familiar" in b:
        return "companion"
    if "abilit" in b:
        return "ability"
    if "_races_companion" in b or "_races_familiar" in b or "_classes_companion" in b:
        return "companion"
    for token, kind in (("_races", "race"), ("_classes", "class"), ("_feats", "feat"), ("_spells", "spell"),
                        ("_equipmods", "equipment_modifier"), ("_equip", "equipment"),
                        ("_templates", "template"), ("_deities", "deity"), ("_domains", "domain"),
                        ("_powers", "power"), ("_languages", "language"), ("_skills", "skill")):
        if token in b:
            return kind
    return None


# A `.pcc` line names its file's kind by its tag (`SPELL:x.lst`); the file name is only a guess (system lane 35e).
# The ability family (`ABILITY:`, and `RACE:`/`CLASS:` for companions) is refined by the name, as `file_kind` does.
TAG_KINDS = {"CLASS": "class", "FEAT": "feat", "SPELL": "spell", "SKILL": "skill", "RACE": "race",
             "TEMPLATE": "template", "LANGUAGE": "language", "DOMAIN": "domain", "DEITY": "deity",
             "EQUIPMENT": "equipment", "EQUIPMOD": "equipment_modifier", "POWER": "power", "ABILITY": "ability"}
ABILITY_FAMILY = ("ability", "class_feature", "race_trait", "companion", "feat", "trait")
# Tags whose files hold engine wiring or objects no kind of KINDS models: known, never a unit, never a refusal.
NON_OBJECT_TAGS = frozenset({"KIT", "WEAPONPROF", "ARMORPROF", "SHIELDPROF", "ABILITYCATEGORY", "COMPANIONMOD",
                             "DATACONTROL", "BIOSET", "STAT", "SIZE", "SAVE", "ALIGNMENT", "VARIABLE", "DATATABLE",
                             "DYNAMIC", "GLOBALMODIFIER", "ALIGNMENTS", "LSTEXCLUDE"})


def S_option_drops(groups, row_names, row_category) -> bool:
    import system_lane  # read at call time (system lane only)
    return system_lane.option_drops(groups, row_names, row_category)


def kind_from_pcc_tag(tag: str, basename: str):
    """The kind of a file a `.pcc` lists under `tag`; None for a `NON_OBJECT_TAGS` tag or an unknown one."""
    kind = TAG_KINDS.get(tag)
    if kind is None:
        return None
    by_name = file_kind(basename)
    for part, k in (("_abilities_racial", "race_trait"), ("_racial_abilities", "race_trait"),
                    ("_ability_class", "class_feature")):  # F6: 35e spellings file_kind does not know
        if part in basename:
            by_name = k
    if tag == "ABILITY":
        return by_name if by_name in ABILITY_FAMILY else "ability"
    if tag in ("RACE", "CLASS") and by_name == "companion":
        return "companion"
    return kind


def token_value(fields, prefix):
    return next((f[len(prefix):] for f in fields if f.startswith(prefix)), None)


def has_token(fields, prefix):
    return any(f.startswith(prefix) for f in fields)


# G5: a line under a class `.MOD` row: the class's own record holds it (`data.mods[].class_lines`) when the class is
# of this book, a `class_mod/` record of this book (`data.class_lines`) when it is of another book
# small systems lane (gaslight S3): a system book's row whose first field is headed by a tag (`ABILITY:X.MOD`,
# `DEITY:None`) that is no `SOURCE...:` header, `CLASS:` row or level line: a row form the tools do not read
TAG_HEADED_ROW = "row headed by a tag (<TAG>:...): a row form the tools do not read, not ingested"
CLASS_SUB_HEADS = ("SUBCLASS:", "SUBCLASSLEVEL:", "SUBSTITUTIONCLASS:", "SUBSTITUTIONLEVEL:")
CLASS_MOD_LINE = ("class level or SUBCLASS line under a class .MOD row (in data.mods[].class_lines of the class's record, "
                  "or in data.class_lines of this book's class_mod record when the class is of another book)")


def is_directive(first: str) -> bool:
    head, sep, _ = first.partition(":")
    return bool(sep) and bool(head) and all(c.isascii() and (c.isupper() or c.isdigit()) for c in head)


def _upper_then_colon(field: str, prefix: str) -> bool:
    """`BONUS:`/`BONUSFEAT:`-shaped: the prefix, ASCII capitals, then a colon."""
    if not field.startswith(prefix):
        return False
    rest = field[len(prefix):]
    i = 0
    while i < len(rest) and rest[i].isascii() and rest[i].isupper():
        i += 1
    return rest[i:].startswith(":")


ABILITY_CONTENT = ("DEFINE:", "DESC:", "ASPECT:", "CSKILL:", "MOVE:", "AUTO:", "TEMPLATE:", "SPROP:",
                   "QUALITY:", "SR:", "DR:", "SAB:", "VISION:")
CLASS_FEATURE_INTERNAL_CONTENT = ABILITY_CONTENT + (
    "TEMPBONUS:", "CHOOSE:", "NATURALATTACKS:", "COMPANIONLIST:", "ADD:", "FOLLOWERS:", "UDAM:", "UMULT:",
    "SELECT:", "COST:", "MOVECLONE:", "SPELLS:", "SERVESAS:", "DEFINESTAT:", "UNENCUMBEREDMOVE:",
    "BENEFIT:", "SPELLLEVEL:", "CMB:")
MONSTER_ABILITY_TYPE_FACETS = ("NaturalAttack", "SpecialAttack", "SpecialQuality", "Universal Monster Rule")


def class_feature_internal_row_is_bare_marker(fields) -> bool:
    return not any(f.startswith(CLASS_FEATURE_INTERNAL_CONTENT) or _upper_then_colon(f, "BONUS")
                   or _upper_then_colon(f, "SPELLKNOWN") or (f.startswith("ABILITY:") and "|AUTOMATIC|" in f)
                   for f in fields)


def row_carries_rule_prose(fields) -> bool:
    for f in fields:
        for p in ("DESC:", "BENEFIT:"):
            if f.startswith(p):
                v = f[len(p):].strip()
                if v and not v.startswith(".CLEAR"):
                    return True
    return False


def has_classifying_token(kind, fields) -> bool:
    if kind == "feat":
        return has_token(fields, "TYPE:") or row_carries_rule_prose(fields)
    if kind == "spell":
        return has_token(fields, "SCHOOL:") or has_token(fields, "CLASSES:") or row_carries_rule_prose(fields)
    if kind == "ability":
        return any(f.startswith(ABILITY_CONTENT) or _upper_then_colon(f, "BONUS") for f in fields)
    return True


def _prefix(value: str) -> str:
    return value.split(" ~ ", 1)[0].strip()


def _names_a_class(prefix: str, classes) -> bool:
    return bool(prefix) and any(prefix == c or (prefix.startswith(c) and prefix[len(c):].startswith(" "))
                                for c in classes)


def _names_a_class_whole(prefix: str, fields, classes) -> bool:
    """System lane F6: the whole key part before ` ~ ` is a class name, or a segment of the row's TYPE is."""
    segs = (token_value(fields, "TYPE:") or "").split(".")
    return (bool(prefix) and prefix in classes) or any(s and s in classes for s in segs)


def race_rule_of(book):
    """M2: the `race_rule` of the system lane whose id prefix the book carries (`system_lane.SYSTEMS`), else None."""
    import system_lane  # read at call time (system lane only)
    tops = [s for s in system_lane.SYSTEMS if str(book).startswith(f"{s}_")]  # the longest prefix (darwins_world_2)
    return system_lane.SYSTEMS[max(tops, key=len)].get("race_rule") if tops else None


def is_monster_race_row(fields, pc_race_rule=False, race_rule=None):
    """A RACE row that is a monster: `race_rule` `monsterclass` (modern, M2): it names a `MONSTERCLASS:`; `d20`
    (35e, 3e, sagaborn_rpg; fix lane 6 G3): it names a `MONSTERCLASS:`, or it names no `FAVCLASS:`, no `PC` TYPE
    segment, no `LEVELADJUSTMENT:`, is no Humanoid with `STARTFEATS:` and a `TEMPLATE:CHOOSE:` (M5 a) and has a `CR:`;
    else it has a `CR:` and (with `pc_race_rule`) no `PC` TYPE
    segment."""
    if race_rule == "monsterclass":
        return has_token(fields, "MONSTERCLASS:")
    if race_rule == "d20":
        if has_token(fields, "MONSTERCLASS:"):
            return True
        if has_token(fields, "FAVCLASS:") or has_token(fields, "LEVELADJUSTMENT:") \
                or "PC" in (token_value(fields, "TYPE:") or "").split("."):
            return False
        # more books lane M5 (a): a Humanoid player race that gives a starting feat and a choice of its sub-templates
        # (two 3e elf rows with a `CR:`) is a race
        if (token_value(fields, "RACETYPE:") or "").strip().lower() == "humanoid" and has_token(fields, "STARTFEATS:") \
                and (token_value(fields, "TEMPLATE:") or "").startswith("CHOOSE:"):
            return False
        return has_token(fields, "CR:")
    if pc_race_rule and "PC" in (token_value(fields, "TYPE:") or "").split("."):
        return False
    return has_token(fields, "CR:")


# Fix lane 5 F6 c: the categories of a race abilities file that gaslight, modern and sidewinder file as `ability`
# (their rows sit in abilities files there): a character's starting occupation or background, not a race trait.
OCCUPATION_CATEGORIES = frozenset({"starting occupation", "background"})


# Fix lane 6 G3 d: a `.MOD` row whose head names its target's category (`CATEGORY=Talent|Evasion.MOD`)
MOD_CATEGORY_HEAD = re.compile(r"^CATEGORY=([^|]+)\|")


def filed_by_category(kind, fields) -> bool:
    """F6 b, c: a row of a file named for one kind whose CATEGORY says it is another: a `*_feats*` row whose CATEGORY
    is not FEAT, a race abilities row of `OCCUPATION_CATEGORIES`. It is refined as the `ability` kind refines it."""
    cat = (token_value(fields, "CATEGORY:") or "").strip().lower()
    return (kind == "feat" and bool(cat) and cat != "feat") or (kind == "race_trait" and cat in OCCUPATION_CATEGORIES)


def twin_text(text):
    """Fix lane 5 F6 d: a row's fields with the tab runs between them made one tab (an exact twin may differ in its
    tab runs only)."""
    return None if text is None else "\t".join(f.strip() for f in text.split("\t") if f.strip())


def refine_kind(kind, fields, monster_races, book_pc_classes, corpus_pc_classes, pc_race_rule=False, race_rule=None):
    """`pc_race_rule` (a `.pcc` book of a system lane): a race row whose TYPE has a `PC` segment stays a race even
    with a `CR:` (3.5 races carry one), and a class name names a class feature only whole (F6). `race_rule`: the
    system's rule for race rows (`is_monster_race_row`)."""
    names_a_class = (lambda p, c: _names_a_class_whole(p, fields, c)) if pc_race_rule else _names_a_class
    if pc_race_rule and filed_by_category(kind, fields):  # fix lane 5 F6 b, c: a system row filed by its CATEGORY
        return refine_kind("ability", fields, monster_races, book_pc_classes, corpus_pc_classes)
    if kind == "race" and race_rule is not None:
        return "monster" if is_monster_race_row(fields, pc_race_rule, race_rule) else "race"
    if kind == "race":
        if pc_race_rule and "PC" in (token_value(fields, "TYPE:") or "").split("."):
            return "race"
        return "monster" if has_token(fields, "CR:") else "race"
    if kind == "race_trait":
        segs = (token_value(fields, "TYPE:") or "").split(".")
        second = segs[1] if len(segs) > 1 else ""
        choice = second.endswith("Choice") or any("Favored Class Bonus" in f or "FavClassBonus" in f
                                                   for f in fields)
        if segs[0] in MONSTER_ABILITY_TYPE_FACETS and not choice:
            return "monster_ability"
        kp = _prefix(token_value(fields, "KEY:") or "")
        if not choice and kp and kp in monster_races:
            return "monster_ability"
        bare = _prefix(token_value(fields, "KEY:") or fields[0])
        if not choice and names_a_class(bare, book_pc_classes):
            return "class_feature"
        return "race_trait"
    if kind == "class_feature":
        other_pre = any(f.startswith("PRE") and not f.startswith("PREDEITY:") for f in fields)
        if has_token(fields, "PREDEITY:") and not other_pre:
            if not names_a_class(_prefix(token_value(fields, "KEY:") or fields[0]), corpus_pc_classes):
                return "feat"
        return "class_feature"
    if kind == "ability":
        t = token_value(fields, "TYPE:") or ""
        if t == "Trait" or t.startswith("Trait."):
            return "trait"
        c = token_value(fields, "CATEGORY:")
        return "feat" if c is not None and c.lower() == "feat" else "ability"
    return kind


REFINE = refine_kind


def mod_base_name(before_mod: str) -> str:
    base = before_mod
    if base.startswith("CATEGORY=") and "|" in base:
        base = base.split("|", 1)[1]
    if base.startswith("CLASS:"):
        base = base[len("CLASS:"):]
    return base.strip()


def mod_typo_correction(base: str):
    """The key a `.MOD` target means when PCGen typed it in one of two known ways, else None: a comma for the
    pipe after `CATEGORY=` (`CATEGORY=Archetype,A ~ B`), or the key's head written again at its end
    (`A ~ BA` for `A ~ B`). Only a correction that a loaded row declares makes the row a typo."""
    if base.startswith("CATEGORY=") and "," in base:
        return base.split(",", 1)[1].strip()
    head = base.split(" ~ ", 1)[0]
    if " ~ " in base and base.endswith(head) and len(base) > len(head) + len(" ~ ") + len(head):
        return base[:-len(head)].strip()
    return None


def slug(name: str) -> str:
    out, last = [], True
    for c in name:
        if c.isascii() and c.isalnum():
            out.append(c.lower())
            last = False
        elif not last:
            out.append("_")
            last = True
    return "".join(out).rstrip("_")


def key_digest(key: str) -> str:
    h = 0xcbf29ce484222325
    for byte in key.encode("utf-8"):
        h = ((h ^ byte) * 0x00000100000001b3) & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"


def unit_id(book, kind, key, collides) -> str:
    return f"{book}:{kind}:{slug(key)}__{key_digest(key)}" if collides else f"{book}:{kind}:{slug(key)}"


# --- the shared library's re-attribution (rows walked under core_essentials only) -----------------
RACE_TRUE_BOOK = {
    **{s: "core_rulebook" for s in ("dwarf", "elf", "gnome", "half_elf", "half_orc", "halfling", "human")},
    **{s: "bestiary" for s in ("aasimar", "drow", "duergar", "goblin", "hobgoblin", "kobold", "merfolk", "orc",
                               "svirfneblin", "tengu", "tiefling")},
    **{s: "bestiary_2" for s in ("dhampir", "fetchling", "grippli", "ifrit", "oread", "sylph", "undine")},
    **{s: "bestiary_3" for s in ("catfolk", "ratfolk", "suli", "vanara", "vishkanya")},
    **{s: "bestiary_4" for s in ("changeling", "kitsune", "nagaji", "samsaran", "wayang", "kasatha", "trox",
                                 "wyrwood", "wyvaran")},
    "gillman": "inner_sea_world_guide", "strix": "inner_sea_world_guide", "skinwalker": "bestiary_5",
    "rougarou": "bestiary_6", "ghoran": "ultimate_wilderness"}
RACE_CHASSIS_ALREADY_NATIVE = ("ghoran",)
RACE_NEWEST_PRINTING = {s: "advanced_race_guide" for s in RACE_TRUE_BOOK if s not in (
    "changeling", "kitsune", "nagaji", "samsaran", "wayang", "kasatha", "trox", "wyrwood", "wyvaran",
    "skinwalker", "rougarou", "ghoran")}
SOURCELONG_TO_BOOK = {
    "Core Rulebook": "core_rulebook", "Bestiary": "bestiary", "Bestiary 2": "bestiary_2",
    "Bestiary 3": "bestiary_3", "Bestiary 4": "bestiary_4", "Bestiary 5": "bestiary_5",
    "Bestiary 6": "bestiary_6", "Advanced Player's Guide": "advanced_players_guide",
    "Advanced Race Guide": "advanced_race_guide", "Advanced Class Guide": "advanced_class_guide",
    "Ultimate Magic": "ultimate_magic", "Ultimate Combat": "ultimate_combat",
    "Ultimate Equipment": "ultimate_equipment", "Ultimate Intrigue": "ultimate_intrigue",
    "Ultimate Wilderness": "ultimate_wilderness", "Pathfinder Unchained": "pathfinder_unchained",
    "Monster Codex": "monster_codex", "Bonus Bestiary": "bonus_bestiary", "Inner Sea Races": "inner_sea_races",
    "Horror Adventures": "horror_adventures", "Inner Sea World Guide": "inner_sea_world_guide",
    "Inner Sea Combat": "inner_sea_combat", "Occult Adventures": "occult_adventures",
    "Inner Sea Bestiary": "inner_sea_bestiary", "Inner Sea Gods": "inner_sea_gods"}
# The retired producer's Decision 17 removals: ids of frozen books only, so they never touch an added book.
DUPLICATE_CHOOSER_IDS = frozenset(
    [f"advanced_players_guide:class_feature:{s}_bloodline" for s in (
        "aquatic", "boreal", "deep_earth", "dreamspun", "protean", "serpentine", "shadow", "starsoul",
        "stormborn", "verdant")]
    + [f"core_rulebook:class_feature:{s}_bloodline" for s in (
        "aberrant", "abyssal", "arcane", "celestial", "destined", "draconic", "elemental", "fey", "infernal",
        "undead")]
    + ["advanced_race_guide:class_feature:imperious_bloodline", "advanced_race_guide:class_feature:kobold_bloodline",
       "adventurers_guide:class_feature:enlightened_bloodrager_bloodline_feat",
       "monster_codex:class_feature:ghoul_bloodline", "occult_adventures:class_feature:ectoplasm_bloodline",
       "occult_adventures:class_feature:psychic_bloodline", "ultimate_magic:class_feature:accursed_bloodline",
       "ultimate_magic:class_feature:djinni_bloodline", "ultimate_magic:class_feature:efreeti_bloodline"]
    + [f"ultimate_magic:class_feature:{s}_bloodline" for s in ("maestro", "marid", "rakshasa", "shaitan")])


# --- the walk ---------------------------------------------------------------------------------------

def walk(base: str, lst_only: bool):
    out = []
    for dirpath, _dirs, files in os.walk(base):
        out += [os.path.join(dirpath, f) for f in files if not lst_only or f.endswith(".lst")]
    return sorted(out, key=lambda p: os.path.normpath(p).split(os.sep))  # Rust PathBuf order


# Rulings lane T4 (c): set by `book_lane.run_system` for one system book run: a file that is not UTF-8 is read as
# Windows-1252 (`system_lane.decode`) instead of being unknown. Off for Pathfinder and Starfinder.
CP1252_FALLBACK = False


def lines_of(path: str):
    """Rust `read_to_string(..).lines()`; None when the file is not UTF-8 (but `CP1252_FALLBACK`)."""
    with open(path, "rb") as fh:
        raw = fh.read()
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        if not CP1252_FALLBACK:
            return None
        import system_lane
        text = system_lane.decode(raw, path)
    parts = text.split("\n")
    if parts and parts[-1] == "":
        parts.pop()
    return [p[:-1] if p.endswith("\r") else p for p in parts]


def book_name_sets(base: str, files=None, race_rule=None):
    """One book's `CR:`-bearing race-row names, and its `CLASS:` names with a `PC` type segment. `files`: the
    (path, tag) list of a `.pcc` book (system lane); the tag then names the race and class files."""
    monsters, pcs = set(), set()
    listed = [(p, t) for p, t in files] if files is not None else [(p, None) for p in walk(base, lst_only=False)]
    for path, tag in listed:
        bn = os.path.basename(path)
        if tag is None:
            is_race = "_races" in bn and "companion" not in bn and "familiar" not in bn
            is_class = "classes" in bn
        else:
            is_race = kind_from_pcc_tag(tag, bn) == "race"
            is_class = kind_from_pcc_tag(tag, bn) == "class"
        if not (is_race or is_class):
            continue
        for line in lines_of(path) or []:
            fields = line.split("\t")
            first = fields[0].strip()
            if is_race and first and not first.startswith("#") and not is_directive(first) \
                    and is_monster_race_row(fields, tag is not None, race_rule):
                monsters.add(first)
            if is_class:
                name = ty = None
                for f in fields:
                    if f.startswith("CLASS:"):
                        name = f[len("CLASS:"):].strip()
                    elif f.startswith("TYPE:"):
                        ty = f[len("TYPE:"):].strip()
                if name is not None and ty is not None and "PC" in ty.split("."):
                    pcs.add(name)
    return monsters, pcs


def race_path_slug(parts):
    return parts[parts.index("races") + 1] if "races" in parts[:-1] else None


def enumerate_book(corpus, book, rel, corpus_pcs, names, pcc_files=None, options=None):
    """`pcc_files`: the (path, tag) list of a `.pcc` book (system lane); None walks the book folder (Pathfinder)."""
    tags = dict(pcc_files) if pcc_files is not None else {}
    if pcc_files is not None:
        refine_kind = lambda *a: REFINE(*a, pc_race_rule=True, race_rule=race_rule_of(book))  # noqa: E731
    else:
        refine_kind = REFINE
    files = [p for p, _t in pcc_files] if pcc_files is not None else walk(os.path.join(corpus, rel), lst_only=True)
    monsters, book_pcs = names[book]
    disp = Counter({d: 0 for d in DISPOSITIONS})
    units, mod_targets, categories, unknown, not_enumerated = [], [], {}, [], set()
    left_out = set()  # (kind, key) of rows that are no unit by rule; a `.MOD` of one must not bring it back
    internal_rows = {}  # (kind, key) -> the unit of this book's `Internal` row; held only when its book `.MOD`s it
    copy_targets = set()
    system = pcc_files is not None  # a `.pcc` book of a system lane: no row with a name and a token is dropped (F5)
    not_units = defaultdict(list)  # system lane: reason -> "file:line" of each row that is no unit
    pointed = set()  # system lane: every name an `ABILITY:` token of this book points to (lowercased)
    system_internal = []  # system lane: (unit, has content) of each Internal row
    if book == "advanced_class_guide":  # the retired producer's one-book `.COPY=` template rule
        for path in files:
            if file_kind(os.path.basename(path)) == "equipment_modifier":
                for line in lines_of(path) or []:
                    first = line.split("\t", 1)[0].strip()
                    if ".COPY=" in first:
                        copy_targets.add(first.split(".COPY=", 1)[0].strip().lower())
    for path in files:
        fn = os.path.basename(path)
        parts = os.path.relpath(path, corpus).split(os.sep)
        kind, lines = file_kind(fn), lines_of(path)
        if path in tags:
            kind = kind_from_pcc_tag(tags[path], fn)
            if kind is None and tags[path] in NON_OBJECT_TAGS and lines is not None:
                not_enumerated.add(fn)
                disp["engine_config_file"] += sum(1 for l in lines if l.split("\t", 1)[0].strip())
                continue
            if kind is None or lines is None:
                unknown.append(os.path.relpath(path, corpus))
                not_enumerated.add(fn)
                disp["not_enumerated_file"] += sum(1 for l in (lines or []) if l.split("\t", 1)[0].strip())
                continue
        if kind is None or lines is None:
            bucket, key = CI._classify_kind_by_filename(fn, book)
            if bucket == "kind_unenumerable" and PROFICIENCY_FILE.search(fn):
                bucket = "non_object_file"
            if lines is None or (bucket == "kind_unenumerable" and str(key).startswith("unclassified:")):
                unknown.append(os.path.relpath(path, corpus))
            not_enumerated.add(fn)
            label = "engine_config_file" if bucket == "non_object_file" else "not_enumerated_file"
            disp[label] += sum(1 for l in (lines or []) if l.split("\t", 1)[0].strip())
            continue
        race_slug = race_path_slug(parts)
        slug_book = RACE_TRUE_BOOK.get(race_slug) if book == SHARED_LIBRARY else None
        newest = RACE_NEWEST_PRINTING.get(race_slug) if book == SHARED_LIBRARY else None
        pfs = "_pfs" in parts
        directive_book = None
        class_now = None  # system lane: the class whose block the next lines of a class file belong to
        under_mod = False  # system lane (G5): the lines below sit under a class `.MOD` row
        for idx, line in enumerate(lines):
            ln = idx + 1
            fields = line.split("\t")
            first = fields[0].strip()
            if not first:
                continue
            if first.startswith("#"):
                disp["comment_or_disabled"] += 1
                continue
            if system and kind == "class" and first.startswith(("SUBCLASS", "SUBSTITUTIONCLASS", "SUBSTITUTIONLEVEL")) \
                    and class_now is None:  # F5: a class variant line under no CLASS: row of this book: named
                disp["class_level_line"] += 1
                not_units[CLASS_MOD_LINE if under_mod else
                          "SUBCLASS or SUBSTITUTIONCLASS line under no CLASS: row of this book"].append(f"{fn}:{ln}")
                continue
            # G5: in a system book a head made only of digits (`24:REPEATLEVEL:4`) is a level line, not a directive
            # rulings lane T4 (a): under a CLASS: row of this book a SUBCLASS/SUBSTITUTION... line is part of the class
            # record (`data.class_lines`), not a tag-headed row: it takes the class-line branch below
            class_sub = system and kind == "class" and class_now is not None and first.startswith(CLASS_SUB_HEADS)
            if is_directive(first) and not first.startswith("CLASS:") and not class_sub \
                    and not (system and first.split(":", 1)[0].isdigit()):
                if system and not first.startswith("SOURCE"):  # small systems lane: named, not dropped
                    not_units[TAG_HEADED_ROW].append(f"{fn}:{ln}")
                if book == SHARED_LIBRARY and slug_book is None and "SOURCELONG:" in line:
                    directive_book = SOURCELONG_TO_BOOK.get(line.split("SOURCELONG:")[1].split("\t", 1)[0].strip())
                disp["directive_line"] += 1
                continue
            resolved = (slug_book or directive_book) if book == SHARED_LIBRARY else None
            if system and options and path in options and ".MOD" not in first and not first.endswith(".FORGET"):
                ident = first.split(".COPY=", 1)[1] if ".COPY=" in first else mod_base_name(first)
                if S_option_drops(options[path], [ident, token_value(fields, "KEY:")], token_value(fields, "CATEGORY:")):
                    not_units["excluded by the INCLUDE/EXCLUDE option of its .pcc line"].append(f"{fn}:{ln}")
                    continue
            if system:
                for f in fields[1:]:
                    if f.strip().startswith("ABILITY:"):
                        pointed.update(x.strip().lower() for x in f.strip()[len("ABILITY:"):].split("|") if x.strip())
            internal = first.startswith("CATEGORY=Internal|") or any(f.strip() == "CATEGORY:Internal"
                                                                    for f in fields)
            if system and ".MOD" in first:
                internal = False  # system lane: `CATEGORY=Internal|X.MOD` is a .MOD row (merged into X), not a row
            if kind == "ability":
                internal = False
            elif kind == "class_feature":
                internal = internal and class_feature_internal_row_is_bare_marker(fields)
            if internal:
                disp["internal_namespace"] += 1
                rk, name, key = refine_kind(kind, fields, monsters, book_pcs, corpus_pcs), mod_base_name(first), \
                    token_value(fields, "KEY:")
                unit = {"book": resolved or book, "source_book": book, "kind": rk, "key": name if key is None else key,
                        "name": name, "origin": "declared", "file": fn, "line": ln,
                        "type_facet": token_value(fields, "TYPE:"),
                        "visible": not any(f.strip() == "VISIBLE:NO" for f in fields),
                        "category": token_value(fields, "CATEGORY:")}
                for n in (name, key):
                    if n:
                        internal_rows.setdefault((rk, n.lower()), unit)
                if system:
                    unit["row_text"] = line.strip()  # F5: an Internal row of a shared key is told apart by its text
                    system_internal.append((unit, any(f.strip().startswith(("ABILITY:", "AUTO:", "TEMPLATE:"))
                                                      or _upper_then_colon(f.strip(), "BONUS") for f in fields[1:])))
                continue
            visible = not any(f.strip() == "VISIBLE:NO" for f in fields)
            if first.endswith(".FORGET"):
                disp["forget_directive"] += 1
                if system:
                    not_units[".FORGET row (it removes an object; no record of its own)"].append(f"{fn}:{ln}")
                continue
            if ".MOD" in first:
                class_now = None
                under_mod = kind == "class" and first.startswith("CLASS:")
                disp["mod_record"] += 1
                head = MOD_CATEGORY_HEAD.match(first) if system else None
                if head and token_value(fields, "CATEGORY:") is None:  # fix lane 6 G3 d: filed as its target is
                    fields = list(fields) + [f"CATEGORY:{head.group(1).strip()}"]
                mod_targets.append((refine_kind(kind, fields, monsters, book_pcs, corpus_pcs),
                                    mod_base_name(first[:first.index(".MOD")]), fn, ln, resolved))
                continue
            if pfs and ".COPY=" not in first and all(
                    not f.strip() or f.strip().lstrip("!").split(":", 1)[0] in ("TYPE", "PRECHARACTERTYPE")
                    for f in fields[1:]):
                disp["pfs_legality_only_row"] += 1
                continue
            if kind == "equipment_modifier" and (token_value(fields, "KEY:") or first).strip().lower() in copy_targets:
                disp["copy_template_row"] += 1
                continue
            if kind == "class" and not first.startswith("CLASS:"):
                disp["class_level_line"] += 1
                if system:
                    not_units[CLASS_MOD_LINE if under_mod else
                              "class level or SUBCLASS line (in its class record: data.class_lines)"].append(f"{fn}:{ln}")
                continue
            if system and kind == "class":
                under_mod = False
                cname = first[len("CLASS:"):].strip()
                if cname == class_now:  # a further CLASS: line of the class above: part of that class's record (F11)
                    disp["class_level_line"] += 1
                    not_units["further CLASS: line of the class above (in its class record: data.class_lines)"].append(f"{fn}:{ln}")
                    continue
                class_now = cname
            if kind == "race_trait" and not system:
                if any(f.lstrip().startswith("TYPE:") and "FavoredClassBonus" in f.lstrip()[5:].split(".")
                       for f in fields):
                    disp["race_favored_class_bonus_row"] += 1
                    left_out.update(("race_trait", n.lower()) for n in (first, token_value(fields, "KEY:")) if n)
                    continue
                if any(f.strip() == "CATEGORY:Choice" for f in fields):
                    disp["race_choice_suboption_row"] += 1
                    left_out.update(("race_trait", n.lower()) for n in (first, token_value(fields, "KEY:")) if n)
                    continue
                if (not has_token(fields, "TYPE:") and not has_token(fields, "DESC:")
                        and not has_token(fields, "BONUS") and any("AUTOMATIC" in f for f in fields)):
                    disp["race_trait_pure_ability_pointer_row"] += 1
                    continue
                if (token_value(fields, "TYPE:") or "").split(".")[0].startswith("ClassLevelAdjustment") \
                        and has_token(fields, "TYPE:"):
                    disp["race_trait_class_level_adjustment_row"] += 1
                    continue
            if ".COPY=" in first:
                name, origin = first.split(".COPY=", 1)[1], "copy"
            elif first.startswith("CLASS:"):
                name, origin = first[len("CLASS:"):], "declared"
            elif first.startswith("CATEGORY=") and "|" in first:
                name, origin = first.split("|", 1)[1], "declared"
            else:
                name, origin = first, "declared"
            rk = refine_kind(kind, fields, monsters, book_pcs, corpus_pcs)
            if pcc_files is not None and origin == "copy":  # system lane F4: a copy is never refused; kind of its base
                units.append({"book": resolved or book, "source_book": book, "kind": rk,
                              "key": name if token_value(fields, "KEY:") is None else token_value(fields, "KEY:"),
                              "name": name, "origin": origin, "file": fn, "line": ln,
                              "type_facet": token_value(fields, "TYPE:"), "visible": visible,
                              "copy_of": mod_base_name(first.split(".COPY=", 1)[0]), "row_text": line.strip()})
                disp["unit_row"] += 1
                continue
            if not system and not has_classifying_token(rk, fields):
                disp["missing_classifying_token"] += 1
                continue
            key = token_value(fields, "KEY:")
            attributed = resolved or book
            if rk == "race":
                attributed = book if race_slug in RACE_CHASSIS_ALREADY_NATIVE else (newest or attributed)
            if rk == "class_feature":
                categories[(fn, ln)] = token_value(fields, "CATEGORY:")
            disp["unit_row"] += 1
            units.append({"book": attributed, "source_book": book, "kind": rk, "key": name if key is None else key,
                          "name": name, "origin": origin, "file": fn, "line": ln,
                          "type_facet": token_value(fields, "TYPE:"), "visible": visible})
            if system:
                units[-1]["row_text"] = line.strip()
                if filed_by_category(kind, fields):
                    units[-1]["by_category"] = True  # F6 b, c: filed by its CATEGORY, not by its file
    return {"disp": disp, "units": units, "mod_targets": mod_targets, "categories": categories, "left_out": left_out,
            "internal_rows": internal_rows, "not_units": not_units, "pointed": pointed, "system": system,
            "system_internal": system_internal,
            "unknown": unknown, "not_enumerated": sorted(not_enumerated)}


def disambiguate(units, categories):
    """The retired producer's two class-feature identity splits, in its order."""
    assigned = defaultdict(dict)
    for u in units:  # fallback-key rows: a later CATEGORY gets its own identity
        if u["kind"] != "class_feature" or u["key"] != u["name"]:
            continue
        cat = categories.get((u["file"], u["line"]))
        if cat == "Internal" or (u["type_facet"] or "").endswith("Choice"):
            continue
        g = assigned[u["key"]]
        if not g:
            g[cat] = u["key"]
        elif cat in g:
            u["key"] = g[cat]
        else:
            g[cat] = u["key"] = f"{u['key']} ~ {cat if cat is not None else 'Uncategorized'}"
    assigned = defaultdict(dict)
    for u in units:  # keyed rows: a second name under one KEY gets its own identity
        if u["kind"] != "class_feature" or u["key"] == u["name"]:
            continue
        g = assigned[u["key"]]
        if not g:
            g[u["name"]] = u["key"]
        elif u["name"] in g:
            u["key"] = g[u["name"]]
        else:
            g[u["name"]] = u["key"] = f"{u['key']} ~ {u['name']}"
    return units


KIND_FAMILY = {k: "race" for k in ("race", "monster", "companion")}
KIND_FAMILY.update({k: "ability" for k in ("ability", "class_feature", "race_trait", "feat", "trait", "monster_ability")})


def copy_kinds(en) -> None:
    """System lane F4: a `.COPY=` unit (it carries `copy_of`, set for a `.pcc` book only) takes the kind of its base:
    the declared unit of the same kind family whose key or name is the base, in its own book first, then in any
    book; a chain of copies is followed."""
    def fam(k):
        return KIND_FAMILY.get(k, k)
    index: dict[tuple, list] = defaultdict(list)
    for b, e in en.items():
        for u in e["units"]:
            for n in {u["key"], u["name"]}:
                index[(fam(u["kind"]), n.lower())].append((b, u))
    for _round in range(5):
        for b, e in en.items():
            for u in e["units"]:
                if "copy_of" not in u:
                    continue
                hits = [x for x in index.get((fam(u["kind"]), u["copy_of"].lower()), []) if x[1] is not u]
                own_kind = u.setdefault("row_kind", u["kind"])  # the kind its own row and file give
                hits.sort(key=lambda x: (x[0] != b, x[1]["kind"] != own_kind, x[1].get("file") != u["file"]))
                if hits:
                    u["kind"] = hits[0][1]["kind"]


def enumerate_corpus(corpus: str, book_dirs: dict[str, str], frozen_books=frozenset(), book_files=None,
                     book_options=None):
    """Every table book, as the retired producer's `main` did: (book -> enumeration, final units).
    The two `.MOD` rules the retired producer lacked (a `.MOD` of the book's own Internal row holds that row as
    the unit instead of a rescue; a `.MOD` whose target is a typo of a held key is listed) apply to added books only: a book of `frozen_books` keeps the frozen file's units, which are never edited."""
    book_files = book_files or {}  # book -> its `.pcc` (path, tag) list (system lane); absent: the folder walk
    names = {b: book_name_sets(os.path.join(corpus, d), book_files.get(b),
                               race_rule_of(b) if b in book_files else None) for b, d in book_dirs.items()}
    corpus_pcs = set().union(set(), *(pcs for _m, pcs in names.values()))
    book_options = book_options or {}  # system lane F10: book -> {file path: INCLUDE/EXCLUDE groups}
    en = {b: enumerate_book(corpus, b, book_dirs[b], corpus_pcs, names, book_files.get(b), book_options.get(b))
          for b in sorted(book_dirs)}
    copy_kinds(en)
    pointed_all = set().union(set(), *(e["pointed"] for e in en.values()))
    for b, e in en.items():  # system lane F5: an Internal row with content that a record points to is a unit
        for unit, content in e["system_internal"]:
            names = {n.lower() for n in (unit["name"], unit["key"]) if n}
            if content and names & pointed_all:
                unit.pop("category", None)
                e["units"].append(unit)
                e["disp"]["internal_namespace"] -= 1
                e["disp"]["unit_row"] += 1
    declared = {(u["kind"], s.lower()) for e in en.values() for u in e["units"] for s in (u["name"], u["key"])}
    # system lane: a `.COPY=` unit took its base's kind (copy_kinds), its `.MOD` row kept the row's own kind; the key
    # is declared for every kind of the family (a `.MOD` of a copied monster is not rescued as a race)
    declared |= {(k, s.lower()) for e in en.values() for u in e["units"] if "copy_of" in u
                 for s in (u["name"], u["key"]) for k, f in KIND_FAMILY.items() if f == KIND_FAMILY.get(u["kind"])}
    left_out = set().union(*(e["left_out"] for e in en.values())) - declared
    for b, e in en.items():
        rescued, e["mod_only_rescue"], e["duplicate_mod_target"], e["duplicate_identity"] = set(), 0, 0, 0
        e["mod_of_a_row_left_out"], e["internal_rows_held_for_their_mod"], e["mod_typo_targets"] = 0, 0, {}
        held_internal = set()
        for kind, base, fn, ln, resolved in e["mod_targets"]:
            if (kind, base.lower()) in declared or (kind == "ability" and ("trait", base.lower()) in declared):
                continue
            new_rules = b not in frozen_books
            internal = e["internal_rows"].get((kind, base.lower())) if new_rules else None
            if internal is not None:  # this book declares the key as an Internal row: that row is the unit, once
                if id(internal) not in held_internal:
                    held_internal.add(id(internal))
                    e["internal_rows_held_for_their_mod"] += 1
                    e["disp"]["internal_namespace"] -= 1
                    e["disp"]["unit_row"] += 1
                    e["categories"][(internal["file"], internal["line"])] = internal.pop("category")
                    e["units"].append(internal)
                continue
            fixed = mod_typo_correction(base)
            if new_rules and fixed is not None and (kind, fixed.lower()) in declared:  # a typo of a held key: listed, no unit
                e["mod_typo_targets"][f"{fn}:{ln}"] = f"{base} -> {fixed}"
                continue
            if (kind, base.lower()) in left_out:  # the row is no unit by rule; its `.MOD` does not undo that
                e["mod_of_a_row_left_out"] += 1
                continue
            if (kind, base.lower()) in rescued:  # a second `.MOD` of one rescued base: no unit
                e["duplicate_mod_target"] += 1
                continue
            rescued.add((kind, base.lower()))
            e["mod_only_rescue"] += 1
            e["units"].append({"book": resolved or b, "source_book": b, "kind": kind, "key": base, "name": base,
                               "origin": "mod_only", "file": fn, "line": ln, "type_facet": None, "visible": True})
    for e in en.values():  # system lane F5: every Internal row that is still no unit, by name
        held = {id(u) for u in e["units"]}
        for unit, content in e["system_internal"]:
            if id(unit) not in held:
                e["not_units"]["CATEGORY:Internal row no written record points to" if content else
                               "CATEGORY:Internal row with no ABILITY, BONUS, AUTO or TEMPLATE token"].append(
                    f"{unit['file']}:{unit['line']}")
    for e in en.values():  # F6 b, d: a row filed by its CATEGORY that is an exact twin of a row of another kind
        if not e.get("system"):
            continue
        others = {(KIND_FAMILY.get(u["kind"], u["kind"]), u["key"].lower(), twin_text(u.get("row_text")))
                  for u in e["units"] if not u.get("by_category") and u.get("row_text") is not None}
        kept = []
        for u in e["units"]:
            if u.get("by_category") and (KIND_FAMILY.get(u["kind"], u["kind"]), u["key"].lower(),
                                         twin_text(u.get("row_text"))) in others:
                e["duplicate_identity"] = e.get("duplicate_identity", 0) + 1
                e["not_units"]["exact twin of an earlier row"].append(f"{u['file']}:{u['line']}")
                continue
            kept.append(u)
        e["units"] = kept
    for e in en.values():
        seen, kept, rows_seen = set(), [], {}
        twin = twin_text if e.get("system") else (lambda t: t)  # F6 d: tab runs aside (a system book)
        for u in disambiguate(e["units"], e["categories"]):
            if (u["kind"], u["key"]) in seen:
                text = twin(u.get("row_text"))
                if text is not None and text not in rows_seen.get((u["kind"], u["key"]), ()):  # F5: rows that differ
                    rows_seen[(u["kind"], u["key"])].add(text)
                    u["second_of_key"] = True
                    kept.append(u)
                    continue
                e["duplicate_identity"] += 1
                if text is not None:
                    e["not_units"]["exact twin of an earlier row"].append(f"{u['file']}:{u['line']}")
                elif e.get("system"):  # never a silent drop in a system book (a second .MOD rescue of one key)
                    e["not_units"]["a second unit of a key already held (no row of its own)"].append(
                        f"{u['file']}:{u['line']}")
            else:
                seen.add((u["kind"], u["key"]))
                rows_seen[(u["kind"], u["key"])] = {twin(u.get("row_text"))}
                kept.append(u)
        e["units"] = kept
    native = {(u["book"], u["kind"], u["key"]) for e in en.values() for u in e["units"]
              if u["book"] == u["source_book"]}
    for e in en.values():  # a shared-library row restating its own book's declaration
        e["units"] = [u for u in e["units"] if not (u["source_book"] == SHARED_LIBRARY and u["book"] != SHARED_LIBRARY
                                                    and (u["book"], u["kind"], u["key"]) in native)]
    units = [u for e in en.values() for u in e["units"] if u["book"] != SHARED_LIBRARY]  # residuals deleted
    population = Counter((u["book"], u["kind"], slug(u["key"])) for u in units)
    for u in units:
        u["id"] = unit_id(u["book"], u["kind"], u["key"], population[(u["book"], u["kind"], slug(u["key"]))] > 1)
        if u.get("second_of_key"):  # F5: a second row of one key (system lane) gets its own id
            u["id"] += f"__{slug(os.path.splitext(u['file'])[0])}_{u['line']}"
    units = [u for u in units if u["id"] not in DUPLICATE_CHOOSER_IDS]
    units.sort(key=lambda u: (u["book"], KINDS.index(u["kind"]), u["key"], u["id"]))
    return en, units


# Units of an added book left out because the record is the creature of a third-party copyright line of
# the book's `.pcc` (the license rule for added books: such a record is left out and listed). unit id ->
# the reason, printed in the book's `third_party_left_out`.
_DEATH_WORM = "the Death Worm: a third-party monster-book `COPYRIGHT:` line of _heroes_of_golarion.pcc"
THIRD_PARTY_LEFT_OUT: dict[str, str] = {
    "heroes_of_golarion:companion:companion_death_worm": _DEATH_WORM,
    "heroes_of_golarion:companion:beast_speaker_mastery_death_worm": _DEATH_WORM,
    "heroes_of_golarion:ability:beast_speaker_companion_death_worm": _DEATH_WORM,
}


# --- oracle and frozen file -------------------------------------------------------------------------

def oracle_paths():
    corpus = os.environ.get("PCGEN_CORPUS_ROOT")
    repo_dir = os.environ.get("PCGEN_REPO_DIR") or (os.path.dirname(corpus) if corpus else None)
    if not corpus or not os.path.isdir(corpus):
        raise Refused("NO ORACLE: set PCGEN_CORPUS_ROOT (scripts/fetch-pcgen-oracle.sh)")
    return corpus, repo_dir


def pinned_sha(repo: str, repo_dir: str | None) -> str:
    with open(os.path.join(repo, "scripts/pcgen-oracle-pin.env"), encoding="utf-8") as fh:
        pin = next(l.split("=", 1)[1].split("#")[0].strip() for l in fh if l.startswith("PCGEN_ORACLE_SHA="))
    head = subprocess.run(["git", "-C", repo_dir or ".", "rev-parse", "HEAD"], capture_output=True,
                          text=True).stdout.strip()
    if head != pin:
        raise Refused(f"OFF_PIN oracle HEAD {head or '?'} != pin {pin}")
    return pin


def frozen_units(repo: str):
    with open(os.path.join(repo, FROZEN), encoding="utf-8") as fh:
        return json.load(fh)["units"]


def produce(repo: str, corpus: str, sha: str, books: list[str], book_dirs: dict[str, str]) -> dict:
    frozen = {u["book"] for u in frozen_units(repo)}
    for b in books:
        if b not in book_dirs:
            raise Refused(f"{b}: not a row of the book table (system_books.rs BOOK_DIRS)")
        if b in frozen:
            raise Refused(f"{b}: has units in the frozen {FROZEN}; an added book has none")
        if b == SHARED_LIBRARY:
            raise Refused(f"{b}: the shared library; its rows belong to the books that print them")
    asked = sorted(set(books))
    en, units = enumerate_corpus(corpus, book_dirs, frozen) if asked else ({}, [])
    out_books, out_units = [], []
    for b in asked:
        e = en[b]
        if e["unknown"]:
            raise Refused("UNCLASSIFIED_FILES " + " ".join(e["unknown"]))
        us = [u for u in units if u["source_book"] == b]
        n = e["disp"]["unit_row"] + e["mod_only_rescue"] - e["duplicate_identity"]
        if n != len(us) or any(u["book"] != b for u in us):
            raise Refused(f"{b}: units {len(us)} != unit_row + mod_only_rescue - duplicate_identity ({n})")
        left_out = {u["id"]: THIRD_PARTY_LEFT_OUT[u["id"]] for u in us if u["id"] in THIRD_PARTY_LEFT_OUT}
        us = [u for u in us if u["id"] not in left_out]
        unproven = sorted({u["kind"] for u in us} - KINDS_PROVEN)
        if unproven:
            raise Refused(f"{b}: unproven kind(s) {', '.join(unproven)} (KINDS_PROVEN; see --agreement)")
        out_books.append({"id": b, "dir": book_dirs[b], "rows": sum(e["disp"].values()), "units": len(us),
                          "dispositions": dict(e["disp"]), "duplicate_identity": e["duplicate_identity"],
                          "duplicate_mod_target": e["duplicate_mod_target"],
                          "mod_only_rescue": e["mod_only_rescue"], "files_not_enumerated": e["not_enumerated"],
                          **({"mod_of_a_row_left_out": e["mod_of_a_row_left_out"]} if e["mod_of_a_row_left_out"] else {}),
                          **({"internal_rows_held_for_their_mod": e["internal_rows_held_for_their_mod"]}
                             if e["internal_rows_held_for_their_mod"] else {}),
                          **({"mod_typo_targets": e["mod_typo_targets"]} if e["mod_typo_targets"] else {}),
                          **({"third_party_left_out": left_out} if left_out else {})})
        out_units += [{"id": u["id"], "book": b, "kind": u["kind"], "name": u["name"], "corpus_key": u["key"],
                       "origin": u["origin"], "visible": u["visible"], "type_facet": u["type_facet"],
                       "source_file": u["file"], "source_line": u["line"]} for u in us]
    return {
        "schema_version": 1,
        "generated_by": "scripts/book_inventory_producer.py",
        "oracle_sha": sha,
        "contract": ("Units of the Pathfinder books added after the frozen docs/work-inventory.json, made by the "
                     "retired producer's enumeration rules. Every row of an added book is in exactly one "
                     "disposition; units = unit_row + mod_only_rescue - duplicate_identity - third_party_left_out per book. "
                     "Deterministic: no timestamp."),
        "kinds_proven": sorted(KINDS_PROVEN),
        "books": out_books,
        "totals": {"books": len(out_books), "units": len(out_units),
                   "by_kind": dict(sorted(Counter(u["kind"] for u in out_units).items()))},
        "units": out_units,
    }


def render(inv: dict) -> str:
    return json.dumps(inv, indent=1, sort_keys=True) + "\n"


FIELDS = (("id", "id"), ("name", "name"), ("key", "corpus_key"), ("origin", "origin"), ("visible", "visible"),
          ("type_facet", "type_facet"))
TRAP_EXEMPT = ("unit_row", "engine_config_file", "not_enumerated_file")


def agreement(repo: str, corpus: str, book_dirs: dict[str, str], tsv: str) -> int:
    """Per kind: units both ways on (book, source_file, source_line), and matched units whose fields differ.
    Per frozen book: whether its trap counts equal the retired producer's (printed)."""
    with open(os.path.join(repo, FROZEN), encoding="utf-8") as fh:
        whole = json.load(fh)
    funits = whole["units"]
    books = {u["book"] for u in funits}
    frozen, produced = defaultdict(dict), defaultdict(dict)
    for u in funits:
        frozen[u["kind"]][(u["book"], u["source_file"], u["source_line"])] = u
    en, units = enumerate_corpus(corpus, book_dirs, books)
    for u in units:
        if u["book"] in books:
            produced[u["kind"]][(u["book"], u["file"], u["line"])] = u
    with open(tsv, "w", encoding="utf-8") as fh:
        fh.write("kind\tfrozen\tproduced\tboth\tfrozen_only\tproduced_only\tfields_differ\n")
        for k in sorted(set(frozen) | set(produced)):
            f, p = frozen[k], produced[k]
            both = f.keys() & p.keys()
            differ = sum(1 for x in both if any(p[x][a] != f[x][b] for a, b in FIELDS))
            fh.write(f"{k}\t{len(f)}\t{len(p)}\t{len(both)}\t{len(f.keys() - p.keys())}\t"
                     f"{len(p.keys() - f.keys())}\t{differ}\n")
    traps = {b["id"]: b.get("trap_hits") for b in whole.get("books", []) if b.get("trap_hits") is not None}
    differ = []
    for b, th in traps.items():
        if b not in en:
            continue
        e = en[b]
        mine = {k: v for k, v in e["disp"].items() if v and k not in TRAP_EXEMPT}
        if e["mod_only_rescue"]:
            mine["mod_only_rescue"] = e["mod_only_rescue"]
        if e["duplicate_identity"] + e["duplicate_mod_target"]:  # the retired producer counted both as one
            mine["duplicate_identity"] = e["duplicate_identity"] + e["duplicate_mod_target"]
        if mine != {k: v for k, v in th.items() if k not in ("copy_record", "invisible_record")}:
            differ.append(b)
    print(f"agreement over {len(books)} frozen books -> {tsv}; trap counts differ in {len(differ)} of "
          f"{len([b for b in traps if b in en])} books {' '.join(differ)}".rstrip())
    return 0


def books_in_file(out: str) -> list[str]:
    """The book ids of an inventory file; a file that is not one is refused (exit 1), not a traceback."""
    with open(out, encoding="utf-8") as fh:
        text = fh.read()
    try:
        return [b["id"] for b in json.loads(text)["books"]]
    except (ValueError, KeyError, TypeError) as e:
        raise Refused(f"{out}: not a book inventory ({type(e).__name__}: {e})")


def books_to_write(out: str, asked: list[str], replace: bool) -> list[str]:
    """The books the written file holds: those already in it plus the asked ones (only the asked, with --replace)."""
    have = [] if replace or not os.path.exists(out) else books_in_file(out)
    return list(dict.fromkeys(have + asked))


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out")
    ap.add_argument("--book", action="append", default=[])
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--replace", action="store_true", help="the file holds only the --book arguments")
    ap.add_argument("--agreement")
    ap.add_argument("--repo", default=REPO)
    a = ap.parse_args(argv)
    if not (a.out or a.agreement) or (a.check and a.book):
        ap.print_usage(sys.stderr)
        return 2
    book_dirs = FileFinder.BOOK_DIRS
    try:
        corpus, repo_dir = oracle_paths()
        sha = pinned_sha(a.repo, repo_dir)
        if a.agreement:
            return agreement(a.repo, corpus, book_dirs, a.agreement)
        out = a.out if os.path.isabs(a.out) else os.path.join(a.repo, a.out)
        if a.check:
            with open(out, encoding="utf-8") as fh:
                have = fh.read()
            books = books_in_file(out)
            if render(produce(a.repo, corpus, sha, books, book_dirs)) != have:
                print(f"DIFFERS {a.out}: run book_inventory_producer.py --out {a.out}"
                      + "".join(f" --book {b}" for b in books), file=sys.stderr)
                return 1
            print(f"OK {a.out} books={len(books)}")
            return 0
        inv = produce(a.repo, corpus, sha, books_to_write(out, a.book, a.replace), book_dirs)
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(render(inv))
        print(f"wrote {a.out} books={inv['totals']['books']} units={inv['totals']['units']}")
        return 0
    except Refused as e:
        print(str(e), file=sys.stderr)
        return 1
    except OSError as e:
        print(f"IO: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
