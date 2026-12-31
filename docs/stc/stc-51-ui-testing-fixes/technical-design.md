---
title: STC-51 — technical design
artifact_type: technical-design
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — technical design

Where each change lands, per surface. The evidence is the cycle-0 scout record in `artifacts/cycle_0/scout/` (six
pages). The scouts only read code: no build, no test, no app ran. A line number below is the scout's, at `tranche-51`
as cut; a card reads it again before it writes. Each claim keeps the scout's status: **proven** (read in code or
data), **likely** (inferred), **guess**. A card's first step proves its guess or stops.

## 1. The totals check (E0.1, E0.2, E0.3)

**Today (proven).** `operator_pcg()` returns one file (`crates/codex-ingest/tests/common/operator_samples.rs:38-54`).
Of the two samples only the second has a PCGen export, so the first sample was never compared. `run.sh --operator`
exports one file (`scripts/oracle_harness/pcg_import_parity/run.sh:45-52`). The operator gates print their
differences and never fail on them (`crates/codex-ingest/tests/pcg_import_parity.rs:958-962`;
`apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs:1175-1177`). The export template lacks the skill points
left and the languages (`grep -n -i -E 'SKILLPOINT|LANGUAGE' scripts/oracle_harness/*.ftl scripts/oracle_harness/pcg_import_parity/*.ftl`
prints nothing).

**Design.**

- **Every operator sample.** A new selection returns every top-level `.pcg` in the samples folder, sorted;
  `$CODEX_OPERATOR_PCG` narrows it to one. Each gate loops over the list and labels each build `operator-<n>` by
  sorted place. No name is printed. A sample with no PCGen export fails. An absent samples folder (as in CI) still
  prints SKIPPED. `run.sh --operator` exports every sample.
- **Exports.** E0.3 makes a fresh PCGen export of every sample on this host. The exports stay in the outbox beside
  their samples. The template gains two keys (E0.2, PCGen tokens `SKILLPOINTS.UNUSED` and `LANGUAGES`). A key is
  compared only where an export holds it, so the committed exports and values files are not made again.
- **The open-work list.** Each sample has its own list in the outbox, beside its export, keyed by its `operator-<n>`
  label. A difference that the list does not hold fails by name. A listed row that is no longer measured fails.
- **Marks.** A row stands only as `ruled` (with a section sign) or as `codex-rule` (naming a Codex rule of
  `decisions.md`, such as CR-1 of D-5). **Every other mark is open work**: `fixable`, `oracle-departs`,
  `desktop-computes`, and an old `codex-rule` row that names no rule. An open row is printed with a count per sample
  and does not pass. The open-row count per sample goes on the board. Open question Q-6 asks whether the old
  `codex-rule`, `oracle-departs` and `desktop-computes` rows stand; until it is answered they are open work.
- **Attack sets.** A weapon whose export holds only `TOTALHIT=+20/+15/+10` is compared attack by attack.
- **Where it runs.** Every operator run is forced onto this host with `RUN_TESTS_GUESTS=` (D-13).

**Proof it is not too narrow.** E0.3's first run must fail on the first sample's Armor Class (29 against 26). If it
passes, the gate is wrong and the card stops.

## 2. The import mapping (E1.1 to E1.4)

All four cards write `crates/codex-ingest/src/pcg_import/map.rs`, one after another (serial-files table).

- **E1.1, an item's own eqmods (likely).** `customised()` turns every `+N` eqmod on a line into an applied modifier
  (`map.rs:1531-1541`). PCGen writes a base item's own eqmods into the line's CUSTOMIZATION, so the Celestial Armor
  line repeats the record's list; the engine adds the +3 a second time as "<label> enhancement". 9 + 3 = 12 against
  9; 26 + 3 = 29 (scout `import-totals-check.md` finding 9). The fix: an eqmod that the base record already holds is
  not attached again. The compare strips `|param` and `&pipe;`.
- **E1.2, stock lines (proven).** Every TEMPLATESAPPLIED line is a custom feat by rule (`map.rs:116-117`). The
  importer strips only the old ` ~ Trait` suffix (`map.rs:1251`). `ABILITY:Favored Class` is never read
  (`map.rs:1124`). The fix lands each kind as what it is: a template with a record or a bookkeeping name makes no
  record; a trait keyed `Trait ~ <name>` is the selected trait with its skill pick; the favored class is saved;
  placeholders make no record; the region goes to the biography's Region line; the charged item's charges are a
  property. The gnome knowledge choice stays custom (no data holds it). `docs/architecture/pcg-import.md` changes in
  the same commit, because a test reads its MAPPING rows.
