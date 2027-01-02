#!/usr/bin/env python3
"""What the spell surfaces show today, as a census: three TSV files and a check.

  spell_surface_census.py --dump-engine BIN --engine-rows FILE   # run the engine once per casting class
  spell_surface_census.py --engine-rows FILE --out-dir DIR        # write the three files
  spell_surface_census.py --engine-rows FILE --out-dir DIR --check

Reads the PCGen oracle only through $PCGEN_CORPUS_ROOT (`eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"`).

* `spell-surface-census.tsv`: one `class` row per class record under `data/corpus/*/class/` whose PCGen class
  carries a spell token (its kind, the PCGen lines that say so, the spellbook number per level, the engine rows a
  level-20 character of that class emits), then one `surface` row per item of the spell ruling and screen or print
  block that must show it, with the source evidence probed now.
* `spell-fields.tsv`: every Pathfinder spell record and whether it holds component codes and a school.
* `item-spells.tsv`: every equipment record that lets its user cast a spell, the spell and its uses per day.

A row with a gap names the card that closes it in `gap_card`; `-` is no gap. `--check` regenerates the three files
in memory and exits 1 when a file differs from DIR or a gap names no card; it prints the counts either way.
A card that closes a surface gap changes that row's probe to the evidence it added.
"""

import argparse
import concurrent.futures
import glob
import json
import os
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
ORACLE = "$PCGEN_CORPUS_ROOT/"

# Cards that close a class gap, found by this census (the surface rows name the ruling's own cards).
CARD_ROWS_MISSED = "E8.7"  # a caster with some casting rows: rows missing at a level or in a shape no surface reads
CARD_NO_ROWS = "E8.8"  # a caster the engine emits no casting row for at any sampled level
CARD_PSIONICS = "E8.10"  # psionic powers on the spell surfaces (was E8.9)

# Alchemist and Investigator brew extracts; their PCGen class carries SPELLBOOK:YES like a wizard's, so no token
# tells them apart. Their book number is the "one new formula" line `per_level_lines` finds for each.
EXTRACT_CASTERS = {"Alchemist", "Investigator"}

# Ruling D-22: a spellbook class whose own per-level number no line of our data or the oracle states keeps the
# wizard's rule the engine borrows for it (`borrowed_rule` in `ground_spellbook_size`); that is no gap.
BORROWED_BOOK_RULE = "borrowed: the wizard's two new spells per level; no line of our data or the oracle states this class's own (ruling D-22)"

PER_LEVEL = re.compile(r"At each new (\w[\w ]*?) level, (?:he|she) gains (one|two|three) new (spells?|formula)[^.]*\.")

