#!/usr/bin/env python3
"""Tests for scripts/spell_surface_census.py: the caster kind of each PCGen class shape, the engine-row gaps of a
class, and the check that fails on a stale file or on a gap that names no card."""
import sys, tempfile, unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts"))
import spell_surface_census as C  # noqa: E402

# One PCGen class shape per kind: (key, header line tokens, level rows).
STANZAS = {
    "Wizard": ("SPELLSTAT:INT\tSPELLBOOK:YES", "1\tCAST:3,1"),
    "Witch": ("SPELLSTAT:INT\tKNOWNSPELLS:LEVEL=0", "1\tCAST:3,1"),
    "Cleric": ("SPELLSTAT:WIS\tKNOWNSPELLS:LEVEL=0|LEVEL=1|LEVEL=2", "1\tCAST:3,1"),
    "Paladin": ("SPELLSTAT:CHA\tKNOWNSPELLS:LEVEL=1|LEVEL=2", "4\tCAST:0,0"),
    "Bard": ("SPELLSTAT:CHA\tMEMORIZE:NO", "1\tCAST:2,1\tKNOWN:4,2"),
    "Skald": ("SPELLSTAT:CHA\tMEMORIZE:NO\tSPELLBOOK:YES", "1\tCAST:2,1\tKNOWN:4,2"),
    "Psychic": ("SPELLSTAT:INT\tMEMORIZE:YES", "1\tCAST:3,1\tKNOWN:4,2"),
    "Occultist": ("TYPE:Base.PC.Spontaneous.Psychic\tSPELLSTAT:INT\tMEMORIZE:YES", "1\tCAST:0,0"),
    "Alchemist": ("SPELLSTAT:INT\tMEMORIZE:YES\tSPELLBOOK:YES", "1\tCAST:0,1"),
    "Psion": ("FACT:SpellType|Psionic\tSPELLSTAT:INT\tMEMORIZE:NO", "1\tKNOWN:0,3"),
    "Loremaster": ("TYPE:Prestige", "1\tADD:SPELLCASTER|Arcane"),
    "Kineticist": ("SPELLSTAT:CON\tMEMORIZE:YES", "1\tBONUS:VAR|x|1"),
    "Fighter": ("HD:10", "1\tBONUS:VAR|x|1"),
}
KINDS = {
    "Wizard": "spellbook", "Witch": "spellbook", "Cleric": "prepares from the list", "Paladin": "prepares from the list",
    "Bard": "knows", "Skald": "knows", "Psychic": "knows", "Occultist": "knows", "Alchemist": "other: extracts",
    "Psion": "other: psionics", "Loremaster": "advances another class", "Kineticist": "not a caster", "Fighter": None,
}


def lines_for(key):
    header, level = STANZAS[key]
    return ["CLASS:Other\tHD:6", "1\tCAST:9", f"CLASS:{key}\tHD:8", f"CLASS:{key}\t{header}", level, f"CLASS:{key}.MOD\tSPELLBOOK:YES", "2\tKNOWN:9", "CLASS:Next\tHD:6", "1\tKNOWN:9"]


class Kinds(unittest.TestCase):
    def test_each_class_shape_sorts_into_its_kind(self):
        for key, kind in KINDS.items():
            with self.subTest(key=key):
                self.assertEqual(C.kind_of(key, *C.class_stanza(lines_for(key), key)), kind)

    def test_a_stanza_reads_only_its_own_rows(self):
        tokens, cast, known = C.class_stanza(lines_for("Wizard"), "Wizard")
        self.assertEqual((cast, known), ([(1, 5)], []))
        self.assertEqual(tokens["SPELLBOOK"], ("SPELLBOOK:YES", 4))


class Levels(unittest.TestCase):
    def test_levels_start_at_the_first_casting_row(self):
        self.assertEqual(C.sample_levels([(4, 9), (5, 10)], []), [4, 10, 20])
        self.assertEqual(C.sample_levels([], [(1, 3)]), [1, 4, 10, 20])

    def test_a_cast_row_opens_a_slot_unless_it_is_only_cantrips_at_will(self):
        self.assertTrue(C.opens_a_slot("4\tCAST:0,0"))  # a 1st-level column, even of 0 (bonus spells fill it)
        self.assertTrue(C.opens_a_slot("1\tCAST:3,1"))
        self.assertTrue(C.opens_a_slot("1\tCAST:5"))
        self.assertFalse(C.opens_a_slot("1\tCAST:0\tKNOWN:2"))

    def test_a_level_without_a_slot_needs_no_per_day_row(self):
        lines = ["CLASS:Medium\tHD:8", "1\tCAST:0\tKNOWN:2", "4\tCAST:0,1\tKNOWN:4,2"]
        _, cast, _ = C.class_stanza(lines, "Medium")
        self.assertEqual(C.slotless_levels(lines, cast, [1, 4, 10, 20]), {1})


