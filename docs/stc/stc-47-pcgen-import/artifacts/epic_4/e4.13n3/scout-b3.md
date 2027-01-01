# Scout E4.13n3 (B3, read-only)
SHA read: origin/tranche-47 = 1a90ff96c820448b8a58d15c7585cb6cac31c243; card branch origin/stc47/e4.13n3 = db7c5ccda7d83663ad16cda1503784b2acd4f204 (8 commits ahead; base-check b7de7a56a5 is an ancestor of tranche-47: OK).

## What still holds (PF half, built B1/B2)
- map.rs/character_custom.rs/customModel.ts MAX_NAME = 400; population 0 in the committed lists; difference-count 10392; kanban row `todo` (close not run); lead's RED (merge-base --is-ancestor) exits 1 until the branch is merged into tranche-47.
- PF tests exist on the branch: GearDetail.test.ts and custom_item_long_name_prints_whole_and_wrapped.
## What moved (claims): 3
1. D-35 (decisions.md:129) now gives the card the `print` token and the Starfinder files; kanban row tokens map,adapter,sheet,print,diff.
2. B2 receipt figure "git cherry 5 lines all -" does not re-derive (6 lines, +); refuter point 2. Fix: restate with the command that does (git diff 94396f2d42 f453f9d922 empty) or cite the cherry against the pre-merge head 62b14a9ffa.
3. Card text says the print "wraps or the card stops": settled by B1 (Typst wraps the 1fr column), but only for PF.
## The Starfinder twins at 1a90ff96c8 (read, no custom surface exists)
- Print: print/mod.rs:147-148 builds `(held, custom)` only when system == "pf1"; else CharacterCustomDto::default(). print/blocks/rest.rs:69 does the same. layout/sf1e.rs (425 lines) lays out weapon rows only; no Gear/Custom block.
- Sheet: StarfinderCharacterSheet.tsx has no item list (only the "Feats, spells and gear" dialog button, line ~109).
- DTO: sf_adapter.rs / sf_choices.rs read custom only for the feat budget (sf_choices.rs:424,1048); nothing hands custom equipment records to the SF sheet.
- Does a Starfinder save hold custom.json at all? import writes it (the population is an SF build, record kind equipment). Build must confirm with load_character_custom_at_root on an imported sf_mechanic root; character_custom.rs:1391 test refuses SF custom exchange into PF only.
## File list (D-35, closed under the change)
- apps/desktop/src-tauri/src/print/mod.rs (lift the pf1-only guard for custom on Starfinder), print/layout/sf1e.rs (a Custom block), print/blocks/* if a shared block is reused, print/golden/*.json if a golden moves
- Starfinder hub DTO producer: sf_adapter.rs (load_starfinder, :422) + its TS type in the frontend; apps/desktop/src/characterHub/StarfinderCharacterSheet.tsx (+ new test beside starfinderSheet.test.ts); test fixture "frontend_starfinder_sheet_fixtures_are_the_adapters_load_responses" (sf_adapter.rs:1271) will need the fixture regenerated.
- docs: receipt, test-inventory.tsv row(s) + render/check; fold: difference-count.txt unchanged (rows already out).
- Run `python3 scripts/files_you_own.py custom_or_empty CustomRecordDto load_starfinder sf1e` first.
## RED commands
- Lead's: `git fetch -q origin && git merge-base --is-ancestor origin/stc47/e4.13n3 origin/tranche-47` exit 1 (clears at fold).
- New REDs to write: (a) desktop src-tauri print test: an imported/seeded Starfinder character with a 150-character custom equipment name prints the whole name wrapped (read with pdf_extract::OutputDev heights as the PF test does); (b) sf_adapter load test: the load response carries the custom equipment names whole; (c) vitest on StarfinderCharacterSheet: whole name in a wrapping element, no nowrap/ellipsis.
## Open questions (D-14 default)
- Does a Starfinder item name show only as a name, or with numbers? D-14: name + description line only; no rules numbers (ENGINE ROWS ONLY).
- Locks: free now are lane-ingest, map, adapter, sheet, print, merge, a build slot (held: build-5, data, hub, lane-skills by e4.13n2 B2, other run). Build must take lane-ingest + map/adapter/sheet/print.
- Worktree stc47-ingest exists at db7c5ccda7 (branch stc47/ingest); merge origin/tranche-47 into the card branch, never force-push.
