"""Selftest for scripts/class_spell_census.py on a hermetic fixture tree (a tiny PCGen corpus and a tiny repo).

Checks: a spell PCGen gives a class and our engine lacks is an `absent` row in a held book; a class that
borrows a list through `SPELLLIST:` gets the lender's rows; an ARG-supplement spell has an engine level but
the class rule (bare table) answers `absent`; a spell only we accept is a row with PCGen `absent`; a `[PRE…]`
grant is not base; a class with no SpellType fact is not in the census; each count line's awk command
reproduces the count the script computed; `--check` passes on a fresh file and fails on a stale one.
The key resolver: a line's `KEY:`, a lower-case `.MOD` name and a screened name's neutral key reach the
package key; a class with two index rows reads the lower level of the two; a psionic power is matched by
the PCGen line its record came from; a psionic discipline list that is no class of its book is dropped;
the Hunter, and a 4th-level caster, take no grant above their ceiling; a class's `PROHIBITED:` schools drop
its grants of those schools (a `.MOD` line's `SCHOOL:` adding to the base line's).
"""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "class_spell_census.py"

CRB = "pathfinder/paizo/roleplaying_game/core_rulebook"
UM = "pathfinder/paizo/roleplaying_game/ultimate_magic"
ACG = "pathfinder/paizo/roleplaying_game/advanced_class_guide"
UNHELD = "pathfinder/paizo/player_companion/some_companion"
UP = "pathfinder/dreamscarred_press/ultimate_psionics"
OA = "pathfinder/paizo/roleplaying_game/occult_adventures"
SCREENED = "Codex-Named Unit (spell_ultimate_magic_um_spells_lst_3)"


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def class_record(book: str, stem: str, closure: str, spell_type: bool) -> list:
    grants = [{"FactDeclare": {"name": "ClassType", "value": "PC"}}]
    if spell_type:
        grants.append({"FactDeclare": {"name": "SpellType", "value": "Arcane"}})
    return [{"id": f"{book}:class:{stem}", "grants": grants, "provenance": {"closure_rows": [closure]}}]


def table(name: str, rows) -> str:
    return json.dumps({"format": "codex.rules_tables/1", "table": name, "rows": rows})


