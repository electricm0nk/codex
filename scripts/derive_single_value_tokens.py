#!/usr/bin/env python3
"""Derive the PCGen tokens that take one value, from the PCGen Java source at the pin (system lane, M1).

Rule, per token class under `$PCGEN_REPO_DIR/code/src/java/plugin/lsttokens` (top folder and the folders of the
object kinds in `FOLDER_TAG`):
- the token name is the string `getTokenName()` returns;
- a class that stores with `put(` on an `ObjectKey`, `StringKey`, `IntegerKey` or `FormulaKey` (or extends
  `AbstractIntToken`, `AbstractStringToken`, `AbstractYesNoToken`, `AbstractStringStoringToken`, which do so) and
  stores in no other way takes ONE value;
- a class that stores with `addToList`/`addToListFor`, a `MapKey`, a `FactKey`/`FactSetKey`, `addToMap` or
  `putToMap` takes MANY;
- a class with both, or with neither (it hands the value on), is not single.
A later `.MOD` value of a single-value token replaces the earlier one (PCGen: the `put` overwrites).

Writes `scripts/single_value_tokens.tsv`: `tag<TAB>token<TAB>java class`, tag `*` for a global token (top folder).
Run: `python3 scripts/derive_single_value_tokens.py` (reads `$PCGEN_REPO_DIR`). Check: `--check` exits 1 when the
committed file differs from a fresh derivation.
"""
from __future__ import annotations

import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "single_value_tokens.tsv")
FOLDER_TAG = {
    "": "*", "ability": "ABILITY", "deity": "DEITY", "domain": "DOMAIN", "equipment": "EQUIPMENT",
    "equipmentmodifier": "EQUIPMOD", "pcclass": "CLASS", "race": "RACE", "skill": "SKILL", "spell": "SPELL",
    "template": "TEMPLATE", "weaponprof": "WEAPONPROF", "companionmod": "COMPANIONMOD",
}
ONE_BASES = ("AbstractIntToken", "AbstractStringToken", "AbstractYesNoToken", "AbstractStringStoringToken")
PUT_ONE = re.compile(r"\bput\s*\([^;]*?\b(ObjectKey|StringKey|IntegerKey|FormulaKey)\.")
MANY = re.compile(r"\b(addToList|addToListFor|addToMap|putToMap)\s*\(|\b(MapKey|FactKey|FactSetKey|ListKey)\.")
NAME = re.compile(r"getTokenName\s*\(\s*\)\s*\{\s*return\s+\"([A-Z0-9_]+)\"\s*;")
EXTENDS = re.compile(r"\bclass\s+\w+\s+extends\s+(\w+)")

HEADER = ("# Single-value PCGen tokens, derived from the PCGen Java source at the pin by\n"
          "# `python3 scripts/derive_single_value_tokens.py` (rule in its docstring; tag * = every kind).\n"
          "# Do not edit by hand.\n")


def derive(repo: str) -> list[tuple[str, str, str]]:
    root = os.path.join(repo, "code", "src", "java", "plugin", "lsttokens")
    out = []
    for folder, tag in sorted(FOLDER_TAG.items()):
        d = os.path.join(root, folder)
        if not os.path.isdir(d):
            continue
        for fn in sorted(os.listdir(d)):
            if not fn.endswith(".java"):
                continue
            src = open(os.path.join(d, fn), encoding="utf-8", errors="replace").read()
            m = NAME.search(src)
            if not m:
                continue
            ext = EXTENDS.search(src)
            one = bool(PUT_ONE.search(src)) or (ext is not None and ext.group(1) in ONE_BASES)
            many = bool(MANY.search(src))
            if one and not many:
                out.append((tag, m.group(1), fn[:-5]))
    return sorted(set(out))


def render(rows) -> str:
    return HEADER + "".join(f"{t}\t{k}\t{c}\n" for t, k, c in rows)


def main(argv) -> int:
    repo = os.environ.get("PCGEN_REPO_DIR")
    if not repo:
        print("PCGEN_REPO_DIR is not set", file=sys.stderr)
        return 2
    text = render(derive(repo))
    if "--check" in argv:
        cur = open(OUT, encoding="utf-8").read() if os.path.exists(OUT) else ""
        print("ok" if cur == text else "differs")
        return 0 if cur == text else 1
    open(OUT, "w", encoding="utf-8").write(text)
    print(f"wrote {OUT}: {text.count(chr(10)) - HEADER.count(chr(10))} tokens")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
