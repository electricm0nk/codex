"""Checks the build-step rules: docs/packs/build-steps.md and kinds/creation_step.schema.json.

It checks: the doc's table of screen pieces and the schema's list of pieces are the same six; a step that names a
piece the rules do not have is refused at that piece; a step that is not text-only and has no piece is refused;
and (when CODEX_PACK_A_DIR names the Pack A checkout) every one of Pack A's creation_step records maps to the
pieces and the mapped step passes the schema. The map below is the one Pack A's rename to rules 1.0 applies.
Failure messages name a record by its index only: no pack content in a log.
"""
import json, os, re, sys, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_pack_schema_examples import load_schemas, pointer, validator_for

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "docs" / "packs" / "build-steps.md"
SCHEMA = "kinds/creation_step.schema.json"
PIECES = {"pick_list", "point_buy", "array_assignment", "rolled_value", "kit_or_money", "text_box"}


def doc_pieces():
    """The back-ticked first cell of each row of the doc's `## The screen pieces` table."""
    rows, inside = [], False
    for line in DOC.read_text().splitlines():
        if line.startswith("## "):
            inside = line.strip() == "## The screen pieces"
            continue
        m = re.match(r"\| `([a-z_]+)` \|", line)
        if inside and m:
            rows.append(m.group(1))
    return rows


class Unmapped(Exception):
    pass


def source(frm):
    """A Pack A `from` as rules 1.0's: a kind, or a list of pointers when it names records."""
    if "names" in frm and "kind" in frm:
        return [{"kind": frm["kind"], "name": n} for n in frm["names"]]
    if "kind" in frm:
        return {"kind": frm["kind"]}
    raise Unmapped("a from with no kind")


def map_pack_a_step(rec):
    """Pack A's draft creation_step -> a rules 1.0 creation_step. Raises Unmapped on a shape no piece covers."""
    step = {"kind": "creation_step", "name": rec["name"], "order": rec["order"]}
    if rec.get("text_only"):
        step["text_only"], step["text"] = True, rec.get("text", "")
        if rec.get("choices"):
            raise Unmapped("a text-only step with choices")
        return step
    pieces, choices = [], list(rec.get("choices", []))
    rng = rec.get("ability_range")
    value_range = {"min": rng["min"], "max": rng["max"]} if rng else None
    targets = next((source(c["from"]) for c in choices if c.get("distinct")), None)
    for c in choices:
        if c.get("free_text"):
            pieces.append({"piece": "text_box", "name": c["field"]})
        elif "options" in c:
            budgets = rec.get("budgets") or {}
            amount = next((v for k, v in budgets.items() if k.startswith("starting_") and isinstance(v, int)), None)
            loadout = next((v for k, v in budgets.items() if k.startswith("own_") and isinstance(v, dict)), None)
            if amount is None or loadout is None:
                raise Unmapped("an options choice with no money budget")
            kit = {"text": c["options"][0]}
            earlier = [p["name"] for p in pieces if p["piece"] == "pick_list"]
            if earlier:
                kit["from_choice"] = earlier[-1]
            pieces.append({"piece": "kit_or_money", "name": c["field"], "kit": kit,
                           "money": {"amount": amount, "text": c["options"][1],
                                     "buys": [{"kind": k, "count": v} for k, v in loadout.items()
                                              if isinstance(v, int)]}})
        elif c.get("from", {}).get("field") == "methods":
            if targets is None:
                raise Unmapped("a method choice with nothing to assign to")
            for m in rec.get("methods", []):
                if "dice" in m:
                    p = {"piece": "rolled_value", "name": m["name"], "count": m["results"], "dice": m["dice"],
                         "steps": m.get("steps", []), "targets": targets}
                elif "values" in m:
                    p = {"piece": "array_assignment", "name": m["name"], "values": m["values"], "targets": targets}
                else:
                    raise Unmapped("a method that neither rolls nor lists values")
                if value_range:
                    p["range"] = value_range
                pieces.append(p)
        elif c.get("distinct"):
            continue  # the targets of the method pieces above
        elif "kind" in c.get("from", {}):
            p = {"piece": "pick_list", "name": c.get("field") or c["from"]["kind"], "count": c.get("pick", 1),
                 "from": source(c["from"])}
            if "where" in c["from"]:
                p["where"] = c["from"]["where"]
            if c.get("may_keep"):
                p["optional"] = True
            pieces.append(p)
        else:
            raise Unmapped("a choice no piece covers")
    step["pieces"] = pieces
    return step


class PackBuildSteps(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schemas = load_schemas()

    def errors(self, instance):
        return [(pointer(e.absolute_path), e.validator)
                for e in validator_for(self.schemas, SCHEMA).iter_errors(instance)]

    def test_the_doc_and_the_schema_list_the_same_six_pieces(self):
        self.assertTrue(DOC.is_file(), f"{DOC.relative_to(ROOT)} is missing")
        self.assertIn(SCHEMA, self.schemas)
        rows = doc_pieces()
        self.assertEqual(sorted(rows), sorted(PIECES))
        names = self.schemas[SCHEMA]["$defs"]["piece"]["properties"]["piece"]["enum"]
        self.assertEqual(sorted(names), sorted(PIECES))

    def test_a_step_naming_an_unknown_piece_is_refused_at_that_piece(self):
        step = {"kind": "creation_step", "name": "Calling", "order": 1,
                "pieces": [{"piece": "text_box", "name": "Name"}, {"piece": "dial", "name": "Mood"}]}
        self.assertEqual(self.errors(step), [("/pieces/1/piece", "enum")])

    def test_a_step_with_no_piece_is_refused_unless_text_only(self):
        self.assertEqual(self.errors({"kind": "creation_step", "name": "Calling", "order": 1}), [("", "required")])
        self.assertEqual(self.errors({"kind": "creation_step", "name": "Done", "order": 9, "text_only": True,
                                      "text": "Print the sheet."}), [])

    @unittest.skipUnless(os.environ.get("CODEX_PACK_A_DIR"), "CODEX_PACK_A_DIR is not set (Pack A runs local only)")
    def test_every_pack_a_creation_step_maps_to_pieces_the_schema_accepts(self):
        records = json.loads((Path(os.environ["CODEX_PACK_A_DIR"]) / "src" / "creation_step.json").read_text())
        self.assertTrue(records, "Pack A has no creation_step record")
        failed, used = [], {}
        for i, rec in enumerate(records):
            try:
                # a step already in rules 1.0 (no draft `choices`) is checked as it stands
                step = map_pack_a_step(rec) if "choices" in rec else rec
            except Unmapped as why:
                failed.append((i, str(why)))
                continue
            errs = self.errors(step)
            if errs:
                failed.append((i, errs))
            for p in step.get("pieces", []):
                used[p["piece"]] = used.get(p["piece"], 0) + 1
            if step.get("text_only"):
                used["(text-only step)"] = used.get("(text-only step)", 0) + 1
        print(f"pack-a creation_step: {len(records) - len(failed)} of {len(records)} mapped; "
              + ", ".join(f"{k} {v}" for k, v in sorted(used.items())))
        self.assertEqual(failed, [], "record indexes that map to no piece or that the schema refuses")


if __name__ == "__main__":
    unittest.main()
