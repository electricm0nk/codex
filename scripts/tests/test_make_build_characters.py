#!/usr/bin/env python3
"""Tests for `scripts/oracle_harness/make_build_characters.py`, which makes our own test characters in PCGen.

The committed set: one folder per `builds.tsv` row holding its `.pcg`, PCGen's value export (`.values.txt`, the file the parity gates read) and PCGen's
PDF sheet; each `.pcg` carries its row's classes, levels, race and one hit-point roll per level; each export names the same classes and levels.
With the pinned PCGen data present (`PCGEN_CORPUS_ROOT`), every committed `.pcg` is what the script writes now.
The load check: PCGen's warning block and an unapplied selection are faults; the data-set lines PCGen logs for
its own sample characters are not.
"""

import os
import re
import sys
import tempfile
import unittest

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts", "oracle_harness"))
import check_builds  # noqa: E402
import make_build_characters as M  # noqa: E402

FIXTURES = os.path.join(REPO_ROOT, "tests", "fixtures", "pcg_characters")


def _rows():
    """the drawn set (builds.tsv) and the named characters taken from a printing (named-builds.tsv)"""
    return check_builds.read_builds(os.path.join(FIXTURES, "builds.tsv"))[1] + M.read_named(M.NAMED_TSV)


class CommittedCharacters(unittest.TestCase):
    def test_every_build_has_a_pcg_an_export_and_a_pdf(self):
        rows = _rows()
        pcgs = sorted(d for d in os.listdir(FIXTURES)
                      if os.path.isfile(os.path.join(FIXTURES, d, f"{d}.pcg")))
        self.assertEqual(pcgs, sorted(r["slug"] for r in rows))
        for r in rows:
            d = os.path.join(FIXTURES, r["slug"])
            with open(os.path.join(d, f"{r['slug']}.pdf"), "rb") as f:
                self.assertEqual(f.read(5), b"%PDF-", r["slug"])
            with open(os.path.join(d, f"{r['slug']}.values.txt")) as f:
                self.assertRegex(f.read(), r"(?m)^pcg\.classes=[1-9]", r["slug"])

    def test_each_pcg_and_export_hold_the_rows_classes_levels_and_race(self):
        for r in _rows():
            d = os.path.join(FIXTURES, r["slug"])
            with open(os.path.join(d, f"{r['slug']}.pcg")) as f:
                pcg = f.read()
            with open(os.path.join(d, f"{r['slug']}.values.txt")) as f:
                export = f.read()
            levels = [int(x) for x in re.findall(r"(?m)^CLASS:[^|]+\|LEVEL:(\d+)", pcg)]
            wanted = [lv for _, lv in check_builds.parse_classes(r["classes"])]
            self.assertEqual(levels, wanted, r["slug"])
            self.assertRegex(pcg, r"(?m)^RACE:", r["slug"])
            # one hit-point roll per character level
            self.assertEqual(len(re.findall(r"(?m)^CLASSABILITIESLEVEL:[^|]+\|HITPOINTS:\d+$", pcg)), int(r["level"]))
            exported = [int(x) for x in re.findall(r"(?m)^pcg\.class\.[^=]+=(\d+)$", export)]
            self.assertEqual(sorted(exported), sorted(wanted), r["slug"])
            self.assertEqual(sum(exported), int(r["level"]), r["slug"])

    @unittest.skipUnless(os.path.isdir(os.path.join(os.environ.get("PCGEN_CORPUS_ROOT", "/nonexistent"), "pathfinder")),
                         "PCGEN_CORPUS_ROOT unset: eval \"$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)\"")
    def test_the_committed_pcgs_are_what_the_script_writes(self):
        with tempfile.TemporaryDirectory() as out:
            self.assertEqual(M.main(["write", "--out", out]), 0)
            for r in _rows():
                with open(os.path.join(out, r["slug"], f"{r['slug']}.pcg")) as a, \
                        open(os.path.join(FIXTURES, r["slug"], f"{r['slug']}.pcg")) as b:
                    self.assertEqual(a.read(), b.read(), r["slug"])


class NamedCharacters(unittest.TestCase):
    """A named character keeps its printing's ability scores and alignment, and every choice of its row has a line
    in the folder's `conversion-notes.md`; a thing Pathfinder lacks is in the row's `custom` column, not the .pcg."""

    def test_a_named_row_writes_its_scores_and_alignment(self):
        row = dict(M.read_named(M.NAMED_TSV)[0])
        with open(os.path.join(FIXTURES, row["slug"], f"{row['slug']}.pcg")) as f:
            pcg = f.read()
        for pair in row["scores"].split(";"):
            stat, score = pair.split("=")
            self.assertRegex(pcg, rf"(?m)^STAT:{stat}\|SCORE:{score}$", row["slug"])
        self.assertRegex(pcg, rf"(?m)^ALIGN:{row['align']}$", row["slug"])
        for custom in [c for c in row["custom"].split(";") if c]:
            self.assertNotIn(custom, pcg, f"{row['slug']}: {custom} is the Custom tab's, not PCGen's")

    def test_every_choice_of_a_named_row_has_a_conversion_note(self):
        for row in M.read_named(M.NAMED_TSV):
            with open(os.path.join(FIXTURES, row["slug"], "conversion-notes.md")) as f:
                notes = [ln for ln in f.read().splitlines() if ln.startswith("- ")]
            choices = M.named_choices(row)
            self.assertGreater(len(choices), 0)
            for choice in choices:
                hits = [ln for ln in notes if ln.startswith(f"- {choice}:")]
                self.assertEqual(len(hits), 1, f"{row['slug']}: one note line for {choice!r}")


