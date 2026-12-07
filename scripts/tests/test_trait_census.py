#!/usr/bin/env python3
"""Tests for `scripts/oracle_harness/trait_census.py` on a small PCGen-shaped fixture tree."""

import io
import json
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts", "oracle_harness"))
import trait_census as TC  # noqa: E402


def _write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(text)


def _pcg(*names):
    return "PCGVERSION:2.0\n" + "".join(
        f"ABILITY:Traits|TYPE:NORMAL|CATEGORY:Special Ability|KEY:{n}|TYPE:Trait.BasicTrait\n" for n in names
    )


def _fixture(tmp, planted=("Held Trait", "Gap Trait")):
    _write(os.path.join(tmp, "fx", "a", "one.pcg"), _pcg("held-trait"))
    _write(os.path.join(tmp, "fx", "a", "racial.pcg"), "ABILITY:Human Racial Trait|CATEGORY:Special Ability|KEY:Skilled\n")
    _write(os.path.join(tmp, "samples", "deep", "two.pcg"), _pcg(*planted))
    _write(os.path.join(tmp, "data", "sheet_rules", "bk", "trait", "t.json"), json.dumps([{"label": "Held Trait"}]))
    _write(os.path.join(tmp, "data", "corpus", "bk", "trait_generic", "r.json"),
           json.dumps({"data": {"name": "Codex-Named Unit (x)"}}))
    lst = os.path.join(tmp, "pcgen", "pathfinder", "paizo", "roleplaying_game", "bk", "t.lst")
    _write(lst, "Gap Trait\tCATEGORY:Special Ability\tTYPE:Trait.BasicTrait\n")
    _write(os.path.join(tmp, "pcgen", "pathfinder", "paizo", "adventure_path", "ap", "g", "t.lst"),
           "Far Trait\tCATEGORY:Special Ability\tTYPE:Trait.CampaignTrait\n")
    _write(os.path.join(tmp, "census.tsv"),
           "publisher\tline\tfolder\tmapped\npaizo\troleplaying_game\tbk\tbk\npaizo\tadventure_path\tap\tnone\n")


def _secret(*planted):
    """The hash key of a fixture: its distinct names (the committed file names `held-trait`)."""
    return TC.secret_of(("held-trait", *(planted or ("Held Trait", "Gap Trait"))))


def _run(tmp, *extra):
    argv = ["--samples", os.path.join(tmp, "samples"), "--fixtures", os.path.join(tmp, "fx"),
            "--data-root", os.path.join(tmp, "data"), "--pcgen-root", os.path.join(tmp, "pcgen"),
            "--book-census", os.path.join(tmp, "census.tsv"), "--tsv", os.path.join(tmp, "out.tsv"), *extra]
    out, err = io.StringIO(), io.StringIO()
    with redirect_stdout(out), redirect_stderr(err):
        code = TC.main(argv)
    return code, out.getvalue(), err.getvalue()


