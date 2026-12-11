#!/usr/bin/env python3
"""E8.2: the map of every served spell's `DOMAINS:` levels, one row per (table, key, domain).

Source: the pinned PCGen oracle (`eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"`
sets `$PCGEN_CORPUS_ROOT`), read from the `.lst` file of every book a `rules_tables` spell table
serves. A record's domains are its own row's `DOMAINS:` plus every `<name>.MOD` row's `DOMAINS:` in
those files (a `.MOD` adds; APG's 445 `.MOD` rows add its subdomains to Core Rulebook spells), in
file order, each domain once at its first-stated level. A row joins the table rows whose key is
its name (`KEY:` when a base row carries one; the variant name for a `.COPY=` row): its own book's
table when that holds the key, else every table that does.

Writes `domain_map.tsv` beside this script and prints the counts and every unjoined name.

Usage: python3 make_domain_map.py   (from the repo root, oracle variables set)
"""
import csv
import glob
import json
import os
import re
import sys
from collections import OrderedDict

HERE = os.path.dirname(os.path.abspath(__file__))
GENERATOR = "crates/codex-ingest/src/bin/ingest_spells.rs"
# The book tables the generator does not write, and the `.lst` file each was ingested from.
NOT_GENERATED = {
    "crb/spell_list/SPELL_LIST": "pathfinder/paizo/roleplaying_game/core_rulebook/cr_spells.lst",
    "apg/spell_list/SPELL_LIST": "pathfinder/paizo/roleplaying_game/advanced_players_guide/apg_spells.lst",
    "acg/spell_list/SPELL_LIST": "pathfinder/paizo/roleplaying_game/advanced_class_guide/acg_spells.lst",
    "advanced_race_guide/spell_list/SPELL_LIST": "pathfinder/paizo/roleplaying_game/advanced_race_guide/arg_spells.lst",
    "ultimate_intrigue/spell_list/SPELL_LIST": "pathfinder/paizo/roleplaying_game/ultimate_intrigue/ui_spells.lst",
    "bestiary_6/spell_list/SPELL_LIST": "pathfinder/paizo/roleplaying_game/bestiary_6/b6_spells.lst",
}


def sources():
    text = open(GENERATOR).read()
    pairs = re.findall(r'lst_rel: "([^"]+)",\s*table_id: "([^"]+)"', text)
    out = OrderedDict((table, lst) for table, lst in NOT_GENERATED.items())
    for lst, table in pairs:
        out[table] = lst
    return out


def domain_levels(token):
    """`Air,Weather=2|Fire=3` -> [(Air, 2), (Weather, 2), (Fire, 3)]; a `[PRE...]` clause is dropped."""
    out = []
    for group in token.split("|"):
        names, sep, level = group.split("[")[0].rpartition("=")
        if sep and level.strip().isdigit():
            out += [(name.strip(), int(level)) for name in names.split(",") if name.strip()]
    return out


def main():
    root = os.environ.get("PCGEN_CORPUS_ROOT")
    if not root:
        sys.exit("PCGEN_CORPUS_ROOT is unset: eval the oracle fetch script first")
    table_rows = {}
    for path in sorted(glob.glob("data/rules_tables/*/spell_list/SPELL_LIST.json")):
        doc = json.load(open(path))
        for row in doc["rows"]:
            table_rows.setdefault(row["key"], []).append(doc["table"])
    domains = OrderedDict()  # (table, key) -> OrderedDict(domain -> level)
    unjoined, base_rows, mod_rows = [], 0, 0
    for table, lst in sources().items():
        for line in open(os.path.join(root, lst), encoding="utf-8"):
            cols = line.rstrip("\n").split("\t")
            if not cols[0].strip() or cols[0].startswith("#"):
                continue
            tokens = [c.strip()[len("DOMAINS:"):] for c in cols[1:] if c.strip().startswith("DOMAINS:")]
            if not tokens:
                continue
            name = cols[0].strip()
            if name.endswith(".MOD"):
                name, mod_rows = name[: -len(".MOD")], mod_rows + 1
            else:
                base_rows += 1
                key = next((c.strip()[4:] for c in cols[1:] if c.strip().startswith("KEY:")), None)
                name = key or name.split(".COPY=")[-1]
            held = table_rows.get(name, [])
            targets = [table] if table in held else held
            if not targets:
                unjoined.append((lst, name))
                continue
            for target in targets:
                record = domains.setdefault((target, name), OrderedDict())
                for token in tokens:
                    for domain, level in domain_levels(token):
                        record.setdefault(domain, level)
    rows = [(t, k, d, l) for (t, k), record in domains.items() for d, l in record.items()]
    with open(os.path.join(HERE, "domain_map.tsv"), "w", newline="") as handle:
        writer = csv.writer(handle, delimiter="\t", lineterminator="\n")
        writer.writerow(["table", "key", "domain", "level"])
        writer.writerows(rows)
    print(f"DOMAINS rows read: base {base_rows}, .MOD {mod_rows}; map rows {len(rows)}; "
          f"table rows {len(domains)}; unjoined {len(unjoined)}")
    for lst, name in unjoined:
        print("unjoined", lst.rsplit("/", 1)[-1], name, sep="\t")
    return 0


if __name__ == "__main__":
    sys.exit(main())