class BookNumber(unittest.TestCase):
    def test_a_stated_line_is_the_book_number_and_an_unstated_one_reads_the_borrowed_ruling(self):
        stated = {"wizard": "two per level (line)"}
        self.assertEqual(C.book_number_of("spellbook", "Wizard", stated), "two per level (line)")
        self.assertEqual(C.book_number_of("spellbook", "Witch", stated), C.BORROWED_BOOK_RULE)
        self.assertIn("D-22", C.BORROWED_BOOK_RULE)
        self.assertEqual(C.book_number_of("knows", "Bard", stated), "n/a")


class Check(unittest.TestCase):
    def tables(self, card="E8.4"):
        return {name: [["x"] * (len(header) - 2) + ["a gap", card]] for name, header in C.HEADERS.items()}

    def test_current_files_with_named_cards_pass(self):
        with tempfile.TemporaryDirectory() as out:
            for name, rows in self.tables().items():
                Path(out, name).write_text(C.render(rows, name))
            self.assertEqual(C.check(self.tables(), out), [])

    def test_a_stale_file_fails(self):
        with tempfile.TemporaryDirectory() as out:
            problems = C.check(self.tables(), out)
            self.assertEqual(len(problems), 3)
            self.assertTrue(all("differs" in problem for problem in problems))

    def test_a_gap_that_names_no_card_fails(self):
        with tempfile.TemporaryDirectory() as out:
            tables = self.tables(card="-")
            for name, rows in tables.items():
                Path(out, name).write_text(C.render(rows, name))
            problems = C.check(tables, out)
            self.assertEqual(len(problems), 3)
            self.assertTrue(all("names no card" in problem for problem in problems))


class Surfaces(unittest.TestCase):
    def test_every_surface_probe_reads_a_file_that_exists_and_every_gap_names_a_card(self):
        for row in C.surface_rows():
            with self.subTest(row=row[3]):
                self.assertIn(row[1], {"tab", "per_day", "add_window_sheet", "add_window_create", "print_spells", "print_spellbook", "backend"})
                self.assertTrue(row[-2] == "-" or row[-1] != "-")


    def test_the_spells_known_cap_and_its_custom_tab_add_read_the_files_that_hold_them(self):
        # The cap on the sheet's add is the engine's known-count rule; the add is a Custom tab target.
        shown = {(row[3], row[1]): row[6] for row in C.surface_rows()}
        self.assertEqual(shown[("spells known are capped", "add_window_sheet")], "shows")
        self.assertEqual(shown[("a Custom tab add: +N spells known at level L", "add_window_sheet")], "shows")


class Psionics(unittest.TestCase):
    def test_a_psionic_class_gap_names_the_levels_without_power_rows_and_closes_when_every_level_has_them(self):
        from collections import Counter
        full = {1: Counter(powers=3), 4: Counter(powers=3)}
        self.assertEqual(C.psionic_gap(full, True), [])
        lacking = {1: Counter(powers=0), 4: Counter(powers=3)}
        self.assertEqual(C.psionic_gap(lacking, True), ["no power points, powers known and highest power level rows at level 1"])
        self.assertEqual(C.psionic_gap(full, False), ["no spell surface reads a power row"])

    def test_the_psionic_card_is_the_one_this_census_names(self):
        self.assertEqual(C.CARD_PSIONICS, "E8.10")


class ItemUses(unittest.TestCase):
    def test_a_spells_token_reads_its_uses_as_pcgen_does(self):
        self.assertEqual(C.spells_token_uses("X|TIMES=ATWILL|CASTERLEVEL=9|Water Walk")[0], "at will")
        self.assertEqual(C.spells_token_uses("X|TIMES=3|TIMEUNIT=Day|CASTERLEVEL=9|Teleport")[0], "3/day")
        self.assertEqual(C.spells_token_uses("X|TIMES=1|CASTERLEVEL=15|Sunburst")[0], "1/day (no TIMEUNIT; PCGen reads 1/day)")
        self.assertEqual(C.spells_token_uses("X|CASTERLEVEL=9|Neutralize Poison")[0], "1/day (no TIMES or TIMEUNIT; PCGen reads 1/day)")
        self.assertEqual(C.spells_token_uses("X|TIMES=2|TIMEUNIT=Charges|CASTERLEVEL=5|Web")[0], "2 charges a use")
        self.assertEqual(C.spells_token_uses("X|TIMES=1|TIMEUNIT=Round|CASTERLEVEL=5|Haste")[0], "not per day: 1/round")

    def test_a_spell_effect_modifier_reads_its_charges_or_one_use(self):
        self.assertEqual(C.spellname_uses("Special Ability ~ Spell Effect / Spell Trigger|SPELLNAME[Acid Arrow]CHARGES[50]"), "50 charges")
        self.assertEqual(C.spellname_uses("Special Ability ~ Spell Effect / Single Use|SPELLNAME[Bless Weapon]"), "1 use")
        self.assertEqual(C.spellname_uses("Special Ability ~ Spell Effect / Completion / Scroll / Arcane|SPELLNAME[Acid Arrow]"), "1 use")
        self.assertEqual(C.spellname_uses("Special Ability ~ Spell Effect / Command Word|SPELLNAME[Light]"), "not stated in the data")


if __name__ == "__main__":
    unittest.main()
