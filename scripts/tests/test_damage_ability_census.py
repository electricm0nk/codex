#!/usr/bin/env python3
"""Tests for `scripts/damage_ability_census.py` on a small data tree."""

import io
import json
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts"))
import damage_ability_census as DAC  # noqa: E402


def _record(root: Path, rel: str, data: dict) -> None:
    path = root / "corpus" / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps({"data": data}))


def _tree(tmp: str) -> Path:
    root = Path(tmp) / "data"
    # A feat whose token puts Dexterity on a weapon's damage: a census row.
    _record(root, "book/feat_generic/fencing_grace.json", {
        "key": "Fencing Grace", "name": "Fencing Grace",
        "raw_tokens": [{"key": "BONUS", "value": "WEAPONPROF=Rapier|DAMAGE|(max(STR,DEX)-STR)"}],
    })
    # A feat whose rule is prose only: a census row.
    _record(root, "book/feat/dervish_dance.json", {
        "key": "Dervish Dance", "name": "Dervish Dance",
        "description": "you can use your Dexterity modifier instead of your Strength modifier on melee attack and damage rolls.",
    })
    # A flat damage bonus names no ability: not a row.
    _record(root, "book/feat/weapon_specialization.json", {
        "key": "Weapon Specialization", "name": "Weapon Specialization",
        "raw_tokens": [{"key": "BONUS", "value": "WEAPONPROF=%LIST|DAMAGE|2"}],
    })
    # A monster's natural attack: not a kind the census reads.
    _record(root, "book/monster/wolf.json", {
        "key": "Wolf", "name": "Wolf",
        "raw_tokens": [{"key": "BONUS", "value": "WEAPONPROF=Bite|DAMAGE|STR/2"}],
    })
    return root


def _run(argv):
    out, err = io.StringIO(), io.StringIO()
    with redirect_stdout(out), redirect_stderr(err):
        code = DAC.main(argv)
    return code, out.getvalue(), err.getvalue()


class DamageAbilityCensusTest(unittest.TestCase):
    def test_lists_token_and_prose_rules_and_skips_flat_bonuses_and_monsters(self):
        with tempfile.TemporaryDirectory() as tmp:
            names = [row["name"] for row in DAC.census(_tree(tmp))]
        self.assertIn("Fencing Grace", names)
        self.assertIn("Dervish Dance", names)
        self.assertNotIn("Weapon Specialization", names)
        self.assertNotIn("Wolf", names)
        self.assertIn("Two-handed: 1.5 times Strength", names, "the core rules are rows too")

    def test_check_passes_when_every_rule_has_a_disposition(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, out, _ = _run(["--root", str(_tree(tmp)), "--check"])
        self.assertEqual(code, 0)
        self.assertIn("Fencing Grace\tfeat_generic\ttoken\tapplied: damage_total::DAMAGE_ABILITY_RULES", out)

    def test_class_feature_damage_rules_name_the_engine_rule_that_applies_them(self):
        for name in ["Gun Training Choice", "Pistol Training", "Musket Training", "Crossbow Training Selection",
                     "Weapon Choice", "Finesse Training"]:
            self.assertTrue(DAC.DISPOSITION[name].startswith(DAC.APPLIED_DAMAGE), name)

    def test_attack_ability_rules_name_the_engine_rule_that_applies_them(self):
        for name in ["Swashbuckler Finesse", "Champion's Finesse", "Inspired Finesse", "Musketeer Instruction",
                     "Two-Weapon Finesse", "Classically Trained", "Sabre Fighting", "Zen Archery", "Furious Huntress",
                     "Replace All with Wisdom"]:
            self.assertEqual(DAC.DISPOSITION[name], DAC.APPLIED_ATTACK, name)
        self.assertIn(DAC.APPLIED_ATTACK, DAC.DISPOSITION["Dervish Dance"])
        self.assertFalse([name for name, rule in DAC.DISPOSITION.items() if "open: the attack ability" in rule])

    def test_check_fails_on_a_rule_with_no_disposition(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = _tree(tmp)
            _record(root, "book/feat/strange_grace.json", {
                "key": "Strange Grace", "name": "Strange Grace",
                "raw_tokens": [{"key": "BONUS", "value": "WEAPONPROF=Club|DAMAGE|CHA-STR"}],
            })
            code, _, err = _run(["--root", str(root), "--check"])
        self.assertEqual(code, 1)
        self.assertIn("UNCLASSIFIED: Strange Grace", err)


if __name__ == "__main__":
    unittest.main()
