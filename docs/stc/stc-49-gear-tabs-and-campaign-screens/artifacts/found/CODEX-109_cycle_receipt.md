# Cycle receipt: CODEX-109, the in-app checks E6.1 could not run

- **Card ID:** CODEX-109 (found by E6.1, CODEX-72)
- **Status:** complete
- **Base:** `origin/tranche-49` at `f196d8f00c`; branch `stc49/CODEX-109`, worktree `.worktrees/stc49-CODEX-109`
  (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0).
- **What the card asks:** run the app and see (1) the Loadout figure in both themes, at a small and a tall window
  (D-3.4, D-3.6); (2) the menu on each screen (D-15.1, D-15.2); (3) one imported character through the one-time move,
  acceptance row 5 (D-11.1). The results replace the 5 "cannot tell" rows of `artifacts/epic_6/independent-check.md`.
- **Change:** docs only. `artifacts/epic_6/independent-check.md` (the 5 rows, plus D-3.5, which the app
  contradicted; the verdict count; the found-card table; "Does not cover"); `progress.md ## DISCOVERED`; this receipt;
  retro events `docs/retro/events/stc49-codex-109.jsonl`. No code, so no test was written: nothing went red or green.
- **Build scope:** the desktop app, debug profile, built in `$HOME/cargo-target/stc49-CODEX-109` (`cargo build` in
  `apps/desktop/src-tauri`, 9 m 55 s, exit 0; `cargo build --locked -p codex-ingest --bin pcg_import` for the import,
  2 m 29 s, exit 0), at `f196d8f00c`. 2 other cargo processes were running before the build (`pgrep -c -x cargo` = 2),
  so the limit of 3 held. Run with `apps/desktop/.claude/skills/run-desktop/driver.sh launch`
  (`RUN_DESKTOP_AGENT=stc49-CODEX-109`, display :60, isolated app-data root in the session scratchpad,
  `CODEX_UI_PROBE_FILE` / `CODEX_UI_PROBE_CMD_FILE` set so the ui-probe gave each screen's text and control rects).
  Clicks went through the ui-probe command channel (`scripts/ui-smoke/lib/commandChannel.mjs`); native file dialogs by
  `xdotool`, with the keys `run.mjs` uses. The window was resized with `xdotool windowsize`. No test suite, no
  typecheck, no full check (AGENTS.md rule 10; nothing in code changed).

## Results

| Row | Verdict | What was seen |
|---|---|---|
| D-3.4 | **does not hold** | Gear tab, Loadout, imported "Stack Tester". 1920x1200, stat block open (default): figure cut below the hips, the Gear tab's box scrolls. 1920x1200 collapsed: whole figure, lists scroll in their box (holds). 1280x1200 collapsed: cut below the waist. 1280x1200 open: tab row at y 960, no figure on screen. 1024x600 collapsed: no figure on screen. **CODEX-116** |
| D-3.5 | **does not hold** (was "holds" from code) | At 1024x600 the figure does not shrink into view; the tab box scrolls. **CODEX-116** |
| D-3.6 | holds | Dark and light (Options -> Appearance -> Light) at 1920x1200: figure lines, hollow and filled dots, slot table readable in both |
| D-11.1 | holds | Import of `crates/codex-ingest/tests/fixtures/pcg_stacks.pcg` through Load -> Import -> PCGen file: `Imported "Stack Tester".` First Gear open: note "Loose items were put away / Caltrops ×100050: moved to the Stash. / Javelin ×3: moved to the Stash." with Close. Close, Weapons, Gear: no note, Javelin ×3 still "Stash · Not Carried". Close the character, Load again, Gear: no note, nothing moved |
| D-15.1 | holds | "☰ Menu" at x 18, y 18 on 17 screens with the fixed menu, and first in its bar (x 24) on the PF sheet and the campaign sheet: 19 screens, listed in the row. Also 5 screens at 1024x600 |
| D-15.2 | holds | Dropdown left edge = menu's left edge, extends right (landing, PF sheet). 0 overlaps between the menu's rect and any other control's rect on all 19 screens (probe rects); no heading under it on the screenshots |

**Acceptance row 5 (DoD), what moved where:** Caltrops ×100050 and Javelin ×3, both carried in no container, moved to
the Stash; carried weight 39 lb -> 33 lb (the sheet's Carried Weight box). They went to the Stash, not the worn
Backpack, because the engine gives the imported Backpack no container load: it is in the sheet's line "6 items not
shown (outside demo corpus): Backpack, Pouch (Belt), Rations (Trail/Per Day), Outfit (Explorer's), Bedroll,
Caltrops", and the Pack icon reads "No carried container. Wear or carry a container first." D-10's "else the Stash"
then applies, so the outcome is correct for the data the app had.

**Verdict count after this card:** `awk -F'|' '/^\| (D|I)-/{n++; gsub(/^ +| +$/,"",$4); c[$4]++} END{print n; for(k in c) print c[k], k}' artifacts/epic_6/independent-check.md`
= 72 rows: 67 holds, 5 does not hold, 0 cannot tell.

## Audits (on this card's diff, `origin/tranche-49...HEAD`)

1. Bundle-tag leaks (outside `docs/stc`): no output.
2. No-stub grep (`crates src apps scripts`): 0 lines (the diff touches none of them).
3. Name guard, each of the 4 files of this card (`git diff --no-index /dev/null <file> | python3 scripts/name_term_guard.py --scan-stdin`):
   0 hits each. The first run on the whole diff found 3 hits on the D-15 rows (the third system's name and its seeded
   character's name); those were reworded to "the third system's sheet" and the scan re-run clean.
4. Wired integration, four checks (on this card's diff): `OK_NO_TOKENS OK_NO_NOOP_HANDLERS OK_NO_MOCK_LEAKS OK_NO_WOULD_STRINGS`.
5. Write scope (`git diff --name-only origin/tranche-49...`): `artifacts/epic_6/independent-check.md` (named by the
   card), `progress.md`, this receipt, `docs/retro/events/stc49-codex-109.jsonl`.

## YouTrack and cards

- **YouTrack:** CODEX-109 set `In Progress` at the start (read back: `In Progress`); `Done` at the end step after the
  push (read back in the lead's answer). Comments by this card: start, results + found card, Done.
- **Found cards:** CODEX-116 (Task, parent CODEX-53, `Open`, on the board `218-5` sprint `233-4`, checked by reading
  the sprint's issue list; relates to CODEX-109): the figure is not wholly visible; lane G.
- **Smoke rows this change breaks or needs (for E6.2):** breaks none (no code). Needs: CODEX-116's check (figure rect
  inside the Gear tab box at 1920x1200 with the stat block open, 1280x1200 and 1024x600); the E3.4 receipt's row for
  the one-time move note can use `pcg_stacks.pcg` as above.

## Seen in passing, not raised (outside STC-49's rulings)

- The Load screen shows "A starter character could not be created: starter character 'Drizzt Do'Urden' did not
  compute (... 'Material ~ Mithril ~ Armor / Medium' is not a material offered on 'Chainmail' ...); not seeding" on a
  fresh app-data root at `f196d8f00c`.
- An imported PCGen file's Backpack, Belt Pouch, Rations, Explorer's Outfit, Bedroll and Caltrops are "outside demo
  corpus" in the dev build, so the engine gives them no weight and no container load.

## Does not cover

- One imported character with one shape: two loose carried stacks, no carried container the engine knows. Not seen:
  a move into a carried container (most room), a refused move, a slotless wearable staying loose, a character saved
  by the app rather than imported.
- The release build: everything was seen on an unoptimized debug build (`npx tauri dev`), where the move note came
  about 3 minutes after the Gear tab opened. Timing in a release build was not measured.
- Window sizes: 1920x1200, 1280x1200, 1024x600 only. Themes: the built-in Wasp dark and light only, no community
  theme.
- D-15: one visit per screen, menu closed for the overlap check (except landing and PF sheet, also open). Screens not
  visited: Settings tabs other than Appearance and Packs, the Encounter builder, Adventure Log, Maps and Wiki tabs of
  the campaign sheet, pack build step 2.
- Screenshots stayed in the session scratchpad; none is in the repo.
