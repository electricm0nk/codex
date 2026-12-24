"""The count pins move with the records: `scripts/book_counts.py --check` fails when a record count changed.

- On the tree as committed, every pin equals the count derived from `data/rules_tables/`.
- One more feat gap row (a joined book's record) makes `--check` fail on the feat gap and feat catalog pins; `--write`
  moves them, and the check passes again.
- A new book's equipment gap rows add its row to `EXPECTED_PER_BOOK` and move the total.
- One more unit in the added-books work inventory makes `--check` fail on the converter gate's record pin; `--write`
  moves it.
"""
import json
import os
import shutil
import sys
import tempfile
import unittest

SCRIPTS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, SCRIPTS)
import book_counts as BC  # noqa: E402

REPO = os.path.dirname(SCRIPTS)


def scratch_repo() -> str:
    """A temp tree with the pinned files and the two gap table folders: enough for the pins."""
    tmp = tempfile.mkdtemp(prefix="book_counts_")
    for rel in sorted({p.file for p in BC.PINS} | {BC.PER_BOOK_FILE}):
        os.makedirs(os.path.dirname(os.path.join(tmp, rel)), exist_ok=True)
        shutil.copyfile(os.path.join(REPO, rel), os.path.join(tmp, rel))
    for kind in BC.GAP_KINDS:
        shutil.copytree(os.path.join(REPO, "data", "rules_tables", kind), os.path.join(tmp, "data", "rules_tables", kind))
    for rel in BC.INVENTORIES:
        os.makedirs(os.path.dirname(os.path.join(tmp, rel)), exist_ok=True)
        shutil.copyfile(os.path.join(REPO, rel), os.path.join(tmp, rel))
    os.symlink(os.path.join(REPO, "data", "corpus"), os.path.join(tmp, "data", "corpus"))  # read only
    return tmp


def add_row(root: str, kind: str, table: str, book: str) -> None:
    path = os.path.join(root, "data", "rules_tables", kind, table)
    with open(path, encoding="utf-8") as fh:
        doc = json.load(fh)
    doc["rows"].append(dict(doc["rows"][0], book=book, key="Scratch Row"))
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(doc, fh)


class BookCountsTest(unittest.TestCase):
    def test_committed_pins_equal_the_counts_of_the_tables(self):
        self.assertEqual(BC.stale(REPO), [])

    def test_one_more_feat_gap_row_fails_the_check_until_write(self):
        root = scratch_repo()
        self.addCleanup(shutil.rmtree, root)
        before = BC.derive(root)
        add_row(root, "feat_gap_tables", "BLOOD_OF_THE_BEAST_FEAT_GAP_ROWS.json", "BOTB")
        names = {s.pin.name for s in BC.stale(root)}
        self.assertIn("feat_gap_total", names)
        self.assertIn("feat_catalog_total", names)
        self.assertNotIn("equipment_gap_total", names)
        BC.write(root)
        self.assertEqual(BC.stale(root), [])
        self.assertEqual(BC.derive(root)["feat_gap_total"], before["feat_gap_total"] + 1)

    def test_a_new_books_equipment_rows_add_its_per_book_row(self):
        root = scratch_repo()
        self.addCleanup(shutil.rmtree, root)
        src = os.path.join(root, "data", "rules_tables", "equipment_gap_tables", "BLOOD_OF_THE_BEAST_GAP_ROWS.json")
        with open(src, encoding="utf-8") as fh:
            doc = json.load(fh)
        doc["rows"] = [dict(doc["rows"][0], book="ZZNEW")] * 2
        with open(src.replace("BLOOD_OF_THE_BEAST", "ZZ_NEW_BOOK"), "w", encoding="utf-8") as fh:
            json.dump(doc, fh)
        names = {s.pin.name for s in BC.stale(root)}
        self.assertEqual(names, {"equipment_gap_total", "equipment_gap_per_book"})
        BC.write(root)
        self.assertEqual(BC.stale(root), [])
        with open(os.path.join(root, BC.PER_BOOK_FILE), encoding="utf-8") as fh:
            text = fh.read()
        self.assertIn('("ZZNEW", 2),', text)

    def test_a_mixed_case_book_code_is_written_once_and_then_current(self):
        # SOURCESHORT codes are not all upper case (AquA, CotR): the row must be read back after it is written.
        root = scratch_repo()
        self.addCleanup(shutil.rmtree, root)
        src = os.path.join(root, "data", "rules_tables", "equipment_gap_tables", "BLOOD_OF_THE_BEAST_GAP_ROWS.json")
        with open(src, encoding="utf-8") as fh:
            doc = json.load(fh)
        doc["rows"] = [dict(doc["rows"][0], book="ZzNew")] * 2
        with open(src.replace("BLOOD_OF_THE_BEAST", "ZZ_NEW_BOOK"), "w", encoding="utf-8") as fh:
            json.dump(doc, fh)
        BC.write(root)
        self.assertEqual(BC.stale(root), [])
        with open(os.path.join(root, BC.PER_BOOK_FILE), encoding="utf-8") as fh:
            self.assertEqual(fh.read().count('("ZzNew", 2),'), 1)

    def test_a_desktop_by_hand_command_names_a_target_the_crate_has(self):
        # The desktop crate is a bin (src/main.rs), no lib: `cargo test --lib` there fails "no library targets".
        crate = os.path.join(REPO, "apps", "desktop", "src-tauri")
        with open(os.path.join(crate, "Cargo.toml"), encoding="utf-8") as fh:
            has_lib = "[lib]" in fh.read() or os.path.isfile(os.path.join(crate, "src", "lib.rs"))
        for what, _where, cmd in BC.BY_HAND:
            for part in cmd.split(";"):
                if "cd apps/desktop/src-tauri" in part and not has_lib:
                    self.assertNotIn(" --lib", part, what)

    def test_one_more_added_inventory_unit_moves_the_converter_record_pin(self):
        root = scratch_repo()
        self.addCleanup(shutil.rmtree, root)
        before = BC.derive(root)["sheet_rule_records"]
        path = os.path.join(root, BC.INVENTORIES[1])
        with open(path, encoding="utf-8") as fh:
            doc = json.load(fh)
        doc["units"].append(doc["units"][0])
        with open(path, "w", encoding="utf-8") as fh:
            json.dump(doc, fh)
        self.assertEqual({s.pin.name for s in BC.stale(root)}, {"sheet_rule_records"})
        BC.write(root)
        self.assertEqual(BC.stale(root), [])
        self.assertEqual(BC.derive(root)["sheet_rule_records"], before + 1)


if __name__ == "__main__":
    unittest.main()
