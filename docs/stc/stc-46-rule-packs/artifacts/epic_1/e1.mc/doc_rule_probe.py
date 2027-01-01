"""Plants one error per doc claim in a copy of the example pack and runs the prebuilt checker on it."""
import copy, json, shutil, subprocess, sys
from pathlib import Path
SRC, BIN, OUT = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])

def load(d, f): return json.loads((d / f).read_text())
def save(d, f, v): (d / f).write_text(json.dumps(v, indent=2))

def formula(text, field="formula"):
    def plant(d):
        v = load(d, "derived_value.json"); v[1][field] = text; save(d, "derived_value.json", v)
    return plant
def when(text):
    def plant(d):
        v = load(d, "derived_value.json")
        v[1]["effects"] = [{"target": "Stamina", "op": "add", "value": 1, "when": text}]
        save(d, "derived_value.json", v)
    return plant
def steps(fn):
    def plant(d):
        v = load(d, "creation_step.json"); fn(v); save(d, "creation_step.json", v)
    return plant
def layout(fn):
    def plant(d):
        v = load(d, "layout/sheet.json"); fn(v); save(d, "layout/sheet.json", v)
    return plant
def ability(fn):
    def plant(d):
        v = load(d, "ability.json"); fn(v); save(d, "ability.json", v)
    return plant
P = lambda v: v["pages"][0]["pieces"]
def kit_later(v):
    v[0]["pieces"].append({"piece": "kit_or_money", "name": "Start",
        "kit": {"text": "t", "from_choice": "Gear"},
        "money": {"amount": 1, "unit": "u", "text": "t", "buys": [{"kind": "item", "count": 1}]}})
def fourth_ability(abbr):
    def plant(d):
        v = load(d, "ability.json"); a = dict(v[2]); a.update(name="Luck " + abbr, abbreviation=abbr); v.append(a); save(d, "ability.json", v)
        m = load(d, "MANIFEST.json"); m["kinds"]["ability"] = 4; save(d, "MANIFEST.json", m)
    return plant
def manifest_key(d):
    v = load(d, "MANIFEST.json"); v["description"] = "token sk-" + "a1B2" * 12; save(d, "MANIFEST.json", v)

