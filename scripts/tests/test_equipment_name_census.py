#!/usr/bin/env python3
"""Tests for `scripts/equipment_name_census.py` on small catalog, PCGen and `.pcg` fixtures."""

import io
import os
import re
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(REPO_ROOT, "scripts"))
import equipment_name_census as ENC  # noqa: E402

SECRET = "Zyzzogeton's Lucky Spoon"


def _touch(path, content):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(content)


def _pcgen(tmp):
    """A PCGen data root with one core book and one companion book."""
    root = os.path.join(tmp, "pcgen")
    core = os.path.join(root, "pathfinder/paizo/core")
    _touch(os.path.join(core, "core.pcc"), "CAMPAIGN:Core Book\nEQUIPMENT:c_equip.lst\n")
    _touch(
        os.path.join(core, "c_equip.lst"),
        "SOURCELONG:Core Book\n"
        "# a comment\n"
        "Potion\tKEY:Potion\tTYPE:Potion\n"
        "Potion.COPY=Potion of Cure Light Wounds\tKEY:Potion of Cure Light Wounds\n"
        "Light Wooden Shield (Base).COPY=Darkwood Buckler\tKEY:Darkwood Buckler\n"
        "Longsword\tTYPE:Weapon\n"
        "Rod\tKEY:Rod\n"
        "Rod.COPY=Rod (Immovable)\tOUTPUTNAME:Immovable Rod\n"
        "Heart Stone\tOUTPUTNAME:Heartstone\n"
        "Metamagic Rod (Lesser Silent)\tOUTPUTNAME:Metamagic Rod of [NAME]\n"
        "Longsword.MOD\tCOST:20\n"
        "Sword (Base)\tOUTPUTNAME:Sword\n"
        "Sword (Base).COPY=Fancy Sword\tKEY:Fancy Sword\n"
        "Sword (Base).COPY=Plain Sword\tKEY:Plain Sword\n"
        "|Shield Spikes\tKEY:Spikes ~ Shield\n",
    )
    comp = os.path.join(root, "pathfinder/paizo/companion")
    _touch(os.path.join(comp, "comp.pcc"), "CAMPAIGN:Companion Book\nEQUIPMENT:x_equip_arms_armor.lst\n")
    _touch(os.path.join(comp, "x_equip_arms_armor.lst"), "Estoc\tTYPE:Weapon\n")
    return root


CATALOG = [
    ENC.CatalogRow("CRB", "Potion of Cure Light Wounds", "Potion", None, "crb/t"),
    ENC.CatalogRow("CRB", "Darkwood Buckler", "Light Wooden Shield (Base)", None, "crb/t"),
    ENC.CatalogRow("CRB", "Longsword", "Longsword", None, "crb/t"),
    ENC.CatalogRow("CRB", "Rod (Immovable)", "Rod", None, "crb/t"),
    ENC.CatalogRow("CRB", "Heart Stone", "Heartstone", None, "crb/t"),
    ENC.CatalogRow("CRB", "Metamagic Rod (Lesser Silent)", "Metamagic Rod of [NAME]", None, "crb/t"),
    ENC.CatalogRow("ISG", "Holy Thing", "Codex-Named Unit (x)", "cited", "gap/t"),
    ENC.CatalogRow("CRB", "Homebrew Widget", "Homebrew Widget", None, "crb/t"),
    ENC.CatalogRow("CRB", "Sword (Base)", "Sword", None, "crb/t"),
    ENC.CatalogRow("CRB", "Plain Sword", "Plain Sword", None, "crb/t"),
]


