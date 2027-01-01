#!/usr/bin/env python3
"""Tests for `scripts/repeatable_mark_census.py`: a record PCGen marks `MULT:YES` whose converted record is not
`repeatable` fails the census and is named; a `.MOD` row's `MULT` overrides its base row; a `MULT:YES` row no
converted record carries is counted as not converted."""

import json
import os
import sys
import tempfile
import unittest

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts"))
import repeatable_mark_census as CENSUS  # noqa: E402

LST = "\n".join([
    "Focus\tKEY:Focus\tCATEGORY:Special Ability\tSTACK:YES\tMULT:YES",
    "Once\tKEY:Once\tCATEGORY:Special Ability",
    "Made Single.MOD\tMULT:NO",
    "Made Single\tKEY:Made Single\tMULT:YES",
    "Unconverted\tKEY:Unconverted\tMULT:YES",
    "# Commented\tMULT:YES",
])


def record(rule_id, repeatable, rows):
    return {"id": rule_id, "repeatable": repeatable, "provenance": {"closure_rows": [f"book/abilities.lst:{n}" for n in rows]}}


class RepeatableMarkCensusTest(unittest.TestCase):
    def run_census(self, rules):
        with tempfile.TemporaryDirectory() as tmp:
            corpus, data = os.path.join(tmp, "corpus"), os.path.join(tmp, "data")
            os.makedirs(os.path.join(corpus, "book"))
            os.makedirs(os.path.join(data, "book", "class_feature"))
            with open(os.path.join(corpus, "book", "abilities.lst"), "w", encoding="utf-8") as handle:
                handle.write(LST)
            with open(os.path.join(data, "book", "class_feature", "all.json"), "w", encoding="utf-8") as handle:
                json.dump(rules, handle)
            out = os.path.join(tmp, "out.json")
            code = CENSUS.main(["--data", data, "--corpus-root", corpus, "--out", out])
            with open(out, encoding="utf-8") as handle:
                return code, json.load(handle)

    def test_a_mult_yes_record_not_marked_repeatable_fails_and_is_named(self):
        code, result = self.run_census([record("book:class_feature:focus", False, [1]), record("book:class_feature:once", False, [2])])
        self.assertEqual(code, 1)
        self.assertEqual(result["mismatches"], ["book:class_feature:focus"])
        self.assertEqual(result["records_pcgen_marks_mult_yes"], 1)

    def test_every_mult_yes_record_marked_repeatable_passes(self):
        code, result = self.run_census([record("book:class_feature:focus", True, [1]), record("book:class_feature:once", False, [2])])
        self.assertEqual(code, 0)
        self.assertEqual((result["of_them_repeatable"], result["mult_yes_and_not_repeatable"]), (1, 0))

    def test_a_mod_rows_mult_overrides_its_base_row_in_closure_order(self):
        code, result = self.run_census([record("book:class_feature:made_single", False, [4, 3])])
        self.assertEqual((code, result["records_pcgen_marks_mult_yes"]), (0, 0))

    def test_a_mult_yes_row_no_record_carries_is_counted_not_converted_and_a_comment_is_not(self):
        _, result = self.run_census([record("book:class_feature:focus", True, [1])])
        self.assertEqual(result["not_converted"], ["book/abilities.lst:4", "book/abilities.lst:5"])


if __name__ == "__main__":
    unittest.main()
