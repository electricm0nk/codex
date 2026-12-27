# Scout record: the import totals check

Cycle 0 of STC-51, 2026-12-27. Read-only pass: no build, no test, no export and no app was run. Each claim has a
status (proven, likely, guess) and its evidence. The operator's two samples are outside the repo, in
`$HOME/workspace/outbox/codex/samples`; here they are "the first sample (Skald 8 / Shifter 1)" and "the second sample
(Swashbuckler 10 / Gunslinger 1)". The PCGen data is found through `scripts/pcgen-oracle-pin.env`
(`$PCGEN_REPO_DIR`, `$PCGEN_CORPUS_ROOT`). Scope source: `docs/stc/stc-51-intake.md` (ruling 2, items 2, 3, 9).

## Findings: which samples the check reads (ruling 2)

1. **Proven.** The check reads one operator sample. `operator_pcg()` takes `$CODEX_OPERATOR_PCG` if set; otherwise it
   sorts the top-level `.pcg` files and returns the first that has `parity/<stem>.txt` beside it, or the first by name.
   The second sample sorts first by name and is the only one with an export, so both rules pick it. The first sample
   was never compared.
   Evidence: `crates/codex-ingest/tests/common/operator_samples.rs:38-54`;
   `ls $HOME/workspace/outbox/codex/samples/parity/*.txt` lists one export.
2. **Proven.** The export script exports one operator file: `run.sh --operator` takes `$CODEX_OPERATOR_PCG`, else the
   first `.pcg` that `find -print -quit` returns (directory order). No command in the repo exports every sample.
   Evidence: `scripts/oracle_harness/pcg_import_parity/run.sh:45-52`.
3. **Proven.** Five more places pass silently: (a) a missing sample or export prints SKIPPED and passes, in both
   gates; (b) the desktop operator gate and `import_operator_file` are ignored as slow, so they run only with
   `--ignored`; (c) `scripts/run_tests.sh` sends a run to a test guest first, and a guest has no samples folder, so
   every operator test there prints SKIPPED (force this host with `RUN_TESTS_GUESTS=`); (d) the two operator-file tests
   read only `operator_pcg()`; (e) only `sample_dir_pcgs()` walks every file, and it checks conversion, not totals.
   Evidence: `crates/codex-ingest/tests/pcg_import_parity.rs:945-962`;
   `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs:1157-1177`;
   `apps/desktop/src-tauri/src/import_operator_file.rs:20-27`;
   `crates/codex-ingest/tests/pcg_import_operator_file.rs:52-55`; `scripts/run_tests.sh:30`, `:67-69`.
4. **Likely (the change needed).** Add a function that returns every top-level `.pcg`, sorted (`$CODEX_OPERATOR_PCG`
   narrows it to one). Each gate loops over the list and labels each build `operator-<n>` by sorted place, so no name
   is printed. Where the samples folder holds a `.pcg`, a sample with no export fails; an absent folder (CI) is still
   SKIPPED. `run.sh --operator` loops over every file. Both outbox lists key their rows by build `operator` today.
   Evidence: `awk -F'\t' 'NR>1{print $1}' $HOME/workspace/outbox/codex/samples/parity/explained*.tsv | sort | uniq -c`
   gives only `operator`.

## Findings: how an export is made, and what it holds

5. **Likely.** `run.sh` joins `scripts/oracle_harness/sheet-totals.txt.ftl` (its `.DESC=` lines removed) and
   `pcg-gear.txt.ftl`, then calls `scripts/pcgen-run-character.sh`, which runs the real PCGen as a headless batch
   export. It needs the oracle checkout at the pinned commit, an executable gradle wrapper, java, and the books the
   file names. All four are present on this host (checkout HEAD equals the pin; java is Temurin 25). An agent can make
   the first sample's export with `CODEX_OPERATOR_PCG=<first sample> bash scripts/oracle_harness/pcg_import_parity/run.sh --operator`.
   Not run here. The script header's cost (about 45 s a file, plus as much for the PDF) is an estimate.
   Evidence: `run.sh:17-38`; `scripts/pcgen-run-character.sh:80-82`; `git -C $PCGEN_REPO_DIR rev-parse HEAD` against
   `scripts/pcgen-oracle-pin.env`.