def _pcg(tmp):
    oracle = os.path.join(tmp, "oracle")
    _touch(
        os.path.join(oracle, "code/pf.pcg"),
        "PCGVERSION:2.0\nGAMEMODE:Pathfinder_RPG\nCHARACTERNAME:A\n"
        "EQUIPNAME:Potion of Cure Light Wounds|QUANTITY:2\n"
        "EQUIPNAME:Longsword +1|QUANTITY:1|CUSTOMIZATION:[BASEITEM:Longsword|DATA:KEY=Longsword]\n"
        "EQUIPNAME:Immovable Rod|QUANTITY:1\n"
        "EQUIPNAME:Estoc|QUANTITY:1\n"
        "EQUIPNAME:Bite (Natural/Primary)|COST:0|QUANTITY:1.0|CUSTOMIZATION:[BASEITEM:Bite|DATA:KEY=Bite]\n"
        "EQUIPNAME:Nothing Held|QUANTITY:0\n"
        "EQUIPNAME:My Blade|QUANTITY:1|CUSTOMIZATION:[BASEITEM:Sword (Base)|DATA:SPROP=sharp]\n"
        "EQUIPNAME:Fancy Sword +1|QUANTITY:1|CUSTOMIZATION:[BASEITEM:Sword (Base)]\n"
        "EQUIPNAME:Plain Sword|QUANTITY:1|CUSTOMIZATION:[BASEITEM:Sword (Base)]\n",
    )
    _touch(os.path.join(oracle, "code/old.pcg"), "Tordek\n12,10\n")  # refused: no PCGVERSION
    samples = os.path.join(tmp, "samples")
    _touch(
        os.path.join(samples, "s.pcg"),
        "PCGVERSION:2.0\nGAMEMODE:Pathfinder_RPG\nCHARACTERNAME:B\n"
        f"EQUIPNAME:{SECRET}|QUANTITY:1\n"
        "EQUIPNAME:Estoc|QUANTITY:1\n"
        "EQUIPNAME:Masterwork Longsword (Small)|QUANTITY:1\n",
    )
    _touch(
        os.path.join(samples, "sf.pcg"),
        "PCGVERSION:2.0\nGAMEMODE:Starfinder\nCHARACTERNAME:C\nEQUIPNAME:Laser Pistol|QUANTITY:1\n",
    )
    return oracle, samples


class ParseTest(unittest.TestCase):
    def test_tags_split_outside_brackets_and_nested_values_decode(self):
        tags = ENC.split_tags("EQUIPNAME:A&pipe;B|CUSTOMIZATION:[BASEITEM:Dagger|DATA:KEY=Dagger$NAME=x]")
        self.assertEqual(tags[0], ("EQUIPNAME", "A|B"))
        nested = dict(ENC.split_tags(tags[1][1][1:-1]))
        self.assertEqual(nested["BASEITEM"], "Dagger")
        self.assertEqual(nested["DATA"], "KEY=Dagger$NAME=x")

    def test_only_masterwork_a_bonus_and_a_size_come_off_a_name(self):
        self.assertEqual(ENC._undecorated("Masterwork Dagger +1 (Small)"), "Dagger")
        self.assertEqual(ENC._undecorated("Ring (Freedom of Movement)"), "Ring (Freedom of Movement)")

    def test_fold_keeps_only_ascii_alphanumerics_lowercased(self):
        self.assertEqual(ENC.fold("Rope (Silk/50 ft.)"), ENC.fold("rope silk 50 ft"))


