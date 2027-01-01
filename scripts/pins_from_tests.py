#!/usr/bin/env python3
"""Move the count pins a batch join used to move by hand, from the failure each test prints.

    python3 scripts/book_counts.py --pins-from-tests     # every row below
    python3 scripts/pins_from_tests.py [--row NAME ...]  # the same, or only the named rows

Each row is one test command, run through `scripts/run_tests.sh`. Four kinds:

- pin: for each failing `assert_eq!` the run prints (`panicked at <file>:<line>:<col>` and `left: X` / `right: Y`), the
  assert at that place is read from the source. A pin moves only when (1) the file is one the row names, (2) the place
  holds an `assert_eq!`, (3) both sides are integers or tuples of integers, (4) exactly one side's value is a literal
  in that assert, outside its strings and comments. That literal (and the same number in the assert's own message) is
  rewritten to the other side's value. The run is repeated until it is green or nothing more moves (a test stops at its
  first failing assert, so the next one shows on the rerun). A row may name a re-derive command run first.
- digest: the golden digest test prints each moved transcript as its new `<sha256>  <id>` line; the line of the same
  id in the digest file is replaced (an id not in the file once is refused).
- writer: the test writes its own fixture when an env var is set; run with it (here, never on a guest), print the
  files that changed, then run again without it.
- judgment: a human compares printings or reasons (reviewed lists, price-unknown, trap baselines). Run once; nothing
  moves; the failure text is printed last as the evidence.

Every move is printed: file:line old -> new, the test. Every failure that did not move is printed with why and its text.
Exit 0 when every pin, digest and writer row ends green; 1 otherwise (judgment rows never change the exit code).
"""
from __future__ import annotations

import argparse
import os
import re
import shlex
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass, field

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DESKTOP = "apps/desktop/src-tauri"
DESKTOP_MANIFEST = f"--manifest-path {DESKTOP}/Cargo.toml"
GOLDEN = "src/rules_core/rules_catalog/golden_digests.txt"
MAX_ROUNDS = 6
SLOT_WAIT_EXIT = 75  # run_tests.sh: no cargo slot free; wait and run again


@dataclass(frozen=True)
class Row:
    name: str
    kind: str  # pin | digest | writer | judgment
    command: str  # run from the repo root through scripts/run_tests.sh
    files: tuple[str, ...] = ()  # pin: the files it may edit; writer: the files it writes
    paths_from: str = ""  # the folder cargo prints panic paths from (the desktop crate is its own workspace)
    before: str = ""  # a re-derive command run first, here
    before_writes: tuple[str, ...] = ()  # the files the re-derive command writes (printed when they change)
    writer_env: str = ""  # writer: NAME=value