# (item of the ruling, surface, file, present|absent, regex, what the surface shows today, card)
# `present`: the surface shows the item when the regex matches the file. `absent`: when it does not match.
TAB = "apps/desktop/src/characterHub/CharacterSheet.tsx"
TAB_MODEL = "apps/desktop/src/characterHub/spellsTabModel.ts"
PER_DAY = "apps/desktop/src/characterHub/spellsPerDayModel.ts"
DIALOG = "apps/desktop/src/characterHub/spellDialogModel.ts"
PICKER = "apps/desktop/src/characterHub/itemPickerFilter.ts"
CATALOG_DTO = "apps/desktop/src/boundary/loadSpellCatalog.ts"
MODE_DTO = "apps/desktop/src/boundary/addSpellSelection.ts"
PRINT = "apps/desktop/src-tauri/src/print/blocks/spells.rs"
PRINT_LOOK = "apps/desktop/src-tauri/resources/print/looks/spells.typ"
POWER_LISTS = "src/rules_core/rules_catalog/class_spell_levels.rs"
KNOWN_RULES = "src/rules_core/pilot_compute/class_casting_tables.rs"
CATALOG = "apps/desktop/src-tauri/src/spell_catalog.rs"
# Where E2.6 built the cap and its add: the sheet's add is saved through the engine's known-count rule (the picker
# itself shows no count), and the add is a target of the Custom tab.
KNOWN_CAP = "src/rules_core/pilot_compute/class_sorcerer_wizard.rs"
CUSTOM_MODEL = "apps/desktop/src/characterHub/customModel.ts"
SURFACES = [
    ("add to spellbook: capped per level", "tab", TAB, "present", r"Add to spellbook", "one Add Spell button; no count, no cap", "E8.4"),
    ("add to spellbook: capped per level", "add_window_sheet", TAB_MODEL, "present", r"left at this level", "the sheet picker offers every level of the class list, no count", "E8.4"),
    ("add to spellbook: capped per level", "add_window_create", DIALOG, "present", r"spellbook\|formula_book\)_size", "the Create dialog turns spellbook_size / formula_book_size rows into quotas per level", "-"),
    ("add to spellbook: only levels castable now", "add_window_sheet", TAB, "present", r"spellWayIn === 'add' \? castableSpellLevels\(", "spell level is not filtered (the copy rule)", "E8.4"),
    ("copy from a spellbook: not capped, any level on the list", "tab", TAB, "present", r"Copy from a spellbook", "no second action", "E8.4"),
    ("copy from a spellbook: not capped, any level on the list", "add_window_sheet", TAB_MODEL, "present", r"onlyLevels !== undefined && !onlyLevels\.includes", "the sheet picker is uncapped and offers any level on the class list, under the name Add Spell", "-"),
    ("each saved spell records its way in", "tab", MODE_DTO, "present", r"SpellWayInDto = 'add' \| 'copy';", "the saved mode is Known, Prepared or Granted; no add or copy", "E8.4"),
    ("a spell in the book not castable yet is marked", "tab", TAB_MODEL, "present", r"not castable yet", "no mark", "E8.4"),
    ("spells known are capped", "tab", TAB_MODEL, "present", r"[Kk]nown \$\{[^}]+\} of \$\{", "no known N of M", "E8.3"),
    ("spells known are capped", "add_window_sheet", KNOWN_CAP, "present", r"\+ granted_spells_known\(input, SORCERER_CLASS_ID", "the engine's known-count rule does not refuse a spell the sheet adds past the count", "E2.6"),
    ("spells known are capped", "add_window_create", DIALOG, "present", r"spells_known", "the Create dialog turns spells_known rows into quotas per level", "-"),
    ("spells known are capped", "print_spells", PRINT, "present", r"spells_known", "a Known / Prepared count of held spells, not the number known", "E8.6"),
    ("a Custom tab add: +N spells known at level L", "add_window_sheet", CUSTOM_MODEL, "present", r"value: `spells_known:\$\{name\}:", "only the spellsOutsideClassList switch", "E2.6"),
    ("no screen for the day's spells", "tab", TAB, "absent", r"[Pp]repare (?:spells|today)|prepareSpell", "no prepare control", "-"),
    ("spells per day for each level", "per_day", PER_DAY, "present", r"_per_day", "the engine's per-day rows by class and level", "-"),
    ("spells per day for each level", "print_spells", PRINT, "present", r"fn per_day_id", "the per-day number per level", "-"),
    ("tick boxes: one per spell per day at each level", "print_spells", PRINT_LOOK, "present", r"#let used-box", "one used box per spell per day", "-"),
    ("the add window filters by spell level", "add_window_create", DIALOG, "present", r"facets: spellFacets\(quota\.spellLevel", "a Level drop-down over the class's own spell levels", "-"),
    ("the add window filters by spell level", "add_window_sheet", TAB_MODEL, "present", r"facets: spellFacets\(classLevel", "a Level drop-down over the routed class's own spell levels", "-"),
    ("the add window filters by school", "add_window_create", DIALOG, "present", r"spellFacets\(quota\.spellLevel, byKey\.get\(listed\.key\)\?\.school", "a School drop-down over the offered records' schools", "-"),
    ("the add window filters by school", "add_window_sheet", TAB_MODEL, "present", r"spellFacets\(classLevel, entry\.school[,)]", "a School drop-down over the offered records' schools", "-"),
    ("the add window filters by domain", "add_window_create", DIALOG, "present", r"domainsFor\(quota\.classToken, byKey\.get\(listed\.key\)\)", "a Domain drop-down over the domains the offered records name", "-"),
    ("the add window filters by domain", "add_window_sheet", TAB_MODEL, "present", r"entry\.school, domainsFor\(", "a Domain drop-down over the domains the offered records name", "-"),
    ("the Spells tab has one section per spell level", "tab", TAB_MODEL, "present", r"bySpellLevel|spellLevelSections|sectionsByLevel", "one flat list in saved order", "E8.3"),
    ("spells grouped by spell level", "print_spells", PRINT, "present", r"spells\.sort_by_cached_key\(\|\(name, \(_, level, _\)\)\|", "spell names grouped by level per class", "-"),
    ("each spell shows its component codes", "tab", CATALOG_DTO, "present", r"\bcomponents\b", "the spell catalog row has no components field", "E8.3"),
    ("each spell shows its component codes", "print_spells", PRINT, "present", r"\"Components\"\)|components\(", "name, level and tags only", "E8.6"),
    ("each spell shows its component codes", "print_spellbook", PRINT, "present", r"\"Components\"", "the card's Components field, filled only from the converted rule's Components line", "-"),
    ("item spells: an Items section on the Spells tab", "tab", TAB, "present", r"[Ii]temSpell|item_spell", "the Spells tab receives no equipment", "E8.5"),
    ("item spells: printed with a tick box per daily use", "print_spells", PRINT, "present", r"Spells from items", "reads held spells and per-day rows only", "E8.6"),
    ("psionic powers: power points per day and known N of M", "tab", TAB_MODEL, "present", r"power points per day · known", "no spell surface reads a power row", CARD_PSIONICS),
    ("psionic powers: one section per power level", "tab", TAB_MODEL, "present", r"`Power level \$\{level\}`", "no power level section", CARD_PSIONICS),
    ("psionic powers: the add window offers the class's powers", "add_window_sheet", POWER_LISTS, "present", r"fn power_lists", "no psionic class has a power list", CARD_PSIONICS),
    ("psionic powers: the add window offers the class's powers", "add_window_sheet", CATALOG, "present", r"fn power_entries", "the spell catalog serves no power", CARD_PSIONICS),
    ("psionic powers: powers known are capped", "backend", KNOWN_RULES, "present", r"fn diagnose_psionic_powers_known", "no power count is policed", CARD_PSIONICS),
    ("psionic powers: the power point total with a blank track", "print_spells", PRINT, "present", r"Power points per day", "no power point line", CARD_PSIONICS),
]