6. **Proven.** The fields the operator's export lacks are mostly an old export, not a template gap. The template has
   held the weapon category, range, base damage, attack count and each attack of a full attack since commit
   `d5f4415be28` (2026-12-03), and the desktop gate compares the range and every later attack. The second sample's
   export is from 2026-11-30. Still missing from the template: skill points left (PCGen token `SKILLPOINTS.UNUSED`) and
   languages (token `LANGUAGES`). Neither gate reads either.
   Evidence: `git log --format='%h %ad %s' --date=short -S'WEAPON.${weap}.RANGE' -- scripts/oracle_harness/sheet-totals.txt.ftl`;
   `grep -c 'RANGE=' scripts/oracle_harness/pcg_import_parity/exports/pf_Rogue.txt` -> 10;
   `grep -n -i -E 'SKILLPOINT|LANGUAGE' scripts/oracle_harness/*.ftl scripts/oracle_harness/pcg_import_parity/*.ftl` -> nothing;
   `pcg_import_parity_desktop.rs:286-292`, `:428`.

## Findings: what the marks do

7. **Proven.** `ruled` is the only mark that lets a difference stand, and its decision must name a section sign. A
   committed list with any other mark panics. In an operator list a row marked fixable, codex-rule, desktop-computes or
   oracle-departs is dropped and explains nothing. Operator differences pass because the operator gate never fails on
   a difference: they are counted and printed only. Neither operator list holds a `ruled` row.
   Evidence: `pcg_import_parity.rs:771-789`, `:846-860`, `:958-962`; `pcg_import_parity_desktop.rs:884-897`, `:1175-1177`;
   `awk -F'\t' 'NR>1{n[$5]++} END{for(k in n) print n[k], k}' $HOME/workspace/outbox/codex/samples/parity/explained_desktop.tsv`.
8. **Likely (the change needed).** Hold operator differences to an open-work list the way the committed gate does
   (`verdict()`, `pcg_import_parity.rs:871-890`): a list per sample in the outbox, beside its export; an unlisted
   difference fails; a listed row no longer measured fails; the row count is printed as open work.

## Findings: item 2 (Armor Class 29 against 26)

9. **Likely.** The armour's own +3 is counted twice. The Celestial Armor record already lists its eqmods, and the
   engine folds the +3 into the record's armour value (6 + 3 = 9; a desktop test pins it). PCGen writes a base item's
   own eqmods into the line's CUSTOMIZATION, so the file's line repeats that list; the player added nothing. The
   importer's `customised()` turns every `+N` eqmod on the line into an applied modifier without checking that the
   record holds it, and the engine adds the +3 again as its own row, labelled "<label> enhancement": the line the
   operator saw. 9 + 3 = 12 and 26 + 3 = 29.
   Evidence: `data/corpus/core_rulebook/equipment/arms_armor/celestial_armor.json` (raw EQMOD tokens);
   `src/rules_core/equipment_effects.rs:863-877`, `:601`, `:750-765`; `src/rules_core/equipment_effects/arms_armor.rs:79-87`;
   `apps/desktop/src-tauri/src/character_hub.rs:15779`; `crates/codex-ingest/src/pcg_import/map.rs:1531-1541`;
   `apps/desktop/src/characterHub/encumbranceTabModel.ts:129-139`; the pinned PCGen file `cr_equip_arms_armor.lst:66`.
10. **Likely.** The helmet (`Bonus AC / Enhancement|+2`) is not the cause: in PCGen it is an armour-type bonus that
    does not stack with the worn armour, and in Codex the helmet has no armour value, so the attached enhancement
    returns nothing. Inferred from the arithmetic; the helmet path was not traced end to end.
    Evidence: the pinned PCGen file `cr_equipmods.lst:165`; `equipment_effects.rs:756`; `map.rs:1542-1554`.
11. **Guess.** `Enhancement Cost|13100` is kept as text although the record holds it, because the held-qualities check
    compares only the last ` ~ ` segment and the `|param` does not match. That would be one of item 3's three "eqmods
    kept as text" lines. Evidence: `map.rs:1555-1558`, `:2603-2614`.