R = "src/rules_core/"
PC = R + "pilot_compute/"
CI = "crates/codex-ingest/"
ROWS = [
    # The rows J1 to J4 moved by hand in every batch, or in most (their receipts' "By-hand pins" lists).
    Row("codex rules_core pins", "pin",
        "cargo test --locked --no-fail-fast -p codex --lib -- rules_core::body_slots:: rules_core::equipment_record:: "
        "rules_core::equipment_resolver:: rules_core::feat_prereqs:: rules_core::pilot_compute:: rules_core::class_census:: "
        "rules_core::rules_catalog::feats_all::",
        (R + "body_slots.rs", R + "equipment_record.rs", R + "equipment_resolver.rs", R + "feat_prereqs.rs",
         R + "class_census.rs", R + "rules_catalog/feats_all.rs", PC + "class_chassis_sheet_rules.rs",
         PC + "conditional_notes.rs", PC + "pool_groups.rs", PC + "multiclass_fold.rs", PC + "prestige_class_entry_gate.rs",
         PC + "generic_class_chassis.rs", PC + "class_shared_core.rs"),
        before="python3 scripts/census_prestige_class_entry_requirements.py",
        before_writes=("tests/fixtures/rules_core/prestige-class-entry-requirements.json",)),
    Row("codex-ingest lib pins", "pin",
        "cargo test --locked --no-fail-fast -p codex-ingest --lib -- pcgen_import::cache_gen:: "
        "pcgen_import::feat_prereq_tokens:: pcgen_import::sheet_rule::",
        (CI + "src/pcgen_import/cache_gen/class_feature.rs", CI + "src/pcgen_import/cache_gen/feat_gap.rs",
         CI + "src/pcgen_import/feat_prereq_tokens.rs", CI + "src/pcgen_import/sheet_rule/closure.rs",
         CI + "src/pcgen_import/sheet_rule/mod.rs")),
    Row("codex-ingest test pins", "pin",
        "cargo test --locked --no-fail-fast -p codex-ingest --test apg_acg_feat_catalog --test feat_prerequisite_enforcement "
        "--test sheet_rule_convert_gate --test class_records_and_closure_attestation",
        (CI + "tests/apg_acg_feat_catalog.rs", CI + "tests/feat_prerequisite_enforcement.rs",
         CI + "tests/sheet_rule_convert_gate.rs", CI + "tests/class_records_and_closure_attestation.rs")),
    Row("desktop catalog pins", "pin",
        f"cargo test --locked --no-fail-fast {DESKTOP_MANIFEST} --bin codex-desktop -- spell_catalog:: equipment_catalog:: "
        "feat_catalog:: pf1_adapter::tests::compose_character_input_seeds_every_census_class_exactly_as_class_seeds_does",
        (f"{DESKTOP}/src/spell_catalog.rs", f"{DESKTOP}/src/equipment_catalog.rs", f"{DESKTOP}/src/feat_catalog.rs",
         f"{DESKTOP}/src/pf1_adapter.rs"), paths_from=DESKTOP),
    # The market test rewrites its fixtures on every run (its run is the switch), so it is a pin row run here.
    Row("market counts", "pin", f"cargo test --locked {DESKTOP_MANIFEST} --test market_counts",
        (f"{DESKTOP}/tests/market_counts.rs",), paths_from=DESKTOP),
    Row("catalog golden digests", "digest",
        "cargo test --locked -p codex --lib -- rules_core::rules_catalog::golden_tests::", (GOLDEN,)),
    Row("rules tables schema", "writer",
        "cargo test --locked -p codex --lib -- rules_core::sheet_rule::schema_publish_tests:: rules_core::rules_data_package::",
        ("schemas/rules",), writer_env="RULES_SCHEMA_OUT=" + os.path.join(REPO, "schemas", "rules")),
    Row("desktop wire fixtures", "writer",
        f"cargo test --locked {DESKTOP_MANIFEST} --bin codex-desktop -- --exact "
        "character_hub::tests::list_class_roster_wire_carries_hit_die_and_skill_ranks_for_every_census_class",
        ("tests/fixtures/desktop_wire",), writer_env="CODEX_WRITE_F4C_WIRE=1"),
    # Judgment: never moved here.
    Row("reviewed book collisions", "judgment",
        "cargo test --locked -p codex --test corpus_catalogs -- --exact sheet_rule_book_collision_census::"
        "book_collisions_with_a_different_converted_value_are_all_on_the_reviewed_list"),
    Row("cross-book feat key collisions", "judgment",
        "cargo test --locked -p codex-ingest --test rules_core_feats_all_via_converter -- --exact "
        "tests::cross_book_key_collisions_are_exactly_the_known_set"),
    Row("corpus trap baseline", "judgment",
        "cargo test --locked -p codex-ingest --test corpus_trap_report_matches_baseline -- --exact "
        "ingested_record_keys_match_their_cited_line every_mod_sourced_ingest_has_a_live_base_declaration"),
    Row("price-unknown", "judgment", f"cargo test --locked {DESKTOP_MANIFEST} --test market_price_census"),
]


# --- parsing a test run ---------------------------------------------------------------------------------------------

