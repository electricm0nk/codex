"""Checks the pack formula grammar written in docs/packs/formulas.md.

A small recogniser of that grammar lives here; it is the grammar's test, not the engine (the engine's parser
computes; this one only says yes or no). It checks: every example the doc lists as accepted parses, every example
it lists as rejected does not, the schema's formula pattern lets every accepted example through, every formula in
the example pieces parses, and (when CODEX_PACK_A_DIR names the Pack A checkout) every formula of Pack A's
derived values parses. Failure messages name a record by its index only: no pack content in a log.
"""
import json, os, re, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "docs" / "packs" / "formulas.md"
SCHEMA_DIR = ROOT / "docs" / "packs" / "schema"

FUNCTIONS = {"ceil": (1, 1), "floor": (1, 1), "round": (1, 1), "min": (2, None), "max": (2, None)}
COMPARE = {"<", "<=", ">", ">=", "==", "!="}
TOKEN = re.compile(r"\s*(?:(?P<dice>\d*d\d+)(?![A-Za-z0-9_])|(?P<num>\d+(?:\.\d+)?)|(?P<name>[A-Za-z_][A-Za-z0-9_]*)"
                   r"|(?P<op><=|>=|==|!=|[-+*/(),.<>]))")


class Bad(Exception):
    pass


def tokens(text):
    out, pos = [], 0
    text = text.rstrip()
    while pos < len(text):
        m = TOKEN.match(text, pos)
        if not m or m.end() == pos:
            raise Bad(f"no token at {pos}")
        kind = m.lastgroup
        out.append((kind, m.group(kind)))
        pos = m.end()
    return out


class Recogniser:
    """formula = sum | sum compare sum. A die may only be a top-level summand (it is printed, never rolled)."""

    def __init__(self, text):
        self.t, self.i = tokens(text), 0
        if not self.t:
            raise Bad("empty")

    def peek(self):
        return self.t[self.i] if self.i < len(self.t) else (None, None)

    def take(self, want=None):
        tok = self.peek()
        if tok[0] is None or (want is not None and tok[1] != want):
            raise Bad(f"wanted {want!r} at token {self.i}")
        self.i += 1
        return tok

    def formula(self):
        self.sum(top=True)
        if self.peek()[1] in COMPARE:
            self.take()
            self.sum(top=True)
        if self.i != len(self.t):
            raise Bad(f"left over at token {self.i}")

    def sum(self, top=False):
        self.summand(top)
        while self.peek()[1] in ("+", "-"):
            self.take()
            self.summand(top)

    def summand(self, top):
        if self.peek()[0] == "dice":
            if not top:
                raise Bad("a die inside a function, a bracket or a product")
            self.take()
            if self.peek()[1] in ("*", "/"):
                raise Bad("a die in a product")
            return
        self.product()

    def product(self):
        self.unary()
        while self.peek()[1] in ("*", "/"):
            self.take()
            self.unary()

    def unary(self):
        if self.peek()[1] == "-":
            self.take()
        self.atom()

    def atom(self):
        kind, val = self.peek()
        if kind == "num":
            self.take()
        elif val == "(":
            self.take()
            self.sum()
            self.take(")")
        elif kind == "name" and val in FUNCTIONS:
            self.take()
            self.take("(")
            n = 1
            self.sum()
            while self.peek()[1] == ",":
                self.take()
                self.sum()
                n += 1
            self.take(")")
            lo, hi = FUNCTIONS[val]
            if n < lo or (hi is not None and n > hi):
                raise Bad(f"{val} takes {lo}..{hi or 'many'} arguments")
        elif kind == "name":
            self.take()
            while self.peek()[1] == ".":
                self.take()
                if self.peek()[0] != "name":
                    raise Bad("a field name after '.'")
                self.take()
        else:
            raise Bad(f"unexpected token {self.i}")


def parses(text):
    try:
        Recogniser(text).formula()
        return True
    except Bad:
        return False


def doc_examples(heading):
    """Formulas in the first column of the table under `## <heading>` in formulas.md."""
    lines = DOC.read_text().splitlines()
    start = lines.index(f"## {heading}")
    rows = []
    for line in lines[start + 1:]:
        if line.startswith("## "):
            break
        m = re.match(r"^\| `([^`]+)` \|", line)
        if m:
            rows.append(m.group(1))
    return rows


def formula_pattern():
    record = json.loads((SCHEMA_DIR / "record.schema.json").read_text())
    return re.compile(record["$defs"]["formula"]["pattern"])


def formulas_in(instance):
    """Every formula string in a record: derived values, by-choice maps, track max, effect fields."""
    found = []
    for key in ("formula", "max"):
        if isinstance(instance.get(key), str):
            found.append(instance[key])
    found += list((instance.get("by_choice") or {}).get("formulas", {}).values())
    for eff in instance.get("effects") or ():
        found += [eff[k] for k in ("value", "when", "cap", "minimum") if isinstance(eff.get(k), str)]
    return found


class PackFormulaGrammar(unittest.TestCase):
    def test_the_grammar_doc_lists_accepted_and_rejected_examples(self):
        self.assertTrue(DOC.is_file(), "docs/packs/formulas.md is missing")
        self.assertGreaterEqual(len(doc_examples("Accepted examples")), 10)
        self.assertGreaterEqual(len(doc_examples("Rejected examples")), 5)

    def test_every_accepted_example_parses_and_passes_the_schema_pattern(self):
        pattern = formula_pattern()
        for text in doc_examples("Accepted examples"):
            with self.subTest(formula=text):
                self.assertTrue(parses(text), "the grammar rejects it")
                self.assertTrue(pattern.search(text), "the schema pattern rejects it")

    def test_every_rejected_example_fails_to_parse(self):
        for text in doc_examples("Rejected examples"):
            with self.subTest(formula=text):
                self.assertFalse(parses(text))

    def test_every_formula_in_the_schema_example_pieces_parses(self):
        n = 0
        for p in sorted((SCHEMA_DIR / "examples" / "valid").glob("*.json")):
            for text in formulas_in(json.loads(p.read_text())["instance"]):
                n += 1
                with self.subTest(example=p.name, formula=text):
                    self.assertTrue(parses(text))
        self.assertGreater(n, 0, "no formula in the valid example pieces")

    @unittest.skipUnless(os.environ.get("CODEX_PACK_A_DIR"), "CODEX_PACK_A_DIR is not set (Pack A runs local only)")
    def test_every_pack_a_derived_value_formula_parses(self):
        records = json.loads((Path(os.environ["CODEX_PACK_A_DIR"]) / "src" / "derived_value.json").read_text())
        pattern = formula_pattern()
        carried = [(i, r["formula"]) for i, r in enumerate(records) if r.get("formula") is not None]
        self.assertTrue(carried, "no Pack A derived value carries a formula")
        rejected = [i for i, f in carried if not (parses(f) and pattern.search(f))]
        print(f"pack-a derived_value: {len(carried)} with a formula of {len(records)}; "
              f"{len(carried) - len(rejected)} accepted")
        self.assertEqual(rejected, [], "record indexes whose formula the grammar rejects")


if __name__ == "__main__":
    unittest.main()
