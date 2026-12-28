"""Checks the invented example pack, docs/packs/example/, against the pack rules.

It checks: the sheet form is the one scripts/build_example_form.py builds, holds no script or link, and its field
map names only fields the form has and passes the form schema; the manifest passes its schema and names a maker and a licence; every <kind>.json member is an array whose
records pass their kind's schema (the record envelope for a kind with no schema) and carry that kind; the manifest's
kind counts equal the members' lengths; the sheet layout passes the layout schema; the pack holds what the rules'
example must show (3 abilities, 2 derived values with one `ceil`, a track, a pick list and a point-buy row, a slot
container); and the name guard finds no guarded word in the folder.
"""
import json, subprocess, sys, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from test_pack_schema_examples import load_schemas, pointer, validator_for

ROOT = Path(__file__).resolve().parents[2]
PACK = ROOT / "docs" / "packs" / "example"


def kind_members():
    return {p.stem: json.loads(p.read_text()) for p in sorted(PACK.glob("*.json")) if p.name != "MANIFEST.json"}


class PackExample(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schemas = load_schemas()

    def errors(self, rel, instance):
        return [f"{pointer(e.absolute_path)}: {e.message}"
                for e in validator_for(self.schemas, rel).iter_errors(instance)]

    def test_the_manifest_passes_its_schema_and_names_maker_and_licence(self):
        path = PACK / "MANIFEST.json"
        self.assertTrue(path.is_file(), f"{path.relative_to(ROOT)} is missing")
        manifest = json.loads(path.read_text())
        self.assertEqual(self.errors("manifest.schema.json", manifest), [])
        self.assertTrue(manifest["maker"].strip())
        self.assertTrue(manifest["license"])

    def test_every_record_passes_its_kind_schema(self):
        members = kind_members()
        self.assertTrue(members, "the example pack has no record members")
        for kind, records in members.items():
            rel = f"kinds/{kind}.schema.json"
            rel = rel if rel in self.schemas else "record.schema.json"
            self.assertIsInstance(records, list, f"{kind}.json is not an array")
            names = [r.get("name") for r in records]
            self.assertEqual(len(names), len(set(names)), f"{kind}.json repeats a name")
            for i, record in enumerate(records):
                with self.subTest(member=f"{kind}.json", record=i):
                    self.assertEqual(record.get("kind"), kind)
                    self.assertEqual(self.errors(rel, record), [])

    def test_the_manifest_counts_equal_the_members(self):
        manifest = json.loads((PACK / "MANIFEST.json").read_text())
        self.assertEqual(manifest["kinds"], {k: len(v) for k, v in kind_members().items()})

    def test_the_sheet_layout_passes_its_schema(self):
        path = PACK / "layout" / "sheet.json"
        self.assertTrue(path.is_file(), f"{path.relative_to(ROOT)} is missing")
        self.assertEqual(self.errors("layout.schema.json", json.loads(path.read_text())), [])

    def test_the_sheet_form_is_what_the_repo_script_builds_and_the_manifest_says_rules_1_2(self):
        import build_example_form as script
        stored = PACK / "form" / "sheet.pdf"
        self.assertTrue(stored.is_file(), f"{stored.relative_to(ROOT)} is missing")
        self.assertEqual(stored.read_bytes(), script.build(), "run: python3 scripts/build_example_form.py")
        self.assertEqual(script.build(), script.build(), "two builds differ")
        self.assertEqual(json.loads((PACK / "MANIFEST.json").read_text())["rules_version"], "1.2")
        text = stored.read_bytes().decode("latin-1")
        for active in ("/JS", "/JavaScript", "/URI", "/Launch", "/EmbeddedFile", "/OpenAction", "/XFA"):
            self.assertNotIn(active, text)

    def test_a_padded_build_is_the_same_form_grown_to_the_asked_size_with_bytes_that_do_not_compress(self):
        import gzip
        import build_example_form as script
        size = 300_000
        padded = script.build(pad_to=size)
        self.assertEqual(len(padded), size)
        self.assertTrue(padded.startswith(b"%PDF-") and padded.endswith(b"%%EOF\n"))
        self.assertEqual(padded, script.build(pad_to=size), "two padded builds differ")
        self.assertGreater(len(gzip.compress(padded)), size * 9 // 10, "the padding compresses")
        self.assertEqual(script.build(pad_to=0), script.build())

    def test_the_form_map_passes_its_schema_and_names_only_fields_the_form_has(self):
        fmap = json.loads((PACK / "form" / "fields.json").read_text())
        self.assertEqual(self.errors("form.schema.json", fmap), [])
        import build_example_form as script
        names = {f[0] for f in script.FIELDS} | {b[0] for b in script.BOXES}
        grouped = [b["field"] for g in fmap["groups"] for b in g["boxes"]]
        self.assertLessEqual(set(fmap["fields"]) | set(grouped), names)
        self.assertTrue(names - set(fmap["fields"]) - set(grouped), "the form keeps a field the map leaves for the player")
        self.assertEqual([len(g["boxes"]) for g in fmap["groups"]], [1, 9], "one single box, one group of several")
        self.assertIn("Oil 5 under", names - set(grouped), "the second field of the printed box the map does not name")
        # One marks entry at the spot the form labels, every one of its max marks on the page (rules 1.2).
        [mark] = fmap["marks"]
        self.assertEqual((mark["page"], mark["x"], mark["y"]), (1,) + script.MARKS[1:])
        r, last = 4, mark["x"] + (mark["max"] - 1) * 1.5 * 8
        self.assertTrue(0 <= mark["x"] - r and last + r <= script.PAGE[0] and 0 <= mark["y"] - r <= script.PAGE[1] - 2 * r)
        self.assertNotIn(script.MARKS[0], names, "the marks are no form field")
        records = {(k, r["name"]) for k, rs in kind_members().items() for r in rs}
        for field, target in fmap["fields"].items():
            if "track" in target:
                self.assertIn(("track", target["track"]["name"]), records, field)

    def test_the_pack_shows_every_shape_the_example_must(self):
        m = kind_members()
        self.assertGreaterEqual(len(m.get("ability", [])), 3)
        derived = m.get("derived_value", [])
        self.assertGreaterEqual(len(derived), 2)
        self.assertTrue(any("ceil(" in d.get("formula", "") for d in derived), "no derived value uses ceil")
        self.assertGreaterEqual(len(m.get("track", [])), 1)
        self.assertGreaterEqual(len(m.get("slot_container", [])), 1)
        steps = m.get("creation_step", [])
        self.assertGreaterEqual(len(steps), 2)
        pieces = {p["piece"] for s in steps for p in s.get("pieces", [])}
        self.assertLessEqual({"pick_list", "point_buy"}, pieces)

    def test_the_name_guard_passes_on_the_pack(self):
        self.assertTrue(PACK.is_dir())
        run = subprocess.run([sys.executable, str(ROOT / "scripts" / "name_term_guard.py"),
                              PACK.relative_to(ROOT).as_posix()], cwd=ROOT, capture_output=True, text=True)
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)


if __name__ == "__main__":
    unittest.main()
