"""Builds item-spell-token-map.tsv: the SPELLS tokens the pinned PCGen line states and our record lacks or holds redacted.

Run from the repo root after `eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"`:
    python3 -I docs/stc/stc-45-abilities-feedback/artifacts/epic_8/E8.5/make_item_spell_token_map.py
A deity or place term (`src/rules_core/pi_screening.rs` PI_BLACKLIST_TERMS) and a redacted record name are
written as `[redacted PI]`, as the record's own stamps already say.
"""
import csv, json, os, re, sys
from pathlib import Path

here = Path(__file__).resolve().parent
census = here.parent / "item-spells.tsv"
oracle = os.environ["PCGEN_CORPUS_ROOT"]
terms = sorted(set(re.findall(r'"([^"]+)"', Path("src/rules_core/pi_screening.rs").read_text().split("PI_BLACKLIST_TERMS: &[", 1)[1].split("];", 1)[0])) - {"[redacted PI]", "OGL"}, key=len, reverse=True)
pi = re.compile(r"\b(" + "|".join(re.escape(t) for t in terms) + r")\b", re.IGNORECASE)
REDACTED = "[redacted PI]"

rows = [r for r in csv.DictReader(open(census), delimiter="\t") if r["token"] == "SPELLS" and (r["held_in"] == "PCGen line only" or "redacted" in r["spell"])]
out = []
for record_path, pcgen_line in sorted({(r["record"], r["pcgen_line"]) for r in rows}):
    record = json.loads(Path("data/corpus", record_path).read_text())
    held = [t["value"] for t in record["data"].get("raw_tokens") or [] if t["key"] == "SPELLS"]
    lst, number = pcgen_line.replace("$PCGEN_CORPUS_ROOT/", "").rsplit(":", 1)
    line = open(Path(oracle, lst), encoding="utf-8", errors="replace").read().split("\n")[int(number) - 1]
    redacted = [t for t in held if t == REDACTED]
    for field in line.split("\t")[1:]:
        if not field.startswith("SPELLS:"):
            continue
        value = field[len("SPELLS:"):]
        if value in held:
            continue
        parts = value.split("|")
        # A record whose name was redacted (its stamp, or the neutral name the redaction gives it).
        if "name" in (record.get("pi_field") or "") or record["data"].get("name", "").startswith("Codex-Named Unit"):
            parts[0] = REDACTED
        new = pi.sub(REDACTED, "|".join(parts))
        if new in held:
            continue
        old = redacted.pop(0) if redacted else ""
        out.append([record_path, "SPELLS", old, new, pcgen_line])
w = csv.writer(open(here / "item-spell-token-map.tsv", "w", newline=""), delimiter="\t", lineterminator="\n")
w.writerow(["record", "key", "old_value", "new_value", "pcgen_line"])
w.writerows(out)
print(f"map rows {len(out)}; records {len({r[0] for r in out})}")
