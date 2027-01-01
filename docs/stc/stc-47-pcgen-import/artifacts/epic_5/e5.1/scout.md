# E5.1 scout, run B4 (read-only)
SHA read: 7d9fcf84f50e8dd92f5a7449d81238b3606bc7f8 (origin/tranche-47). Card branch origin/stc47/e5.1 = 329b26ead3 (parent 2098d110f9). Base check OK. Kanban: E5.1 todo; E0.MC, E0.1 complete.
Prior scouts/plans read: B1 and B2 (scout.md, plan.md). B2 plan stands (continue from 329b26ead3, steps A-H, findings F-1..F-8).

## Still holds
- RED: test name absent at origin/tranche-47 (git grep exit 1); on the card branch the test exists (written in the save commit).
- convert.rs CONVERTER_VERSION still 0.15.0 on tranche-47 (the save commit makes 0.16.0).
## Moved (1 claim)
1. origin/tranche-47 moved 94396f2d42 -> 7d9fcf84f5 (38 commits): spell-list and class_spell_levels files, golden_digests, rules_data_package.rs; see below for this card's files.
## Locks at scout time
classcore held by "e6.4a B3" (lock folder present), lane-sf-drone, build-2. data, hub, lane-monster free. Builder must wait on classcore (poll 60 s, up to 240 min per lead note), freeing others first.
E6.4a also edits src/rules_core/sheet_rule.rs: merge origin/tranche-47 into the lane branch before verify.
## Open questions (D-14 defaults) as B2 scout: report count vs 1869/1809; first book wins (F-2); one generic Monster group in raceRoster.ts; first MONSTERCLASS only, count others; no ceiling.
## Not covered
Reads by git grep/diff only; no cargo run.
