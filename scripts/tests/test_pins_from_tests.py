"""`scripts/pins_from_tests.py` moves a count pin only from a failure that names the old literal and the new value.

The failure texts in `fixtures/pins_from_tests/` are captured from a real PR check run (timestamps cut); the source
lines the tests write are the asserts those failures pointed at, as they stood then.
"""
import os
import shutil
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, SCRIPTS)
import pins_from_tests as P  # noqa: E402

FIX = os.path.join(os.path.dirname(os.path.abspath(__file__)), "fixtures", "pins_from_tests")
ROW = {r.name: r for r in P.ROWS}
CENSUS_FILE = "crates/codex-ingest/tests/class_records_and_closure_attestation.rs"
EQUIPMENT_FILE = "apps/desktop/src-tauri/src/equipment_catalog.rs"
SERVED_ROWS_ASSERT = '''        assert_eq!(
            entries.len(),
            // 8119 + 349 gap rows of the two Player Companion books (258 + 91).
            // 8468 -> 9414: the books added to the book table since, less ACG's two `.FORGET` rows
            9414,
            "the equipment catalog's served-row count moved; re-derive the floor below before \\
             changing it"
        );'''


def fixture(name: str) -> str:
    with open(os.path.join(FIX, name), encoding="utf-8") as fh:
        return fh.read()


