#!/usr/bin/env python3
"""Complete every class's spell list from the books we hold (E4.1), by map then apply.

`map <census.tsv> <map.tsv> <corpus root>`
        reads the class/spell census (`scripts/class_spell_census.py`) and writes the map file
        (table, spell, level). A row is kept when the engine has no level for it (`our_level` absent),
        its book is one we hold (`our_book` not `none`) and it is a `base` grant, or an unconditional
        `SPELLLEVEL:Adept` grant (the Adept's own list is stated that way on its class line, as the
        Summoner's was for E2.12). The PCGen name goes to the package key by the census's own resolver
        (its `key` column: the line's PCGen `KEY:`, exact, then ignoring case and an `X ~ ` copy wrapper,
        then the neutral key of a screened name);
        a name with no package key is dropped and counted. The row's table is the class's table for
        the PCGen list it reads (`via`); a class with one table and a list of another name (Psychic
        Detective reads the Psychic list) writes its own table. A spell at two levels for one table takes
        the lower.
`apply <map.tsv>`
        adds each map row to its table (an existing table keeps every row it had; a key it already holds
        is an error), writes the new tables, and sets the index rows of each INDEX_ROWS class in
        STATIC_CLASS_SPELL_LISTS to exactly its rows (a class names every list it reads; a spell on two is
        the lower level).
A class whose PCGen class line carries `PROHIBITED:` schools (the Red Mantis Assassin) reads a table of its
own: the census drops its grants of those schools, so the map fills its table with the rest of its lists.
Then `cargo run --locked --bin rules_tables_package -- --write` stamps the licence screen.
"""
import csv, json, os, sys
from collections import defaultdict
from pathlib import Path

REPO = Path(__file__).resolve().parents[6]
sys.path.insert(0, str(REPO / "scripts"))
from class_spell_census import Engine, Keys  # noqa: E402

PKG = REPO / "data/rules_tables"
INDEX = PKG / "class_spell_levels/STATIC_CLASS_SPELL_LISTS.json"
NEW_TABLES = {
    "magus": "ultimate_magic/magus_spell_list/MAGUS_SPELL_LIST",
    "antipaladin": "apg/antipaladin_spell_list/ANTIPALADIN_SPELL_LIST",
    "adept": "crb/adept_spell_list/ADEPT_SPELL_LIST",
    "oracle": "apg/oracle_spell_list/ORACLE_SPELL_LIST",
    "red_mantis_assassin": "adventurers_guide/red_mantis_assassin_spell_list/RED_MANTIS_ASSASSIN_SPELL_LIST",
}
SORCERER, CLERIC, WIZARD, WITCH = ("crb/sorcerer_spell_list/SORCERER_SPELL_LIST", "crb/cleric_spell_list/CLERIC_SPELL_LIST",
                                   "crb/wizard_spell_list/WIZARD_SPELL_LIST", "apg/witch_spell_list/WITCH_SPELL_LIST")
# class -> [(list table, corpus class of its ARG supplement)], from each class's PCGen `SPELLLIST:` (the census `via`).
INDEX_ROWS = {
    "class:magus": [(NEW_TABLES["magus"], "class:magus")],
    "class:antipaladin": [(NEW_TABLES["antipaladin"], "class:antipaladin")],
    "class:adept": [(NEW_TABLES["adept"], "class:adept")],
    "class:oracle": [(CLERIC, "class:cleric"), (NEW_TABLES["oracle"], "class:oracle")],
    "class:daughter_of_urgathoa": [(CLERIC, "class:cleric")],
    "class:vcabalist": [(WITCH, "class:witch")],
    "class:couatl_outsider": [(SORCERER, "class:sorcerer"), (CLERIC, "class:cleric")],
    "class:guardian_naga": [(SORCERER, "class:sorcerer"), (CLERIC, "class:cleric")],
    "class:spirit_naga": [(SORCERER, "class:sorcerer"), (CLERIC, "class:cleric")],
    "class:sorcerer_cleric_arcane": [(SORCERER, "class:sorcerer"), (CLERIC, "class:cleric")],
    # SPELLLIST Sorcerer|Wizard less its PROHIBITED schools: a table of its own, not the two whole lists.
    "class:red_mantis_assassin": [(NEW_TABLES["red_mantis_assassin"], "class:red_mantis_assassin")],
    "class:vwarlock": [(SORCERER, "class:sorcerer"), (WIZARD, "class:wizard")],
}


def short(table):
    return table.split("/")[1].removesuffix("_spell_list")


