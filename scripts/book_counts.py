#!/usr/bin/env python3
"""The count command of a batch join: the pinned counts and the aggregate files, derived from the tree.

    python3 scripts/book_counts.py --check   # exit 1 on a stale pin or a stale aggregate file
    python3 scripts/book_counts.py --write   # run the aggregate generators, then rewrite every stale pin
    python3 scripts/book_counts.py --pins-only --check|--write   # the pins alone (seconds, no cargo, no oracle)
    python3 scripts/book_counts.py --pins-from-tests   # BY_HAND pins a test failure names, moved (scripts/pins_from_tests.py)

Run it after the whole-tree generators, the converter and `rules_tables_package --write` (workflow-instruction.md
section 5). Three parts, in this order:

1. STEPS: the aggregate generators that have a write and a check mode, run as they are.
2. PINS: a literal count in a test, rewritten from a count of `data/rules_tables/` rows. Each pin is found by a
   pattern that must match exactly once; a pattern that matches 0 or 2 times exits 2 (the anchor moved: fix PINS).
   Only the number is rewritten; the history prose in the assert message beside it is left as it is.
3. BY_HAND: pins the engine computes (eligible feats, degraded lines, digests, census lists). No derive command
   exists outside the test itself; the test failure prints the new value. Printed, never checked here.
"""
from __future__ import annotations

import argparse
import collections
import glob
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GAP_KINDS = ("equipment_gap_tables", "feat_gap_tables")
FEATS_ALL = "src/rules_core/rules_catalog/feats_all.rs"
PER_BOOK_FILE = "tests/corpus_catalogs/equipment_gap_tables.rs"
INVENTORIES = ("docs/work-inventory.json", "docs/work-inventory.pathfinder-1e-added.json")
FCB_GLOB = "data/corpus/*/race_trait_generic/*.json"

GAP_CMD = "python3 -c \"import json,glob;print(sum(len(json.load(open(f))['rows']) for f in glob.glob('data/rules_tables/{kind}/*.json')))\""
DERIVE_CMD = {
    "equipment_gap_total": GAP_CMD.format(kind="equipment_gap_tables"),
    "feat_gap_total": GAP_CMD.format(kind="feat_gap_tables"),
    "feat_catalog_total": "the hand-authored feat total pinned in " + FEATS_ALL
    + " (new books add none) + " + GAP_CMD.format(kind="feat_gap_tables"),
    "sheet_rule_records": "python3 -c \"import json;print(json.load(open('docs/work-inventory.json'))['totals']['units'])\""
    " + python3 -c \"import json;print(len(json.load(open('docs/work-inventory.pathfinder-1e-added.json'))['units']))\""
    " + the race_trait_generic records whose TYPE holds FavoredClassBonus (the command in sheet_rule_convert_gate.rs)"
    " + CLASS_ABILITY_RECORDS",
    "equipment_gap_per_book": "python3 -c \"import json,glob,collections;print(sorted(collections.Counter(r['book'] for f in glob.glob('data/rules_tables/equipment_gap_tables/*.json') for r in json.load(open(f))['rows']).items()))\"",
}

# The hand-authored feat tables (`hand_authored_feat_tables`) are held books' own modules; a new book adds none (D-6:
# it joins through the gap tables), so their pinned sum is read, not derived.
HAND_FEAT_TOTAL = re.compile(r"let total: usize = books\.iter\(\)\.map\(\|book\| book\.entries\.len\(\)\)\.sum\(\);\s*assert_eq!\(\s*total,\s*(\d+),")


# The `CATEGORY:Class` ability rows no unit holds (`load_population`'s `class_ability_records`): the Advanced Class
# Guide's acg_abilities_globalvar.lst:5-14 less Bloodrager. They are in no committed table, so the number is read from
# the PCGen file, not derived; sheet_rule_convert_gate.rs fails when a new book adds such a row.
CLASS_ABILITY_RECORDS = 9


@dataclass(frozen=True)
class Pin:
    name: str  # a key of DERIVE_CMD
    file: str
    pattern: str  # one group: the number