- **E1.3, GM awards (proven cause, likely path).** The lost 2 Constitution is `+1 CON Score Bonus|APPLIEDTO:,`, taken
  twice. The line falls to a custom feat, because the pool-pick step reads only class-feature options and the pick
  helper hard-codes that sub-tab (`map.rs:819-829`). The fix lands each award as a pick of the Misc sub-tab's
  `gm_awards` pool, once per time taken. First step: prove on the engine's explanation rows that such a pick moves
  the ability score, hit points and the save.
- **E1.4, skill points left (guess).** Nothing reads `SKILLSREMAINING`, `SKILLSGAINED` or `SKILLPOOL`, and by hand
  the sheet's formula gives 0 for both samples. The leftover points Codex shows come from an input not seen yet. First step: compare the saved
  skill allocations, grants and available/spent from the E0.3 receipt with the file. The fix never reads
  `SKILLSREMAINING` (ruling 2: the total decides).

## 3. Attack lines and the estoc (E2.1, E2.2, E2.3)

- **E2.1, screen (proven).** The engine computes every attack (`combat.weapon_iterative_attack.<line>.<n>`) and the
  range bands (`combat.weapon_range_band.<line>.<n>`). The Weapons tab's Attack cell shows the first value only
  (`apps/desktop/src/characterHub/weaponsTabModel.ts:213`); the Attack panel's Melee and Ranged tiles are single
  numbers (`apps/desktop/src/characterHub/panels/CombatPanels.tsx:86-92`). The change is in the screen models only;
  no number is computed in TypeScript. Band words follow D-4. Open guess: an imported copy may lack its iterative rows;
  the E0.3 receipt says.
- **E2.2, engine (proven).** No engine code reads the wield-category chain, and the variable that switches the estoc
  has no contributions (scout `attack-lines.md` finding 7). The fix is generic: it reads the weapon record's own
  wield-category chain against the character's Exotic Weapon Proficiency pick, not the weapon's name. With the pick,
  the estoc is one-handed (Strength x1) and takes finesse; with Slashing Grace on it, Dexterity replaces Strength on
  damage (CR-1, D-5). Files: `src/rules_core/damage_total.rs`, `src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs`,
  `src/rules_core/pilot_compute_corpus.rs`, `src/rules_core/feat_effects.rs`. Q-4 and Q-5 shape its reach.
- **E2.3, pick lists (proven).** Every weapon feat offers the same 106 core-table rows, without Estoc
  (`python3 -c "import json;d=json.load(open('data/rules_tables/crb/weapon_tables/WEAPON_TABLE.json'));print(len(d['rows']), any(r['key']=='Estoc' for r in d['rows']))"`).
  The level-up pick saves a chooser feat with no target, and the backend guard accepts it. The list becomes per feat
  and per character: a command with arguments in `apps/desktop/src-tauri/src/feat_catalog.rs`, registered in
  `apps/desktop/src-tauri/src/main.rs`. The save refuses a chooser feat with no target, or a target off its list.
  Open: where the per-feat list rule comes from (PCGen's CHOOSE lines are not in the Codex feat records).

## 4. The Load list (E3.1, E3.2, E3.3)

- **Today (proven).** The Load screen builds two lists. Pack rows sit below core rows in their own section, with
  their own Open button, and never set the selection (`apps/desktop/src/characterHub/LoadCharacterScreen.tsx:285-313`).
  Every row action goes to a core command that looks only under the characters root.
- **Hazard (proven).** A pack id sent to the core delete returns `ok: true` for a missing folder
  (`apps/desktop/src-tauri/src/character_hub.rs:8955-8960`): the screen would say "Deleted" and keep the file. So a
  pack row gets its own delete command and never reaches the core one.
- **Design.** One list, merged by a pure function, keyed by kind and id, newest first, one date format. Load keeps the
  pack screen route. Delete, Clone, Export and Import get pack commands beside the core ones in
  `apps/desktop/src-tauri/src/packs/character.rs` (level 1; one set of commands is level 2). The screen re-reads the
  pack list after a pack action. `character_hub.rs` is not written. Q-7 asks whether pack rows follow the landing's
  rule set; until answered they show under every rule set, as today.
- **E3.3.** `pack-differences.md` (new) lists each place the code treats a pack apart, with file, line, level and the
  card that closes it. The scout's table is the start (`artifacts/cycle_0/scout/pack-list-and-waiting-cards.md`).

## 5. Languages on the screen (E4.1)

The Biography tab is inline in `apps/desktop/src/characterHub/CharacterSheet.tsx`; it has no languages field. The cut
text is the one-line input (likely). The design: one new component (new: `apps/desktop/src/characterHub/LanguagesField.tsx`), a
wrapping text area used in the Skills panel and the Biography tab. Its commit refreshes the engine records
the way the biography blur does, so the other place updates without a reopen. The text "+N bonus language slot (not
yet selectable)" goes, as STC-40 decided and never carried out.