# The id shapes the surfaces read, copied from them: PER_DAY_ID (spellsPerDayModel.ts, and print's per_day_id),
# KNOWN_ID and BOOK_ID (spellDialogModel.ts). `per_day_unread` is a per-day row in a shape no surface reads.
PER_DAY_ID = re.compile(r"^class_(?:spell|chassis)\.(?:.+\.)?(?!spontaneous\.|partial_caster\.)([a-z_]+)\.(?:(?:spontaneous|partial_caster)\.)?(total|base)_(?:spells|extracts)_per_day\.(?:spell|extract)_level_(\d+)$")
ENGINE_FAMILIES = {
    "per_day": PER_DAY_ID,
    "per_day_unread": re.compile(r"\.(?:spells|extracts)_per_day\.(?:spell|extract)_level_\d+$"),
    "known": re.compile(r"^class_(?:spell|chassis)\.(?:.+\.)?(?!spontaneous\.)([a-z_]+)\.(?:spontaneous\.)?spells_known\.spell_level_(\d+)$"),
    "book": re.compile(r"^class_spell\.(?:.+\.)?([a-z_]+)\.(?:spellbook|formula_book)_size\.(?:spell|extract)_level_(\d+)(_and_higher)?$"),
    "powers": re.compile(r"_manifesting\.(?:powers_known|power_points|max_power_level)$"),
}
DUMPED = re.compile(r"spell|known|power|extract|formula")


