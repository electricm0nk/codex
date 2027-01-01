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

    def test_no_damage_rule_is_left_open(self):
        self.assertFalse([name for name, rule in DAC.DISPOSITION.items() if rule.startswith("open:")])
        for name in ["Composite Bow Strength Rating", "Bowstr", "Adaptive"]:
            self.assertTrue(DAC.DISPOSITION[name].startswith(DAC.APPLIED_DAMAGE), name)

    def test_composite_bow_rows_name_the_attack_halfs_rule(self):
        # The rating's TOHIT|-2|PREVARGT:%CHOICE,STR is applied on the attack row, not only its damage half.
        for name in ["Composite Bow Strength Rating", "Bowstr"]:
            self.assertIn("damage_total::composite_bow_attack_penalty", DAC.DISPOSITION[name], name)

    def test_mythic_damage_feats_share_their_base_feats_key_so_no_input_tells_them_apart(self):
        # The premise of the mythic rows' disposition, read from the shipped catalog: each mythic row's
        # key is a base feat's key in another book's feat table. A distinct key would make them holdable.
        tables = Path(REPO_ROOT) / "data" / "rules_tables"
        mythic = json.loads((tables / "feat_gap_tables" / "MYTHIC_ADVENTURES_FEAT_GAP_ROWS.json").read_text())["rows"]
        keys = {row["name"]: row["key"] for row in mythic}
        base = [path for path in tables.rglob("*.json") if "feat" in str(path.relative_to(tables)) and "MYTHIC" not in path.name]
        base_text = "".join(path.read_text() for path in base)
        for name in ["Weapon Finesse (Mythic)", "Guided Hand (Mythic)"]:
            self.assertEqual(DAC.DISPOSITION[name], DAC.NO_INPUT_MYTHIC, name)
            self.assertEqual(keys[name], name.removesuffix(" (Mythic)"), name)
            self.assertIn(json.dumps(keys[name]), base_text, f"{name}: its key names a base feat")

    def test_an_alchemists_bomb_and_throw_anything_name_the_engine_rule_that_applies_them(self):
        for name in ["Bomb", "Throw Anything"]:
            self.assertTrue(DAC.DISPOSITION[name].startswith(DAC.APPLIED_DAMAGE), name)
        self.assertIn("granted_attack_rows", DAC.DISPOSITION["Bomb"])
        self.assertEqual(DAC.DISPOSITION["Blackstar Bomb*"], DAC.NOT_A_ROLL, "its Intelligence is on a bull rush")

    def test_monster_and_race_builder_attacks_are_on_no_playable_race(self):
        # The premise of the monster rows' disposition: no race the race picker serves (RACE_CORPUS_BOOKS,
        # read from race_resolver.rs) lists the record's key among its traits or alternates.
        src = (Path(REPO_ROOT) / "src" / "rules_core" / "race_resolver.rs").read_text()
        books = src.split("pub const RACE_CORPUS_BOOKS: &[&str] =")[1].split(";")[0].split('"')[1::2]
        corpus = Path(REPO_ROOT) / "data" / "corpus"
        race_text = "".join(
            path.read_text() for book in books for kind in ["race_trait", "race"] for path in (corpus / book / kind).rglob("*.json")
        ) + "".join((corpus / book / "_settled" / "race_trait.json").read_text() for book in books if (corpus / book / "_settled" / "race_trait.json").exists())
        rows = {row["name"]: row for row in DAC.census(corpus.parent) if row["name"] in DAC.NO_INPUT_MONSTER_RULES}
        self.assertEqual(sorted(rows), sorted(DAC.NO_INPUT_MONSTER_RULES))
        for name, row in rows.items():
            self.assertEqual(DAC.DISPOSITION[name], DAC.NO_INPUT_MONSTER, name)
            for rel in row["paths"]:
                record = json.loads((Path(REPO_ROOT) / rel).read_text())["data"]
                self.assertNotIn("/race_trait/", rel, name)
                self.assertNotIn(json.dumps(record["key"]), race_text, f"{name}: a playable race lists {record['key']}")

    def test_class_feature_attacks_and_blade_skills_name_the_engine_rule_that_applies_them(self):
        for name in ["KB Selector", "Dark Studies", "Emotional Intensity", "Dragon Bite", "Shifter Claw", "Prehensile Hair"]:
            self.assertTrue(DAC.DISPOSITION[name].startswith(DAC.APPLIED_CLASS_ATTACK), name)
        for name in ["Mind Blade Finesse", "Focused Offense"]:
            self.assertTrue(DAC.DISPOSITION[name].startswith(DAC.APPLIED_ATTACK), name)
        self.assertTrue(DAC.DISPOSITION["Hand of the Acolyte"].startswith(DAC.APPLIED_THROWN_LINE))
        left = [name for name, rule in DAC.DISPOSITION.items() if "no weapon row" in rule]
        self.assertEqual(left, [])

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
