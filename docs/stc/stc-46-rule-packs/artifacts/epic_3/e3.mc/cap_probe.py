"""Does a row's parts list account for its value when an effect's cap or minimum binds, or two sets meet?
Prints the Guard row of the example pack's sample character for each planted effect list.
Run: python3 -I cap_probe.py <example pack> <expected rows file> <built engine runner, rows mode> <scratch>"""
import json, shutil, subprocess, sys
from pathlib import Path
SRC, ROWS, ENGINE, OUT = Path(sys.argv[1]), sys.argv[2], sys.argv[3], Path(sys.argv[4])
CASES = [
 ("add", [{"target": "Guard", "op": "add", "value": 5}]),
 ("add-with-cap-that-binds", [{"target": "Guard", "op": "add", "value": 5, "cap": 12}]),
 ("add-with-minimum-that-binds", [{"target": "Guard", "op": "add", "value": -8, "minimum": 6}]),
 ("two-sets", [{"target": "Guard", "op": "set", "value": 3}, {"target": "Guard", "op": "set", "value": 7}]),
]
print("id\tvalue\tparts\tparts_name_the_bound")
for cid, effects in CASES:
    d = OUT / cid
    shutil.rmtree(d, ignore_errors=True); shutil.copytree(SRC, d)
    v = json.loads((d / "calling.json").read_text())
    next(r for r in v if r["name"] == "Lamplighter")["effects"] = effects
    (d / "calling.json").write_text(json.dumps(v, indent=2))
    out = subprocess.run([ENGINE, str(d), ROWS, "Guard"], capture_output=True, text=True, check=True).stdout.strip()
    row = json.loads(out)
    parts = "; ".join(f"{p['label']} {p['value']}" for p in row["parts"])
    bound = "n/a" if cid in ("add",) else ("yes" if any(w in parts for w in ("cap", "minimum")) or cid == "two-sets" and parts.count("=") == 1 else "NO")
    print(f"{cid}\t{row['value']}\t{parts}\t{bound}")
