---
canonical: true
bundle_id: SD-43
slug: market-inventory-and-abilities
tranche: 43
date: 2026-11-29
status: final
---

# Campaign Codex 0.43 — Market, Inventory and Abilities

The Market and the gear screen are fixed and consistent across Pathfinder, Starfinder and Cyberpunk RED. The
Feats tab is now Abilities, with seven sub-tabs. The sheet has a fixed layout and a rest-and-recovery block.
House rules, a campaign-folder move and custom-item export/import are new. Figures are listed under "Figures"
as `R-n`, each with the command that produced it. Run the commands from the repository root.

## Summary

SD-43 fixed the Market and Inventory defects the operator found after SD-42 (container names and stacking,
selling, the drop target, double-click, filters and the list cap), added a sell window with three pricing
modes, and gave every system one Market button. It renamed the Feats tab to Abilities and put Class Features,
Racial Abilities, Traits, Archetype, Favored Class Bonus, Background and Misc beside Feats, each with
engine-checked pools, prerequisites and refusal reasons. The board has 84 cards; 80 are `complete`, two
(E3.33, E3.34) are `forwarded` to SD-45 by operator ruling (SD-44 until 2026-11-30), and E7.3 and E7.4 are this file and the PR (R-1).

## User-Visible Changes

- **Market and Inventory (E1.1-E1.15).** Containers keep their names (no `#N`), a filled container is never
  stacked, and putting an item into a stack splits it. The gear list is one column in natural order with
  nested boxes and a Not Carried section. The whole container box is a drop target. Double-click or Enter
  moves an item to the first free slot, else swaps; one piece moves at a time. Selling a container moves its
  direct contents to Carried. Sell removes the copy you clicked.
- **Sell window (E1.6, E1.8, E1.13, E1.14).** Market Rate, Build or Negotiate; the Market inventory shows a
  sell value column. A Cashless session keeps your choice.
- **One Market button (E1.7).** Every panel (Pathfinder, Starfinder, Cyberpunk RED) has the same
  `MarketButton`; Print and the pricing control left the panels.
- **Market list (E1.9-E1.11).** The description box shows the item's stats, stated by the engine. Filters are
  per list with an `Other` value and counts that cover every row. The 200-row cap is gone; the list is windowed.
- **Sheet (E2.1-E2.6).** A fixed layout on the Pathfinder sheet, shared by the Starfinder and Cyberpunk RED
  sheets; Show Progression is visible. Open campaign opens the folder; one banner per campaign. A cited
  rest-and-recovery table, a print block, read-only text under Biography, and an override you edit in the
  Custom dialog (clearing it restores the table text).
- **Abilities (E3.1-E3.11, E3.15-E3.32).** Seven sub-tabs on one generic budget engine: Feats, Class
  Features (grants per level for every catalog pool, prerequisites with refusal reasons), Racial Abilities
  (alternate racial traits; a replaces conflict is refused), Traits, Archetype (per class; slot conflicts
  refused), Favored Class Bonus (hit point, skill rank or race alternate, with engine totals), Background and
  Misc. Overrides on the six new sub-tabs; the printout lists chosen abilities and the favored class bonus.
  Where the corpus lacks the data a sentence says what is missing; nothing is a hidden picker.
- **Names (E4.1, E4.2).** One display-name derivation for every item kind; names you approved ship in the
  Market and Inventory.
- **Feedback and Update (E5.1-E5.4).** The report client handles every reply; reports can be anonymous with
  an optional Handle, and say so when GitHub is unavailable. The Update menu has a channel selector beside
  `Channel:` and wider text. The Developer tab is slimmer and embeds the Corpus Ingest Diagnostic.
- **Campaign folder and house rules (E6.1-E6.5).** Relocating the campaign folder copies, verifies, then
  switches. A House Rules menu per character and system, with HP at level-up in seven methods and an
  Ambidextrous rule that removes the off-hand penalty. Custom items export and import.

## Defects Fixed

- Container names showing `#N`, a filled container stacking, a sold item removing the wrong copy (E0.4, E1.1,
  E1.12): reproduced on a fresh character, then fixed.
