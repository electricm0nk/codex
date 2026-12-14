# E6.5 scout (read-only) — SHA read: cadb95e2e152277945eacd6349cf35546397ee97 (origin/tranche-47)
Base check ok (b7de7a56a5 is an ancestor). Kanban: E6.5 todo, depends E0.MC = complete.

## Still holds
- REFUSED_SKILL_RANKS = "sf_level_up.skill_ranks" (sf_level_up.rs:61); rule at :515-530 (`ranks+added > max_ranks`, message "<label>: N ranks at character level L; at most M"). SfLevelUpSkillDto (sf_level_up.rs:130) = skill,label,ranks,added,max_ranks (no class-skill flag; card wants "class skill or not" row field -> new/extended dto).
- SfChoicesDto (sf_choices.rs:87): feats, feat_picks, spells, gear, class_picks:Option. No skill_ranks yet. SfChoicesRequest (:540); commands create_starfinder_character (sf_creation.rs:934), save_starfinder_choices (sf_choices.rs:630). SfCreationRequest carries `choices: Option<SfChoicesDto>`, so one field serves both paths.
- Census: GAP_CARDS ("skill ranks","E6.5") at sf_creation.rs:1410; row built at :1839 ("creation saves no ranks ... no screen edits them after", pick/change "no"); 10 rows E6.5 / "cannot pick" (envoy, mechanic, mystic, operative, solarian, soldier, technomancer, biohacker, vanguard, witchwarper).
- Battleflower test seed exists: sf_creation.rs:1385-1389 pushes SkillAllocation profession_dancer ranks 2 (census helper); :1594 gives full ranks for gate reads.
- All card-listed files exist (sf_choices.rs, sf_creation.rs, starfinderChoices.ts, starfinderCreation.ts, StarfinderCreateForm.tsx, StarfinderCharacterSheet.tsx, SkillAllocationDialog.tsx, ui-smoke spec.json, ui-smoke-inventory.md).
- None of the Starfinder frontend files mentions ranks/skill allocation today; SkillAllocationDialog is used by CharacterSheet.tsx (14 refs) and has one file of its own. spec.json has no sf-skill-ranks-* rows (RED holds).
- SF tests named in acceptance do not exist yet (starfinder_skill_ranks_above_the_level_are_refused_and_nothing_is_saved, a_battleflower_archetype_is_taken_with_dancer_ranks_given_at_creation).

## What moved (2 claims)
1. Census path: the card's acceptance awk reads docs/stc/stc-47-pcgen-import/artifacts/epic_6/sf-choice-census.tsv; that file/dir does NOT exist at the SHA. The census lives at docs/stc/stc-45-abilities-feedback/artifacts/epic_6/sf-choice-census.tsv (git ls-tree), and the lead's RED reads the stc-45 path. Probe: `git ls-tree -r --name-only origin/tranche-47 | grep sf-choice-census`. The census code (sf_creation.rs) has no tsv write/path hit by grep for "tsv"/"stc-45"/"stc-47"; the writer must be found at build (check how --include-ignored census regenerates it).
2. Receipt path `$S/artifacts/epic_6/E6.4_cycle_receipt.md` is under stc-45 (docs/stc/stc-45-abilities-feedback/artifacts/epic_6/E6.4_cycle_receipt.md), not stc-47; its "Discovered cards" attempt-6 line confirms the 10 battleflower archetypes need 2 Profession (Dancer) ranks.

## RED (reproduces)
Lead's RED command exits 1 on the census file (E6.5 rows: `awk -F'\t' 'NR>1 && $10=="E6.5" && $9!="ok"'` on the stc-45 path = 10 rows, verdict "cannot pick"; 258 rows "-", 17 E6.4, 10 E6.5 -- awk `NR>1{print $10}|sort|uniq -c`).

## File list (lead + scout)
apps/desktop/src-tauri/src/sf_choices.rs, sf_creation.rs (maybe sf_level_up.rs only to reuse/export the rule helper; it is NOT in the card list -> run files_you_own.py); src/boundary/starfinderChoices.ts, starfinderCreation.ts; characterHub/StarfinderCreateForm.tsx, StarfinderCharacterSheet.tsx, new StarfinderSkillRanksDialog.tsx (or optional `skills` prop on SkillAllocationDialog); apps/desktop/scripts/ui-smoke/spec.json; docs/testing/ui-smoke-inventory.md; docs/testing/test-inventory.tsv (+render/check); the census tsv (stc-45 path) only via the census test regeneration / fold. Token sfcensus = fold only.

## Open questions and D-14 defaults
- Q1: reuse of the rank rule: sf_level_up.rs holds the check inline in the level-up preview. Default: extract a small shared fn in sf_level_up.rs (smaller diff than duplicate); needs sf_level_up.rs in the write list (not named by card) -> confirm with files_you_own.py; else call from sf_choices via a pub(crate) fn.
- Q2: class-skill flag: SfLevelUpSkillDto lacks it. Default: new SfSkillRowDto (id,label,ranks,max,classSkill) in sf_choices.rs.
- Q3: census path mismatch (above). Default: write/regenerate at the stc-45 path the test already uses; fold strikes ("skill ranks","E6.5").
- Q4: saved-character shape: SfChoicesDto.skill_ranks Option keeps saved ranks (serde default); add an old-file load test per "SAVED CHARACTERS LOAD".
- Q5: acceptance runs `ui-smoke` with RUN_DESKTOP_AGENT=e65 (card) vs env RUN_DESKTOP_AGENT=stc47-e6.5-B1: use the env's.
Not covered by this scout: no cargo built, UI smoke not run, census writer not located.