12. **Likely.** The fix should not move the committed characters: their +N armour and shield lines are on plain bases
    whose records list no +N of their own, and the committed difference count is 0.
    Evidence: `cat tests/fixtures/pcg_characters/difference-count.txt` -> 0. Not every base record was checked.

## Findings: item 9 (115 hit points against 126)

13. **Proven.** The 2 Constitution points are the GM award, not a worn item. The file has Constitution 14. The worn
    ioun stone gives +2: the import-side list records Codex 14 and the desktop list Codex 16, so the desktop applies
    it. PCGen's 18 includes `+1 CON Score Bonus` taken twice (`APPLIEDTO:,` is two entries; the record stacks), and
    PCGen's own export prints it with `(2x)`. 14 + 2 + 2 = 18. Codex has 16: 82 rolled + 11 x 3 = 115, and Fortitude
    one lower. The outbox list's reason ("a worn item's enhancement the desktop does not apply") is wrong.
    Evidence: `grep -a -E '^STAT|GM Awards|Pink Rhomboid' <second sample>`; `grep -n 'CON Score' parity/<second sample>.txt`
    (line 378); the pinned PCGen file `cr_abilities.lst:482`; the outbox rows `stat.CON 18 14` and `stat.CON 18 16`.
14. **Likely.** Why the importer loses it: in `read_ability` the line matches no arm, so it becomes a custom feat and a
    pool line. The pool-pick step matches pool lines only against class-feature options; GM awards sit in the Misc
    sub-tab's `gm_awards` pool. Codex holds the rule (`+1 CON Score Bonus`, target ability Con, value 1, repeatable).
    Even a match would give +1: the pick helper hard-codes the class-features sub-tab, and only a pick with a parameter
    choice repeats per APPLIEDTO entry. The sample's other three GM award lines take the same path.
    Evidence: `map.rs:1206-1265`, `:819-829`, `:835-836`, `:917-934`, `:938-942`;
    `data/sheet_rules/core_rulebook/ability/1_con_score_bonus__6aa4ec4db6fe0d14.json`;
    `src/rules_core/ability_budget.rs:1933`; `apps/desktop/src-tauri/src/abilities.rs:788-808`.

## Intake corrections

1. Item 2 note says a "+3 ~ Armor" eqmod was added to an armour whose base holds +3. Nothing was added: the line's
   eqmod list is the base record's own, character for character, and the importer attaches it again.
2. Item 2 note calls the source of the extra 3 a guess. It is traced by reading (record 9 plus an applied +3); the
   helmet guess is ruled out by arithmetic.
3. Items 7 and 8 note says the totals check cannot see a range. That holds only for the stale export of 2026-11-30;
   a fresh export gives the range with no template change.
4. Item 9 note says a row marked `fixable` passes the check. In code a non-`ruled` operator row is dropped; the check
   passes because operator differences are only printed. The fix is in the gate, not in the marks.
5. Item 9 note: the outbox reason for the Constitution row is contradicted by the lists themselves. The lead's guess
   (the GM award taken twice) was right.
6. Item 2 note on which file the check takes is right but incomplete: with no export at all the fallback is the first
   file by name, which is also the second sample; and no command exports every sample.
7. Cross-note for item 4: the second sample's `+1 Skill Rank` award (three skills) goes down the same lost-award path,
   so it can move both the skill totals and the skill points left. Not looked up.

## Unknowns

- Not run: the first sample's PCGen export, and today's Codex values for both samples (the outbox lists date from
  2026-11-19, so some rows may be fixed since).
- Not measured: the value of the "enhancement" row (expected 3). The helmet's option eqmod was not traced end to end.
- Not looked up: the line that drops `Enhancement Cost|13100`.
- Not looked up: whether the engine adds an ability-score bonus from a `gm_awards` pick, end to end; and whether the
  Add Language award would duplicate languages from the LANGUAGE line.
- Needs a ruling: what happens to the old operator rows marked codex-rule, oracle-departs and desktop-computes.
- Not decided by the scout: whether new template keys mean re-exporting the committed exports and the committed
  values files (a long run), or comparing those fields only where an export holds them.
- Not checked: whether the committed characters' values files are made with this same template
  (`scripts/oracle_harness/make_build_characters.py` also reads it).