PINS = [
    Pin("equipment_gap_total", PER_BOOK_FILE, r"assert_eq!\(\s*total, (\d+),\s*\"\d+ = "),
    Pin("feat_gap_total", "apps/desktop/src-tauri/src/feat_catalog.rs", r"assert_eq!\(total, (\d+), \"the feat gap lane is"),
    Pin("feat_gap_total", "crates/codex-ingest/tests/feat_gap_tables.rs", r"assert_eq!\(\s*added, (\d+),"),
    Pin("feat_catalog_total", FEATS_ALL, r"assert_eq!\(\n\s*total, (\d+),"),
    Pin("feat_catalog_total", "apps/desktop/src-tauri/src/feat_catalog.rs", r"assert_eq!\(total_rows, (\d+), \"the served catalog"),
    Pin("feat_catalog_total", "apps/desktop/src-tauri/src/feat_catalog.rs",
        r"let response = build_feat_catalog\(\);\s*assert_eq!\(\s*response\.entries\.len\(\),\s*(\d+),"),
    Pin("feat_catalog_total", "apps/desktop/src-tauri/src/character_hub.rs",
        r"assert_eq!\(response\.entries\.len\(\), (\d+), \"no record may be filtered away\""),
    Pin("feat_catalog_total", "apps/desktop/src-tauri/src/character_hub.rs", r"assert_eq!\(response\.entries\.len\(\), (\d+)\);"),
    Pin("feat_catalog_total", "crates/codex-ingest/tests/apg_acg_feat_catalog.rs", r"assert_eq!\(total, (\d+), \"\d+ = \d+ \+"),
    Pin("feat_catalog_total", "crates/codex-ingest/tests/feat_prerequisite_enforcement.rs", r"assert_eq!\(reports\.len\(\), (\d+)\);"),
    Pin("feat_catalog_total", "src/rules_core/feat_identity.rs", r"assert_eq!\(checked, (\d+), \"the whole ingested feat catalog"),
    Pin("feat_catalog_total", "src/rules_core/feat_prereqs.rs", r"assert_eq!\(reports\.len\(\), (\d+)\);"),
    Pin("sheet_rule_records", "crates/codex-ingest/tests/sheet_rule_convert_gate.rs", r"assert_eq!\(r\.report\.records, ([\d_]+),"),
]
PER_BOOK_PIN = Pin("equipment_gap_per_book", PER_BOOK_FILE, r"const EXPECTED_PER_BOOK: &\[\(&str, usize\)\] = &\[(.*?)\n\];")
PER_BOOK_ROW = re.compile(r'^(\s*)\("([A-Za-z0-9]+)", (\d+)\),$', re.M)

# Aggregate generators: (what, write command, check command). Cargo steps are skipped by --pins-only.
STEPS = [
    ("added work inventory", "python3 scripts/book_inventory_producer.py --out docs/work-inventory.pathfinder-1e-added.json",
     "python3 scripts/book_inventory_producer.py --check --out docs/work-inventory.pathfinder-1e-added.json"),
    ("token coverage ledger", "python3 scripts/token_coverage.py", "python3 scripts/token_coverage.py --check"),
    ("record vars", "cargo run --locked --release -p codex-ingest --bin gen_record_vars",
     "cargo run --locked --release -p codex-ingest --bin gen_record_vars -- --check"),
]

