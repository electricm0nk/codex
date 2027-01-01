# Cycle receipt: E4.2 Menu top left

- **Card ID:** CODEX-65 (E4.2)
- **Status:** complete
- **Base:** `origin/tranche-49` at `0896d585fd`; branch `stc49/E4.2`, worktree `.worktrees/stc49-E4.2`.
- **Build scope:** `apps/desktop` unit test `src/layout/AppMenu.test.ts` and `npm run typecheck`, through `scripts/run_tests.sh` (guest test-01, the working tree on top of `0896d585fd`). Not the full check (AGENTS.md rule 10).
- **Test names red then green:** `AppMenu.test.ts` assertion "the fixed menu's style is left: 18, top: 18" (RED: failed on the old `right: 18`; GREEN after the change), plus "the dropdown is left-anchored", "no comment still says top-right", and "the bar name leaves room on the left for the menu" for the two framed sheets.

## Change
- `layout/AppMenu.tsx`: fixed copy `right: 18` -> `left: 18`; dropdown always `left: 0` (opens to the right); comment says top-left.
- `App.tsx`: comment says top-left.
- Room made (a screen file only to make room, named here): `characterHub/StarfinderCharacterSheet.tsx` and the second non-fantasy sheet file in the same folder: bar name block `marginRight: '4rem'` (room for the old right menu) -> `marginLeft: '5rem'`.

## Screens that show the fixed copy
Command: `grep -n "<AppMenu " -r apps/desktop/src | grep -v test` lists own-bar menus in `CharacterSheet.tsx` and `CampaignSheet.tsx` only; every other hub screen gets App's fixed copy (`screenMenus === 0`, `App.tsx`). Menu box: top 18 to about 40 px, left 18 to about 100 px (estimate).

| Screen | Under the menu | Action |
|---|---|---|
| Landing, Load, Create, catalogs, DM toolkit, Campaign Manager, pack build, campaign list/create/edit | shell padding `3rem 2rem` (48 px top): no heading or button above y=48 | none |
| The two framed non-PF sheets (SheetFrame, fixed full window) | the bar's name began at x=24, under the menu | `marginLeft: 5rem` on the name block |
| PF sheet, Campaign sheet | own bar menu, already left | none |

## Audits
1. bundle-tag leaks: nothing. 2. no-stub grep: nothing. 3. name guard on `git diff origin/tranche-49`: 0 hits, exit 0 (a first draft hit on a guarded word in a test; reworded). 4. four checks: OK_NO_TOKENS, OK_NO_NOOP_HANDLERS, OK_NO_MOCK_LEAKS, OK_NO_WOULD_STRINGS. 5. write scope: 5 source files, all lane N or the make-room clause.

- **YouTrack:** CODEX-65 Done (read back at the end); 3 comments.
- **Found cards:** none.
- **Smoke rows this change breaks or needs:** none break: `spec.json` rows click the menu by label ("☰ Menu"), not by position (`grep -n 'target": "☰ Menu' apps/desktop/scripts/ui-smoke/spec.json`).
- **Does not cover:** pixel geometry was not rendered (source-text test plus estimated sizes); the 5rem clearance and the 48 px claim are arithmetic, not a screenshot; E6.2's smoke run is the visual check. Narrow window widths not examined.
