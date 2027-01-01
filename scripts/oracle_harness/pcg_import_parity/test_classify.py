"""classify.py: a gear line is a natural attack by its natural-attack type words, not by the word `natural` alone."""
import importlib.util
import pathlib
import unittest

SPEC = importlib.util.spec_from_file_location(
    "classify", next(iter(sorted((pathlib.Path(__file__).resolve().parents[3] / "docs" / "stc").glob(
        "stc-*-pcgen-import/artifacts/epic_0/e0.3/classify.py")))))
classify = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(classify)


def named(field, pcgen="0", codex="0.02"):
    return classify.import_mechanism("some_build", field, pcgen, codex, {field: codex}, set(), set())


class NaturalAttackGearLines(unittest.TestCase):
    def test_a_natural_attack_line_is_named_by_its_primary_or_secondary_type(self):
        for field in ("gear.bite_natural_primary@equipped", "gear.natural_primary_wing@equipped.weight", "gear.claw_natural_secondary@equipped"):
            self.assertEqual(named(field, "absent", "1"), "natural-attack-as-a-gear-line", field)

    def test_an_amulet_of_natural_armour_is_no_natural_attack(self):
        self.assertEqual(named("gear.2_amulet_armor_natural_of@equipped.weight"), "gear-weight-not-read")


if __name__ == "__main__":
    unittest.main()