PANIC = re.compile(r"^thread '([^']+)'(?: \(\d+\))? panicked at (.+?):(\d+):(\d+):$", re.M)
BODY_END = re.compile(r"^(thread '|---- |failures:$|note: run with|test result:|error: test failed)", re.M)
LEFT = re.compile(r"^  left: (.*)$", re.M)
RIGHT = re.compile(r"^ right: (.*)$", re.M)
DIGEST_LINE = re.compile(r'^\s*"([0-9a-f]{64})  ([^"]+)",?$', re.M)
NUMERIC = re.compile(r"^-?\d+$|^\((?:-?\d+, )*-?\d+\)$")


@dataclass
class Failure:
    test: str
    file: str
    line: int
    col: int
    body: str
    left: str | None = None
    right: str | None = None


def parse_failures(text: str) -> list[Failure]:
    """Every panic in a cargo test output, with its place and, for an `assert_eq!`, both printed sides."""
    out = []
    for m in PANIC.finditer(text):
        end = BODY_END.search(text, m.end() + 1)
        body = text[m.end() + 1: end.start() if end else len(text)].rstrip("\n")
        left, right = LEFT.search(body), RIGHT.search(body)
        out.append(Failure(m.group(1), m.group(2), int(m.group(3)), int(m.group(4)), body,
                           left.group(1).strip() if left else None, right.group(1).strip() if right else None))
    return out


# --- moving a pin -------------------------------------------------------------------------------------------------


@dataclass
class Move:
    file: str
    line: int
    old: str
    new: str
    test: str


def macro_span(text: str, start: int) -> int:
    """End offset (after the closing paren) of the macro call whose `(` follows `start`; -1 if unbalanced."""
    i = text.index("(", start)
    depth = 0
    while i < len(text):
        c = text[i]
        if c == '"':
            i = skip_string(text, i)
            continue
        if text.startswith("//", i):
            i = text.index("\n", i)
            continue
        if c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    return -1


def skip_string(text: str, i: int) -> int:
    i += 1
    while i < len(text) and text[i] != '"':
        i += 2 if text[i] == "\\" else 1
    return i + 1


def ranges(span: str) -> list[tuple[int, int, str]]:
    """A macro call cut into code, string and `//` comment parts: (start, end, kind)."""
    # shortcut: a char literal holding `"` (`'"'`) is read as a string start; no pinned assert has one today.
    out, i, start = [], 0, 0
    while i < len(span):
        if span[i] == '"' or span.startswith("//", i):
            out.append((start, i, "code"))
            if span[i] == '"':
                end, kind = skip_string(span, i), "string"
            else:
                end, kind = span.find("\n", i) + 1 or len(span), "comment"
            out.append((i, end, kind))
            i = start = end
            continue
        i += 1
    out.append((start, len(span), "code"))
    return out


def value_re(value: str) -> re.Pattern:
    """A printed integer or integer tuple as the source may write it (`10_369`, `(1, 2)` over lines)."""
    parts = [r"_?".join(re.escape(d) for d in n) for n in re.findall(r"-?\d+", value)]
    body = r"\s*,\s*".join(parts)
    if value.startswith("("):
        body = r"\(\s*" + body + r"\s*,?\s*\)"
    return re.compile(r"(?<![\w.])" + body + r"(?![\w.])")


def spelled_like(old_src: str, new_value: str) -> str:
    """The new value written the way the old literal was: underscores in thousands when the old had them."""
    if "_" in old_src and NUMERIC.match(new_value) and not new_value.startswith("("):
        return f"{int(new_value):_}"
    return new_value