class NameListTest(unittest.TestCase):
    def test_the_copy_base_and_placeholder_names_are_rows_and_true_names_are_not(self):
        with tempfile.TemporaryDirectory() as tmp:
            index = ENC.PcgenIndex(_pcgen(tmp))
            rows, tally = ENC.name_list(CATALOG, index)
        by_key = {row["key"]: row for row in rows}
        self.assertEqual(by_key["Potion of Cure Light Wounds"]["kind"], "copy-base-name")
        self.assertEqual(by_key["Potion of Cure Light Wounds"]["pcgen_name"], "Potion of Cure Light Wounds")
        self.assertEqual(by_key["Darkwood Buckler"]["kind"], "copy-base-name")
        self.assertEqual(by_key["Metamagic Rod (Lesser Silent)"]["kind"], "outputname-placeholder")
        self.assertEqual(by_key["Potion of Cure Light Wounds"]["pcgen_book"], "Core Book")
        # The line name and a placeholder-free OUTPUTNAME are both PCGen names of the key.
        self.assertNotIn("Longsword", by_key)
        self.assertEqual(by_key["Rod (Immovable)"]["kind"], "copy-base-name")
        self.assertNotIn("Heart Stone", by_key)
        self.assertNotIn("Holy Thing", by_key)
        self.assertEqual(tally["pi-neutral"], 1)
        self.assertEqual(tally["no PCGen record"], 1)
        self.assertEqual(tally["served"], len(CATALOG))


    def test_an_equipmod_name_pcgen_leads_with_a_bar_matches_without_it(self):
        catalog = [ENC.CatalogRow("CRB", "Spikes ~ Shield", "Shield Spikes", None, "crb/m"),
                   ENC.CatalogRow("CRB", "Spikes ~ Shield", "Spikes ~ Shield", None, "crb/m")]
        with tempfile.TemporaryDirectory() as tmp:
            rows, tally = ENC.name_list(catalog, ENC.PcgenIndex(_pcgen(tmp)))
        self.assertEqual([(r["catalog_name"], r["kind"]) for r in rows], [("Spikes ~ Shield", "key-as-name")])
        self.assertEqual(tally["right"], 1)


class MatchListTest(unittest.TestCase):
    def _run(self):
        with tempfile.TemporaryDirectory() as tmp:
            index = ENC.PcgenIndex(_pcgen(tmp))
            oracle, samples = _pcg(tmp)
            return ENC.match_list(CATALOG, index, oracle, samples)

    def test_every_line_gets_a_status_and_the_unmatched_carry_their_book(self):
        rows, tally = self._run()
        by_item = {(row["status"], row["item"]): row for row in rows}
        self.assertEqual(tally["lines"], 13)
        self.assertEqual(tally["files_refused"], 1)
        self.assertEqual(tally[ENC.MATCHED], 2)  # the potion by its key; Longsword +1 by BASEITEM
        self.assertEqual(tally[ENC.NO_COPIES], 1)
        # A line whose only match is the abstract shape PCGen's `.COPY=` records are made from.
        self.assertEqual(tally[ENC.BASE_ONLY], 1)
        self.assertEqual(by_item[(ENC.BASE_ONLY, "Sword (Base)")]["oracle_lines"], 1)
        # A base match whose line names the record made from that base: PCGen's record, not ours.
        self.assertEqual(by_item[(ENC.IN_PCGEN, "Fancy Sword")]["pcgen_book"], "Core Book")
        self.assertEqual(by_item[(ENC.OURS_BY_BASE, "Plain Sword")]["catalog_key"], "Plain Sword")
        self.assertEqual(tally[ENC.STARFINDER], 1)
        estoc = by_item[(ENC.IN_PCGEN, "Estoc")]
        self.assertEqual((estoc["pcgen_book"], estoc["oracle_lines"], estoc["sample_lines"]), ("Companion Book", 1, 1))
        self.assertTrue(estoc["pcgen_lst"].endswith("x_equip_arms_armor.lst:1"), estoc["pcgen_lst"])
        # Our row, another name form: PCGen's OUTPUTNAME, and a decorated name whose base we hold.
        self.assertEqual(by_item[(ENC.IN_OUR_DATA, "Rod (Immovable)")]["catalog_key"], "Rod (Immovable)")
        self.assertEqual(by_item[(ENC.IN_OUR_DATA, "Longsword")]["sample_lines"], 1)
        self.assertIn((ENC.NATURAL_ATTACK, "Bite (Natural/Primary)"), by_item)
        self.assertEqual(by_item[(ENC.NOT_IN_PCGEN, ENC.OWN_ITEM)]["sample_lines"], 1)
        self.assertNotIn(ENC.MATCHED, {row["status"] for row in rows})

    def test_another_game_modes_decorated_item_is_not_our_row_by_its_undecorated_name(self):
        with tempfile.TemporaryDirectory() as tmp:
            pcgen = os.path.join(tmp, "pcgen")
            _touch(os.path.join(pcgen, "35e/b/b.pcc"), "CAMPAIGN:Old Book\nEQUIPMENT:b_equip.lst\n")
            _touch(os.path.join(pcgen, "35e/b/b_equip.lst"), "Shield (Heavy/Metal)\tTYPE:Shield\n")
            oracle = os.path.join(tmp, "oracle")
            _touch(os.path.join(oracle, "c.pcg"), "PCGVERSION:2.0\nGAMEMODE:35e\nCHARACTERNAME:A\n"
                   "EQUIPNAME:+3 heavy steel shield|QUANTITY:1|CUSTOMIZATION:[BASEITEM:Shield (Heavy/Metal)|DATA:NAME=+3 heavy steel shield]\n")
            catalog = [ENC.CatalogRow("CRB", "Heavy Steel Shield (Base)", "Heavy Steel Shield", None, "crb/t")]
            rows, tally = ENC.match_list(catalog, ENC.PcgenIndex(pcgen), oracle, None)
        self.assertEqual(tally[ENC.IN_OUR_DATA], 0)
        self.assertEqual([r["status"] for r in rows], [ENC.IN_PCGEN])

    def test_no_sample_text_reaches_the_rows(self):
        rows, _ = self._run()
        self.assertNotIn(SECRET, repr(rows))
        self.assertNotIn("Masterwork Longsword", repr(rows))


