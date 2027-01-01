"""Checks the sheet layout rules: docs/packs/sheet-layout.md and layout.schema.json.

It checks: the doc's table of sheet pieces and the schema's list of pieces are the same seven; the schema's grid is
the print grid's 12 columns (GRID_COLUMNS in the desktop print model); the doc's example layout passes; a layout
naming a piece the rules do not have is refused at that piece; a piece placed past the grid's last column is refused
at its span; a layout cannot set the foot line (the app prints it from the manifest); the doc's sheet form section
names the checker's form and field-map member paths and its example field map passes form.schema.json and uses
the fields, widgets, groups and marks shapes; the section names every form-map refusal of the checker; a field map entry
that maps a field to two things is refused at that field; and a group filled from kinds or with no box, a widgets
entry with no index and an empty map break the schema.
"""
import json, re, sys, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_pack_schema_examples import load_schemas, pointer, validator_for

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "docs" / "packs" / "sheet-layout.md"
PRINT_MODEL = ROOT / "apps" / "desktop" / "src-tauri" / "src" / "print" / "model.rs"
CHECKER = ROOT / "crates" / "codex-pack" / "src" / "lib.rs"
SCHEMA = "layout.schema.json"
FORM_SCHEMA = "form.schema.json"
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


def doc_example(title="An example layout"):
    """The one JSON block under the doc's `## <title>`."""
    m = re.search(r"```json\n(.*?)\n```", doc_section(title), re.S)
    return json.loads(m.group(1)) if m else None


def checker_const(name):
    m = re.search(rf'pub const {name}: &str = "([^"]+)";', CHECKER.read_text())
    return m.group(1) if m else None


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


    def form_errors(self, form_map):
        return sorted((pointer(e.absolute_path), e.validator)
                      for e in validator_for(self.schemas, FORM_SCHEMA).iter_errors(form_map))

    def test_the_doc_names_the_checker_form_member_paths(self):
        section = doc_section("The sheet form")
        for name in ("FORM", "FORM_MAP"):
            path = checker_const(name)
            self.assertIsNotNone(path, f"pub const {name} not found in the checker")
            self.assertIn(f"`{path}`", section, f"sheet-layout.md 'The sheet form' does not name {path}")

    def test_the_doc_example_field_map_passes_and_uses_every_target(self):
        self.assertIn(FORM_SCHEMA, self.schemas)
        form_map = doc_example("The sheet form")
        self.assertIsNotNone(form_map, "the doc has no example field map")
        self.assertEqual(self.form_errors(form_map), [])
        targets = {k for entry in form_map["fields"].values() for k in entry}
        self.assertEqual(targets, {"row", "track", "kinds"})
        self.assertTrue(form_map.get("widgets"), "the example fills one widget")
        self.assertTrue(form_map.get("groups"), "the example fills a check box group")
        self.assertTrue(any("widget" in b for g in form_map["groups"] for b in g["boxes"]),
                        "a group box names one widget")
        self.assertTrue(form_map.get("marks"), "the example draws marks at a page position")

    def test_the_doc_sheet_form_section_names_every_form_map_refusal_of_the_checker(self):
        section = doc_section("The sheet form")
        found = set(re.findall(r"^    (Form(?:Map|NoSuch\w+|FieldKind|WidgetTwice|MarkPlace))\b", CHECKER.read_text(), re.M))
        self.assertEqual(found, {"FormMap", "FormNoSuchField", "FormNoSuchTarget", "FormNoSuchWidget",
                                 "FormFieldKind", "FormWidgetTwice", "FormMarkPlace"})
        for kind in found:
            self.assertIn(f"`LinkError::{kind}`", section, f"'The sheet form' does not name LinkError::{kind}")

    def test_a_group_filled_from_kinds_or_with_no_box_breaks_the_schema_at_that_group(self):
        group = {"boxes": [{"field": "Tick 1"}], "fill": {"row": "Grit"}}
        self.assertEqual(self.form_errors({"groups": [group]}), [])
        self.assertEqual(self.form_errors({"groups": [dict(group, fill={"kinds": ["item"]})]}),
                         [("/groups/0/fill", "oneOf")])
        self.assertEqual(self.form_errors({"groups": [dict(group, boxes=[])]}), [("/groups/0/boxes", "minItems")])
        self.assertEqual(self.form_errors({"widgets": [{"field": "Notes", "fill": {"row": "Grit"}}]}),
                         [("/widgets/0", "required")])
        self.assertEqual(self.form_errors({}), [("", "minProperties")])

    def test_a_field_mapped_to_two_targets_is_refused_at_that_field(self):
        form_map = {"fields": {"Box 1": {"row": "Grit", "kinds": ["item"]}}}
        self.assertEqual(self.form_errors(form_map), [("/fields/Box 1", "oneOf")])
        del form_map["fields"]["Box 1"]["kinds"]
        self.assertEqual(self.form_errors(form_map), [])


if __name__ == "__main__":
    unittest.main()