class Tree:
    """A temp repo root holding source files with an assert at a given line."""

    def __init__(self, case: unittest.TestCase):
        self.root = tempfile.mkdtemp(prefix="pins_from_tests_")
        case.addCleanup(shutil.rmtree, self.root)

    def put(self, rel: str, at_line: dict) -> None:
        last = max(at_line)
        lines = []
        n = 1
        while n <= last:
            if n in at_line:
                block = at_line[n].split("\n")
                lines += block
                n += len(block)
            else:
                lines.append("")
                n += 1
        path = os.path.join(self.root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write("\n".join(lines) + "\n// end\n")

    def read(self, rel: str) -> str:
        with open(os.path.join(self.root, rel), encoding="utf-8") as fh:
            return fh.read()


class ParseTest(unittest.TestCase):
    def test_an_assert_eq_failure_gives_its_place_and_both_sides(self):
        [f] = P.parse_failures(fixture("ingest_census.txt"))
        self.assertEqual((f.test, f.file, f.line, f.col), ("every_census_class_has_a_converted_class_record", CENSUS_FILE, 22, 5))
        self.assertEqual((f.left, f.right), ("141", "138"))

    def test_every_panic_of_a_run_is_read_and_a_custom_panic_has_no_sides(self):
        fails = P.parse_failures(fixture("desktop_catalog.txt"))
        self.assertEqual([(f.file, f.line, f.left, f.right) for f in fails], [
            ("src/character_hub.rs", 18564, "2105", "2086"),
            ("src/equipment_catalog.rs", 1163, "9775", "9414"),
            ("src/equipment_catalog.rs", 1655, None, None),
            ("src/equipment_catalog.rs", 2275, "412", "384"),
        ])
        self.assertIn("UE: pinned 595, catalog says 598", fails[2].body)


class MovePinTest(unittest.TestCase):
    def test_the_pinned_literal_and_its_echo_in_the_message_move(self):
        t = Tree(self)
        t.put(CENSUS_FILE, {22: '    assert_eq!(ids.len(), 138, "census carries 138 class ids");'})
        [f] = P.parse_failures(fixture("ingest_census.txt"))
        move, why = P.move_pin(t.root, f, ROW["codex-ingest test pins"])
        self.assertEqual(why, "")
        self.assertEqual((move.file, move.line, move.old, move.new), (CENSUS_FILE, 22, "138", "141"))
        self.assertIn('assert_eq!(ids.len(), 141, "census carries 141 class ids");', t.read(CENSUS_FILE))

    def test_a_multi_line_assert_moves_its_literal_and_keeps_its_history_comment(self):
        t = Tree(self)
        t.put(EQUIPMENT_FILE, {1163: SERVED_ROWS_ASSERT, 2275: "        assert_eq!(cross_book.len(), 384);"})
        fails = P.parse_failures(fixture("desktop_catalog.txt"))
        results = [P.move_pin(t.root, f, ROW["desktop catalog pins"]) for f in fails]
        moved = [(m.file, m.line, m.old, m.new) for m, _ in results if m]
        self.assertEqual(moved, [(EQUIPMENT_FILE, 1163, "9414", "9775"), (EQUIPMENT_FILE, 2275, "384", "412")])
        text = t.read(EQUIPMENT_FILE)
        self.assertIn("            9775,\n", text)
        self.assertIn("// 8468 -> 9414: the books added", text)
        self.assertIn("assert_eq!(cross_book.len(), 412);", text)
        whys = [why for m, why in results if not m]
        self.assertEqual(whys, ["apps/desktop/src-tauri/src/character_hub.rs is not a file this row may edit",
                                "not an assert_eq! failure (no left/right printed)"])

    def test_a_list_failure_is_never_moved(self):
        [f] = P.parse_failures(fixture("feat_key_collisions.txt"))
        move, why = P.move_pin(tempfile.gettempdir(), f, ROW["codex-ingest test pins"])
        self.assertIsNone(move)
        self.assertIn("not a file this row may edit", why)
        row = P.Row("x", "pin", "", (f.file,))
        self.assertEqual(P.move_pin(tempfile.gettempdir(), f, row), (None, "a side is not an integer or a tuple of integers"))

    def failure(self, rel, line, left, right, col=9):
        return P.Failure("t", rel, line, col, "", left, right)

    def test_a_value_only_in_the_message_or_behind_a_const_is_not_moved(self):
        t = Tree(self)
        rel = "src/rules_core/body_slots.rs"
        t.put(rel, {5: '        assert_eq!(rows.len(), GAP_ROW_COUNT, "was 1070 before");'})
        move, why = P.move_pin(t.root, self.failure(rel, 5, "1162", "1070"), ROW["codex rules_core pins"])
        self.assertIsNone(move)
        self.assertEqual(why, "neither 1162 nor 1070 is a literal in the assert")
        self.assertIn("GAP_ROW_COUNT", t.read(rel))

    def test_both_sides_literal_is_refused(self):
        t = Tree(self)
        rel = "src/rules_core/body_slots.rs"
        t.put(rel, {3: "        assert_eq!(f(7), 8);  // 7"})
        move, why = P.move_pin(t.root, self.failure(rel, 3, "7", "8"), ROW["codex rules_core pins"])
        self.assertIsNone(move)
        self.assertIn("both sides", why)

    def test_a_tuple_and_an_underscored_literal_keep_their_spelling(self):
        t = Tree(self)
        rel = "src/rules_core/equipment_record.rs"
        t.put(rel, {2: '        assert_eq!((tagged_files, tagged_rows, weapon_rows), (286, 343, 133), "Container tag");',
                    4: "        assert_eq!(rows.len(), 10_369);"})
        row = ROW["codex rules_core pins"]
        m1, _ = P.move_pin(t.root, self.failure(rel, 2, "(288, 345, 135)", "(286, 343, 133)"), row)
        m2, _ = P.move_pin(t.root, self.failure(rel, 4, "10556", "10369"), row)
        self.assertEqual((m1.old, m1.new, m2.old, m2.new), ("(286, 343, 133)", "(288, 345, 135)", "10_369", "10_556"))
        text = t.read(rel)
        self.assertIn("(288, 345, 135), \"Container tag\"", text)
        self.assertIn("assert_eq!(rows.len(), 10_556);", text)

    def test_a_place_without_an_assert_eq_is_refused(self):
        t = Tree(self)
        rel = "src/rules_core/body_slots.rs"
        t.put(rel, {3: "        assert!(n == 8);"})
        self.assertEqual(P.move_pin(t.root, self.failure(rel, 3, "7", "8"), ROW["codex rules_core pins"]),
                         (None, f"{rel}:3:9 does not hold an assert_eq!"))

    def test_a_desktop_path_through_tests_dot_dot_resolves_to_the_crate_source(self):
        t = Tree(self)
        t.put(EQUIPMENT_FILE, {7: "        assert_eq!(cross_book.len(), 384);"})
        move, _ = P.move_pin(t.root, self.failure("tests/../src/equipment_catalog.rs", 7, "412", "384"), ROW["desktop catalog pins"])
        self.assertEqual(move.file, EQUIPMENT_FILE)


class MoveAllTest(unittest.TestCase):
    def test_a_failure_printed_twice_in_one_run_moves_once(self):
        # The desktop crate compiles one module into two test binaries (`src/` and `tests/../src/`): one run prints the
        # same failure twice. The second must not read the moved literal as the old one and move it back.
        t = Tree(self)
        t.put(EQUIPMENT_FILE, {2275: "        assert_eq!(cross_book.len(), 384);"})
        f = P.Failure("t", "src/equipment_catalog.rs", 2275, 9, "", "412", "384")
        g = P.Failure("t", "tests/../src/equipment_catalog.rs", 2275, 9, "", "412", "384")
        moves, left = P.move_all(t.root, [f, g], ROW["desktop catalog pins"])
        self.assertEqual([(m.old, m.new) for m in moves], [("384", "412")])
        self.assertEqual([why for _, why in left], ["moved already in this run"])
        self.assertIn("assert_eq!(cross_book.len(), 412);", t.read(EQUIPMENT_FILE))


class DigestTest(unittest.TestCase):
    def test_each_moved_transcript_replaces_its_own_line(self):
        t = Tree(self)
        old_a, old_b, new_a = "7" * 64, "f" * 64, "6" * 64
        path = os.path.join(t.root, P.GOLDEN)
        os.makedirs(os.path.dirname(path))
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(f"{old_a}  feats_all/hand_authored_feat_tables\n{old_b}  feats_all/all_feat_tables\n")
        # The shape `{differing:#?}` prints (golden_tests.rs).
        body = f'transcripts whose digest moved: [\n    "{new_a}  feats_all/hand_authored_feat_tables",\n]'
        moves, why = P.move_digests(t.root, P.Failure("t", "src/rules_core/rules_catalog/golden_tests.rs", 1, 5, body))
        self.assertEqual((why, [(m.line, m.old, m.new) for m in moves]), ("", [(1, "7" * 12, "6" * 12)]))
        self.assertEqual(t.read(P.GOLDEN), f"{new_a}  feats_all/hand_authored_feat_tables\n{old_b}  feats_all/all_feat_tables\n")

    def test_an_id_not_in_the_file_is_refused(self):
        t = Tree(self)
        path = os.path.join(t.root, P.GOLDEN)
        os.makedirs(os.path.dirname(path))
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(f"{'7' * 64}  a\n")
        body = f'[\n    "{"6" * 64}  b",\n]'
        self.assertEqual(P.move_digests(t.root, P.Failure("t", "x", 1, 1, body)), ([], f"id b is in {P.GOLDEN} 0 times, not once"))


class RowsTest(unittest.TestCase):
    def test_every_pin_file_a_row_names_exists(self):
        for row in P.ROWS:
            for rel in row.files:
                self.assertTrue(os.path.exists(os.path.join(P.REPO, rel)), f"{row.name}: {rel}")


if __name__ == "__main__":
    unittest.main()