_PCGEN = os.path.join(os.environ.get("PCGEN_CORPUS_ROOT", "/nonexistent"), "pathfinder")


@unittest.skipUnless(os.path.isdir(_PCGEN), "PCGEN_CORPUS_ROOT unset: eval \"$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)\"")
class SelectionsPcgenRequires(unittest.TestCase):
    """PCGen drops a feat or a race trait the .pcg does not select the way PCGen writes it: a multiple feat carries
    `APPLIEDTO:` (empty when PCGen asks for no choice), and a planetouched race holds its default subrace."""

    @classmethod
    def setUpClass(cls):
        cls.resolver = M.Resolver(M.Index(os.environ["PCGEN_CORPUS_ROOT"]), M.read_names())

    def test_a_multiple_feat_with_no_choice_is_written_with_an_empty_applied_to(self):
        for feat in ("Extra Rage Power", "Psionic Talent", "Extra Hex"):
            self.assertTrue(self.resolver.feat(feat).endswith("|APPLIEDTO:"), feat)

    def test_a_chosen_target_is_written(self):
        self.assertTrue(self.resolver.feat("Weapon Focus (Greataxe)").endswith("|APPLIEDTO:Greataxe"))

    def test_a_chooser_feat_with_no_named_choice_gets_the_listed_default(self):
        self.assertTrue(self.resolver.feat("Slashing Grace").endswith("|APPLIEDTO:Longsword"))

    def test_a_feat_that_is_not_multiple_has_no_applied_to(self):
        self.assertNotIn("APPLIEDTO", self.resolver.feat("Toughness"))

    def test_a_chooser_feat_with_no_choice_and_no_default_fails_loudly(self):
        r = M.Resolver(self.resolver.ix, {})
        with self.assertRaises(M.Missing):
            r.feat("Slashing Grace")

    def test_a_planetouched_race_holds_its_default_subrace(self):
        rows = {r["slug"]: r for r in _rows()}
        for slug, subrace in (("alchemist", "Tiefling ~ Default"), ("oracle", "Aasimar ~ Default")):
            pcg, _ = M.build_pcg(rows[slug], self.resolver)
            self.assertIn(f"ABILITY:Special Ability|TYPE:NORMAL|CATEGORY:Special Ability|KEY:{subrace}", pcg.splitlines())

    def test_a_race_with_no_subrace_choice_gets_no_subrace_line(self):
        for r in _rows():
            pcg, _ = M.build_pcg(r, self.resolver)
            self.assertEqual("CATEGORY:Special Ability" in pcg, r["race"] in ("Tiefling", "Aasimar"), r["slug"])

    def test_a_small_wielders_one_handed_weapon_beside_a_shield_is_sized_small(self):
        rows = {r["slug"]: r for r in _rows()}
        pcg, _ = M.build_pcg(rows["druid"], self.resolver)
        self.assertRegex(pcg, r"DATA:NAME=\+3 scimitar\$SIZE=S\$EQMOD=")
        pcg, _ = M.build_pcg(rows["cleric"], self.resolver)  # a dwarf is Medium
        self.assertNotIn("$SIZE=", pcg)


class LoadCheck(unittest.TestCase):
    CLEAN = (
        "2026-12-04T00:17:34 LSTERROR main LstUtils:145 Illegal FACT subtoken 'IsOrc' 'True'\n"
        "2026-12-04T00:17:49 SEVERE main AbilitySelectionApplication:62 Unable to apply Selection: '' to Ability"
        "  (*LANGBONUS) because the given selection does not exist in the loaded data\n"
        "2026-12-04T00:17:49 SEVERE main GameMode:1745 Attempt to fetch AbilityCategory: Class Archetype... but it"
        " does not exist\n"
        "2026-12-04T00:18:00 INFO main CharacterManager:193 Loaded character x - /p/x.pcg\n"
    )

    def test_the_data_set_lines_of_a_clean_load_are_not_faults(self):
        self.assertEqual(M.load_notices(self.CLEAN, "x.pcg"), [])

    def test_a_warning_block_is_a_fault(self):
        log = ("2026-12-04 WARNING main CharacterManager:251 The following warnings were encountered while loading"
               " x.pcg\n2026-12-04 WARNING main CharacterManager:258 * Equipment not found: Pouch, Belt\n"
               "2026-12-04 INFO main CharacterManager:193 Loaded character x\n")
        self.assertEqual(len(M.load_notices(log, "x.pcg")), 2)
        self.assertEqual(M.load_notices(log, "y.pcg"), [])

    def test_an_unapplied_selection_is_a_fault(self):
        log = self.CLEAN + ("2026-12-04 SEVERE main AbilitySelectionApplication:62 Unable to apply Selection:"
                            " 'Bastard sword' to Ability Weapon Focus\n")
        self.assertEqual(len(M.load_notices(log, "x.pcg")), 1)

    def test_an_unknown_equipment_modifier_is_a_fault(self):
        log = self.CLEAN + "2026-12-04 SEVERE main Equipment:2230 Could not find EquipmentModifier: Keeen\n"
        self.assertEqual(len(M.load_notices(log, "x.pcg")), 1)


if __name__ == "__main__":
    unittest.main()