def oracle_root():
    root = os.environ.get("PCGEN_CORPUS_ROOT")
    if not root or not os.path.isdir(root):
        sys.exit('PCGEN_CORPUS_ROOT is not set: eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"')
    return root


_LINES = {}


def lst_lines(root, path):
    if path not in _LINES:
        _LINES[path] = Path(root, path).read_text(encoding="utf-8", errors="replace").split("\n")
    return _LINES[path]


def class_stanza(lines, key):
    """The header tokens (first of each, with its line) and the (level, line) of each CAST / KNOWN level row."""
    tokens, cast, known, inside = {}, [], [], False
    for number, line in enumerate(lines, 1):
        fields = [field for field in line.split("\t") if field]
        if not fields:
            continue
        head = fields[0]
        if head.startswith("CLASS:"):
            inside = head[6:] == key
            if inside:
                for token in fields[1:]:
                    name = "FACT:SpellType" if token.startswith("FACT:SpellType") else token.split(":", 1)[0]
                    tokens.setdefault(name, (token, number))
        elif inside and head[0].isdigit():
            level = int(re.match(r"\d+", head).group())
            for token in fields[1:]:
                if token.startswith("CAST:"):
                    cast.append((level, number))
                elif token.startswith("KNOWN:"):
                    known.append((level, number))
                elif token.startswith("ADD:SPELLCASTER"):
                    tokens.setdefault("ADD:SPELLCASTER", (token, number))
    return tokens, cast, known


def kind_of(key, tokens, cast, known):
    """The kind of caster a PCGen class is, or why it is none."""
    value = lambda name: tokens.get(name, ("", 0))[0]
    if not (cast or known):
        return "advances another class" if "ADD:SPELLCASTER" in tokens else ("not a caster" if "SPELLSTAT" in tokens else None)
    if "psionic" in value("FACT:SpellType").lower():
        return "other: psionics"
    if key in EXTRACT_CASTERS:
        return "other: extracts"
    if value("MEMORIZE") == "MEMORIZE:NO" or known:
        return "knows"
    if value("SPELLBOOK") == "SPELLBOOK:YES":
        return "spellbook"
    if "Spontaneous" in value("TYPE").split("."):
        return "knows"
    if re.search(r"[:|]LEVEL=1(?:\||$)", value("KNOWNSPELLS")):
        return "prepares from the list"
    return "spellbook"


def per_level_lines(root):
    """`At each new <class> level, he gains N new spells/formula` in the oracle's class ability lines, by class."""
    found = {}
    for path in sorted(glob.glob(os.path.join(root, "pathfinder", "**", "*abilities*class*.lst"), recursive=True)):
        rel = os.path.relpath(path, root)
        for number, line in enumerate(lst_lines(root, rel), 1):
            for match in PER_LEVEL.finditer(line):
                found.setdefault(match.group(1).lower(), f"{match.group(2)} per level ({ORACLE}{rel}:{number}: \"{match.group(0).strip()}\")")
    return found


def book_number_of(kind, key, per_level):
    """The spellbook number per level a class's own line states, the borrowed ruling, or n/a for a non-book kind."""
    if kind not in ("spellbook", "other: extracts"):
        return "n/a"
    return per_level.get(key.lower(), BORROWED_BOOK_RULE)


def class_records():
    for path in sorted(glob.glob(str(REPO / "data/corpus/*/class/*.json"))):
        record = json.loads(Path(path).read_text())
        yield Path(path), record


def casting_classes(root):
    for path, record in class_records():
        source = record.get("source") or {}
        key = (source.get("record_key") or "").removeprefix("CLASS:")
        if not source.get("path") or not key:
            continue
        tokens, cast, known = class_stanza(lst_lines(root, source["path"]), key)
        kind = kind_of(key, tokens, cast, known)
        if kind is not None:
            yield f"class:{path.stem}", path.parts[-3], key, source["path"], kind, tokens, cast, known


