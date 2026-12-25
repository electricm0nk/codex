#!/usr/bin/env python3
"""Write the good/poor save shape the pinned oracle DECLARES for each prestige class whose
converted save formula is no PF1 save form.

The oracle states a prestige class's saves twice: a `BONUS:SAVE|BASE.<Save>|<formula>` field and
a `BONUS:VAR|ClassSaveGood_<Save>` / `ClassSavePoor_<Save>` field. For the classes below the
formula is defective (PCGen divides before it adds, so `classlevel+1/2` is `level + 1/2`: +10 at
10th), so the converted record's save shape is Unrecognized and the multiclass fold cannot read
it. The declaration is the shape. The fold reads this file
(`src/rules_core/pilot_compute/multiclass_fold.rs`, `declared_prestige_save_shape`) only for a
save the converted record does not answer.

The declaration is trusted only when the class's own formulas agree with it: every save declared
good has a larger formula value than every save declared poor at every level 1..10, and saves
with the same declaration have equal formula values. A save that breaks the rule is written
`conflict`, not `good` or `poor`: the fold names it and does not fold it, because the oracle's two
statements disagree and only the printed table can settle it. An operator ruling settles a
conflict (`RULINGS`); a ruling on a slot that is no conflict stops the script.

The table holds words (`good`, `poor`, `conflict`), never oracle text.

    eval "$(scripts/fetch-pcgen-oracle.sh --check --quiet)"
    python3 scripts/declared_prestige_save_shapes.py          # write the table
    python3 scripts/declared_prestige_save_shapes.py --check  # exit 1 when the table differs
"""

from __future__ import annotations

import argparse
import ast
import json
import os
import re
import sys
from fractions import Fraction
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
OUT = REPO_ROOT / "data" / "class_saves" / "declared-prestige-save-shapes.json"

# The classes whose converted save shape is Unrecognized. A Rust test
# (`every_unrecognized_save_has_a_declared_shape_entry`) checks this list against the converted
# records, so a class that joins or leaves the population fails there, named.
CLASSES = [
    "Evangelist",
    "Exalted",
    "Mammoth Rider",
    "Pure Legion Enforcer",
    "Sentinel",
    "Ulfen Guard",
    "Daivrat",
    "Winter Witch",
]
SAVES = ["Fortitude", "Reflex", "Will"]
# Operator rulings on conflict slots. Sentinel's Fortitude: good (ruling Q-6, 2026-12-09; its
# formula is the good save's, its declaration says poor).
RULINGS = {("Sentinel", "Fortitude"): "good"}
LEVELS = range(1, 11)


def corpus_root() -> Path:
    root = os.environ.get("PCGEN_CORPUS_ROOT") or (
        os.environ.get("PCGEN_REPO_DIR") and str(Path(os.environ["PCGEN_REPO_DIR"]) / "data")
    )
    if not root:
        raise SystemExit('PCGEN_CORPUS_ROOT is not set: eval "$(scripts/fetch-pcgen-oracle.sh --check --quiet)"')
    return Path(root)


def slugify(name: str) -> str:
    return re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")


def value(formula: str, level: int) -> Fraction:
    """The formula's exact value at `level`, read the way PCGen's parser groups it."""
    text = re.sub(r'classlevel\("[^"]*"\)', "L", formula)
    node = ast.parse(text, mode="eval").body

    def ev(n: ast.AST) -> Fraction:
        if isinstance(n, ast.Name) and n.id == "L":
            return Fraction(level)
        if isinstance(n, ast.Constant) and isinstance(n.value, int):
            return Fraction(n.value)
        if isinstance(n, ast.BinOp):
            a, b = ev(n.left), ev(n.right)
            ops = {ast.Add: a + b, ast.Sub: a - b, ast.Mult: a * b}
            if isinstance(n.op, ast.Div):
                return a / b
            if type(n.op) in ops:
                return ops[type(n.op)]
        raise SystemExit(f"formula {formula!r}: unsupported term {ast.dump(n)}")

    return ev(node)


def class_fields(root: Path, name: str) -> tuple[str, list[str]]:
    # A class's fields run over several `CLASS:<Name>` lines of one file.
    hits: dict[str, list[str]] = {}
    for path in sorted((root / "pathfinder").rglob("*.lst")):
        for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
            if line.startswith(f"CLASS:{name}\t"):
                hits.setdefault(str(path.relative_to(root)), []).extend(line.split("\t")[1:])
    if len(hits) != 1:
        raise SystemExit(f"{name}: CLASS lines in {len(hits)} oracle files, expected 1")
    return next(iter(hits.items()))


def shapes(fields: list[str], name: str) -> dict[str, str]:
    declared: dict[str, str] = {}
    formula: dict[str, str] = {}
    for field in fields:
        m = re.match(r"BONUS:VAR\|ClassSave(Good|Poor)_(\w+)\|", field)
        if m:
            declared[m.group(2)] = m.group(1).lower()
        if field.startswith("BONUS:SAVE|"):
            parts = field.split("|")
            for column in parts[1].split(","):
                formula[column.removeprefix("BASE.")] = parts[2]
    if set(declared) != set(SAVES) or set(formula) != set(SAVES):
        raise SystemExit(f"{name}: declarations {sorted(declared)}, formulas {sorted(formula)}")
    values = {s: [value(formula[s], lv) for lv in LEVELS] for s in SAVES}
    out = dict(declared)
    for s in SAVES:
        for t in SAVES:
            if s == t:
                continue
            same = declared[s] == declared[t]
            if same and values[s] != values[t]:
                # The save whose formula differs from the rest of its declaration group.
                group = [u for u in SAVES if declared[u] == declared[s]]
                if sum(values[u] == values[s] for u in group) <= sum(values[u] == values[t] for u in group):
                    out[s] = "conflict"
            if declared[s] == "good" and declared[t] == "poor" and not all(
                g > p for g, p in zip(values[s], values[t])
            ):
                out[s] = out[t] = "conflict"
    return out


def apply_rulings(name: str, got: dict[str, str], rulings: dict) -> dict[str, str]:
    out = dict(got)
    for (ruled, save), word in rulings.items():
        if ruled != name:
            continue
        if out[save] != "conflict":
            raise SystemExit(f"{name} {save}: ruled {word}, but the oracle gives {out[save]}, not a conflict")
        out[save] = word
    return out


def build() -> dict:
    root = corpus_root()
    entries = []
    for name in CLASSES:
        source, fields = class_fields(root, name)
        got = apply_rulings(name, shapes(fields, name), RULINGS)
        entries.append({
            "class_id": f"class:{slugify(name)}",
            "source_file": source,
            "fortitude": got["Fortitude"],
            "reflex": got["Reflex"],
            "will": got["Will"],
        })
    return {
        "_comment": (
            "Generated by scripts/declared_prestige_save_shapes.py from the pinned oracle's "
            "ClassSaveGood/ClassSavePoor declarations and the operator rulings in its RULINGS. Do not hand-edit: re-run the script."
        ),
        "entries": entries,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="exit 1 when the committed table differs")
    args = parser.parse_args()
    text = json.dumps(build(), indent=2) + "\n"
    if args.check:
        if not OUT.is_file() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(REPO_ROOT)} differs from the oracle's declarations", file=sys.stderr)
            return 1
        print(f"{OUT.relative_to(REPO_ROOT)} matches ({len(CLASSES)} classes)")
        return 0
    OUT.write_text(text, encoding="utf-8")
    print(f"wrote {OUT.relative_to(REPO_ROOT)} ({len(CLASSES)} classes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
