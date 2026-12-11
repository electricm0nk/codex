#!/usr/bin/env python3
"""E4.3 wave 3, sub-cause D1 (decisions.md section 22 D-22). Run from the repo root.

No shipping code reads `classified_by_cycle` (data/corpus/*/LICENSE.json), `planned_resolution_bundle`
(data/stubs/*.json) or `bundle` (data/cyberpunk-red/corpus/MANIFEST.json): `git grep` finds only the
generator `crates/codex-ingest/src/bin/gen_book_cache.rs` writing the first, and nothing else. So the
field is removed from the data, edited in place line by line (never regenerated: regeneration destroys
the post-hoc licence fields), and from its generator.

The generator also used the cycle id as the marker of its own pass inside `screening_method_note`
("PASS -- <cycle id> (monster lane)"); the marker becomes "PASS -- (monster lane)" (and companion), the
form wave 2 already left in the data notes, so a re-run still finds and replaces its own pass.

Usage: python3 apply_d1.py [--dry-run]
"""
import re
import subprocess
import sys
from pathlib import Path

FIELDS = re.compile(r'^\s*"(classified_by_cycle|planned_resolution_bundle|bundle)": "[^"]*",?\n$')
NOTE_MARK = re.compile(r"PASS -- [A-Z0-9][A-Za-z0-9.-]* \((monster|companion) lane\)")
GEN = "crates/codex-ingest/src/bin/gen_book_cache.rs"


def edit_json(path):
    lines = Path(path).read_text().splitlines(keepends=True)
    out, removed, notes = [], 0, 0
    for i, line in enumerate(lines):
        m = FIELDS.match(line)
        if m and (m.group(1) != "bundle" or path.endswith("cyberpunk-red/corpus/MANIFEST.json")):
            removed += 1
            # a removed last member leaves the previous line's comma dangling
            if not line.rstrip().endswith(",") and out and out[-1].rstrip().endswith(","):
                out[-1] = out[-1].rstrip()[:-1] + "\n"
            continue
        new, k = NOTE_MARK.subn(lambda m: f"PASS -- ({m.group(1)} lane)", line)
        notes += k
        out.append(new)
    return "".join(out), removed, notes


def edit_gen(text):
    n0 = len(text)
    text, k1 = re.subn(r'\n[ \t]*classified_by_cycle: "[^"]*",', "", text)  # spec rows
    text, k2 = re.subn(r"\n[ \t]*classified_by_cycle: &'static str,", "", text)  # struct fields
    text, k3 = re.subn(r'\n[ \t]*"classified_by_cycle": [^\n]*,', "", text)  # json! keys
    text, k4 = re.subn(r'"PASS -- \{\} \((monster|companion) lane\), \{ingested_at\}',
                       r'"PASS -- (\1 lane), {ingested_at}', text)
    text, k5 = re.subn(r"\n[ \t]*spec\.classified_by_cycle,", "", text)  # the format! argument
    text, k6 = re.subn(r'&format!\("PASS -- \{\} \((monster|companion) lane\)", spec\.classified_by_cycle\)',
                       r'"PASS -- (\1 lane)"', text)
    return text, (k1, k2, k3, k4, k5, k6)


def main():
    dry = "--dry-run" in sys.argv
    files = subprocess.run(["git", "grep", "-l", "-E",
                            '"(classified_by_cycle|planned_resolution_bundle|bundle)"|PASS -- [A-Z0-9]', "--",
                            "data"], capture_output=True, text=True, check=True).stdout.split()
    tot_r = tot_n = 0
    for f in files:
        if not f.endswith(".json"):
            continue
        new, r, n = edit_json(f)
        tot_r += r
        tot_n += n
        if not dry and (r or n):
            Path(f).write_text(new)
    gen, ks = edit_gen(Path(GEN).read_text())
    if not dry:
        Path(GEN).write_text(gen)
    print(f"data fields removed {tot_r}; note markers rewritten {tot_n}; generator edits {ks}")


if __name__ == "__main__":
    main()
