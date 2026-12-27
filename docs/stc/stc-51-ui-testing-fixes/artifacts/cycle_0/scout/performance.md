# Scout record: speed after a character is loaded

Cycle 0 of STC-51, 2026-12-27. Read-only pass: no build, no test and no app was run, so **no time was measured**.
Each claim has a status (proven, likely, guess) and its evidence.
Scope source: `docs/stc/stc-51-intake.md` (item 11, answer 3, CODEX-150, CODEX-411, CODEX-412).

## Findings

1. **Proven.** Only the active tab is mounted. Every tab switch unmounts the old panel and mounts the new one, so each
   panel's on-mount commands run again on every visit. The Abilities sub-tabs work the same way.
   Evidence: `apps/desktop/src/characterHub/CharacterSheet.tsx:4689`, `:4670`; `apps/desktop/src/characterHub/AbilitiesTab.tsx:43`.
2. **Proven.** What each tab calls when it opens (Pathfinder sheet):
   - Weapons, Defense, Pets, Custom, Notes: no command.
   - Gear: the held-equipment list (sync) and the equipment catalog (kept once per app run); a click on a gear row
     calls the gear description (async), which recomputes the whole sheet.
   - Spells: the whole spell list on every open (sync), the class spell levels (sync), the progression ledger (async:
     one base compute per character level, plus a full feat catalog build).
   - Abilities: Feats calls the feat list (sync; rebuilds the all-book catalog every open); Traits calls the trait
     list and the ability options; Racial, Archetype, Background and Misc call the ability options; Class Features
     calls them twice.
   - Actions: two class-feature description lists (sync; each clones a whole static list).
   - Biography: the rest text (sync), which runs the WHOLE sheet compute.
   Evidence: `CharacterSheet.tsx:1071-1090`, `:1102-1128`, `:1131`, `:2241-2270`, `:2333`, `:2490`;
   `AbilitySubTab.tsx:231-246`; `RestText.tsx:37`; `GearScreen.tsx:135-149`, `:923-937`, `:953-975`;
   `apps/desktop/src-tauri/src/character_ledger.rs:858-869`; `feat_catalog.rs:409-425`, `:483-511`;
   `class_feature_descriptions.rs:281-283`.
3. **Proven.** The Biography tab recomputes the whole sheet every time it opens, on the main thread, only to read the
   class summary, the race id, the game system and the alternate-trait keys. All four are in the saved file.
   Evidence: `apps/desktop/src-tauri/src/print/blocks/rest.rs:67-77`, `:37-53`.
4. **Proven.** Almost every command is sync and runs on the main thread, so the window cannot paint or take a click
   while one runs. The repo's own comments give this reason for the two it moved.
   Evidence: `grep -rn -c '#\[tauri::command\]' apps/desktop/src-tauri/src | awk -F: '{s+=$2} END{print s}'` -> 201;
   the same with `(async)` -> 8; `character_hub.rs:7131-7133`, `:8228-8230`, `:3047-3048`.
5. **Likely.** Opening a character computes the whole sheet twice: once in the Load screen, then again when the sheet
   mounts, though it was handed that detail. Both run sync. CODEX-139 timed one sheet load at 3 to 4 s in a release
   build (quoted from the CODEX-150 description, not re-measured). A guess: a tab click in the first seconds after
   opening waits behind the second compute.
   Evidence: `LoadCharacterScreen.tsx:434`; `CharacterSheet.tsx:2882-2926`.
6. **Proven.** A gear write costs three whole-sheet computes: the write, a republish from disk, then a refresh with no
   argument. The third is redundant. Sell does the same.
   Evidence: `CharacterSheet.tsx:3542-3556`, `:3576-3577`, `:3411-3431`, `:3869-3871`.
7. **Proven.** Book data and sheet rules are NOT read from disk on every call: each is loaded once per app run. The
   book count costs the first load once, then shows per call only through the size of the in-memory package a compute
   walks. What is read per call is the character's own small save files.
   Evidence: `apps/desktop/src-tauri/src/corpus_fixtures.rs:164-167`; `character_hub.rs:898-910`. Sizes:
   `ls data/corpus | wc -l` -> 179; `find data/sheet_rules -type f | wc -l` -> 77862; `du -sh data/sheet_rules` -> 382M.