## 6. The print (E5.1 to E5.4)

All four cards write `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs`, in order.

- **E5.1, feat text (proven).** The print joins a feat to its text by label
  (`apps/desktop/src-tauri/src/print/blocks/feats.rs:67`). The two converted rules are labelled "Combat Expertise
  (AC)" and "chosen weapon damage", so no line matches. The join moves to the rule id. The existing test repeats the
  label join, so it passes on a miss; it moves to the rule id too. The skills "Total" is a caption at
  `apps/desktop/src-tauri/resources/print/looks/skills.typ:60`, not a sum; it goes.
- **E5.2, box fit (proven).** The Attack box is 1.1 cm wide and the weapons Attack column 0.95 cm. A string wider
  than a fixed box gives no warning. The fit is reported through the look's metadata
  (`apps/desktop/src-tauri/src/print/typst.rs:251`), and a test prints a character with base attack +16 or more (four
  values). Band words follow D-4.
- **E5.3, weapons by page (proven).** "In hand" is the weapon row's `in_hand` flag: equipped copies, Unarmed,
  natural and class-feature attacks. Page 1 keeps those; every other weapon goes to a new "Other Weapons" block on
  page 2. A print-only block id needs its entry in `apps/desktop/src/characterHub/sheetLayout.ts`. Q-2 and Q-3 shape
  it.
- **E5.4, languages to Bio (proven).** One placed line moves from the sheet list to the Bio list
  (`apps/desktop/src-tauri/src/print/layout/pf1e.rs:27`), plus its pins. The Bio box is off by default; Q-1.

## 7. Waiting cards (E6.1, E6.2, E6.3)

- **E6.1 (CODEX-424).** The labels come from each `book.json`'s `campaign` field through a generated
  `apps/desktop/src/bookLabels.ts` (new), written by `scripts/book_registry.py`; its `--check` runs in
  `scripts/verify.sh`, so the block cannot go stale. Five screens, not three. The spell filter comes from the books
  served.
- **E6.2 (CODEX-143).** The engine rule landed (`git merge-base --is-ancestor c8d16b51756 HEAD`). Only the fighter row
  is open. Likely cause: the check resets every copy before weighing (`crates/codex-ingest/tests/pcg_import_parity.rs:392`).
- **E6.3 (CODEX-135).** A `marks` shape in the form map, drawn by the form fill, checked against the page, with the
  rules version 1.2. Fully additive. Only the example form; the pack is "Pack A".

## 8. Speed after a character is loaded (E0.4, E7.1 to E7.7)

**What the scout found (no time measured).** Only the active tab is mounted, so each tab's on-mount commands run on
every visit. Almost every command is sync, on the main thread (201 sync against 8 async:
`grep -rn -c '#\[tauri::command\]' apps/desktop/src-tauri/src | awk -F: '{s+=$2} END{print s}'`). Biography runs the
whole sheet compute to read four saved fields. Opening a character computes the sheet twice; a gear write three times.
Book data loads once per app run, not per call.

**The tab-switch measure (E0.4).**

- **Screen side.** The probe (`apps/desktop/src/testSupport/uiProbe.ts`) wraps the one internal call every command
  goes through and records each command's start and end. A new step clicks a tab and waits for the settled screen:
  the tab is selected, no command is pending, no "Loading" text shows. It records milliseconds from click to settle,
  and the milliseconds of each command inside. The rows live in a spec file of their own (new: `apps/desktop/scripts/ui-smoke/tab-timing.json`); `run.mjs` gets a `--spec` argument, so the card does not touch `spec.json`.
- **Engine side.** An ignored release-profile test, `apps/desktop/src-tauri/src/tab_command_timing.rs` (new), calls
  each tab's root function on a committed character and prints its engine time.
- **The split.** The receipt says which share is engine, which is command transport and which is screen.
- **Characters.** A committed character and the default character; on this host also both operator samples, read
  from a path in an environment variable (no committed row holds their path).
- **Limits of the measure.** The screen tests run a dev build at opt-level 2, and the probe resolves about 150 ms
  (scout `performance.md` finding 11; an estimate from the debounce, not measured). The receipt states both and
  promises no number for the alpha.

**The fixes, in order.** E7.1 Biography reads its rest text from the saved file. E7.2 one sheet compute on open, one
reload per gear write. E7.3 static catalogs once per app run. E7.4 the tab and sheet-write commands become async. E7.5
the held set once per compute, and the always-read rules cut down (CODEX-411, CODEX-412). E7.6 a per-saved-state
cache, only if the re-measure still needs it. E7.7 the limit goes into the package's check (D-7).
