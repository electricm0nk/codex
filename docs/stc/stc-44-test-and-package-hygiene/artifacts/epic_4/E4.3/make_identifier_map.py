#!/usr/bin/env python3
"""Write artifacts/epic_4/identifier-map.tsv (E4.3, wave 1): every tagged file and folder name, and every
tagged code name, fixture id and fixture label, with its new name by function.

Run from the repo root on the pre-change tree. Rows:
  kind   file | dir | token
  old    repo path (file, dir) or the exact token
  new    repo path or token
  reason one line: what the thing does

Refuses to write when any new name already exists (as a path, or as a token anywhere in tracked files).
"""
import re, subprocess, sys
from pathlib import Path

OUT = Path(sys.argv[1])


def git(*a):
    return subprocess.run(["git", *a], capture_output=True, text=True, check=True).stdout


files = [f for f in git("ls-files").splitlines() if not f.startswith(("docs/", "archived-tests/"))]
rows = []

# 1. Rules-core fixtures: the package tag is one underscore segment; the rest of the name says what it holds.
for f in files:
    p = Path(f)
    if p.parent.as_posix() != "tests/fixtures/rules_core":
        continue
    m = re.match(r"^(pf1_.*?)_sd\d+_(.*)$", p.name) or re.match(r"^()sd19_(seam_crb_.*)$", p.name)
    if m:
        new = (m.group(1) + "_" if m.group(1) else "") + m.group(2)
        rows.append(("file", f, (p.parent / new).as_posix(), "rules-core fixture: class, level and feature"))

# 2. Folders and the oracle-harness custom-equipment campaign.
rows += [
    ("dir", "tests/fixtures/sd14", "tests/fixtures/saved_characters", "saved-character roots read by the store tests"),
    ("dir", "tests/fixtures/wire/sd20", "tests/fixtures/wire/parity", "wire-contract parity fixtures"),
    ("dir", "apps/desktop/src-tauri/tests/fixtures/sd41-old-save", "apps/desktop/src-tauri/tests/fixtures/old-save",
     "a character root saved before equipment sets existed"),
]
for suffix in (".pcc", "_combo.pcg", "_items.lst", "_stats.txt.ftl"):
    rows.append(("file", f"scripts/oracle_harness/eqm-fixtures/sd33r6_eqm{suffix}",
                 f"scripts/oracle_harness/eqm-fixtures/custom_eqm{suffix}",
                 "custom-equipment (EQMOD) campaign for the oracle harness and the .pcg import tests"))

# 3. Tokens: code names, fixture ids and fixture labels. Whole-token replacement in living files.
tokens = [
    ("sd18_fighter_neg_control_test", "fighter_neg_control_test", "macro: a fighter does not gain the class's feature"),
    ("sd18_multiclass_neg_control_test", "multiclass_neg_control_test", "macro: a multiclass build does not gain it"),
    ("sd18_boundary_neg_control_test", "boundary_neg_control_test", "macro: one level below does not gain it"),
    ("rows_from_sd18_multiclass_neg_rows", "rows_from_multiclass_neg_rows", "census rows from the multiclass macro"),
    ("rows_from_sd13_progression_macro", "rows_from_progression_macro", "census rows from the progression macro"),
    ("rows_from_sd13_progression_bespoke", "rows_from_progression_bespoke", "census rows from hand-written tests"),
    ("sd14PersistenceMigrationContext", "persistenceMigrationContext", "triage draft: operator's persistence note"),
    ("SD-14 persistence/migration context", "Persistence/migration context", "triage draft: that field's label"),
    ("sd14.fixture.pf1-human-fighter-level1", "fixture.pf1-human-fighter-level1", "saved-character fixture id"),
    ("sd20_boundary_contract_parity", "boundary_contract_parity", "wire parity fixture case id"),
    ("sd20_tabletop_readiness_human_fighter_level_1", "tabletop_readiness_human_fighter_level_1",
     "wire parity fixture case id"),
    ("sd20-epic-seam-v1", "parity-seam-v1", "wire parity fixture shape tag (no reader)"),
    ("sd19_seam_crb_fixtures", "seam_crb_fixtures", "source label passed to the LST parsers in a test"),
    ("sd33r6_eqm", "custom_eqm", "stem of the custom-equipment campaign files"),
    ("SD33R6", "CUSTOMEQM","custom-equipment campaign: SOURCESHORT and item-name prefix"),
    ("SD33 R6 EQM Test", "Custom EQM Test", "custom-equipment campaign: CAMPAIGN and KEY"),
    ("SD-33 Remediation Wave 6 EQM Test", "Custom EQM Test", "custom-equipment campaign: SOURCELONG"),
    ("sd-33-r5-eqm", "custom-eqm", "PLAYERNAME of the oracle-harness .pcg fixtures"),
    ("sd-33-r6-eqm", "custom-eqm", "PLAYERNAME of the custom-equipment .pcg fixture"),
    ("sd41-old-save", "old-save", "a character root saved before equipment sets existed"),
]
rows += [("token", o, n, r) for o, n, r in tokens]

# Character ids inside rules-core fixtures: pf1-crb-...-sdNN-... -> the same id without the tag.
ids = set(re.findall(r"pf1-crb-[a-z0-9-]*-sd\d+-[a-z0-9-]+",
                     git("grep", "-h", "-o", "-E", r"pf1-crb-[a-z0-9-]*-sd[0-9]+-[a-z0-9-]+", "--", ".",
                         ":!docs", ":!archived-tests")))
for i in sorted(ids):
    rows.append(("token", i, re.sub(r"-sd\d+-", "-", i), "rules-core fixture character id"))

# Collision checks.
existing = set(files) | {Path(f).parent.as_posix() for f in files}
bad = [r for r in rows if r[0] in ("file", "dir") and r[2] in existing]
news = [r[2] for r in rows if r[0] in ("file", "dir")]
bad += [r for r in rows if r[0] in ("file", "dir") and news.count(r[2]) > 1]
corpus = []
for f in files:
    try:
        corpus.append((f, Path(f).read_text()))
    except (UnicodeDecodeError, IsADirectoryError, FileNotFoundError):
        pass
for kind, old, new, _ in rows:
    # Reviewed, not collisions: two .pcg fixtures share one PLAYERNAME; one campaign name; `old-save` and
    # `boundary_contract_parity` already appear as prose words and as the fixture file's own stem.
    if kind == "token" and new not in {"custom-eqm", "Custom EQM Test", "old-save", "boundary_contract_parity"}:
        rx = re.compile(r"(?<![A-Za-z0-9_.\-])" + re.escape(new) + r"(?![A-Za-z0-9_\-])")
        hit = [f for f, t in corpus if new in t and rx.search(t)]
        if hit:
            bad.append((kind, old, new, "COLLIDES: " + ",".join(hit[:3])))
if bad:
    sys.exit("collisions:\n" + "\n".join("\t".join(b) for b in bad))
OUT.write_text("kind\told\tnew\treason\n" + "".join("\t".join(r) + "\n" for r in rows))
print(f"rows {len(rows)}: " + ", ".join(f"{k} {sum(r[0] == k for r in rows)}" for k in ("file", "dir", "token")))
