"""ruled_rows.py: only mechanisms marked ruled get ledger rows, each in the list it was measured in."""
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))  # also runs from the repo root
import ruled_rows

TABLE = (
    "character\tvalue\tpcgen\tcodex\tmechanism\tlist\n"
    "pf_Cleric\tspells.cleric.1.per_day\t4\t3\tdomain-slot-counted-apart\tsheet\n"
    "pf_Paladin\tgear.gauntlet@notcarried\tabsent\t1\titem-outside-the-equipment-set\timport\n"
    "aegis\tac\t12\t11\tsome-fixed-mechanism\tsheet\n"
    "bard\tski.x\t5\t4\tpcgen-lists-a-both-hands-item-twice\tsheet\n"
)
RULINGS = (
    "mechanism\tstatus\tdecision\n"
    "domain-slot-counted-apart\truled\truling-a, notes §1\n"
    "item-outside-the-equipment-set\truled\truling-b, notes §2\n"
    "pcgen-lists-a-both-hands-item-twice\tfix\tPCGen is right\n"
)


class RuledRows(unittest.TestCase):
    def run_in(self, ledgers=None):
        tmp = pathlib.Path(tempfile.mkdtemp())
        (tmp / "table.tsv").write_text(TABLE, encoding="utf-8")
        (tmp / "rulings.tsv").write_text(RULINGS, encoding="utf-8")
        for name, text in (ledgers or {}).items():
            (tmp / name).write_text(text, encoding="utf-8")
        args = ["--table", str(tmp / "table.tsv"), "--rulings", str(tmp / "rulings.tsv"), "--out-dir", str(tmp)]
        return tmp, args

    def test_only_ruled_mechanisms_get_a_row_in_their_own_list(self):
        tmp, args = self.run_in()
        self.assertEqual(ruled_rows.main(args), 0)
        sheet = (tmp / "explained_desktop.tsv").read_text(encoding="utf-8").splitlines()
        imported = (tmp / "explained.tsv").read_text(encoding="utf-8").splitlines()
        self.assertEqual(sheet[1:], ["pf_Cleric\tspells.cleric.1.per_day\t4\t3\truled\truling-a, notes §1"])
        self.assertEqual(imported[1:], ["pf_Paladin\tgear.gauntlet@notcarried\tabsent\t1\truled\truling-b, notes §2"])

    def test_a_second_write_changes_nothing_and_another_decisions_rows_stay(self):
        other = "pf_Rogue\thp\t1\t2\truled\truling-d, notes §4"
        tmp, args = self.run_in({"explained_desktop.tsv": "build\tfield\tpcgen\tcodex\twhy\tdecision\n" + other + "\n"})
        ruled_rows.main(args)
        first = (tmp / "explained_desktop.tsv").read_text(encoding="utf-8")
        self.assertIn(other, first)
        self.assertEqual(ruled_rows.main(args), 0)
        self.assertEqual((tmp / "explained_desktop.tsv").read_text(encoding="utf-8"), first)
        self.assertEqual(ruled_rows.main(args + ["--check"]), 0)

    def test_a_ruled_row_whose_mechanism_left_the_table_stays_and_a_contradicted_one_goes(self):
        kept = "pf_Rogue\thp\t1\t2\truled\truling-a, notes §1"
        contradicted = "pf_Cleric\tspells.cleric.1.per_day\t9\t8\truled\truling-a, notes §1"
        tmp, args = self.run_in({"explained_desktop.tsv": "build\tfield\tpcgen\tcodex\twhy\tdecision\n" + kept + "\n" + contradicted + "\n"})
        ruled_rows.main(args)
        first = (tmp / "explained_desktop.tsv").read_text(encoding="utf-8")
        self.assertIn(kept, first)
        self.assertNotIn(contradicted, first)
        self.assertIn("pf_Cleric\tspells.cleric.1.per_day\t4\t3\truled", first)
        ruled_rows.main(args)
        self.assertEqual((tmp / "explained_desktop.tsv").read_text(encoding="utf-8"), first)

    def test_an_answer_1_ruling_must_cite_the_rule_text(self):
        with self.assertRaises(SystemExit):
            ruled_rows.ruled_mechanisms([{"mechanism": "m", "status": "ruled", "decision": "answer 1, notes §5"}])
        ruled_rows.ruled_mechanisms([{"mechanism": "m", "status": "ruled", "decision": "answer 1, notes §5 (CRB Improved Critical: no stacking)"}])

    def test_check_reports_a_ledger_a_write_would_change(self):
        tmp, args = self.run_in()
        self.assertEqual(ruled_rows.main(args + ["--check"]), 1)

    def test_a_fields_pattern_rules_only_the_rows_whose_field_matches_it(self):
        decisions = ruled_rows.ruled_mechanisms([{"mechanism": "m", "status": "ruled", "decision": "answer 1, §7.11 (CRB x)", "fields": r"weapon\..*\.damage"}])
        table = [{"character": "a", "value": v, "pcgen": "1", "codex": "2", "mechanism": "m", "list": "sheet"} for v in ("weapon.x_thrown.damage", "weapon.x_thrown.attack.0")]
        self.assertEqual([c[1] for c in ruled_rows.ledger_rows(table, decisions)["sheet"]], ["weapon.x_thrown.damage"])

    def test_two_rulings_of_one_mechanism_each_rule_the_rows_their_fields_match(self):
        decisions = ruled_rows.ruled_mechanisms([
            {"mechanism": "m", "status": "ruled", "decision": "answer 1, §7.11 (CRB thrown)", "fields": r"weapon\..*_thrown\.damage"},
            {"mechanism": "m", "status": "ruled", "decision": "answer 1, §7.11 (CRB off-hand)", "fields": r"weapon\.gauntlet\.damage"},
        ])
        table = [{"character": "a", "value": v, "pcgen": "1", "codex": "2", "mechanism": "m", "list": "sheet"} for v in ("weapon.x_thrown.damage", "weapon.gauntlet.damage", "weapon.y.damage")]
        self.assertEqual([(c[1], c[5]) for c in ruled_rows.ledger_rows(table, decisions)["sheet"]],
                         [("weapon.gauntlet.damage", "answer 1, §7.11 (CRB off-hand)"), ("weapon.x_thrown.damage", "answer 1, §7.11 (CRB thrown)")])

    def test_a_builds_pattern_rules_only_the_builds_it_matches(self):
        decisions = ruled_rows.ruled_mechanisms([
            {"mechanism": "m", "status": "ruled", "decision": "answer 1, §7.11 (CRB x)", "fields": r"carried\.weight", "builds": "a|b", "codex": "9"},
        ])
        table = [{"character": c, "value": "carried.weight", "pcgen": "1", "codex": "2", "mechanism": "m", "list": "sheet"} for c in ("a", "b", "c")]
        self.assertEqual([(r[0], r[3]) for r in ruled_rows.ledger_rows(table, decisions)["sheet"]], [("a", "9"), ("b", "9")])

    def test_a_ruling_may_name_the_value_the_engine_reads_now_where_it_moved_after_the_table_was_made(self):
        decisions = ruled_rows.ruled_mechanisms([
            {"mechanism": "m", "status": "ruled", "decision": "answer 1, §7.11 (SF Armory x)", "fields": r"gear\.a@carried\.weight", "codex": "0.1"},
            {"mechanism": "m", "status": "ruled", "decision": "answer 1, §7.11 (SF Armory y)", "fields": r"gear\.b@carried\.weight"},
        ])
        table = [{"character": "a", "value": v, "pcgen": "0", "codex": "absent", "mechanism": "m", "list": "import"} for v in ("gear.a@carried.weight", "gear.b@carried.weight")]
        self.assertEqual([(c[1], c[3]) for c in ruled_rows.ledger_rows(table, decisions)["import"]], [("gear.a@carried.weight", "0.1"), ("gear.b@carried.weight", "absent")])

    def test_a_ruled_decision_must_name_a_section(self):
        with self.assertRaises(SystemExit):
            ruled_rows.ruled_mechanisms([{"mechanism": "m", "status": "ruled", "decision": "ruling-a"}])

    def test_a_row_whose_ruling_was_withdrawn_is_dropped(self):
        old = "ruling-c, notes §3"
        withdrawn = "pf_Rogue\thp\t1\t2\truled\t" + old
        kept = "pf_Rogue\tac\t1\t2\truled\truling-a, notes §1"
        tmp, args = self.run_in({"explained_desktop.tsv": "build\tfield\tpcgen\tcodex\twhy\tdecision\n" + withdrawn + "\n" + kept + "\n"})
        (tmp / "rulings.tsv").write_text(RULINGS + "pcgen-omits-a-worn-item-skill-bonus\tfix\t" + old + "\n", encoding="utf-8")
        self.assertEqual(ruled_rows.main(args + ["--check"]), 1)
        self.assertEqual(ruled_rows.main(args), 0)
        text = (tmp / "explained_desktop.tsv").read_text(encoding="utf-8")
        self.assertNotIn(withdrawn, text)
        self.assertIn(kept, text)

    def test_a_row_the_gate_calls_stale_is_dropped(self):
        stale = "pf_Rogue\thp\t1\t2\truled\truling-a, notes §1"
        tmp, args = self.run_in({"explained_desktop.tsv": "build\tfield\tpcgen\tcodex\twhy\tdecision\n" + stale + "\n"})
        (tmp / "gate.log").write_text('stale ruled row (covers no difference): Explained { build: "pf_Rogue", field: "hp", pcgen: "1", codex: "2" }\n', encoding="utf-8")
        args += ["--stale", str(tmp / "gate.log")]
        self.assertEqual(ruled_rows.main(args + ["--check"]), 1)
        ruled_rows.main(args)
        self.assertNotIn(stale, (tmp / "explained_desktop.tsv").read_text(encoding="utf-8"))

    def test_check_prints_the_rows_each_ledger_holds(self):
        import contextlib
        import io
        tmp, args = self.run_in()
        ruled_rows.main(args)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            ruled_rows.main(args + ["--check"])
        self.assertIn("explained_desktop.tsv: 1 ruled rows", out.getvalue())
        self.assertIn("explained.tsv: 1 ruled rows", out.getvalue())
        # The table no longer measures them once ledgered: the count still reads the ledger.
        (tmp / "table.tsv").write_text(TABLE.splitlines()[0] + "\n", encoding="utf-8")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            ruled_rows.main(args + ["--check"])
        self.assertIn("explained_desktop.tsv: 1 ruled rows", out.getvalue())

    def test_the_committed_rulings_and_ledgers_agree(self):
        self.assertEqual(ruled_rows.main(["--check"]), 0)


if __name__ == "__main__":
    unittest.main()
