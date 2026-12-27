---
title: STC-51 — risks and open questions
artifact_type: risks-and-open-questions
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — risks and open questions

## 1. Risks the run can heal itself

The card that meets one of these handles it inside its own scope and says so in its receipt.

| # | Risk | What the card does |
|---|---|---|
| R-1 | A cause in the card plan is a guess (E1.4 skill points, E2.1 imported copies without iterative rows, E6.2 fighter weight, E5.1 class and spell text) | The card's first step proves it from the E0.3 receipt or the code. If the proof names another card's file, the card stops and reports (R-9). |
| R-2 | The old outbox lists date from 2026-11-19 (intake item 9), so some rows are fixed since | E0.3 re-runs the check first and counts rows as measured, not as listed. |
| R-3 | A line number from the scout has moved | The card reads the line again before it writes. |
| R-4 | A figure from the scout was made by a script that was not kept (the 71 feat records of E5.1) | The card recounts it with a command in its receipt; until then it is an estimate. |
| R-5 | A screen-test row breaks by design before E8.1 (`pack-load-character-opens-pack-character`, `sheet-weapons-rifle-attacks-and-range-bands`, `sheet-languages-stored-aldric`, `sheet-gear-enter-on-worn-item`) | The work card names the row in its receipt and leaves `spec.json` alone; E8.1 changes it. |
| R-6 | Two cards land on `docs/testing/test-inventory.tsv` near the same time | The lead lands one card at a time; each card rebases and re-renders the `.md` with `scripts/test_inventory.py`. |

## 2. Risks the run cannot heal

| # | Risk | Why it needs someone else | Who |
|---|---|---|---|
| R-7 | A wrong held set (E7.5) or a stale cache (E7.6) is a wrong number on a sheet, and a test may not see it | The proof is only as wide as the characters it reads (AGENTS.md rule 7). E7.5 keeps the import check and the class census green; E7.6 keys on every file the compute reads. A sheet number the operator sees wrong after the alpha is a new card. | lead, then operator on the alpha |
| R-8 | The tab limit holds on the dev build at opt-level 2, not on the operator's machine (D-7) | The screen tests cannot run the alpha. The operator's reading on the alpha is the acceptance (answer 4). If the alpha is still slow, the lead needs the operator's number per tab. | operator |
| R-9 | A card's proof names a file that another card owns (E1.4 may need `character_hub.rs` or `CharacterSheet.tsx`) | The order of a shared file is the lead's (serial-files table, `epic-breakdown.md` §2). | lead |
| R-10 | E1.3's first step finds that the engine does not apply a `gm_awards` pick to the ability score | The fix moves into an engine file E1.3 does not own. The card stops and names the file. | lead |
| R-11 | A tab is still over the limit after E7.1 to E7.6 | A blocker for E7.7 (D-7), not a deferral. E7.7 names the tab, its split and what was tried. | lead, then operator |
| R-13 | E8.3 is planned on haiku, and it holds the PR check watch and the build watch, which run for hours. A haiku agent has returned mid-run on a long wait before (lead's memory, not a repo record) | The tier is the card plan's; changing it is the lead's call | lead |
| R-12 | The operator samples change during the run | Every operator figure is measured on this host on the day; the receipt states the file time (`ls -la --time-style=long-iso $HOME/workspace/outbox/codex/samples`). | operator |

## 3. Open questions

Q-1 to Q-7 are the card plan's `rulings_needed`, for the operator. The pick is the lead's proposal; the operator
decides. Each question goes on its card as a comment with tag `needs-todd`. A card named here does not close before
its answer; the other cards go on.

| # | Question | Options | Pick | Cards |
|---|---|---|---|---|
| Q-1 | Item 14: after the languages move to the Bio section, a default print has no languages, because the Bio box is off by default. Is that what you want? | (a) Yes: languages print only when the Bio box is ticked. (b) Tick the Bio box by default. (c) Keep languages on page 1 when the Bio box is not ticked. | (a), the ruling as given | E5.4 |
| Q-2 | Item 12: a weapon that is Not Carried (on the mule) has no engine numbers today, and an earlier ruling keeps it off the Weapons block. Does it print on page 2? | (a) By name only, marked not carried. (b) With full numbers (new engine rows). (c) Not at all, as today. | (a) | E5.3 |
| Q-3 | Item 12: where do the other weapons print when the Abilities and Feats section is not ticked? | (a) At the top of whichever page comes second. (b) On a page of their own. (c) At the end of page 1, flowing over. | (a) | E5.3 |
| Q-4 | Item 10: the rule that makes the estoc one-handed is the same one for the bastard sword, the katana and the dwarven waraxe. May the fix cover all four? Characters that hold the feat on those weapons get new numbers. | (a) Yes: one rule for every such weapon. (b) Estoc only. | (a) | E2.2 |
| Q-5 | Item 10: today Codex lets an estoc take Weapon Finesse and Swashbuckler Finesse without Exotic Weapon Proficiency (Estoc). Its record says finesse needs the feat. Remove finesse from an estoc held without the feat? | (a) Yes: by the record, finesse only with the feat. (b) No: leave it as today. | (a) | E2.2 |
| Q-6 | Ruling 2: the old lists beside your samples hold rows marked `codex-rule`, `oracle-departs` and `desktop-computes` (for example one Craft skill where PCGen has several; Not Carried lines). What happens to them? | (a) All count as open work until you rule on each. (b) You rule on the list now, before the first measured run. (c) They stand as explained. | (a) | E0.1, E0.3 |
| Q-7 | Item 1: core characters on Load Character follow the rule set chosen on the landing. A rule pack is not a rule set. When do rule-pack characters show? | (a) Under every rule set, as today. (b) Only when their pack is chosen on the landing. | (a) | E3.1 |

Q-8 is a gap in the card plan, for the lead:

| # | Question | Options | Pick | Cards |
|---|---|---|---|---|
| Q-8 | No card sets the version surfaces to `0.51.0` or moves `docs/stc/current-release.json` to tranche 51 (D-9; `grep -c '0.51' docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json` prints 0). Which card does it? | (a) Add the version surfaces to E8.2's files (STC-49 did it in its closure card E7.4). (b) A new closure card before E8.1. (c) Leave the version at `0.50.x`. | (a): a change to the card plan, made by the lead in the JSON first | E8.2 |

## 4. File-touch partitions

- The serial-files table in `epic-breakdown.md` §2 is the partition. One card writes a shared file at a time, in its
  order.
- `src/rules_core/` has one writer at a time across the folder. E2.2 and E6.2 own different files and may run
  together. E7.5 runs after both.
- `apps/desktop/scripts/ui-smoke/spec.json` is written by E8.1 only.
- `docs/architecture/pcg-import.md` changes with `map.rs` in the same commit (E1.2, E1.3), because a test reads it.
  The other architecture docs are E8.2's.
- `decisions.md` is append-only for E2.2, E5.3 and E5.4, in landing order (D-15).
- Cross-package: none. No other package branch is open at package build (`git branch -r --list 'origin/tranche-*'`
  lists only `origin/tranche-51`).
- Outside the repo: the outbox samples folder is read by E0.1 to E1.4. Its open-work lists are written outside the
  repo by E0.1 and E0.3 only.
