"""Checks the pack rules' JSON Schemas against their example pieces.

Every file in docs/packs/schema/examples/valid/ must pass the schema it names; every file in
docs/packs/schema/examples/invalid/ must fail, and fail for the reason it states (`fails_because`:
the JSON Schema keyword and the JSON pointer of the failing value), and for no other place.
"""
import json, unittest
from pathlib import Path

import jsonschema

SCHEMA_DIR = Path(__file__).resolve().parents[2] / "docs" / "packs" / "schema"
EXAMPLES = SCHEMA_DIR / "examples"
RULES_VERSION = "1.1"
# 500 MB per pack (operator ruling, 2026-12-14), 5 MB per image, 100 MB for the sheet form, 20,000 records per pack.
LIMITS = {"pack_bytes": 500 * 1024 * 1024, "image_bytes": 5 * 1024 * 1024, "form_bytes": 100 * 1024 * 1024,
          "records": 20000}


def load_schemas():
    schemas = {}
    for p in sorted(SCHEMA_DIR.rglob("*.schema.json")):
        schemas[p.relative_to(SCHEMA_DIR).as_posix()] = json.loads(p.read_text())
    return schemas


def validator_for(schemas, rel):
    store = {s["$id"]: s for s in schemas.values()}
    try:  # jsonschema >= 4.18
        from referencing import Registry, Resource

        registry = Registry().with_resources((i, Resource.from_contents(s)) for i, s in store.items())
        return jsonschema.Draft202012Validator(schemas[rel], registry=registry)
    except ImportError:  # older jsonschema: the deprecated resolver
        resolver = jsonschema.RefResolver.from_schema(schemas[rel], store=store)
        return jsonschema.Draft202012Validator(schemas[rel], resolver=resolver)


def pointer(path):
    return "".join("/" + str(p) for p in path)


def keywords(err):
    yield err.validator
    for sub in err.context or ():
        yield from keywords(sub)


def examples(folder):
    return sorted((EXAMPLES / folder).glob("*.json"))


class PackSchemaExamples(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schemas = load_schemas()

    def test_the_rules_files_exist_and_are_valid_2020_12_schemas(self):
        for rel in ("manifest.schema.json", "record.schema.json"):
            self.assertIn(rel, self.schemas)
        self.assertTrue(any(r.startswith("kinds/") for r in self.schemas), "no kinds/*.schema.json")
        for rel, s in self.schemas.items():
            with self.subTest(schema=rel):
                jsonschema.Draft202012Validator.check_schema(s)
                self.assertEqual(s["$schema"], "https://json-schema.org/draft/2020-12/schema")
                self.assertEqual(s["x-rules-version"], RULES_VERSION)

    def test_the_manifest_schema_carries_the_limits(self):
        m = self.schemas["manifest.schema.json"]
        self.assertEqual(m["x-limits"], LIMITS)
        self.assertEqual(m["properties"]["kinds"]["additionalProperties"]["maximum"], LIMITS["records"])

    def test_each_kind_schema_is_the_record_envelope_plus_its_kind(self):
        envelope = self.schemas["record.schema.json"]["$id"]
        for rel, s in self.schemas.items():
            if not rel.startswith("kinds/"):
                continue
            with self.subTest(schema=rel):
                kind = rel[len("kinds/"):-len(".schema.json")]
                self.assertIn({"$ref": envelope}, s["allOf"])
                self.assertEqual(s["properties"]["kind"], {"const": kind})

    def test_every_schema_has_a_valid_and_an_invalid_example(self):
        named = {f: {json.loads(p.read_text())["schema"] for p in examples(f)} for f in ("valid", "invalid")}
        for rel in self.schemas:
            with self.subTest(schema=rel):
                self.assertIn(rel, named["valid"])
                self.assertIn(rel, named["invalid"])

    def test_valid_examples_pass(self):
        found = examples("valid")
        self.assertTrue(found, "no valid examples")
        for p in found:
            ex = json.loads(p.read_text())
            with self.subTest(example=p.name):
                errs = list(validator_for(self.schemas, ex["schema"]).iter_errors(ex["instance"]))
                self.assertEqual([f"{pointer(e.absolute_path)}: {e.message}" for e in errs], [])

    def test_invalid_examples_fail_for_their_stated_reason(self):
        found = examples("invalid")
        self.assertTrue(found, "no invalid examples")
        for p in found:
            ex = json.loads(p.read_text())
            why = ex["fails_because"]
            with self.subTest(example=p.name, keyword=why["keyword"], at=why["at"]):
                self.assertTrue(why.get("reason"), "an invalid example states its reason in words")
                errs = list(validator_for(self.schemas, ex["schema"]).iter_errors(ex["instance"]))
                self.assertTrue(errs, "the example passed")
                self.assertEqual({pointer(e.absolute_path) for e in errs}, {why["at"]})
                self.assertIn(why["keyword"], {k for e in errs for k in keywords(e)})


if __name__ == "__main__":
    unittest.main()
