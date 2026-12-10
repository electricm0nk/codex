"""More planted doc-rule cases than e1.mc/doc_rule_probe.py holds: the rules earlier receipts listed as not planted.
Run: python3 -I doc_rule_probe_more.py <example pack> <built codex-pack-check> <scratch folder>"""
import json, shutil, subprocess, sys
from pathlib import Path
SRC, BIN, OUT = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])

def edit(member, fn):
    def plant(d):
        v = json.loads((d / member).read_text()); fn(v); (d / member).write_text(json.dumps(v, indent=2))
    return plant
dv = lambda fn: edit("derived_value.json", fn)
effect = lambda **f: dv(lambda v: v[1].update(effects=[dict({"target": "Stamina", "op": "add", "value": 1}, **f)]))
track = lambda fn: edit("track.json", fn)
layout = lambda fn: edit("layout/sheet.json", fn)
steps = lambda fn: edit("creation_step.json", fn)
BY = lambda f: {"step": "Calling", "formulas": {"Ferryman": f, "Lamplighter": "2"}}

# (id, page, the doc's claim, expect refused?, plant)
CASES = [
 ("m-base", "README", "the example pack passes", False, lambda d: None),
 ("m-when-no-comparison", "formulas", "when: a condition is a formula with ONE comparison (none given)", True, effect(when="Oil.current")),
 ("m-die-in-bracket", "formulas", "a die inside a bracket is refused", True, dv(lambda v: v[1].update(formula="(d6) + 1"))),
 ("m-die-top-level-control", "formulas", "control: a die as a top-level term passes", False, dv(lambda v: v[1].update(formula="d20 + NRV"))),
 ("m-grammar-track-max", "formulas", "the grammar is checked in a track's max", True, track(lambda v: v[0].update(max="GRT +"))),
 ("m-grammar-by-choice", "formulas", "the grammar is checked in each by_choice formula", True, dv(lambda v: (v[1].pop("formula"), v[1].update(by_choice=BY("GRT +"))))),
 ("m-by-choice-control", "formulas", "control: a good by_choice map passes", False, dv(lambda v: (v[1].pop("formula"), v[1].update(by_choice=BY("GRT + 1"))))),
 ("m-grammar-effect-value", "formulas", "the grammar is checked in an effect's value", True, effect(value="GRT +")),
 ("m-grammar-effect-cap", "formulas", "the grammar is checked in an effect's cap", True, effect(cap="(GRT")),
 ("m-grammar-effect-minimum", "formulas", "the grammar is checked in an effect's minimum", True, effect(minimum="GRT WIT")),
 ("m-compare-in-track-max", "formulas", "a comparison only in an effect's when (a track's max)", True, track(lambda v: v[0].update(max="GRT < 3"))),
 ("m-compare-in-effect-value", "formulas", "a comparison only in an effect's when (an effect's value)", True, effect(value="GRT < 3")),
 ("m-reserved-track-name", "formulas", "no value may be named by a function name (a track)", True, track(lambda v: v[0].update(name="max"))),
 ("m-layout-51-pages", "sheet-layout", "pages: at most 50", True, layout(lambda v: v.update(pages=v["pages"] * 51))),
 ("m-layout-page-no-pieces", "sheet-layout", "a page's pieces: at least one", True, layout(lambda v: v["pages"][0].update(pieces=[]))),
 ("m-layout-top-misspelt", "sheet-layout", "a misspelt field at the top of the layout is refused", True, layout(lambda v: v.update(pagez=[]))),
 ("m-layout-piece-extra-field", "sheet-layout", "a field a sheet piece does not have is refused", True, layout(lambda v: v["pages"][0]["pieces"][0].update(colour="red"))),
 ("m-layout-span-13", "sheet-layout", "span is 1 to 12", True, layout(lambda v: v["pages"][0]["pieces"][0]["place"].update(x=0, span=13))),
 ("m-step-order-zero", "build-steps", "order counts from 1", True, steps(lambda v: v[0].update(order=0))),
]
print("id\tpage\tclaim\tdoc_says_refused\tchecker_refused\texit\terror_lines\tagree\tat")
for cid, page, claim, expect, plant in CASES:
    d = OUT / cid
    shutil.rmtree(d, ignore_errors=True); shutil.copytree(SRC, d)
    plant(d)
    r = subprocess.run([BIN, str(d)], capture_output=True, text=True)
    lines = [l for l in r.stdout.splitlines() if l.strip() and "Fix:" in l]
    where = "; ".join(sorted({":".join(l.split(": ")[0].split(":")[:1] + l.split(": ")[0].split(":")[2:]) for l in lines}))[:90]
    refused = r.returncode == 1
    print(f"{cid}\t{page}\t{claim}\t{'yes' if expect else 'no'}\t{'yes' if refused else 'no'}\t{r.returncode}\t{len(lines)}\t{'yes' if expect == refused else 'NO'}\t{where}")
