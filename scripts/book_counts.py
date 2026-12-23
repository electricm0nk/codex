#!/usr/bin/env python3
"""The count command of a batch join: the pinned counts and the aggregate files, derived from the tree.

    python3 scripts/book_counts.py --check   # exit 1 on a stale pin or a stale aggregate file
    python3 scripts/book_counts.py --write   # run the aggregate generators, then rewrite every stale pin
    python3 scripts/book_counts.py --pins-only --check|--write   # the pins alone (seconds, no cargo, no oracle)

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

GAP_CMD = "python3 -c \"import json,glob;print(sum(len(json.load(open(f))['rows']) for f in glob.glob('data/rules_tables/{kind}/*.json')))\""
DERIVE_CMD = {
    "equipment_gap_total": GAP_CMD.format(kind="equipment_gap_tables"),
    "feat_gap_total": GAP_CMD.format(kind="feat_gap_tables"),
    "feat_catalog_total": "the hand-authored feat total pinned in " + FEATS_ALL
    + " (new books add none) + " + GAP_CMD.format(kind="feat_gap_tables"),
    "equipment_gap_per_book": "python3 -c \"import json,glob,collections;print(sorted(collections.Counter(r['book'] for f in glob.glob('data/rules_tables/equipment_gap_tables/*.json') for r in json.load(open(f))['rows']).items()))\"",
}

# The hand-authored feat tables (`hand_authored_feat_tables`) are held books' own modules; a new book adds none (D-6:
# it joins through the gap tables), so their pinned sum is read, not derived.
HAND_FEAT_TOTAL = re.compile(r"let total: usize = books\.iter\(\)\.map\(\|book\| book\.entries\.len\(\)\)\.sum\(\);\s*assert_eq!\(\s*total,\s*(\d+),")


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
     "cd apps/desktop/src-tauri && cargo test --locked --lib -- spell_catalog:: equipment_catalog:: feat_catalog::"),
    ("market fixtures (the test writes them: its run is the switch)", "tests/fixtures/market/market-counts.json, tests/fixtures/market/market-rows.jsonl",
     "cd apps/desktop/src-tauri && cargo test --locked --test market_counts"),
    ("ui smoke spec figures", "apps/desktop/scripts/ui-smoke/spec.json", "the screen tests, apps/desktop/scripts/ui-smoke (run by the join, not here)"),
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
        if int(m.group(1)) != values[pin.name]:
            found.append(Stale(pin, line_of(text, m.start(1)), m.group(1), str(values[pin.name])))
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
    ap.add_argument("--pins-only", action="store_true", help="skip STEPS (the generators); pins only")
    args = ap.parse_args()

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