def build_fixture(root: Path) -> tuple[Path, Path]:
    corpus = root / "corpus"
    repo = root / "repo"
    # PCGen side.
    write(corpus / CRB / "cr_classes.lst",
          "CLASS:Bard\tHD:8\n"
          "CLASS:Fighter\tHD:10\n"
          "CLASS:Couatl\tHD:8\tSPELLLIST:2|Bard|Wizard\n"
          "CLASS:Mantis\tHD:8\tPROHIBITED:Evocation,Conjuration\tSPELLLIST:1|Wizard\n")
    write(corpus / ACG / "acg_classes.lst",
          "CLASS:Skald\tHD:8\tSPELLLIST:1|Bard\n"
          "CLASS:Hunter\tHD:8\tSPELLLIST:2|Druid|Ranger\n"
          "CLASS:Bloodrager\tHD:10\n")
    write(corpus / UP / "up_classes.lst", "CLASS:Psion\tHD:6\n")
    write(corpus / UP / "up_powers.lst",
          "Mind Thrust\tCLASSES:Psion=1\n"
          "Mind Thrust (Greater)\tOUTPUTNAME:Mind Thrust, Greater\tCLASSES:Psion=3\n"
          "Kinetic Push\tCLASSES:Kineticist=1\n")
    write(corpus / OA / "oa_classes.lst", "CLASS:Kineticist\tHD:8\n")
    write(corpus / CRB / "cr_spells.lst",
          "# a comment\tCLASSES:Bard=9\n"
          "SOURCELONG:Core Rulebook\tSOURCESHORT:CR\n"
          "Alarm\tCLASSES:Bard=1|Wizard=1\n"
          "Blend\tCLASSES:Druid=1\n"
          "Sky Fall\tCLASSES:Bloodrager=5\n"
          "Big Storm\tCLASSES:Druid=8\n"
          "Mass Thing\tKEY:Thing (Mass)\tCLASSES:Bard=3\n"
          "Burn\tSCHOOL:Evocation\tCLASSES:Wizard=1\n"
          "Veil\tSCHOOL:Illusion\tCLASSES:Wizard=1\n"
          "Shift\tSCHOOL:Illusion\tCLASSES:Wizard=2\n"
          "Summon Air\tSCHOOL:Conjuration|AirSchool\tCLASSES:Wizard=2\n")
    write(corpus / UM / "um_spells.lst",
          "Allegro\tCLASSES:Bard=2\n"
          "Gated Song\tCLASSES:Bard=3[PREVAREQ:Thing,1]\n"
          "Screened Song\tCLASSES:Bard=1\n")
    write(corpus / UM / "_pfs" / "um_spells_pfs.lst", "Allegro.MOD\tCLASSES:.CLEARALL\tCLASSES:Bard=2\n")
    write(corpus / UNHELD / "pc_spells.lst", "Companion Song\tCLASSES:Bard=1\n")
    write(corpus / CRB / "cr_spells_mod.lst", "Blend.MOD\tCLASSES:Bard=2\nalarm.MOD\tCLASSES:Bard=1\n"
          "Shift.MOD\tSCHOOL:Evocation\nVeil.MOD\tSCHOOL:AirSchool\n")
    # Our side.
    write(repo / "data/sheet_rules/core_rulebook/class/bard.json",
          json.dumps(class_record("core_rulebook", "bard", f"{CRB}/cr_classes.lst:1", True)))
    write(repo / "data/sheet_rules/core_rulebook/class/fighter.json",
          json.dumps(class_record("core_rulebook", "fighter", f"{CRB}/cr_classes.lst:2", False)))
    write(repo / "data/sheet_rules/advanced_class_guide/class/skald.json",
          json.dumps(class_record("advanced_class_guide", "skald", f"{ACG}/acg_classes.lst:1", True)))
    write(repo / "data/sheet_rules/core_rulebook/class/couatl.json",
          json.dumps(class_record("core_rulebook", "couatl", f"{CRB}/cr_classes.lst:3", True)))
    write(repo / "data/sheet_rules/core_rulebook/class/mantis.json",
          json.dumps(class_record("core_rulebook", "mantis", f"{CRB}/cr_classes.lst:4", True)))
    write(repo / "data/sheet_rules/advanced_class_guide/class/hunter.json",
          json.dumps(class_record("advanced_class_guide", "hunter", f"{ACG}/acg_classes.lst:2", True)))
    write(repo / "data/sheet_rules/advanced_class_guide/class/bloodrager.json",
          json.dumps(class_record("advanced_class_guide", "bloodrager", f"{ACG}/acg_classes.lst:3", True)))
    write(repo / "data/sheet_rules/ultimate_psionics/class/psion.json",
          json.dumps(class_record("ultimate_psionics", "psion", f"{UP}/up_classes.lst:1", True)))
    write(repo / "data/sheet_rules/occult_adventures/class/kineticist.json",
          json.dumps(class_record("occult_adventures", "kineticist", f"{OA}/oa_classes.lst:1", True)))
    for stem, label, line, level in (("mind_thrust", "Mind Thrust", 1, 1),
                                     ("mind_thrust_greater", "Mind Thrust, Greater", 2, 3)):
        write(repo / f"data/sheet_rules/ultimate_psionics/power/{stem}.json", json.dumps([{
            "id": f"ultimate_psionics:power:{stem}", "label": label,
            "granted_by": [{"by": {"ClassSpellList": {"id": "psion", "spell_level": level}}, "when": "Always"}],
            "provenance": {"closure_rows": [f"{UP}/up_powers.lst:{line}", f"{CRB}/cr_spells_mod.lst:2"]}}]))
    write(repo / "src/rules_core/rules_catalog/acg/hunter_spell_list.rs",
          "pub const HUNTER_SPELL_CEILING: u8 = 6;\n")
    write(repo / "data/rules_tables/ultimate_magic/spell_list/SPELL_LIST.json",
          table("ultimate_magic/spell_list/SPELL_LIST", [{"key": SCREENED, "name_pi_line": 3, "level": 1}]))
    write(repo / "data/rules_tables/class_spell_levels/STATIC_CLASS_SPELL_LISTS.json",
          table("class_spell_levels/STATIC_CLASS_SPELL_LISTS", [
              {"class_id": "class:bard", "list": "crb/bard_spell_list/BARD_SPELL_LIST",
               "corpus_class_id": "class:bard"},
              {"class_id": "class:skald", "list": "crb/bard_spell_list/BARD_SPELL_LIST",
               "corpus_class_id": "class:bard"},
              {"class_id": "class:druid", "list": "crb/druid_spell_list/DRUID_SPELL_LIST",
               "corpus_class_id": "class:druid"},
              {"class_id": "class:couatl", "list": "crb/bard_spell_list/BARD_SPELL_LIST",
               "corpus_class_id": "class:bard"},
              {"class_id": "class:couatl", "list": "crb/wizard_spell_list/WIZARD_SPELL_LIST",
               "corpus_class_id": "class:wizard"},
          ]))
    write(repo / "data/rules_tables/crb/bard_spell_list/BARD_SPELL_LIST.json",
          table("crb/bard_spell_list/BARD_SPELL_LIST",
                [["Alarm", 1], ["Only Ours", 4], ["Thing (Mass)", 3], [SCREENED, 1]]))
    write(repo / "data/rules_tables/crb/wizard_spell_list/WIZARD_SPELL_LIST.json",
          table("crb/wizard_spell_list/WIZARD_SPELL_LIST", [["Alarm", 2], ["Only Ours", 3]]))
    write(repo / "data/rules_tables/crb/druid_spell_list/DRUID_SPELL_LIST.json",
          table("crb/druid_spell_list/DRUID_SPELL_LIST", [["Blend", 1], ["Big Storm", 8]]))
    write(repo / "data/rules_tables/advanced_race_guide/class_spell_levels/ARG_CLASS_SPELL_LEVELS.json",
          table("advanced_race_guide/class_spell_levels/ARG_CLASS_SPELL_LEVELS",
                [["class:bard", [["Blend", 2]]]]))
    write(repo / "src/rules_core/pilot_compute/class_bard_skald.rs",
          "pub(super) fn unmet_bard_known_spell_conditions(input: &CharacterInput, l: u8) -> Vec<String> {\n"
          "    let x = bard_spell_level(spell_id);\n"
          "}\n"
          "pub(super) fn unmet_skald_known_spell_conditions(input: &CharacterInput, l: u8) -> Vec<String> {\n"
          "    let x = parse_skald_spell_id(spell_id);\n"
          "}\n"
          "pub(super) fn parse_skald_spell_id(spell_id: &str) -> Option<u8> {\n"
          "    class_spell_membership_refusal(SKALD_CLASS_ID, spell_id)\n"
          "}\n")
    return corpus, repo