class TraitCensus(unittest.TestCase):
    def test_a_planted_trait_our_data_lacks_is_counted_missing_and_a_held_one_is_not(self):
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp)
            code, out, _ = _run(tmp, "--output")
            self.assertEqual(code, 0)
            rows = open(os.path.join(tmp, "out.tsv")).read().splitlines()
            self.assertEqual(rows[0].split("\t"), TC.HEADER)
            self.assertEqual(len(rows), 2)
            self.assertEqual(rows[1].split("\t"), [TC.name_hash("Gap Trait", _secret()), "", "roleplaying_game/bk", "yes", "1", "record needed"])
            code, out, _ = _run(tmp, "--check")
            self.assertEqual(code, 0)
            self.assertIn("traits named: 2 (distinct), held: 1, missing: 1, files read: 3 of 3", out)
            self.assertNotIn("Gap Trait", out)

    def test_a_missing_trait_from_a_book_we_do_not_hold_needs_a_ruling_and_racial_lines_are_not_counted(self):
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp, planted=("Far Trait", "Nowhere Trait"))
            _run(tmp, "--output")
            rows = [r.split("\t") for r in open(os.path.join(tmp, "out.tsv")).read().splitlines()[1:]]
            by_hash = {r[0]: r for r in rows}
            self.assertEqual(by_hash[TC.name_hash("Far Trait", _secret("Far Trait", "Nowhere Trait"))][2:], ["adventure_path/ap", "no", "1", "ruling needed"])
            self.assertEqual(by_hash[TC.name_hash("Nowhere Trait", _secret("Far Trait", "Nowhere Trait"))][2:], ["unknown", "no", "1", "ruling needed"])
            self.assertNotIn(TC.name_hash("Skilled", _secret("Far Trait", "Nowhere Trait")), by_hash)

    def test_check_fails_when_the_tsv_is_stale_and_refuses_without_a_sample_dir(self):
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp)
            _run(tmp, "--output")
            _write(os.path.join(tmp, "samples", "deep", "three.pcg"), _pcg("Another Gap"))
            code, _, err = _run(tmp, "--check")
            self.assertEqual(code, 1)
            self.assertIn("differs from a fresh run", err)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(TC.main(["--samples", "", "--pcgen-root", tmp, "--tsv", "t", "--book-census", "c", "--check"]), 3)
            self.assertIn("skipped: CODEX_SAMPLE_DIR is not set", out.getvalue())

    def test_a_trait_matches_held_one_across_case_and_punctuation_and_counts_it_folded_only(self):
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp)
            _, out, _ = _run(tmp, "--check")
            self.assertIn("held by folded match only: 1", out)  # held-trait vs Held Trait
            self.assertIn("redacted name (never matched): 1", out)

    def test_a_pick_key_is_cut_to_the_name_after_its_last_separator(self):
        self.assertEqual(TC.trait_name("ABILITY:Traits|CATEGORY:Special Ability|KEY:Trait ~ Some Name|DESC:x"), ("Some Name", "key"))
        self.assertEqual(TC.trait_name("ABILITY:Traits|Plain Name|"), ("Plain Name", "positional"))
        self.assertEqual(TC.trait_name("ABILITY:Human Racial Trait|KEY:Skilled"), (None, None))

    def test_a_pick_key_with_the_category_on_either_side_names_the_same_trait(self):
        for key in ("Trait ~ Some Name", "Some Name ~ Trait", "Some Name"):
            self.assertEqual(TC.trait_name(f"ABILITY:Traits|CATEGORY:Special Ability|KEY:{key}|DESC:x"), ("Some Name", "key"))
        self.assertEqual(TC.trait_name("ABILITY:Traits|KEY:No Traits ~ Trait|DESC:x"), (None, "placeholder"))

    def test_traits_keyed_name_then_category_are_counted_apart_and_the_placeholder_not_at_all(self):
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp, planted=("Alpha Gap ~ Trait", "Beta Gap ~ Trait", "No Traits ~ Trait"))
            code, out, _ = _run(tmp, "--output")
            self.assertEqual(code, 0)
            self.assertIn("missing: 2", out)
            self.assertIn("'placeholder': 1", out)
            code, out, _ = _run(tmp, "--check")
            self.assertEqual(code, 0)
            self.assertIn("traits named: 3 (distinct), held: 1, missing: 2, files read: 3 of 3", out)

    def test_the_book_is_read_through_the_key_column_and_a_display_name_beats_a_key_that_only_shares_the_name(self):
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp, planted=("Keyed Thing ~ Trait",))
            _write(os.path.join(tmp, "pcgen", "pathfinder", "paizo", "roleplaying_game", "bk", "k.lst"),
                   "Shown Name\tKEY:Trait ~ Keyed Thing\tTYPE:Trait.BasicTrait\n")
            _run(tmp, "--output")
            rows = [r.split("\t") for r in open(os.path.join(tmp, "out.tsv")).read().splitlines()[1:]]
            self.assertEqual(rows[0][2:4], ["roleplaying_game/bk", "yes"])
            # the other pick order is not the .pcg's KEY: a row whose display name is the name wins
            _write(os.path.join(tmp, "pcgen", "pathfinder", "paizo", "adventure_path", "ap", "g", "own.lst"),
                   "Keyed Thing\tTYPE:Trait.CampaignTrait\n")
            _run(tmp, "--output")
            rows = [r.split("\t") for r in open(os.path.join(tmp, "out.tsv")).read().splitlines()[1:]]
            self.assertEqual(rows[0][2:4], ["adventure_path/ap", "no"])

    def test_an_exact_key_in_a_held_book_beats_a_display_name_in_a_book_we_lack(self):
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp, planted=("Keyed Thing ~ Trait",))
            _write(os.path.join(tmp, "pcgen", "pathfinder", "paizo", "roleplaying_game", "bk", "k.lst"),
                   "Shown Name\tKEY:Keyed Thing ~ Trait\tTYPE:Trait.BasicTrait\n")
            _write(os.path.join(tmp, "pcgen", "pathfinder", "paizo", "adventure_path", "ap", "g", "own.lst"),
                   "Keyed Thing\tKEY:Keyed Thing ~ Trait\tTYPE:Trait.CampaignTrait\n")
            _run(tmp, "--output")
            rows = [r.split("\t") for r in open(os.path.join(tmp, "out.tsv")).read().splitlines()[1:]]
            self.assertEqual(rows[0][2:6], ["roleplaying_game/bk", "yes", "1", "record needed"])

    def test_a_trait_whose_name_sits_in_a_held_record_key_is_held_whatever_the_pick_order(self):
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp, planted=("Other Gap ~ Trait",))
            _write(os.path.join(tmp, "data", "corpus", "bk", "trait_generic", "k.json"),
                   json.dumps({"data": {"name": "Shown Name", "key": "Trait ~ Other Gap"}}))
            code, out, _ = _run(tmp, "--check")
            self.assertIn("traits named: 2 (distinct), held: 2, missing: 0, files read: 3 of 3", out)
            self.assertIn("held by the name inside a record KEY only: 1", out)

    def test_the_hash_depends_on_the_set_of_names_not_on_the_sample_files(self):
        self.assertNotEqual(TC.name_hash("Gap Trait", "a"), TC.name_hash("Gap Trait", "b"))
        self.assertNotEqual(TC.secret_of(["Gap Trait"]), TC.secret_of(["Gap Trait", "Other"]))
        self.assertEqual(TC.secret_of(["Gap-Trait", "other"]), TC.secret_of(["Other", "gap trait"]))
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp)
            _run(tmp, "--output")
            _write(os.path.join(tmp, "samples", "deep", "bare.pcg"), "PCGVERSION:2.0\n")  # names no trait
            code, _, _ = _run(tmp, "--check")
            self.assertEqual(code, 0)

    def test_a_listed_file_that_cannot_be_read_fails_the_read_count_and_not_with_a_traceback(self):
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp)
            files = [os.path.join(tmp, "samples", "deep", "two.pcg"), os.path.join(tmp, "samples", "deep", "gone.pcg")]
            _, stats = TC.census(files, os.path.join(tmp, "data"), os.path.join(tmp, "pcgen"), os.path.join(tmp, "census.tsv"))
            self.assertEqual(stats["read"], 1)
            self.assertEqual(stats["second"], stats["distinct"])

    def test_check_fails_when_the_second_count_differs_and_when_the_operator_file_is_missing(self):
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp)
            _run(tmp, "--output")
            code, _, err = _run(tmp, "--check", "--operator", os.path.join(tmp, "absent.pcg"))
            self.assertEqual(code, 2)
            self.assertIn("does not exist", err)
            real = TC.second_count
            TC.second_count = lambda files: 99
            try:
                code, _, err = _run(tmp, "--check")
            finally:
                TC.second_count = real
            self.assertEqual(code, 1)
            self.assertIn("second count 99 differs", err)

    def test_the_tsv_and_book_census_paths_are_required_and_no_operator_file_is_reported_as_not_given(self):
        with tempfile.TemporaryDirectory() as tmp:
            _fixture(tmp)
            err = io.StringIO()
            with redirect_stderr(err), self.assertRaises(SystemExit) as ctx:
                TC.main(["--samples", os.path.join(tmp, "samples"), "--pcgen-root", os.path.join(tmp, "pcgen"), "--check"])
            self.assertEqual(ctx.exception.code, 2)
            self.assertIn("--tsv", err.getvalue())
            self.assertFalse(hasattr(TC, "package_dir"))
            _run(tmp, "--output")
            code, out, _ = _run(tmp, "--check")
            self.assertEqual(code, 0)
            self.assertIn("operator file not given", out)
            self.assertIn("files read: 3 of 3", out)


if __name__ == "__main__":
    unittest.main()
