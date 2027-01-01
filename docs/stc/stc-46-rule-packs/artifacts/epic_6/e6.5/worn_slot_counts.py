"""Counts only: can a Pack A build step make a character wear a slotted record? Run inside Pack A's src/:
    python3 -I worn_slot_counts.py <pack src folder>
Prints counts; no record name, text or number of the pack."""
import glob, json, sys
from pathlib import Path

src = Path(sys.argv[1])
records = []
for f in sorted(src.glob("*.json")):
    if f.name != "MANIFEST.json":
        data = json.loads(f.read_text())
        records += data if isinstance(data, list) else []
steps = [r for r in records if r.get("kind") == "creation_step"]
pieces = [p for s in steps for p in s.get("pieces", [])]
picks = [p for p in pieces if p.get("piece") == "pick_list"]
def kinds(p):
    f = p.get("from")
    return {f.get("kind")} if isinstance(f, dict) else {x.get("kind") for x in f or []}
slotted = [r for r in records if isinstance(r.get("slot"), str)]
slotted_kinds = {r.get("kind") for r in slotted}
priced_slotted = [r for r in slotted if isinstance(r.get("price"), (int, float)) and not isinstance(r.get("price"), bool)]
money = [p for p in pieces if p.get("piece") == "kit_or_money"]
slots = {r["slot"] for r in slotted}
reads = [r for r in records if r.get("kind") == "derived_value" and isinstance(r.get("formula"), str) and any(s + "." in r["formula"] for s in slots)]
print(f"creation steps: {len(steps)}; pick lists: {len(picks)}; pick lists offering a slotted kind: {sum(1 for p in picks if kinds(p) & slotted_kinds)}")
print(f"slotted records: {len(slotted)}; slotted records with a numeric price (buyable by kit_or_money money): {len(priced_slotted)}")
print(f"kit_or_money pieces: {len(money)}; derived values whose formula reads a worn slot: {len(reads)}")