def run(*args):
    return subprocess.run([sys.executable, str(SCRIPT), *args], capture_output=True, text=True, timeout=60)


def data_rows(path: Path):
    lines = path.read_text(encoding="utf-8").splitlines()
    header = lines[0].split("\t")
    return [dict(zip(header, l.split("\t"))) for l in lines[1:] if not l.startswith("#")]


class ClassSpellCensus(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        root = Path(self.tmp.name)
        self.corpus, self.repo = build_fixture(root)
        self.out = root / "out" / "class-spell-lists.tsv"
        self.out.parent.mkdir()
        r = run("--corpus-root", str(self.corpus), "--repo", str(self.repo), "--out", str(self.out))
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.rows = data_rows(self.out)

    def tearDown(self):
        self.tmp.cleanup()

    def find(self, cls, spell):
        return [r for r in self.rows if r["class"] == cls and r["spell"] == spell]

    def test_a_spell_pcgen_gives_and_we_lack_is_an_absent_row_in_a_held_book(self):
        (row,) = self.find("class:bard", "Allegro")
        self.assertEqual((row["pcgen_level"], row["our_level"], row["rule_level"]), ("2", "absent", "absent"))
        self.assertEqual(row["our_book"], "ultimate_magic")
        self.assertEqual(row["base"], "yes")

    def test_pfs_overlays_are_not_read(self):
        self.assertTrue(all("/_pfs" not in r["book"] for r in self.rows))

    def test_a_borrowing_class_gets_the_lenders_rows(self):
        (row,) = self.find("class:skald", "Allegro")
        self.assertEqual(row["via"], "CLASSES:Bard")
        self.assertEqual(row["pcgen_level"], "2")

    def test_an_arg_supplement_spell_has_an_engine_level_but_the_bare_table_rule_refuses_it(self):
        (row,) = self.find("class:bard", "Blend")
        self.assertEqual((row["pcgen_level"], row["our_level"], row["rule_level"]), ("2", "2", "absent"))
        self.assertEqual(row["rule"], "unmet_bard_known_spell_conditions")
        self.assertEqual(row["via"], "CLASSES.MOD:Bard")

    def test_a_rule_reached_through_a_parse_helper_resolves_to_class_spell_level(self):
        (row,) = self.find("class:skald", "Blend")
        self.assertEqual((row["our_level"], row["rule_level"]), ("2", "2"))

    def test_a_spell_only_we_accept_is_a_row_with_pcgen_absent(self):
        (row,) = self.find("class:bard", "Only Ours")
        self.assertEqual((row["pcgen_level"], row["our_level"]), ("absent", "4"))

    def test_a_pre_gated_grant_is_not_base_and_an_unheld_book_maps_to_none(self):
        (gated,) = self.find("class:bard", "Gated Song")
        self.assertEqual(gated["base"], "no")
        self.assertEqual(gated["condition"], "PREVAREQ:Thing,1")
        (unheld,) = self.find("class:bard", "Companion Song")
        self.assertEqual(unheld["our_book"], "none")

    def test_a_class_with_no_spell_type_is_not_in_the_census(self):
        self.assertFalse([r for r in self.rows if r["class"] == "class:fighter"])
        self.assertFalse(self.find("class:bard", "a comment"))

    def test_each_count_lines_awk_command_reproduces_the_count(self):
        counts = [l for l in self.out.read_text(encoding="utf-8").splitlines() if l.startswith("# count\t")]
        self.assertEqual(sorted(l.split("\t")[1] for l in counts),
                         ["class:bard", "class:couatl", "class:hunter", "class:mantis", "class:psion",
                          "class:skald"])
        # (the Bloodrager's one grant is above its ceiling: no row, so no count line)
        for line in counts:
            fields = line.split("\t")
            stated = " ".join(f for f in fields[2:] if "=" in f and not f.startswith("command:"))
            command = next(f for f in fields if f.startswith("command: "))[len("command: "):]
            got = subprocess.run(["bash", "-c", command], cwd=self.out.parent, capture_output=True,
                                 text=True, check=True).stdout.strip()
            self.assertEqual(got, stated, line)

    def test_a_lines_key_token_reaches_the_package_key(self):
        (row,) = self.find("class:bard", "Mass Thing")
        self.assertEqual((row["key"], row["our_level"]), ("Thing (Mass)", "3"))

    def test_a_lower_case_mod_name_reaches_the_package_key(self):
        (row,) = self.find("class:bard", "alarm")
        self.assertEqual((row["key"], row["our_level"]), ("Alarm", "1"))

    def test_a_screened_name_reaches_its_neutral_key(self):
        (row,) = self.find("class:bard", "Screened Song")
        self.assertEqual((row["key"], row["our_level"]), (SCREENED, "1"))

    def test_a_class_with_two_index_rows_reads_the_lower_level_of_the_two(self):
        rows = self.find("class:couatl", "Alarm")
        self.assertEqual({r["our_level"] for r in rows}, {"1"})
        (only,) = self.find("class:couatl", "Only Ours")
        self.assertEqual((only["pcgen_level"], only["our_level"]), ("absent", "3"))

    def test_a_power_is_matched_by_the_pcgen_line_its_record_came_from(self):
        (row,) = self.find("class:psion", "Mind Thrust (Greater)")
        self.assertEqual((row["key"], row["our_level"]), ("Mind Thrust, Greater", "3"))
        self.assertFalse([r for r in self.rows if r["class"] == "class:psion" and r["pcgen_level"] == "absent"])

    def test_a_discipline_list_that_is_no_class_of_its_book_is_dropped(self):
        self.assertFalse([r for r in self.rows if r["class"] == "class:kineticist"])

    def test_a_fourth_level_caster_takes_no_grant_above_fourth(self):
        self.assertFalse(self.find("class:bloodrager", "Sky Fall"))

    def test_the_hunter_takes_no_grant_above_its_ceiling(self):
        self.assertEqual([r["our_level"] for r in self.find("class:hunter", "Blend")], ["1"])
        self.assertFalse([r for r in self.find("class:hunter", "Big Storm") if r["pcgen_level"] != "absent"])

    def test_a_prohibited_school_drops_the_classs_grants_of_it(self):
        mantis = {r["spell"] for r in self.rows if r["class"] == "class:mantis" and r["pcgen_level"] != "absent"}
        # Burn (evocation) and Summon Air (conjuration, one of two schools) dropped; Shift gains evocation by its
        # .MOD; Veil's .MOD adds an elemental school and keeps illusion.
        self.assertEqual(mantis, {"Alarm", "Veil"})
        self.assertEqual({r["spell"] for r in self.rows if r["class"] == "class:couatl" and r["via"] == "CLASSES:Wizard"},
                         {"Alarm", "Burn", "Veil", "Shift", "Summon Air"})

    def test_check_passes_on_a_fresh_file_and_fails_on_a_stale_one(self):
        args = ("--corpus-root", str(self.corpus), "--repo", str(self.repo), "--out", str(self.out), "--check")
        self.assertEqual(run(*args).returncode, 0)
        with self.out.open("a", encoding="utf-8") as fh:
            fh.write("class:bard\tStale\t1\tabsent\tabsent\t-\t-\t-\t-\t-\t-\tStale\n")
        r = run(*args)
        self.assertEqual(r.returncode, 1)
        self.assertIn("stale", r.stdout + r.stderr)


if __name__ == "__main__":
    unittest.main()