def move_pin(root: str, f: Failure, row: Row) -> tuple[Move | None, str]:
    """Rewrite the pinned literal of one failing `assert_eq!`; (None, why) when the failure does not allow it."""
    rel = os.path.relpath(os.path.normpath(os.path.join(root, row.paths_from, f.file)), root)
    if rel not in row.files:
        return None, f"{rel} is not a file this row may edit"
    if f.left is None or f.right is None:
        return None, "not an assert_eq! failure (no left/right printed)"
    if not (NUMERIC.match(f.left) and NUMERIC.match(f.right)):
        return None, "a side is not an integer or a tuple of integers"
    path = os.path.join(root, rel)
    with open(path, encoding="utf-8") as fh:
        text = fh.read()
    lines = text.split("\n")
    if f.line > len(lines):
        return None, f"{rel} has no line {f.line}"
    start = sum(len(x) + 1 for x in lines[: f.line - 1]) + f.col - 1
    if not re.match(r"assert_eq!\s*\(", text[start:]):
        return None, f"{rel}:{f.line}:{f.col} does not hold an assert_eq!"
    end = macro_span(text, start)
    if end < 0:
        return None, "the assert's parentheses do not close"
    span = text[start:end]
    parts = ranges(span)

    def kind_of(m: re.Match) -> str:
        return next((k for a, b, k in parts if a <= m.start() and m.end() <= b), "mixed")

    hits = {side: [m for m in value_re(v).finditer(span) if kind_of(m) == "code"]
            for side, v in (("left", f.left), ("right", f.right))}
    if bool(hits["left"]) == bool(hits["right"]):
        return None, (f"both sides ({f.left}, {f.right}) are literals in the assert" if hits["left"]
                      else f"neither {f.left} nor {f.right} is a literal in the assert")
    old, new = (f.left, f.right) if hits["left"] else (f.right, f.left)
    old_src = hits["left" if hits["left"] else "right"][0].group(0)
    new_src = spelled_like(old_src, new)
    # The literal and its echo in the assert's message move; `//` history comments inside the call stay as written.
    out, last = [], 0
    for m in value_re(old).finditer(span):
        if kind_of(m) in ("code", "string"):
            out += [span[last:m.start()], new_src]
            last = m.end()
    out.append(span[last:])
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(text[:start] + "".join(out) + text[end:])
    return Move(rel, f.line, old_src, new_src, f.test), ""


def move_digests(root: str, f: Failure) -> tuple[list[Move], str]:
    """Replace each moved transcript's line of the golden digest file by the line the test printed."""
    new_lines = DIGEST_LINE.findall(f.body)
    if not new_lines:
        return [], "no `<sha256>  <id>` line printed"
    path = os.path.join(root, GOLDEN)
    with open(path, encoding="utf-8") as fh:
        lines = fh.read().split("\n")
    moves = []
    for digest, ident in new_lines:
        at = [i for i, x in enumerate(lines) if x.split("  ", 1)[-1] == ident]
        if len(at) != 1:
            return [], f"id {ident} is in {GOLDEN} {len(at)} times, not once"
        old = lines[at[0]].split("  ", 1)[0]
        lines[at[0]] = f"{digest}  {ident}"
        moves.append(Move(GOLDEN, at[0] + 1, old[:12], digest[:12], f.test))
    with open(path, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines))
    return moves, ""


# --- running ------------------------------------------------------------------------------------------------------