def opens_a_slot(line):
    """Whether a level row's CAST token gives a daily number: a column above 0-level, or a 0-level count above 0.
    A lone 0-level column of 0 is cantrips cast at will (the Medium's knacks at levels 1-3)."""
    columns = next((token[5:].split(",") for token in line.split("\t") if token.startswith("CAST:")), [])
    return len(columns) > 1 or any(column.strip() not in ("", "0") for column in columns)


def slotless_levels(lines, cast, levels):
    """The levels whose CAST row in force (the last at or below the level) gives no daily number."""
    in_force = lambda level: max((row for row in cast if row[0] <= level), default=None)
    return {level for level in levels if (row := in_force(level)) is None or not opens_a_slot(lines[row[1] - 1])}


SAMPLE_LEVELS = (1, 4, 10, 20)


def sample_levels(cast, known):
    """The class's first casting level, then each of SAMPLE_LEVELS above it."""
    first = min(level for level, _ in cast or known)
    return sorted({first} | {level for level in SAMPLE_LEVELS if level > first})


def dump_engine(binary, out):
    root = oracle_root()
    runs = [(row[0], level) for row in casting_classes(root) if row[4] not in ("advances another class", "not a caster")
            for level in sample_levels(row[6], row[7])]

    def run(job):
        class_id, level = job
        text = subprocess.run([binary, "--sheet-dump", f"{class_id}:{level}"], capture_output=True, text=True, cwd=REPO).stdout
        status = re.search(r"^status: (\S+)", text, re.M)
        rows = [(row_id, value) for row_id, value in re.findall(r"^\s*id=(\S+) value=(\S+)", text, re.M) if DUMPED.search(row_id)]
        return class_id, level, [("status", status.group(1) if status else "no output")] + rows

    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        results = sorted(pool.map(run, runs))
    with open(out, "w") as handle:
        handle.write("class_id\tlevel\trow_id\tvalue\n")
        for class_id, level, rows in results:
            for row_id, value in rows:
                handle.write(f"{class_id}\t{level}\t{row_id}\t{value}\n")
    print(f"runs: {len(results)}; classes: {len({r[0] for r in results})}; rows: {sum(len(rows) - 1 for *_, rows in results)}")


def read_engine_rows(path):
    """{class_id: {level: Counter of ENGINE_FAMILIES, plus `status`}}."""
    families = {}
    for line in Path(path).read_text().splitlines()[1:]:
        class_id, level, row_id, value = line.split("\t")
        seen = families.setdefault(class_id, {}).setdefault(int(level), Counter())
        if row_id == "status":
            seen["status"] = value
            continue
        for name, pattern in ENGINE_FAMILIES.items():
            seen[name] += bool(pattern.search(row_id))
    return families