# Pins the engine computes; the named test prints the new value when it fails. what | where | command.
BY_HAND = [
    ("catalog golden digests (the test prints each moved line)", "src/rules_core/rules_catalog/golden_digests.txt",
     "cargo test --locked -p codex --lib -- rules_core::rules_catalog::golden_tests::"),
    ("feat prerequisite rows, eligible and degraded counts", "src/rules_core/feat_prereqs.rs, crates/codex-ingest/tests/feat_prerequisite_enforcement.rs, crates/codex-ingest/src/pcgen_import/feat_prereq_tokens.rs",
     "cargo test --locked -p codex --lib -- rules_core::feat_prereqs:: ; cargo test --locked -p codex-ingest --test feat_prerequisite_enforcement --lib -- feat_prereq_tokens::"),
    ("hand-authored feat book count (books.len()) and the per-book feat slices", FEATS_ALL,
     "cargo test --locked -p codex --lib -- rules_core::rules_catalog::feats_all::"),
    ("equipment resolver, body slot, equipment record pins", "src/rules_core/equipment_resolver.rs, src/rules_core/body_slots.rs, src/rules_core/equipment_record.rs",
     "cargo test --locked -p codex --lib -- rules_core::equipment_resolver:: rules_core::body_slots:: rules_core::equipment_record::"),
    ("conditional notes, pool groups, class census, class chassis pins", "src/rules_core/pilot_compute/conditional_notes.rs, src/rules_core/pilot_compute/pool_groups.rs, src/rules_core/class_census.rs, src/rules_core/pilot_compute/generic_class_chassis.rs",
     "cargo test --locked -p codex --lib -- rules_core::pilot_compute:: rules_core::class_census::"),
    ("sheet-rule converter pins (degraded lines, PRE heads, closure tables)", "crates/codex-ingest/src/pcgen_import/sheet_rule/mod.rs, crates/codex-ingest/src/pcgen_import/sheet_rule/closure.rs, crates/codex-ingest/tests/sheet_rule_convert_gate.rs",
     "cargo test --locked -p codex-ingest --lib -- pcgen_import::sheet_rule:: ; cargo test --locked -p codex-ingest --test sheet_rule_convert_gate"),
    ("cache_gen feat gap and class feature census pins", "crates/codex-ingest/src/pcgen_import/cache_gen/feat_gap.rs, crates/codex-ingest/src/pcgen_import/cache_gen/class_feature.rs",
     "cargo test --locked -p codex-ingest --lib -- pcgen_import::cache_gen::"),
    ("desktop spell and equipment catalog counts, feat categories", "apps/desktop/src-tauri/src/spell_catalog.rs, apps/desktop/src-tauri/src/equipment_catalog.rs, apps/desktop/src-tauri/src/feat_catalog.rs",
     "cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop -- spell_catalog:: equipment_catalog:: feat_catalog::"),
    ("market fixtures (the test writes them: its run is the switch)", "tests/fixtures/market/market-counts.json, tests/fixtures/market/market-rows.jsonl",
     "cd apps/desktop/src-tauri && cargo test --locked --test market_counts"),
    ("ui smoke spec figures", "apps/desktop/scripts/ui-smoke/spec.json", "the screen tests, apps/desktop/scripts/ui-smoke (run by the join, not here)"),
    ("prestige class entry gate population (scripts/census_prestige_class_entry_requirements.py prints population=N)",
     "src/rules_core/pilot_compute/prestige_class_entry_gate.rs",
     "cargo test --locked -p codex --lib -- --exact rules_core::pilot_compute::prestige_class_entry_gate::prestige_class_entry_gate_tests::registry_loads_and_matches_the_re_derive_command"),
    ("census class id count", "crates/codex-ingest/tests/class_records_and_closure_attestation.rs",
     "cargo test --locked -p codex-ingest --test class_records_and_closure_attestation -- --exact every_census_class_has_a_converted_class_record"),
    ("reviewed book collisions with a different converted value (review each pair against both printings)",
     "tests/corpus_catalogs/sheet_rule_book_collision_census.rs",
     "cargo test --locked -p codex --test corpus_catalogs -- --exact sheet_rule_book_collision_census::book_collisions_with_a_different_converted_value_are_all_on_the_reviewed_list"),
    ("cross-book feat key collisions (check each against both corpus rows)", "crates/codex-ingest/tests/rules_core_feats_all_via_converter.rs",
     "cargo test --locked -p codex-ingest --test rules_core_feats_all_via_converter -- --exact tests::cross_book_key_collisions_are_exactly_the_known_set"),
    ("corpus trap baseline rows key-differs-from-name and mod-record (oracle env set)", "docs/governance/corpus-trap-baseline.tsv",
     "cargo test --locked -p codex-ingest --test corpus_trap_report_matches_baseline -- --exact ingested_record_keys_match_their_cited_line every_mod_sourced_ingest_has_a_live_base_declaration"),
    ("desktop slow pins: equipment served rows, per-book description pins, cross-book key collisions, offered Equipmods rows",
     "apps/desktop/src-tauri/src/equipment_catalog.rs, apps/desktop/src-tauri/src/character_hub.rs",
     "cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop -- --ignored --exact character_hub::tests::every_equipmods_row_the_picker_offers_is_recognized_by_the_attach_gate equipment_catalog::tests::converted_equipment_prose_population equipment_catalog::tests::description_coverage_is_pinned_per_book equipment_catalog::tests::keys_do_not_collide_across_books_and_crbs_own_duplicates_are_pinned equipment_catalog::tests::catalog_spans_every_ingested_book_with_their_real_counts equipment_catalog::tests::filter_equipment_catalog_matches_category_exactly_across_every_book character_hub::tests::every_offered_modifier_row_charges_the_price_the_picker_displayed"),
    ("a book with a class record gets its CLASS_FAMILY_BOOKS row from book_registry.py --join (one list, the desktop"
     " imports it); then the class census, chassis, roster and class catalog pins",
     "src/rules_core/pilot_compute/generic_class_chassis.rs, apps/desktop/src-tauri/src/class_catalog_generic.rs, src/rules_core/class_census.rs, src/rules_core/pilot_compute/class_shared_core.rs, apps/desktop/src-tauri/src/pf1_adapter.rs, apps/desktop/src-tauri/src/class_catalog.rs, apps/desktop/src-tauri/src/character_hub.rs",
     "cargo test --locked -p codex --lib -- --include-ignored rules_core::class_census:: rules_core::pilot_compute::generic_class_chassis:: rules_core::pilot_compute::class_shared_core:: rules_core::pilot_compute::multiclass_fold:: ; "
     "cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop -- --include-ignored class_catalog pf1_adapter::tests::compose_character_input_seeds_every_census_class_exactly_as_class_seeds_does character_hub::tests::level_up_options_name_the_engines_mix_refusal_before_accept character_hub::tests::all_generic_classes_reach_a_real_chassis_at_character_creation_altitude"),
    ("desktop wire fixtures (the test writes them with CODEX_WRITE_F4C_WIRE=1; read the diff)",
     "tests/fixtures/desktop_wire/class-roster-wire.json, tests/fixtures/desktop_wire/level-up-fighter6-wire.json",
     "cd apps/desktop/src-tauri && CODEX_WRITE_F4C_WIRE=1 cargo test --locked --bin codex-desktop -- --exact character_hub::tests::list_class_roster_wire_carries_hit_die_and_skill_ranks_for_every_census_class"),
    ("Market rows with no or a zero price: list each in price-unknown.json with its reason and the sources tried (converter, a d20pfsrd URL)",
     "data/price_overrides/price-unknown.json",
     "cd apps/desktop/src-tauri && cargo test --locked --test market_price_census"),
    ("equipment resolver free-form collisions and skill-bonus feat counts (slow)",
     "src/rules_core/equipment_resolver.rs, src/rules_core/pilot_compute/feat_skill_bonus_sheet_rules.rs",
     "cargo test --locked -p codex --lib -- --ignored --exact rules_core::equipment_resolver::tests::the_two_lookups_agree_on_every_catalog_key_but_the_one_pinned_collision rules_core::pilot_compute::feat_skill_bonus_sheet_rules::tests::every_skill_bonus_feat_is_counted"),
    ("prestige-alone game rule denominator (the census prestige count; slow)",
     "src/rules_core/pilot_compute/class_occult_and_psionic.rs",
     "cargo test --locked -p codex --lib -- --ignored --exact rules_core::pilot_compute::class_occult_and_psionic::prestige_alone_tests::a_prestige_class_alone_states_the_game_rule"),
    ("frontend level-up prestige option count (reads tests/fixtures/desktop_wire/level-up-fighter6-wire.json: move it after"
     " the wire fixtures are rewritten, then run the frontend)",
     "apps/desktop/src/characterHub/classRoster.test.ts",
     "cd apps/desktop && npm test -- classRoster"),
]


