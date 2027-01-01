"""Checks the monster/kit/racial-hit-dice census on a hermetic fixture corpus."""
import sys, tempfile, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "oracle_harness"))
import monster_class_census as m


def corpus(files):
    d = tempfile.TemporaryDirectory()
    for rel, body in files.items():
        p = Path(d.name, "pathfinder", rel)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(body)
    return d


class CensusTest(unittest.TestCase):
    def test_planted_monster_class_counted_and_comment_not(self):
        with corpus({"paizo/a/c.lst": "CLASS:Planted\tTYPE:Base.Monster\n#CLASS:Commented\tTYPE:Monsters\nCLASS:Other\tTYPE:Monsters\n"}) as d:
            rows, _ = m.scan(d)
        self.assertEqual({k[1] for k, r in rows.items() if "monster-typed" in r["flags"]}, {"Planted"})
        self.assertNotIn(("class", "Commented"), rows)

    def test_kit_hidden_race_and_mod_union(self):
        with corpus({
            "paizo/a/c.lst": "CLASS:Boss\tVISIBLE:NO\nCLASS:Boss.MOD\tTYPE:Monster\n",
            "paizo/a/k.lst": "CLASS:Boss\tLEVEL:2\n",
            "other/r.lst": "Beast\tMONSTERCLASS:Boss:3\nBeast.MOD\tMONSTERCLASS:Boss:4\nPlain\tSIZE:M\n# Note\tMONSTERCLASS:x\n",
        }) as d:
            rows, dropped = m.scan(d)
            paizo, _ = m.scan(d, "paizo")
        self.assertEqual(rows[("class", "Boss")]["flags"], {"monster-typed", "hidden", "kit-granted"})
        self.assertEqual(rows[("race", "Beast")]["flags"], {"racial-hit-dice"})
        self.assertEqual((dropped, ("race", "Plain") in rows, len(rows), len(paizo)), (1, False, 2, 1))

    def test_forget_suffix_is_not_a_class_name(self):
        with corpus({"paizo/a/c.lst": "CLASS:Boss\tTYPE:Monster\nCLASS:Boss.FORGET\nCLASS:Ghost.FORGET\n"}) as d:
            rows, _ = m.scan(d)
        self.assertEqual({k[1] for k in rows}, {"Boss", "Ghost"})

    def test_publisher_column_names_no_third_party_folder(self):
        with corpus({"paizo/a/c.lst": "CLASS:A\tTYPE:Monster\n", "somepub/c.lst": "CLASS:A\nCLASS:B\n"}) as d:
            rows, _ = m.scan(d)
        self.assertEqual(rows[("class", "A")]["folders"], {"paizo", "other"})
        self.assertNotIn("somepub", m.table(rows))

    def test_either_is_counted_per_distinct_name(self):
        with corpus({"paizo/a/c.lst": "CLASS:Twin\tTYPE:Monster\nTwin\tMONSTERCLASS:Twin:1\n"}) as d:
            rows, _ = m.scan(d)
        self.assertIn("either-names=1", m.summary(rows))
        self.assertIn("rows=2", m.summary(rows))

    def test_tsv_argument_is_required(self):
        with corpus({"paizo/a/c.lst": "CLASS:A\n"}) as d:
            with self.assertRaises(SystemExit) as e:
                m.main(["--check", "--pcgen-root", d])
            self.assertEqual(e.exception.code, 2)
        self.assertFalse(hasattr(m, "resolve_tsv"))

    def test_check_detects_stale_tsv(self):
        with corpus({"paizo/a/c.lst": "CLASS:Guardian Naga\tTYPE:Monster\n"}) as d, tempfile.TemporaryDirectory() as o:
            tsv = str(Path(o, "x.tsv"))
            args = ["--pcgen-root", d, "--tsv", tsv]
            self.assertEqual(m.main(args + ["--check"]), 1)
            self.assertEqual(m.main(args), 0)
            self.assertEqual(m.main(args + ["--check"]), 0)
            Path(tsv).write_text("stale\n")
            self.assertEqual(m.main(args + ["--check"]), 1)


if __name__ == "__main__":
    unittest.main()