def class_rows(root, engine):
    per_level = per_level_lines(root)
    rows = []
    for class_id, book, key, path, kind, tokens, cast, known in casting_classes(root):
        shown = [f"{name}:{tokens[name][0][:60]}@{tokens[name][1]}" for name in ("TYPE", "FACT:SpellType", "MEMORIZE", "SPELLBOOK", "KNOWNSPELLS", "ADD:SPELLCASTER") if name in tokens]
        shown.append(f"CAST rows {len(cast)}" + (f" from level {cast[0][0]} @{cast[0][1]}" if cast else ""))
        shown.append(f"KNOWN rows {len(known)}" + (f" from level {known[0][0]} @{known[0][1]}" if known else ""))
        evidence = f"{ORACLE}{path} CLASS:{key} :: " + "; ".join(shown)
        book_number = book_number_of(kind, key, per_level)
        families = engine.get(class_id)
        if kind in ("advances another class", "not a caster"):
            engine_text, gap, card = "not run", "-", "-"
        else:
            if families is None:
                sys.exit(f"{class_id}: no engine rows; run --dump-engine first")
            engine_text = "; ".join(f"L{level} {seen['status']}: " + ",".join(f"{name}={seen[name]}" for name in ENGINE_FAMILIES) for level, seen in sorted(families.items()))
            slotless = slotless_levels(lst_lines(root, path), cast, families)
            lacking = lambda name: ",".join(str(level) for level, seen in sorted(families.items())
                                            if not seen[name] and not (name == "per_day" and level in slotless))
            missing = []
            if kind == "other: psionics":
                missing = psionic_gap(families, all(row[-1] == "-" for row in surface_rows() if row[3].startswith("psionic")))
            else:
                if lacking("per_day"):
                    unread = sum(seen["per_day_unread"] for seen in families.values())
                    missing.append(f"no per-day row the per-day model reads at level {lacking('per_day')}" + (f" ({unread} rows in another id shape)" if unread else ""))
                if kind == "knows" and lacking("known"):
                    missing.append(f"no spells-known rows at level {lacking('known')}")
                if kind in ("spellbook", "other: extracts") and lacking("book"):
                    missing.append(f"no spellbook-size rows at level {lacking('book')}")
            gap = "; ".join(missing) or "-"
            none = not any(seen[name] for seen in families.values() for name in ("per_day", "per_day_unread", "known", "book"))
            card = "-" if not missing else CARD_PSIONICS if kind == "other: psionics" else CARD_NO_ROWS if none else CARD_ROWS_MISSED
        rows.append(["class", class_id, book, kind, evidence, book_number, engine_text, gap, card])
    return rows


def psionic_gap(families, surfaces_read):
    """A psionic class's gap: no spell surface reads a power row (`surfaces_read`: every psionic surface probe
    found its evidence), else the sampled levels where the engine emits no power points, powers known and highest
    power level rows."""
    if not surfaces_read:
        return ["no spell surface reads a power row"]
    lacking = ",".join(str(level) for level, seen in sorted(families.items()) if seen["powers"] < 3)
    return [f"no power points, powers known and highest power level rows at level {lacking}"] if lacking else []


def surface_rows():
    rows = []
    for item, surface, path, mode, pattern, today, card in SURFACES:
        hit = re.search(pattern, (REPO / path).read_text()) is not None
        shows = hit if mode == "present" else not hit
        evidence = f"{path}: {mode} /{pattern}/ -> {'found' if hit else 'not found'}"
        gap = "-" if shows else today
        rows.append(["surface", surface, "", item, evidence, "n/a", "shows" if shows else "does not show", gap, "-" if shows else card])
    return rows


def spell_rows(root):
    rows = []
    for path in sorted(glob.glob(str(REPO / "data/corpus/*/spell/**/*.json"), recursive=True)):
        record = json.loads(Path(path).read_text())
        data, source = record.get("data") or {}, record.get("source") or {}
        tokens = {token.get("key") for token in data.get("raw_tokens") or []}
        line = None
        if source.get("path") and source.get("line"):
            line = lst_lines(root, source["path"])[source["line"] - 1]
        head = line.split("\t")[0] if line else ""
        line_kind = "no-lst-line" if line is None else "commented" if head.startswith("#") else "mod" if head.endswith(".MOD") else "copy" if ".COPY" in head else "base"
        components = "COMPS" in tokens
        school = bool(data.get("school")) or "SCHOOL" in tokens
        pinned = "yes" if line and "\tCOMPS:" in line else "no"
        where = f"{ORACLE}{source['path']}:{source['line']}" if line else "no PCGen line"
        gap, card = "-", "-"
        if line_kind == "base" and not (components and school):
            gap = ", ".join(part for part, held in (("no component codes", components), ("no school", school)) if not held)
            gap += "; the PCGen line holds COMPS" if pinned == "yes" else "; the PCGen line holds no COMPS either"
            card = "E8.3"
        book = Path(path).relative_to(REPO / "data/corpus").parts[0]
        rows.append([book, data.get("key") or Path(path).stem, line_kind, "yes" if components else "no", "yes" if school else "no", pinned, where, gap, card])
    return rows