def run(command: str, log_dir: str, tag: str, local: bool = False) -> tuple[int, str]:
    """One run through the door, retried while no cargo slot is free; returns (exit code, combined output)."""
    env = dict(os.environ)
    if local:
        env["RUN_TESTS_GUESTS"] = ""  # a writer or fixture-rewriting test writes in this tree, not a guest's
    argv = ["bash", "scripts/run_tests.sh", "--", *shlex.split(command)]
    for _ in range(60):
        print(f"  run: {command}", flush=True)
        p = subprocess.run(argv, cwd=REPO, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if p.returncode != SLOT_WAIT_EXIT:
            break
        print("  run_tests.sh exit 75 (no cargo slot); waiting 60 s", flush=True)
        time.sleep(60)
    log = os.path.join(log_dir, f"{tag}.log")
    with open(log, "w", encoding="utf-8") as fh:
        fh.write(p.stdout)
    print(f"  exit {p.returncode}, log {log}", flush=True)
    return p.returncode, p.stdout


@dataclass
class Result:
    row: Row
    green: bool = False
    moves: list[Move] = field(default_factory=list)
    left: list[tuple[Failure, str]] = field(default_factory=list)  # failures that did not move, with why
    note: str = ""


def changed(paths: tuple[str, ...]) -> list[str]:
    out = subprocess.run(["git", "status", "--porcelain", "--", *paths], cwd=REPO, capture_output=True, text=True).stdout
    return [line[3:] for line in out.splitlines()]


def move_all(root: str, failures: list[Failure], row: Row) -> tuple[list[Move], list[tuple[Failure, str]]]:
    """Every move one run's failures allow; a place is moved once per run (one module can be in two test binaries)."""
    moves, left, done = [], [], set()
    for f in failures:
        place = (os.path.normpath(os.path.join(row.paths_from, f.file)), f.line)
        if place in done:
            left.append((f, "moved already in this run"))
            continue
        if row.kind == "digest" and DIGEST_LINE.search(f.body):
            got, why = move_digests(root, f)
        else:
            move, why = move_pin(root, f, row)
            got = [move] if move else []
        if got:
            done.add(place)
        moves += got
        if not got:
            left.append((f, why))
    return moves, left


def run_row(row: Row, log_dir: str) -> Result:
    res = Result(row)
    tag = re.sub(r"\W+", "_", row.name)
    print(f"row {row.name} ({row.kind})", flush=True)
    if row.before:
        print(f"  before: {row.before}", flush=True)
        if subprocess.run(row.before, shell=True, cwd=REPO).returncode != 0:
            res.note = f"the re-derive command failed: {row.before}"
            return res
        res.note = "re-derived: " + (", ".join(changed(row.before_writes)) or "nothing changed")
    local = row.kind == "writer" or row.name == "market counts"
    if row.kind == "writer":
        code, _ = run(f"env {row.writer_env} {row.command}", log_dir, tag + "_write", local=True)
        res.note += "wrote: " + (", ".join(changed(row.files)) or "nothing changed")
    for n in range(1 if row.kind == "judgment" else MAX_ROUNDS):
        code, text = run(row.command, log_dir, f"{tag}_{n}", local=local)
        if code == 0:
            res.green = True
            return res
        failures = parse_failures(text)
        if not failures:
            res.note += f"; exit {code} and no panic printed (a build error?): see the log"
            return res
        if row.kind in ("judgment", "writer"):
            res.left = [(f, row.kind) for f in failures]
            return res
        moved_now, res.left = move_all(REPO, failures, row)
        for m in moved_now:
            print(f"  moved {m.file}:{m.line} {m.old} -> {m.new} | {m.test}", flush=True)
        res.moves += moved_now
        if not moved_now:
            return res
    res.note += f"; still red after {MAX_ROUNDS} runs"
    return res


def report(results: list[Result]) -> int:
    print("\n== pins moved (file:line old -> new | test)")
    for r in results:
        for m in r.moves:
            print(f"moved {m.file}:{m.line} {m.old} -> {m.new} | {m.test}")
    print("\n== rows")
    for r in results:
        state = "green" if r.green else "RED"
        print(f"{state} {r.row.kind} {r.row.name}: {len(r.moves)} moved{'; ' + r.note if r.note else ''}")
    print("\n== not moved: decide by hand (judgment rows last), the evidence each test printed")
    for r in sorted(results, key=lambda r: r.row.kind == "judgment"):
        for f, why in r.left:
            print(f"-- {r.row.name} | {f.test} | {f.file}:{f.line} | {why}\n{f.body}\n")
    return 0 if all(r.green for r in results if r.row.kind != "judgment") else 1


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--row", action="append", help="run only this row (by name; repeatable)")
    args = ap.parse_args(argv)
    rows = [r for r in ROWS if not args.row or r.name in args.row]
    if args.row and len(rows) != len(args.row):
        sys.exit(f"pins_from_tests: unknown row; rows: {', '.join(r.name for r in ROWS)}")
    log_dir = tempfile.mkdtemp(prefix="pins_from_tests_")
    return report([run_row(r, log_dir) for r in rows])


if __name__ == "__main__":
    sys.exit(main())