8. **Likely (CODEX-411).** The held set is built again by many engine readers within one sheet compute; production
   call sites outside `sheet_rule.rs` are spread over about 20 files (the count includes test code in those files).
   Evidence: `grep -rn -E '\b(held_set|render_sheet|render_held_unprinted)\(' src apps/desktop/src-tauri/src --include=*.rs | grep -v src/rules_core/sheet_rule.rs | awk -F: '{print $1}' | sort | uniq -c`;
   `src/rules_core/ability_budget.rs:383-386`.
9. **Proven (CODEX-412).** The fact-granted index exists, and its `always` bucket is read for every character. The
   figure 1,371 was not re-derived. Evidence: `src/rules_core/sheet_rule.rs:2916-2968`.
10. **Proven.** None of the three cards has a comment. CODEX-411 and CODEX-412 carry `STC-50-todo`; CODEX-150 carries
    `next-package-intake`. Evidence: the YouTrack issue read of each.
11. **Proven.** No timing hook exists in the app or the screen tests. The screen-test spec has no timing step; it uses
    fixed waits. The probe's snapshot carries a time stamp set after a debounced observer (about 150 ms). The probe
    runs only in dev builds, and the screen tests run a dev profile at opt-level 2, not the release alpha.
    Evidence: `apps/desktop/scripts/ui-smoke/run.mjs:661-690`, `:694`, `:1085-1089`;
    `apps/desktop/src/testSupport/uiProbe.ts:14`, `:299`; `grep -rn -E 'Instant::now' apps/desktop/src-tauri/src`.
12. **Likely.** The cheapest honest measure is in the existing screen-test harness: wrap the one internal call every
    command goes through, in the probe, and record each command's start and end; add a step that clicks a tab, waits
    until the tab is selected, no command is pending and no "Loading" text shows, and records the time. For a
    release-profile engine figure, an ignored Rust test calls each tab's root function on a committed character.
    Evidence: `grep -rn -E "from '@tauri-apps/api/core'" apps/desktop/src --include=*.ts --include=*.tsx | grep -v test | wc -l` -> 95;
    `character_hub.rs:3132`; `abilities.rs:274`; `character_ledger.rs:858`; `print/blocks/rest.rs:67`.
13. **Likely.** Moving the compute commands off the main thread is safe for the engine's per-compute state: every hold
    found is thread-local, and the book data is in once-cells. The risk it creates: two commands at once on one save.
    Evidence: `grep -rn 'thread_local!' src apps/desktop/src-tauri/src` (3 holds);
    `src/rules_core/encumbrance.rs:317-343`; `src/rules_core/pilot_compute/class_shared_core.rs:1817-1830`;
    `src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs:2884-2897`.
14. **Guess.** Part of the switch is screen work: a tab change re-renders the whole sheet component, which derives its
    panels from the explanation rows on every render. Only the measure can say how big this share is.
    Evidence: `wc -l apps/desktop/src/characterHub/CharacterSheet.tsx` -> 4832; tab state at line 2637.

## Intake corrections

1. Item 11 note says each tab asks the engine for the whole sheet again. No tab calls the sheet load when it opens.
   The whole sheet is computed twice on open and three times per gear write. Per tab, a whole-sheet compute comes only
   from Biography and from a click on a gear row. Spells recomputes the base once per level; Class Features builds one
   held set per level. The other tabs re-fetch whole catalogs on every visit.
2. Item 11 note links the slowness to the book count growing. Book data is loaded once per app run, not per call.
   The figure 51 was not re-derived.
3. The intake names no main-thread cause beyond CODEX-150's move command. Almost every command is sync, the sheet load
   among them.

## Unknowns

- No time was measured. How the 10 s splits between engine, transport of big catalog payloads and screen re-render
  is the measure card's job.
- Whether the operator's slow switches fall in the first seconds after opening or happen at any time.
- The payload size of the spell, feat and class-feature lists per call.
- Whether the held-equipment list runs an engine compute (its body was not read).
- Whether the Gear tab's one-time move writes on every Gear visit for a character with loose carried items.
- Whether rule packs change the static catalogs at run time, which a once-cache would have to clear on.
- Whether the release build ships the sheet rules the way the dev build reads them (`character_hub.rs:904-908`); this
  decides whether the first-load cost differs between the alpha and the screen-test build.