SPELLS_OPTION = re.compile(r"^(TIMES|TIMEUNIT|CASTERLEVEL)=")
ITEMS_SECTION = re.compile(r"[Ii]temSpell|item_spell")


def spells_token_uses(value):
    """A `SPELLS` token's uses, read as PCGen reads them (no TIMES is 1, no TIMEUNIT a day): the engine's own rule."""
    parts = value.split("|")
    options = dict(part.split("=", 1) for part in parts[1:] if SPELLS_OPTION.match(part))
    times, unit = options.get("TIMES"), (options.get("TIMEUNIT") or "").lower()
    if times is not None and times.upper() == "ATWILL":
        return "at will", options
    unstated = [word for word, held in (("TIMES", times is not None), ("TIMEUNIT", bool(unit))) if not held]
    note = f" (no {' or '.join(unstated)}; PCGen reads {'1' if times is None else times}/day)" if unstated else ""
    times = times or "1"
    if unit.startswith("charge"):
        return f"{times} charge{'' if times == '1' else 's'} a use{note}", options
    if unit and unit != "day":
        return f"not per day: {times}/{unit}", options
    return f"{times}/day{note}", options


def spellname_uses(modifier):
    """A spell-effect modifier's uses: its `CHARGES[n]`, or one use for the single-use and scroll effects."""
    charges = re.search(r"CHARGES\[(\d+)\]", modifier)
    if charges:
        return f"{charges.group(1)} charges"
    head = modifier.split("|")[0]
    return "1 use" if "Single Use" in head or "Completion" in head else "not stated in the data"


def item_rows(root):
    rows = []
    shown = ITEMS_SECTION.search((REPO / TAB).read_text()) is not None
    for path in sorted(glob.glob(str(REPO / "data/corpus/*/equipment/**/*.json"), recursive=True)):
        record = json.loads(Path(path).read_text())
        data, source = record.get("data") or {}, record.get("source") or {}
        tokens = [(token.get("key"), token.get("value") or "") for token in data.get("raw_tokens") or []]
        held_in = "corpus record"
        line = f"{ORACLE}{source.get('path')}:{source.get('line')}" if source.get("path") else "no PCGen line"
        if not tokens and source.get("path") and source.get("line"):
            pinned = lst_lines(root, source["path"])[source["line"] - 1]
            tokens = [tuple(field.split(":", 1)) for field in pinned.split("\t")[1:] if ":" in field]
            held_in = "PCGen line only"
        name = data.get("name") or data.get("key") or Path(path).stem
        rel = Path(path).relative_to(REPO / "data/corpus")
        book = rel.parts[0]
        found = []
        for key, value in tokens:
            if key == "SPELLS":
                parts = value.split("|")
                uses, options = spells_token_uses(value)
                spells = [part.split(",")[0] for part in parts[1:] if not (SPELLS_OPTION.match(part) or re.match(r"!?PRE[A-Z]+:", part))]
                # A token whose value our record does not hold (a redacted value) still lets its user cast a spell.
                if not spells:
                    spells, uses = [f"not stated in the data (the token reads {value[:30]!r})"], "not stated in the data"
                for spell in spells:
                    found.append([book, str(rel), name, spell, uses, options.get("CASTERLEVEL", ""), "SPELLS", held_in, line])
            elif key == "EQMOD" and "SPELLNAME[" in value:
                for modifier in (part for part in value.split(".") if "SPELLNAME[" in part):
                    level = re.search(r"CASTERLEVEL\[([^\]]*)\]", modifier)
                    for spell in re.findall(r"SPELLNAME\[([^\]]*)\]", modifier):
                        found.append([book, str(rel), name, spell, spellname_uses(modifier), level.group(1) if level else "", "EQMOD SPELLNAME", held_in, line])
        for row in found:
            if row[4] == "not stated in the data":
                row.extend(["the data does not state the uses", "E8.5"])
            elif held_in != "corpus record":
                row.extend(["our record does not hold the token the PCGen line states", "E8.5"])
            elif not shown:
                row.extend(["no item spell is shown on any surface", "E8.5"])
            else:
                row.extend(["-", "-"])
        rows.extend(found)
    return rows