def gap_rows(root: str, kind: str) -> list[dict]:
    rows: list[dict] = []
    for path in sorted(glob.glob(os.path.join(root, "data", "rules_tables", kind, "*.json"))):
        with open(path, encoding="utf-8") as fh:
            rows.extend(json.load(fh)["rows"])
    return rows


def read(root: str, rel: str) -> str:
    with open(os.path.join(root, rel), encoding="utf-8") as fh:
        return fh.read()


def favored_class_bonus_records(root: str) -> int:
    """`load_population`'s `favored_class_bonus_records`: race traits whose TYPE holds FavoredClassBonus."""
    n = 0
    for path in glob.glob(os.path.join(root, FCB_GLOB)):
        with open(path, encoding="utf-8") as fh:
            tokens = json.load(fh).get("data", {}).get("raw_tokens", [])
        n += any(t.get("key") == "TYPE" and "FavoredClassBonus" in str(t.get("value", "")).split(".") for t in tokens)
    return n


def sheet_rule_records(root: str) -> int:
    """The converter's population: the held inventory's units + the added books' units + the favored class bonuses + the class
    ability rows."""
    with open(os.path.join(root, INVENTORIES[0]), encoding="utf-8") as fh:
        held = json.load(fh)["totals"]["units"]
    with open(os.path.join(root, INVENTORIES[1]), encoding="utf-8") as fh:
        added = len(json.load(fh)["units"])
    return held + added + favored_class_bonus_records(root) + CLASS_ABILITY_RECORDS