- Gear Sell opening nothing on the first click after launch (E1.15).
- Market inventory sell value and Negotiate prefill ignoring copies from lists not yet opened (E1.14).
- Class-granted choices the Abilities census could not reach: converter and ingest fixes for member typing,
  offers, own-key gates, cross-record gates and bloodline picks (E3.12-E3.32).
- A release-build hang on the Abilities tab was not reproduced (see Known Issues).

## Operational Notes

- `docs/release/current-release.json` names tranche 43 and this file; `apps/desktop/package.json` and
  `tauri.conf.json` are `0.43.0` (R-3). The publish workflow stamps `0.43.<run>` and signs the update
  manifest with `UPDATE_SIGNING_KEY` (R-4).
- The retrospective is `docs/retro/sd43-market-inventory-and-abilities-retrospective.md`.
- Graphify is out of scope for this tranche (operator, 2026-11-22).

## Verification Evidence

- Widest verify on the E7.2 tree: root `cargo test --locked -j 8 --no-fail-fast`: 301 suites, 6,954 passed,
  0 failed; desktop workspace: 1,787 passed, 0 failed; frontend 232 of 232 files. Details and logs:
  `artifacts/epic_7/E7.2_cycle_receipt.md`.
- The `.deb` (extracted) and the AppImage were built at `0.43.1`, started on a fresh profile, and showed all
  seven Abilities sub-tabs and Settings, Update, Check `ok`.
- ui-smoke has 238 rows (R-5); E7.1's receipt holds the evidence.

## Known Issues

- **Forwarded by operator ruling (2026-11-29), now to SD-45 (2026-11-30).** E3.33: 42 class-granted choice sites lost to the
  converted data (PI redaction 35, converter 7). E3.34: 6 pool sites whose gate no character can meet in the
  engine. They are listed in `docs/stc/stc-45-abilities-feedback/intake.md` item 1; the census prints them.
- **Class Features blocks the UI for about 2 s** on first open in the release build (observed, not diagnosed).
- **The debug build's black-webview hang** was not diagnosed.
- **Not tested:** the system `.deb` install path (`dpkg -i`), macOS and Windows installers, an upgrade from an
  installed 0.22.x, and the report key path (the local build had no `CODEX_REPORT_KEY`).
- Deferred by ruling: see `forward-scope-register.md` §1 (DEF-1 to DEF-7).

## Figures

- **R-1** Kanban rows, rows `complete`, rows `forwarded`: **84 80 2**.
  `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {n++; if ($5 ~ /^ complete *$/) c++; if ($5 ~ /^ forwarded *$/) f++} END{print n, c, f}' docs/release/SD-43-market-inventory-and-abilities/kanban.md`
- **R-3** Desktop manifest versions: **0.43.0,0.43.0**.
  `grep -h -m1 '"version"' apps/desktop/package.json apps/desktop/src-tauri/tauri.conf.json | awk -F'"' '{print $4}' | paste -sd,`
- **R-4** `UPDATE_SIGNING_KEY` references in the publish workflow: **2**.
  `grep -n 'UPDATE_SIGNING_KEY' .github/workflows/publish-tester-release.yml | awk 'END{print NR}'`
- **R-5** ui-smoke spec rows: **238**, from 223 on `origin/develop`.
  `python3 -c "import json;print(len(json.load(open('apps/desktop/scripts/ui-smoke/spec.json'))['rows']))"`; the base:
  `git show origin/develop:apps/desktop/scripts/ui-smoke/spec.json | python3 -c "import json,sys;print(len(json.load(sys.stdin)['rows']))"`

## Does not cover

- R-1 changes with later cards; it is pinned to the tree at E7.3.
- No person has used the Abilities tab on a large or multiclass character in a release build; the check used
  one seeded Wizard 5.

## Update Eligibility

Update eligibility is set at publish time by the release manifest (`tools/release/check_release_manifest.py`).
This document does not decide it. The first tester publish of 0.43.x comes after the operator-gated merge of
`tranche-43`; the repo keeps `0.43.0` until the workflow stamps `0.43.<run>`.