# (id, page, the doc's claim, expect refused?, plant)
CASES = [
 ("base", "README", "the example pack passes", False, lambda d: None),
 ("f-trailing-op", "formulas", "rejected: an operator with nothing after it", True, formula("GRT +")),
 ("f-unclosed", "formulas", "rejected: an unclosed bracket", True, formula("(GRT + WIT")),
 ("f-two-values", "formulas", "rejected: two values with no operator", True, formula("GRT WIT")),
 ("f-ceil-two-args", "formulas", "rejected: ceil takes one argument", True, formula("ceil(GRT, WIT)")),
 ("f-max-one-arg", "formulas", "rejected: max takes two or more", True, formula("max(GRT)")),
 ("f-die-in-product", "formulas", "rejected: a die in a product", True, formula("2 * d6")),
 ("f-die-in-function", "formulas", "rejected: a die inside a function", True, formula("ceil(d6 / 2)")),
 ("f-two-compares", "formulas", "rejected: more than one comparison", True, when("GRT < WIT < 3")),
 ("f-when-good", "formulas", "control: a condition in an effect's when passes", False, when("Oil.current < 3")),
 ("f-when-unknown-name", "formulas", "control: a when is read (an unknown name in it is refused)", True, when("Luck < 3")),
 ("f-fourth-ability-control", "formulas", "control: a fourth ability with a plain abbreviation passes", False, fourth_ability("LCK")),
 ("f-dot-no-field", "formulas", "rejected: a . with no field after it", True, formula("Oil.")),
 ("f-caret", "formulas", "rejected: ^ is not an operator (schema pattern)", True, formula("GRT ^ 2")),
 ("f-compare-outside-when", "formulas", "a comparison only in an effect's when", True, formula("GRT < WIT")),
 ("f-unknown-name", "formulas", "the checker refuses a formula whose name it cannot find", True, formula("GRT + Luck")),
 ("f-case", "formulas", "names are matched as written (grt is not GRT)", True, formula("grt + 1")),
 ("f-reserved-function-name", "formulas", "no value may be named by a function name", True, fourth_ability("ceil")),
 ("f-reserved-die-name", "formulas", "no value may be named by a word of the shape of a die", True, fourth_ability("d6")),
 ("b-unknown-piece", "build-steps", "a piece not in the table", True, steps(lambda v: v[0]["pieces"][0].update(piece="slider"))),
 ("b-no-pieces", "build-steps", "a step with no pieces that is not text_only", True, steps(lambda v: v[0].pop("pieces"))),
 ("b-extra-field", "build-steps", "a field a piece does not have", True, steps(lambda v: v[0]["pieces"][0].update(colour="red"))),
 ("b-from-no-record", "build-steps", "a pick_list whose from names no record", True, steps(lambda v: v[0]["pieces"][1].update({"from": [{"kind": "calling", "name": "Nobody"}]}))),
 ("b-order-twice", "build-steps", "order is unique within the pack", True, steps(lambda v: v[1].update(order=1))),
 ("b-piece-name-twice", "build-steps", "a piece's name is unique within its step", True, steps(lambda v: v[1]["pieces"][1].update(name="Spend Points"))),
 ("b-kit-from-later-step", "build-steps", "from_choice names a pick_list of this or an earlier step", True, steps(kit_later)),
 ("b-kit-from-nothing", "build-steps", "from_choice names a pick_list", True, steps(lambda v: (kit_later(v), v[0]["pieces"][-1]["kit"].update(from_choice="Nowhere")))),
 ("l-unknown-piece", "sheet-layout", "a piece the rules do not have", True, layout(lambda v: P(v)[0].update(piece="chart"))),
 ("l-past-grid", "sheet-layout", "a piece past the grid's last column", True, layout(lambda v: P(v)[0]["place"].update(x=4))),
 ("l-foot", "sheet-layout", "a foot field is refused", True, layout(lambda v: v.update(foot="mine"))),
 ("l-image-not-under-images", "sheet-layout", "an image that is not a PNG or JPEG member under images/", True, layout(lambda v: P(v).append({"piece": "image", "place": {"x": 0, "span": 12}, "image": "crest.gif"}))),
 ("l-image-web-address", "sheet-layout", "an image is never a web address", True, layout(lambda v: P(v).append({"piece": "image", "place": {"x": 0, "span": 12}, "image": "https://example.invalid/a.png"}))),
 ("l-image-absent", "sheet-layout", "an image names a member of the pack", True, layout(lambda v: P(v).append({"piece": "image", "place": {"x": 0, "span": 12}, "image": "images/none.png"}))),
 ("l-pointer-no-record", "sheet-layout", "a pointer that names no record of the pack", True, layout(lambda v: P(v)[4]["track"].update(name="Wax"))),
 ("l-no-pages", "sheet-layout", "pages: at least one", True, layout(lambda v: v.update(pages=[]))),
 ("l-row-gap", "sheet-layout", "a gap in a row (the page says the PRINT refuses it, not the checker)", False, layout(lambda v: P(v)[0]["place"].update(span=6))),
 ("l-number-row-unknown", "sheet-layout", "number.row is an engine explanation row's id (no refusal is stated)", False, layout(lambda v: P(v)[1].update(row="Luck"))),
 ("l-track-points-at-other-kind", "sheet-layout", "track: a pointer to a track record", True, layout(lambda v: P(v)[4].update(track={"kind": "ability", "name": "Grit"}))),
 ("s-key-shaped-value", "safety", "what never goes in a pack: a key (no check is named)", False, manifest_key),
]
rows = []
for cid, page, claim, expect, plant in CASES:
    d = OUT / cid
    shutil.rmtree(d, ignore_errors=True); shutil.copytree(SRC, d)
    plant(d)
    r = subprocess.run([BIN, str(d)], capture_output=True, text=True)
    lines = [l for l in r.stdout.splitlines() if l.strip()]
    refused = r.returncode == 1
    where = "; ".join(sorted({":".join(l.split(": ")[0].split(":")[:1] + l.split(": ")[0].split(":")[2:]) for l in lines}))[:90]
    rows.append((cid, page, claim, expect, refused, r.returncode, len(lines), where))
print("id\tpage\tclaim\tdoc_says_refused\tchecker_refused\texit\terror_lines\tagree\tat")
for cid, page, claim, expect, refused, rc, n, where in rows:
    print(f"{cid}\t{page}\t{claim}\t{'yes' if expect else 'no'}\t{'yes' if refused else 'no'}\t{rc}\t{n}\t{'yes' if expect == refused else 'NO'}\t{where}")