def derive(root: str) -> dict:
    hand = HAND_FEAT_TOTAL.search(read(root, FEATS_ALL))
    if not hand:
        sys.exit(f"book_counts: the hand-authored feat total is not found in {FEATS_ALL}")
    equipment = gap_rows(root, "equipment_gap_tables")
    feats = len(gap_rows(root, "feat_gap_tables"))
    return {
        "equipment_gap_total": len(equipment),
        "feat_gap_total": feats,
        "feat_catalog_total": int(hand.group(1)) + feats,
        "equipment_gap_per_book": collections.Counter(r["book"] for r in equipment),
        "sheet_rule_records": sheet_rule_records(root),
    }


def find_one(text: str, pin: Pin) -> re.Match:
    found = list(re.finditer(pin.pattern, text, re.S if pin is PER_BOOK_PIN else 0))
    if len(found) != 1:
        sys.exit(f"book_counts: {pin.file}: pin {pin.name} pattern matched {len(found)} times, not once; fix PINS")
    return found[0]


def line_of(text: str, pos: int) -> int:
    return text.count("\n", 0, pos) + 1


@dataclass
class Stale:
    pin: Pin
    line: int
    old: str
    new: str


def per_book_text(block: str, want: collections.Counter) -> str:
    """The EXPECTED_PER_BOOK block with each count set from the tables and a row added for each new code."""
    seen = set()

    def fix(m: re.Match) -> str:
        seen.add(m.group(2))
        return f'{m.group(1)}("{m.group(2)}", {want.get(m.group(2), 0)}),'

    out = PER_BOOK_ROW.sub(fix, block)
    for code in sorted(set(want) - seen):
        out += f'\n    ("{code}", {want[code]}),'
    return out


def stale(root: str) -> list[Stale]:
    values = derive(root)
    found = []
    for pin in PINS:
        text = read(root, pin.file)
        m = find_one(text, pin)
        if int(m.group(1).replace("_", "")) != values[pin.name]:
            new = f"{values[pin.name]:_}" if "_" in m.group(1) else str(values[pin.name])  # keep the Rust digit grouping
            found.append(Stale(pin, line_of(text, m.start(1)), m.group(1), new))
    text = read(root, PER_BOOK_FILE)
    m = find_one(text, PER_BOOK_PIN)
    new = per_book_text(m.group(1), values["equipment_gap_per_book"])
    if new != m.group(1):
        found.append(Stale(PER_BOOK_PIN, line_of(text, m.start(1)), "per-book rows", "per-book rows from the tables"))
    return found


def write(root: str) -> list[Stale]:
    """Rewrite every stale pin in place; returns what moved."""
    moved = stale(root)
    values = derive(root)
    for rel in sorted({s.pin.file for s in moved}):
        text = read(root, rel)
        for s in [s for s in moved if s.pin.file == rel]:
            m = find_one(text, s.pin)
            repl = per_book_text(m.group(1), values["equipment_gap_per_book"]) if s.pin is PER_BOOK_PIN else s.new
            text = text[: m.start(1)] + repl + text[m.end(1):]
        with open(os.path.join(root, rel), "w", encoding="utf-8") as fh:
            fh.write(text)
    return moved


def run_steps(mode: str) -> int:
    failed = 0
    for what, write_cmd, check_cmd in STEPS:
        cmd = write_cmd if mode == "write" else check_cmd
        print(f"step {what}: {cmd}", flush=True)
        if subprocess.run(cmd, shell=True, cwd=REPO).returncode != 0:
            print(f"FAIL step {what}", flush=True)
            failed += 1
    return failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    mode.add_argument("--pins-from-tests", action="store_true",
                      help="run the BY_HAND tests and move each pin their failure names (scripts/pins_from_tests.py)")
    ap.add_argument("--pins-only", action="store_true", help="skip STEPS (the generators); pins only")
    args = ap.parse_args()
    if args.pins_from_tests:
        import pins_from_tests
        return pins_from_tests.main([])

    failed = 0 if args.pins_only else run_steps("write" if args.write else "check")
    found = write(REPO) if args.write else stale(REPO)
    for s in found:
        verb = "moved" if args.write else "STALE"
        print(f"{verb} {s.pin.file}:{s.line} {s.pin.name} {s.old} -> {s.new} | {DERIVE_CMD[s.pin.name]}")
    print(f"pins: {len(PINS) + 1}, {'moved' if args.write else 'stale'} {len(found)}")
    for what, where, cmd in BY_HAND:
        print(f"by hand: {what} | {where} | {cmd}")
    if failed or (args.check and found):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
