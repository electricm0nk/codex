"""Checks the invented example pack, docs/packs/example/, against the pack rules.

It checks: the manifest passes its schema and names a maker and a licence; every <kind>.json member is an array whose
records pass their kind's schema (the record envelope for a kind with no schema) and carry that kind; the manifest's
kind counts equal the members' lengths; the sheet layout passes the layout schema; the pack holds what the rules'
example must show (3 abilities, 2 derived values with one `ceil`, a track, a pick list and a point-buy row, a slot
container); and the name guard finds no guarded word in the folder.
"""
import json, subprocess, sys, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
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
