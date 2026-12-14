---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
artifact_type: content-unit-inventory
date: 2026-12-06
status: authored, not launched — baselines measured 2026-12-06 at b7de7a56a5 unless marked
---

# STC-47 Content-Unit Inventory

What this package counts, with the baseline, the command and the denominator. Every command runs from the repo root of
`tranche-47` at `b7de7a56a5`. `D` is `tests/fixtures/pcg_characters`. `S` is `docs/stc/stc-45-abilities-feedback`. Each
figure that moves a baseline has a second, independent count in §6. Counts use `awk`, not `grep -o`.

## 1. The difference table

The table lists every printed value where the import and PCGen differ. The package takes it to 0, less the ruled rows
(`scope-draft.md` DoD row 1).

| Unit | Baseline | Command | Denominator | Target |
|---|---|---|---|---|
| Difference rows, committed ceiling | 10,735 | `cat $D/difference-count.txt` | all rows of the two committed lists | 0 (ruled rows aside) |
| of those, on the sheet list | 9,352 | `awk 'END{print NR-1}' $D/differences-sheet.tsv` | 10,735 | 0 |
| of those, on the import list | 1,383 | `awk 'END{print NR-1}' $D/differences-import.tsv` | 10,735 | 0 |
| Difference-table rows (STC-45's re-derivation) | 10,735 (9,352 `sheet` + 1,383 `import`) | `awk 'END{print NR-1}' $S/artifacts/epic_1/difference-table.tsv`; per list `awk -F'\t' 'NR>1{n[$6]++} END{for(k in n) print k, n[k]}' $S/artifacts/epic_1/difference-table.tsv` | 10,735 | re-derived at the base by E0.3 |
| Builds that carry a difference | 62 of 62 builds | `awk -F'\t' 'FNR>1{c[$1]=1} END{for(k in c) n++; print n}' $D/differences-sheet.tsv $D/differences-import.tsv` | 62 builds in the two lists | 0 builds |
| Builds, by source | 55 committed folders + 7 PCGen exports (`pf_Cleric`, `pf_Paladin`, `pf_Rogue`, `pf_goldielocks`, `sf_mechanic`, `sf_mechanic_drone`, `sf_soldier`) | `ls -d $D/*/ \| awk 'END{print NR}'`; the 7: `awk -F'\t' 'FNR>1{c[$1]=1} END{for(k in c) if(k ~ /^(pf\|sf)_/) n++; print n}' $D/differences-*.tsv` | 62 | 62 compared |
| Rows on the 7 PCGen exports | 1,202 of 10,735 (`pf_Cleric` 166, `pf_Paladin` 257, `pf_Rogue` 271, `pf_goldielocks` 385, `sf_mechanic` 53, `sf_mechanic_drone` 60, `sf_soldier` 10) | `awk -F'\t' 'FNR>1 && $1 ~ /^(pf\|sf)_/{n++} END{print n}' $D/differences-*.tsv` | 10,735 | 0 |
| Rows on the 55 committed folders | 9,533 of 10,735; per build min 120, max 233 | `awk -F'\t' 'FNR>1 && $1 !~ /^(pf\|sf)_/{n++} END{print n}' $D/differences-*.tsv` | 10,735 | 0 |
| Mechanisms in the table | 72 | `awk -F'\t' 'NR>1{c[$5]++} END{for(k in c) n++; print n}' $S/artifacts/epic_1/difference-table.tsv` | 10,735 rows | each owned by a card (E0.3) |

### 1.1 Split by character

Full per-build counts, most to least: `awk -F'\t' 'FNR>1{c[$1]++} END{for(k in c) print c[k], k}' $D/differences-sheet.tsv $D/differences-import.tsv \| sort -rn`.
The five largest are `pf_goldielocks` 385, `pf_Rogue` 271, `pf_Paladin` 257, `wizard` 233 and `druid` 223. The five
smallest are `ranger` 120, `psychic` 135, `sf_soldier` 10, `sf_mechanic` 53 and `sf_mechanic_drone` 60 (the last three
are the Starfinder exports). The 55 committed folders sit between 120 and 233 rows each. The table's own `character`
column gives the same 62 counts (§6).

### 1.2 Split by kind

"Kind" is the part of the `field` column (lists) or the `value` column (table) before its first dot. Command:
`awk -F'\t' 'FNR>1{split($2,a,"."); k[a[1]]++} END{for(x in k) print k[x], x}' $D/differences-sheet.tsv $D/differences-import.tsv \| sort -rn`.
It prints 42 kinds that sum to 10,735. Denominator: 10,735.

| Kind | Rows | Kind | Rows | Kind | Rows |
|---|---|---|---|---|---|
| skill | 4,593 | ac | 190 | cmd | 20 |
| weapon | 1,154 | load | 177 | move | 16 |
| gear | 1,085 | shield | 156 | cmb | 8 |
| ability | 868 | initiative | 123 | hp | 7 |
| spell | 522 | carried | 118 | theme | 6 |
| spells | 513 | feat | 84 | dr | 6 |
| save | 224 | level | 60 | racial_trait | 4 |
| armor | 219 | stat, sr, spell_failure, armor_check | 59 each | bab | 3 |
| attack | 212 | max_dex | 45 | race, import, credits, class, bulk | 2 each |
| class_feature | 27 | vision | 43 | stamina, resolve, money, kac, eac, acp | 1 each |

The import list holds 25 kinds. `gear` is 1,085 of its 1,383 rows (`awk -F'\t' 'NR>1{split($2,a,"."); if(a[1]=="gear") n++} END{print n}' $D/differences-import.tsv`).
A card reads its own population from E0.3's output, not from this table (`decisions.md` D-9).

## 2. The committed test set

| Unit | Baseline | Command | Denominator | Target |
|---|---|---|---|---|
| Files tracked under `$D` | 172 | `git ls-files $D \| awk 'END{print NR}'` | tracked files | 172 plus the files E4.13i and E4.13g add (builds) |
| of those, in 55 build folders | 166 (55 `.pcg`, 55 `.pdf`, 55 `.txt`, 1 `.md`) | `git ls-files $D \| awk -F/ 'NF==5{n=split($5,a,"."); e[a[n]]++} END{for(k in e) print e[k], k}'` | 172 | 55 `.pcg` import with an empty "Import Errors" section |
| of those, at the top of `$D` | 6 (`builds.tsv`, `named-builds.tsv`, `pcgen-names.tsv`, the two lists, `difference-count.txt`) | `git ls-files $D \| awk -F/ 'NF==4{print $4}'` | 172 | the lists end at 0 rows |
| Committed `.pcg` files | 55 | `ls $D/*/*.pcg \| awk 'END{print NR}'` | 55 folders | every one imports |
| PCGen export files for the 7 exports | 11 (4 `.pdf`, 7 `.txt`) | `git ls-files scripts/oracle_harness/pcg_import_parity/exports \| awk 'END{print NR}'` | 7 builds | unchanged |
| Committed `.pcg` files that name a trait | 0 | `grep -l -i 'trait' $D/*/*.pcg \| awk 'END{print NR}'` | 55 files | see §5 |
| Local sample files (outside the repo) | 38 | `find ~/workspace/outbox/codex/samples -name '*.pcg' \| awk 'END{print NR}'`; the gates read `$CODEX_SAMPLE_DIR`, unset in the authoring shell | 38 files | 38 import; every error line maps to a complete card or an STC-48 book |

## 3. The Starfinder census

The census is `$S/artifacts/epic_6/sf-choice-census.tsv`; E6.MC makes it again inside this package (`artifacts/epic_6/`).
The status is the `verdict` column (column 9). Command for the table:
`awk -F'\t' 'NR>1{n[$9]++} END{for(k in n) print n[k], k}' $S/artifacts/epic_6/sf-choice-census.tsv`. Denominator:
285 rows.

| Status (`verdict`) | Rows | Gap? | Target |
|---|---|---|---|
| `ok` | 192 | no | 219 (192 + the 27 below) |
| `cannot pick` | 26 | yes | 0 |
| `cannot change` | 1 | yes | 0 |
| `no record grants it` | 30 | no (helper records) | 30, unchanged |
| `not a class, theme, race or archetype choice` | 30 | no | 30, unchanged |
| `granted` | 5 | no | 5, unchanged |
| `creation fact` | 1 | no | 1, unchanged |
| all rows | 285 | 27 gap rows | 0 gap rows |

The 27 gap rows (27 of 219 choice rows; 66 of the 285 rows are not choices: 30 + 30 + 5 + 1) split by `kind` and
`verdict` with `awk -F'\t' '$9=="cannot pick"||$9=="cannot change"{print $2}' $S/artifacts/epic_6/sf-choice-census.tsv \| sort \| uniq -c`:

| Kind | Rows | Owner card |
|---|---|---|
| `never offered` | 15 (all the drone race `core:race:drone`) | E6.4a |
| `skill ranks` | 10 (10 classes, one row each) | E6.5 |
| `other` | 1 (the mechanic class) | E6.4a |
| `ability increases` | 1 (`cannot change`, character level) | E6.4b |

Rows that name the drone: 16 of the 27 (`awk -F'\t' '($9=="cannot pick"||$9=="cannot change") && /[Dd]rone/{n++} END{print n}' $S/artifacts/epic_6/sf-choice-census.tsv`).
`GAP_CARDS` in `apps/desktop/src-tauri/src/sf_creation.rs` holds 5 lines today: `skill ranks`, `cannot pick`,
`cannot change`, `gate not enforced`, `count not enforced` (`sed -n 1409,1415p apps/desktop/src-tauri/src/sf_creation.rs \| awk '/^ +\("/{n++} END{print n}'`).
Two of the five hold 0 rows today. Target: 0 lines, so a gap that returns fails the census test (`decisions.md` D-16).

## 4. "Retire in 0.47" lines

| Unit | Baseline | Command | Denominator | Target |
|---|---|---|---|---|
| "retire in 0.47" lines in `scripts` | 16 lines in 4 files (6, 6, 2, 2) | `grep -rn -i "retire in 0.47" --include=*.py --include=*.json scripts \| awk 'END{print NR}'`; files `git grep -l -i "retire in 0.47" -- scripts '*.json' \| awk 'END{print NR}'` | `.py` and `.json` files under `scripts` | 0; every one says 0.48 |
| "retire in 0.47" lines outside `docs/stc` and `docs/retro` | 17 | `git grep -n -i -F 'retire in 0.47' -- . ':!docs/stc' ':!docs/retro' \| awk 'END{print NR}'` | tracked files | 0 |
| "retire in 0.46" lines in the same scope | 2 (the two schema descriptions) | `git grep -n -i -E 'retire in 0\.46' -- . ':!docs/stc' ':!docs/retro' \| awk 'END{print NR}'` | tracked files | 0 |
| Live lines naming a passed or wrong retirement version (DoD row 9's set) | 22 in 7 files | `git grep -n -i -E 'retire in 0\.4[67]\|0\.47 stops\|until 0\.47' -- . ':!docs/stc' ':!docs/retro' \| awk 'END{print NR}'`; files: the same with `-l` | tracked files | 0 |

Per file of the 22 (`git grep -n … \| awk -F: '{c[$1]++} END{for(k in c) print c[k], k}'`):
`scripts/package_name_guard.py` 6, `scripts/package_name_guard_baseline.json` 6, `scripts/release/write_release_manifest.py` 3,
`scripts/tests/test_package_name_guard.py` 3, `docs/architecture/release-pipeline.md` 2,
`schemas/update/channel-index.schema.json` 1, `schemas/update/update-manifest.schema.json` 1.
The scope's first command sees 16 of the 22; card C1 works from the 22 (`decisions.md` D-18).

## 5. Not measured

| Unit | Why not yet | Instrument | Target |
|---|---|---|---|
| Monster classes, kit classes and races with racial hit dice in the pinned PCGen data | the denominator is a ruling of card E0.1 (all publishers or one; names or lines); the oracle checkout is not set in the authoring shell (`PCGEN_CORPUS_ROOT` is empty) | card E0.1 | one committed count with its command, and a re-run that agrees; 3 of them playable (E5) |
| Traits the test set names that our data lacks | the committed set names none (0 of 55 files, §2), so the population is the 38 local samples and the operator file; the samples need `$CODEX_SAMPLE_DIR` | card E0.2, output `missing-traits.tsv` | a committed file; DoD row 1 reads it |
| Rows the wider comparison adds (three shapes it skips today) | the widened comparison does not exist before E0.4 | card E0.4 | each new row owned by a card |
| Time per card | no timing is taken at authoring | card E0.P | a measured projection; no run passes 7 days without a re-plan |

## 6. Second counts (two independent implementations)

| Figure | First count | Second count | Result |
|---|---|---|---|
| 10,735 difference rows | `awk 'END{print NR-1}'` on the three files, as in §1 | `awk -F'\t' 'FNR>1' $D/differences-sheet.tsv $D/differences-import.tsv \| awk 'END{print NR}'` prints 10,735; `wc -l` minus one header per file gives 9,353 − 1 and 1,384 − 1 | agree |
| Rows per character (62) | the two lists, `awk -F'\t' 'FNR>1{print $1}' $D/differences-*.tsv \| sort \| uniq -c` | the table's own column 1, `awk -F'\t' 'NR>1{print $1}' $S/artifacts/epic_1/difference-table.tsv \| sort \| uniq -c` | the two outputs are byte-equal (`cmp`) |
| Rows per kind (42) | the two lists | the table's `value` column | the two outputs are byte-equal (`cmp`) |
| 27 gap rows | `awk` on column 9, §3 | `cut -f9 $S/artifacts/epic_6/sf-choice-census.tsv \| tail -n +2 \| sort \| uniq -c` | agree: 192, 26, 1, 30, 30, 5, 1 |
| 55 committed `.pcg` | `ls $D/*/*.pcg \| awk 'END{print NR}'` | `git ls-files $D \| awk -F/ 'NF==5 && $5 ~ /\.pcg$/' \| awk 'END{print NR}'` | agree (55) |
| 22 retirement lines | `git grep -n … \| awk 'END{print NR}'` | `git grep -c … \| awk -F: '{s+=$2} END{print s}'` | agree (22) |

## 7. What this inventory does not cover

- **The 38 local samples and the operator file.** They sit outside the repo; this shell had `CODEX_SAMPLE_DIR` and
  `CODEX_OPERATOR_PCG` unset, so §2 counts the sample files by their folder and never imports one.
- **The table's rows are STC-45's, re-derived by no run today.** The committed ceiling and the table agree on 10,735
  rows, but a run on the PCGen exports today could differ. Card E0.3 re-derives the table at the base.
- **"Kind" is a field prefix, not a rule.** Two rows of one kind can have different causes; the 72 mechanisms carry
  the cause.
- **No figure here says a value is correct.** Each counts rows. Agreement between two counts proves the counting, not
  that PCGen's number is the right one.
- **Pack A and Pack B.** Not counted here; they belong to `../stc-46-rule-packs/content-unit-inventory.md`.
