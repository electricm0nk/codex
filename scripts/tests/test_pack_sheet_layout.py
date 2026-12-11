"""Checks the sheet layout rules: docs/packs/sheet-layout.md and layout.schema.json.

It checks: the doc's table of sheet pieces and the schema's list of pieces are the same seven; the schema's grid is
the print grid's 12 columns (GRID_COLUMNS in the desktop print model); the doc's example layout passes; a layout
naming a piece the rules do not have is refused at that piece; a piece placed past the grid's last column is refused
at its span; and a layout cannot set the foot line (the app prints it from the manifest).
"""
import json, re, sys, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_pack_schema_examples import load_schemas, pointer, validator_for

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "docs" / "packs" / "sheet-layout.md"
PRINT_MODEL = ROOT / "apps" / "desktop" / "src-tauri" / "src" / "print" / "model.rs"
SCHEMA = "layout.schema.json"
PIECES = {"text", "number", "box_group", "track", "list", "image", "rule_text"}


def doc_section(title):
    lines, inside = [], False
    for line in DOC.read_text().splitlines():
        if line.startswith("## "):
            inside = line.strip() == f"## {title}"
            continue
        if inside:
            lines.append(line)
    return "\n".join(lines)


def doc_pieces():
    """The back-ticked first cell of each row of the doc's `## The sheet pieces` table."""
    return re.findall(r"^\| `([a-z_]+)` \|", doc_section("The sheet pieces"), re.M)


def doc_example():
    """The one JSON block under the doc's `## An example layout`."""
    m = re.search(r"```json\n(.*?)\n```", doc_section("An example layout"), re.S)
    return json.loads(m.group(1)) if m else None


class PackSheetLayout(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schemas = load_schemas()

    def errors(self, layout):
        return sorted((pointer(e.absolute_path), e.validator)
                      for e in validator_for(self.schemas, SCHEMA).iter_errors(layout))

    def test_the_doc_and_the_schema_list_the_same_seven_pieces(self):
        self.assertTrue(DOC.is_file(), f"{DOC.relative_to(ROOT)} is missing")
        self.assertIn(SCHEMA, self.schemas)
        self.assertEqual(sorted(doc_pieces()), sorted(PIECES))
        names = self.schemas[SCHEMA]["$defs"]["piece"]["properties"]["piece"]["enum"]
        self.assertEqual(sorted(names), sorted(PIECES))

    def test_the_schema_grid_is_the_print_grid(self):
        m = re.search(r"pub const GRID_COLUMNS: u8 = (\d+);", PRINT_MODEL.read_text())
        self.assertIsNotNone(m, "GRID_COLUMNS not found in the print model")
        self.assertEqual(self.schemas[SCHEMA]["x-grid-columns"], int(m.group(1)))

    def test_the_doc_example_layout_passes(self):
        layout = doc_example()
        self.assertIsNotNone(layout, "the doc has no example layout")
        self.assertEqual(self.errors(layout), [])
        used = {p["piece"] for page in layout["pages"] for p in page["pieces"]}
        self.assertEqual(used, PIECES, "the example uses every piece")

    def test_a_layout_naming_an_unknown_piece_is_refused_at_that_piece(self):
        layout = {"pages": [{"pieces": [
            {"piece": "text", "place": {"x": 0, "span": 12}, "text": "Notes"},
            {"piece": "dial", "place": {"x": 0, "span": 12}}]}]}
        self.assertEqual(self.errors(layout), [("/pages/0/pieces/1/piece", "enum")])

    def test_a_piece_past_the_grid_is_refused_at_its_span(self):
        layout = {"pages": [{"pieces": [
            {"piece": "box_group", "place": {"x": 8, "span": 6}, "boxes": 3}]}]}
        self.assertEqual(self.errors(layout), [("/pages/0/pieces/0/place/span", "maximum")])
        layout["pages"][0]["pieces"][0]["place"] = {"x": 8, "span": 4}
        self.assertEqual(self.errors(layout), [])

    def test_a_layout_cannot_set_the_foot_line(self):
        layout = {"pages": [{"pieces": [{"piece": "text", "place": {"x": 0, "span": 12}, "text": "Notes"}]}],
                  "foot": "anything"}
        self.assertEqual(self.errors(layout), [("", "additionalProperties")])


if __name__ == "__main__":
    unittest.main()