def class_tables():
    out = defaultdict(list)
    for row in json.load(open(INDEX))["rows"]:
        if row["class_id"] not in INDEX_ROWS:
            out[row["class_id"]].append(row["list"])
    for cls, rows in INDEX_ROWS.items():
        out[cls] = [t for t, _ in rows]
    # The Hunter reads the Druid and Ranger tables in code (its ceiling), not by index rows.
    out["class:hunter"] = ["crb/druid_spell_list/DRUID_SPELL_LIST", "crb/ranger_spell_list/RANGER_SPELL_LIST"]
    return out


def table_for(tables, cls, lst):
    by_name = {short(t): t for t in tables.get(cls, [])}
    if lst.lower() in by_name:
        return by_name[lst.lower()]
    return tables[cls][0] if len(tables.get(cls, [])) == 1 else None


def build_map(census, out, corpus):
    engine = Engine(REPO)
    keys = Keys(REPO, Path(corpus), engine.all_keys(), engine.power_origins)  # the key universe only
    tables = class_tables()
    levels = defaultdict(dict)
    tally = defaultdict(int)
    with open(census) as handle:
        for row in csv.DictReader((l for l in handle if not l.startswith("#")), delimiter="\t"):
            if row["our_level"] != "absent" or row["our_book"] == "none":
                continue
            adept_list = row["via"] == "SPELLLEVEL:Adept" and row["condition"] == "-"
            if row["base"] != "yes" and not adept_list:
                tally["not_base"] += 1
                continue
            table = table_for(tables, row["class"], row["via"].split(":", 1)[1])
            if table is None:
                tally["no_table"] += 1
                print("no table:", row["class"], row["via"], file=sys.stderr)
                continue
            spell = row["key"]
            if spell not in keys.keys:
                tally["no_package_key"] += 1
                print("no package key:", row["class"], row["spell"], row["our_book"], file=sys.stderr)
                continue
            if spell in engine.tables.get(short(table), {}):
                tally["held_needs_index_row"] += 1  # the class reads a list that holds it once its index row lands
                continue
            tally["kept"] += 1
            level, held = int(row["pcgen_level"]), levels[table].get(spell)
            tally["two_levels"] += held is not None and held != level
            levels[table][spell] = level if held is None else min(held, level)
    with open(out, "w") as handle:
        handle.write("table\tspell\tlevel\n")
        for table in sorted(levels):
            for spell in sorted(levels[table]):
                handle.write(f"{table}\t{spell}\t{levels[table][spell]}\n")
    print(dict(tally), "tables:", len(levels), "rows:", sum(map(len, levels.values())))
    for table in sorted(levels):
        print(f"  {table}\t{len(levels[table])}")


def stamp(table):
    return {"license": "OGL", "book": table.split("/")[0], "screen": "pi_screening::classify_field", "pi_hits": [], "redacted": []}


def apply(mapfile):
    add = defaultdict(list)
    with open(mapfile) as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            add[row["table"]].append([row["spell"], int(row["level"])])
    for table, rows in sorted(add.items()):
        path = PKG / f"{table}.json"
        body = json.load(open(path)) if path.is_file() else {
            "format": "codex.rules_tables/1", "table": table, "licence": stamp(table), "rows": []}
        held = {k for k, _ in body["rows"]}
        clash = [k for k, _ in rows if k in held]
        if clash:
            sys.exit(f"{table} already holds {len(clash)} map keys, first {clash[0]!r}")
        body["rows"] = sorted(body["rows"] + rows)
        os.makedirs(path.parent, exist_ok=True)
        path.write_text(json.dumps(body, indent=2, ensure_ascii=False) + "\n")
    index = json.load(open(INDEX))
    wanted = {(cls, table) for cls, rows in INDEX_ROWS.items() for table, _ in rows}
    index["rows"] = [r for r in index["rows"] if r["class_id"] not in INDEX_ROWS or (r["class_id"], r["list"]) in wanted]
    have = {(r["class_id"], r["list"]) for r in index["rows"]}
    for cls, rows in INDEX_ROWS.items():
        for table, corpus_cls in rows:
            if (cls, table) not in have:
                index["rows"].append({"class_id": cls, "list": table, "corpus_class_id": corpus_cls})
    INDEX.write_text(json.dumps(index, indent=2, ensure_ascii=False) + "\n")
    print("tables:", len(add), "rows:", sum(map(len, add.values())), "index rows:", len(index["rows"]))


if __name__ == "__main__":
    if sys.argv[1:2] == ["map"] and len(sys.argv) == 5:
        build_map(*sys.argv[2:5])
    elif sys.argv[1:2] == ["apply"] and len(sys.argv) == 3:
        apply(sys.argv[2])
    else:
        sys.exit("usage: class_spell_lists.py map <census.tsv> <map.tsv> <corpus root> | apply <map.tsv>")