HEADERS = {
    "spell-surface-census.tsv": ["row", "subject", "book", "kind_or_item", "evidence", "book_number_per_level", "engine_rows_or_shows", "gap", "gap_card"],
    "spell-fields.tsv": ["book", "spell_key", "lst_line_kind", "component_codes", "school", "pcgen_line_has_comps", "pcgen_line", "gap", "gap_card"],
    "item-spells.tsv": ["book", "record", "item", "spell", "uses_per_day", "caster_level", "token", "held_in", "pcgen_line", "gap", "gap_card"],
}


def render(rows, name):
    clean = lambda cell: str(cell).replace("\t", " ").replace("\n", " ")
    return "\n".join("\t".join(clean(cell) for cell in row) for row in [HEADERS[name]] + rows) + "\n"


def build(engine_rows):
    root = oracle_root()
    engine = read_engine_rows(engine_rows)
    return {
        "spell-surface-census.tsv": class_rows(root, engine) + surface_rows(),
        "spell-fields.tsv": spell_rows(root),
        "item-spells.tsv": item_rows(root),
    }


def counts(tables):
    census = tables["spell-surface-census.tsv"]
    lines = [f"class kind {kind}: {n}" for kind, n in sorted(Counter(row[3] for row in census if row[0] == "class").items())]
    base = [row for row in tables["spell-fields.tsv"] if row[2] == "base"]
    lines.append(f"spell records: {len(tables['spell-fields.tsv'])}; base records: {len(base)}; base records without component codes: {sum(row[3] == 'no' for row in base)}; without a school: {sum(row[4] == 'no' for row in base)}")
    items = tables["item-spells.tsv"]
    per_day = sum(bool(re.match(r"\d+/day", row[4])) or row[4] == "at will" for row in items)
    stated = sum(row[4] != "not stated in the data" for row in items)
    lines.append(f"item-spell rows: {len(items)}; equipment records: {len({row[1] for row in items})}; rows that state uses per day: {per_day}; rows that state their uses: {stated}")
    for name, rows in tables.items():
        gaps = [row for row in rows if row[-1] != "-"]
        lines.append(f"{name}: rows {len(rows)}; gap rows {len(gaps)}; by card " + ", ".join(f"{card} {n}" for card, n in sorted(Counter(row[-1] for row in gaps).items())))
    return lines


def check(tables, out_dir):
    problems = []
    for name, rows in tables.items():
        for row in rows:
            if row[-2] != "-" and row[-1] in ("", "-"):
                problems.append(f"{name}: a gap names no card: {row[:3]}")
        path = Path(out_dir, name)
        if not path.exists() or path.read_text() != render(rows, name):
            problems.append(f"{name}: differs from {path} (re-run without --check)")
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--engine-rows", required=True)
    parser.add_argument("--dump-engine", metavar="CLASS_CENSUS_BIN")
    parser.add_argument("--out-dir")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    if args.dump_engine:
        dump_engine(args.dump_engine, args.engine_rows)
        return 0
    if not args.out_dir:
        parser.error("--out-dir is required")
    tables = build(args.engine_rows)
    print("\n".join(counts(tables)))
    if args.check:
        problems = check(tables, args.out_dir)
        print("\n".join(problems) or "check: the three files are current and every gap names a card")
        return 1 if problems else 0
    Path(args.out_dir).mkdir(parents=True, exist_ok=True)
    for name, rows in tables.items():
        Path(args.out_dir, name).write_text(render(rows, name))
    return 0


if __name__ == "__main__":
    sys.exit(main())
