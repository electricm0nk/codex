#!/usr/bin/env python3
"""Build the class spell lists of the tabled casters with a spells-known table and no list.

The seven casters below get a list table. Guardian Naga, Spirit Naga and Sorcerer/Cleric (Arcane)
cast from the sorcerer and cleric lists the package already carries, so they get none here.

`map`   reads the class/spell census TSV (E0.6) and the package's spell keys, writes the map file
        (table, spell, level). A row is kept when its book is one we hold and it is either a
        `base` grant or a `SPELLLEVEL:Summoner` grant under `PREVAREQ:StandardSummoner,1` (the
        Summoner's own list lives there; the Unchained book's unconditional ones are the Unchained
        Summoner's list, and other `SPELLLEVEL` rows come with an ability, so neither is kept). The spell name is
        matched to the package's key ignoring case (`CLASSES.MOD` rows are lower case) and the
        `Occultist Spell ~ ` wrapper of the Occultist's spell copies; a name the
        package does not carry is dropped. A spell at two levels for one class takes the lower.
`apply` writes each list table and adds its index row to STATIC_CLASS_SPELL_LISTS from the map.
Run `cargo run --bin rules_tables_package -- --write` after `apply` to stamp the licence screen.
"""
import csv, glob, json, os, sys
from collections import defaultdict

TABLES = {
    "class:summoner": "apg/summoner_spell_list/SUMMONER_SPELL_LIST",
    "class:medium": "occult_adventures/medium_spell_list/MEDIUM_SPELL_LIST",
    "class:mesmerist": "occult_adventures/mesmerist_spell_list/MESMERIST_SPELL_LIST",
    "class:occultist": "occult_adventures/occultist_spell_list/OCCULTIST_SPELL_LIST",
    "class:psychic": "occult_adventures/psychic_spell_list/PSYCHIC_SPELL_LIST",
    "class:psychic_detective": "occult_adventures/psychic_detective_spell_list/PSYCHIC_DETECTIVE_SPELL_LIST",
    "class:spiritualist": "occult_adventures/spiritualist_spell_list/SPIRITUALIST_SPELL_LIST",
}
STANDARD_SUMMONER = "PREVAREQ:StandardSummoner,1"
PKG = "data/rules_tables"
INDEX = f"{PKG}/class_spell_levels/STATIC_CLASS_SPELL_LISTS.json"


def package_spell_keys():
    keys = set()
    for path in glob.glob(f"{PKG}/*/spell_list/SPELL_LIST.json"):
        keys.update(row["key"] for row in json.load(open(path))["rows"])
    for path in glob.glob(f"{PKG}/*/*_spell_list/*_SPELL_LIST.json"):
        keys.update(row[0] for row in json.load(open(path))["rows"] if isinstance(row, list))
    return keys


def build_map(census, out):
    keys = {key.lower(): key for key in package_spell_keys()}
    levels = defaultdict(dict)  # table -> spell -> level
    counts = defaultdict(lambda: defaultdict(int))
    with open(census) as handle:
        for row in csv.DictReader((l for l in handle if not l.startswith("#")), delimiter="\t"):
            table = TABLES.get(row["class"])
            if table is None:
                continue
            tally = counts[row["class"]]
            tally["rows"] += 1
            summoner_list = row["via"] == "SPELLLEVEL:Summoner" and row["condition"] == STANDARD_SUMMONER
            if row["base"] != "yes" and not summoner_list:
                tally["not_base"] += 1
                continue
            if row["our_book"] == "none":
                tally["book_not_held"] += 1
                continue
            spell = keys.get(row["spell"].split(" ~ ")[-1].lower())
            if spell is None:
                tally["no_package_key"] += 1
                continue
            tally["kept"] += 1
            level = int(row["pcgen_level"])
            held = levels[table].get(spell)
            if held is not None and held != level:
                tally["two_levels"] += 1
            levels[table][spell] = level if held is None else min(held, level)
    with open(out, "w") as handle:
        handle.write("table\tspell\tlevel\n")
        for table in sorted(levels):
            for spell in sorted(levels[table]):
                handle.write(f"{table}\t{spell}\t{levels[table][spell]}\n")
    for cls in sorted(counts):
        print(cls, dict(counts[cls]), "list rows:", len(levels[TABLES[cls]]))


def stamp(table):
    return {"license": "OGL", "book": table.split("/")[0], "screen": "pi_screening::classify_field", "pi_hits": [], "redacted": []}


def write_table(table, rows):
    path = f"{PKG}/{table}.json"
    os.makedirs(os.path.dirname(path), exist_ok=True)
    body = {"format": "codex.rules_tables/1", "table": table, "licence": stamp(table), "rows": rows}
    with open(path, "w") as handle:
        handle.write(json.dumps(body, indent=2, ensure_ascii=False) + "\n")


def apply(mapfile):
    lists = defaultdict(list)
    with open(mapfile) as handle:
        for row in csv.DictReader(handle, delimiter="\t"):
            lists[row["table"]].append([row["spell"], int(row["level"])])
    for table, rows in lists.items():
        write_table(table, sorted(rows))
    index = json.load(open(INDEX))
    have = {row["class_id"] for row in index["rows"]}
    for cls, table in sorted(TABLES.items()):
        if cls not in have and table in lists:
            index["rows"].append({"class_id": cls, "list": table, "corpus_class_id": cls})
    with open(INDEX, "w") as handle:
        handle.write(json.dumps(index, indent=2, ensure_ascii=False) + "\n")
    print("tables:", len(lists), "rows:", sum(map(len, lists.values())), "index rows:", len(index["rows"]))


if __name__ == "__main__":
    if sys.argv[1:2] == ["map"]:
        build_map(sys.argv[2], sys.argv[3])
    elif sys.argv[1:2] == ["apply"]:
        apply(sys.argv[2])
    else:
        sys.exit("usage: class_spell_lists.py map <census.tsv> <map.tsv> | apply <map.tsv>")