class MainTest(unittest.TestCase):
    def test_check_fails_while_a_list_holds_rows_and_writes_both_files_with_count_lines(self):
        with tempfile.TemporaryDirectory() as tmp:
            pcgen = _pcgen(tmp)
            oracle, samples = _pcg(tmp)
            out = os.path.join(tmp, "out")
            argv = ["--pcgen-data", pcgen, "--oracle-dir", oracle, "--sample-dir", samples, "--out-dir", out, "--check"]
            stdout, stderr = io.StringIO(), io.StringIO()
            with redirect_stdout(stdout), redirect_stderr(stderr):
                code = ENC.main(argv, catalog=CATALOG)
            self.assertEqual(code, 1)
            for name in ("equipment-names.tsv", "equipment-unmatched.tsv"):
                with open(os.path.join(out, name), encoding="utf-8") as fh:
                    text = fh.read()
                self.assertTrue(text.startswith("# count: "), text[:80])
                self.assertNotIn(SECRET, text)
            self.assertNotIn(SECRET, stdout.getvalue() + stderr.getvalue())
            with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                clean = ENC.main(argv, catalog=[ENC.CatalogRow("CRB", "Longsword", "Longsword", None, "crb/t"),
                                                ENC.CatalogRow("CRB", "Rod (Immovable)", "Rod", None, "crb/t")])
            # The rod's row is still named by its copy base, and its line names another form.
            self.assertEqual(clean, 1)

    def test_the_real_catalog_reads_every_table_the_resolver_chains(self):
        tables = ENC.catalog_table_ids(REPO_ROOT)
        self.assertEqual(tables[0], "crb/equipment_data/arms_armor/ARMS_ARMOR_TABLE")
        # Derived, not pinned: the last name the Rust chain lists, and one table file per gap table.
        with open(os.path.join(REPO_ROOT, ENC.GAP_RS), encoding="utf-8") as fh:
            chain = re.findall(r"&\*([A-Z0-9_]+_GAP_ROWS)", fh.read())
        self.assertEqual(tables[-1], "equipment_gap_tables/" + chain[-1])
        gap_dir = os.path.join(REPO_ROOT, "data/rules_tables/equipment_gap_tables")
        files = [f for f in os.listdir(gap_dir) if f.endswith("_GAP_ROWS.json")]
        for table in tables:
            self.assertTrue(os.path.isfile(os.path.join(REPO_ROOT, "data/rules_tables", table + ".json")), table)
        self.assertEqual(sum(table.startswith("equipment_gap_tables/") for table in tables), len(files))
        self.assertEqual(len(set(tables)), len(tables))


if __name__ == "__main__":
    unittest.main()
