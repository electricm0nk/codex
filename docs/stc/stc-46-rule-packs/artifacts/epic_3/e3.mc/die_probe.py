"""Do the pack checker and the formula-sheet engine agree on where a die may stand? One planted die per formula
field, in a copy of the example pack; the checker binary and the engine's pack_rows both read each copy.
Run: python3 -I die_probe.py <example pack> <expected rows file> <built codex-pack-check> <built engine runner> <scratch>"""
import json, shutil, subprocess, sys
from pathlib import Path
SRC, ROWS, CHECK, ENGINE, OUT = Path(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4], Path(sys.argv[5])

def edit(member, fn):
    def plant(d):
        v = json.loads((d / member).read_text()); fn(v); (d / member).write_text(json.dumps(v, indent=2))
    return plant
def effect(**f):  # an effect on a record the sample character picks, so the engine reads it
    def fn(v):
        r = next(r for r in v if r["name"] == "Lamplighter")
        r["effects"] = [dict({"target": "Guard", "op": "add", "value": 1}, **f)]
    return edit("calling.json", fn)
def derived(name, **f):
    return edit("derived_value.json", lambda v: next(r for r in v if r["name"] == name).update(**f))

# (id, the field, the planted text, plant)
CASES = [
 ("base", "none (the example pack as it is)", "", lambda d: None),
 ("effect-control", "an effect with value, when, cap, minimum and no die", "GRT / WIT > 1 / 20 / 1", effect(value="GRT", when="WIT > 1", cap="20", minimum="1")),
 ("die-derived-formula", "formula of a derived_value (top level)", "d20 + NRV", derived("Guard", formula="d20 + NRV")),
 ("die-effect-when", "when of an effect", "d20 >= GRT", effect(when="d20 >= GRT")),
 ("die-effect-value", "value of an effect", "d6 + 1", effect(value="d6 + 1")),
 ("die-effect-cap", "cap of an effect", "d6 + 1", effect(cap="d6 + 1")),
 ("die-effect-minimum", "minimum of an effect", "d6 + 1", effect(minimum="d6 + 1")),
 ("die-track-max", "max of a track", "d6 + GRT", edit("track.json", lambda v: v[0].update(max="d6 + GRT"))),
 ("die-container-slots", "slots of a slot_container", "d6 + 1", edit("slot_container.json", lambda v: v[0].update(slots="d6 + 1"))),
]
print("id\tfield\tplanted\tchecker_refused\tchecker_fix_lines\tengine_rows\tengine_error_lines\tengine_refused\tagree\tengine_says")
for cid, field, text, plant in CASES:
    d = OUT / cid
    shutil.rmtree(d, ignore_errors=True); shutil.copytree(SRC, d)
    plant(d)
    c = subprocess.run([CHECK, str(d)], capture_output=True, text=True)
    fix = sum(1 for l in c.stdout.splitlines() if "Fix:" in l)
    rows, errs, says = subprocess.run([ENGINE, str(d), ROWS], capture_output=True, text=True, check=True).stdout.rstrip("\n").split("\t")
    cr, er = c.returncode == 1, int(errs) > 0
    assert c.returncode in (0, 1), c.returncode
    print(f"{cid}\t{field}\t{text}\t{'yes' if cr else 'no'}\t{fix}\t{rows}\t{errs}\t{'yes' if er else 'no'}\t{'yes' if cr == er else 'NO'}\t{says}")
