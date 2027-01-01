# Cycle receipt: E5.1 Campaign Manager screen

- **Card ID:** CODEX-68 (E5.1)
- **Status:** complete
- **Base:** `origin/tranche-49` at `0896d585fd`; branch `stc49/E5.1`, worktree `.worktrees/stc49-E5.1`.
- **Build scope:** `cd apps/desktop && npm ci && npm test -- campaign && npm run typecheck`, through `scripts/run_tests.sh` (a guest). `12/12 test files passed` (the filter `campaign`, denominator 12 files whose path holds "campaign"), typecheck exit 0. Not the full `npm test` and not the full check (AGENTS.md rule 10).
- **Files:** `apps/desktop/src/campaign/CampaignManagerScreen.tsx`, `apps/desktop/src/campaign/campaignManagerScreen.test.ts`, `docs/testing/test-inventory.tsv` and `.md` (row reworded; render and check ok: 1420 units = 1420 rows).

## Change
- `CampaignManagerDisplay`: a `div` with the old banner's art, accent tint, scrim gradient, 100 px height, full width; text "Campaign Manager"; no click, no pointer, no disabled look, no title. It does not use the `landing-banner` class, because that class lifts and re-frames the banner on hover (a hint). `ActionBanner` lives in `LandingScreen.tsx` (not Lane C), so it was not edited; the styles are copied.
- The `h2` "Campaign Manager" is gone.
- `CampaignActionBar`: New campaign…, Open campaign, Open folder…, Edit, Help, Cancel. Open campaign is disabled with no selection and opens the selected campaign through `onLoad`, as the banner did.
- Removed `OpenCampaignBanner` and `OPEN_CAMPAIGN_HINT` (no other user: `grep -rn` over `apps/desktop/src` before the edit).

## Test names, red then green (`campaignManagerScreen.test.ts`)
- RED (the old banner under the new component name): `Error: not a button` from case "display text is fixed and is not a button". Right reason: the display rendered a `<button>`.
- GREEN: "display text is fixed and is not a button"; "display keeps the old art, gradient and height"; "bottom bar order is New campaign, Open campaign, Open folder, Edit, Help, Cancel"; "Open campaign is disabled with no selection and enabled with one".

## Audits (against `origin/develop`)
1 leaks: nothing printed. 2 no-stub: nothing printed. 3 name guard: `name-terms: stdin 2040 lines, 0 hits`, exit 0.
4 wired (the four doctrine checks): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5 scope: only Lane C files, the inventory rows, and this receipt.

- **YouTrack:** Done (read back at the end; comment count in the card).
- **Found cards:** none.
- **Smoke rows this change breaks or needs:** `campaign-open-button` (clicks the "Banner Campaign" row, expects the OPEN BANNER CAMPAIGN button at 700 px: gone; replace with a row for the Open campaign bar button and the static display). `campaign-manager-list` (expects "OPEN " text from the banner and the bar labels New campaign…, Open folder…, Edit, Help, Cancel: needs Open campaign added; "OPEN " may no longer match). Rows `campaign-manager-empty`, `campaign-create-member-one`, `campaign-help-screen` read no banner text; not verified in the real app.
- **Does not cover:** rendering is by static markup only. Not covered: the real window (the look of the display against the old banner), the click path of Open campaign (the handler is the one the banner used), a double-click (none), keyboard focus, themes. The smoke rows were not run (E6.2 owns them); the break list is read from `spec.json`, not observed.
