# Cycle C0 — cycle_0 / Launch: pre-launch list, placeholder gate, the run script

- **Card ID:** C0   **Model:** fable (the lead; not dispatched)   **RETRO_ACTOR:** stc45-lead
- **Commit SHA(s):** `ae2e264204`   **Base SHA:** 87b4b4ea02   **Lane / tree:** lead / `.worktrees/tranche-45`
- **Files touched:** `artifacts/cycle_0/{gen_workflow.py,workflow.template.js,workflow.js,red_checks.tsv,run_reds.py,reds.json,run1_shards.json,C0_cycle_receipt.md}`, `kanban.md` (row C0), `progress.md`, `technical-requirements.md` (P-5), `docs/retro/events/stc45-lead.jsonl`
- **FILES YOU OWN closure check:** package files only. No file under `apps/`, `src/`, `crates/`, `scripts/`, `tests/`, `tools/`, `data/`, `.github/` is touched (`git show --stat HEAD -- apps src crates scripts tests tools data .github` prints nothing). `python3 scripts/test_inventory.py check` → `ok: 1343 units = 1343 inventory rows`; `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` → exit 0.
- **Acceptance criterion (verbatim from epic-breakdown.md):** `python3 -I docs/stc/stc-45-abilities-feedback/artifacts/cycle_0/gen_workflow.py` prints `85 cards`; `awk '/agent\(/ && !/model:/' docs/stc/stc-45-abilities-feedback/artifacts/cycle_0/workflow.js` prints nothing.
- **RED (pre-change command, exit code, failing line quoted):** `python3 -I docs/stc/stc-45-abilities-feedback/artifacts/cycle_0/gen_workflow.py` → exit 2, `can't open file ... gen_workflow.py: [Errno 2] No such file or directory` (the folder `artifacts/cycle_0/` did not exist at 87b4b4ea02: `git ls-tree 87b4b4ea02 docs/stc/stc-45-abilities-feedback/artifacts/` lists `README.md` only).
- **GREEN (same command, output):** `wrote docs/stc/stc-45-abilities-feedback/artifacts/cycle_0/workflow.js: 85 cards`; the awk prints nothing.
- **Figures:** 85 — board rows — `awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'` — the package's `kanban.md`. 16 — rows with Tier `fable`, of 85 — `awk -F'|' '$4 ~ /fable/' kanban.md | awk 'END{print NR}'`. 56 — RED checks run, 0 exited 0 — `python3 -I artifacts/cycle_0/run_reds.py` — the cards of runs A and B and E6.1 that are dispatched (57 rows less C0). 64 — placeholder-gate lines — `grep -rn '<[a-z_-]*>' docs/stc/stc-45-abilities-feedback/ --include=*.md | awk 'END{print NR}'` at 87b4b4ea02. 22 — shards of run 1, over 6 census cards — `python3 -c "import json;d=json.load(open('artifacts/cycle_0/run1_shards.json'));print(sum(len(v['items']) for v in d.values()), len(d))"`.
- **Row-count command output:** `wrote ... workflow.js: 85 cards`
- **Timing:** n/a (no timing stated)
- **Tests added, with their inventory rows:** none. The script's check is a dry run (below), not a test file.
- **Saved-shape check:** n/a (no saved file changes)
- **Licence step:** n/a (no `data/` write)
- **Samples:** no sample file, name or text is in this receipt or the commit — the pre-launch output below holds two counts (2 and 36) only.
- **Build scope verified:** scripts only: the generator, then a dry run of `workflow.js` under node with a fake `agent()` that returns `complete`: `agents 86 complete 84 stopped 0 notDispatched [] maxLive 9` (84 dispatched cards + 2 test shards; at most 9 agents at once = 8 lanes + shards under the locks). A second dry run with `reds: {E0.1: {exit: 0}}` → `E0.1: refused: the recorded RED exited 0`. No cargo was run.
- **Identifier audit:** n/a (no file under src, crates, apps, scripts, tests, tools, data)
- **Wired-integration four-check audit:** n/a (same reason)
- **Read:** the generated `workflow.js` prompt for one card was read end to end in the dry run design; the pre-launch output below.
- **Movement, four buckets:** closure 1 (C0) / reclassification 0 / reachability 0 / measurement-correction 1 (P-5's help flag)
- **Rulings and defaults applied:** `decisions.md §11b` (go wide: run 1 holds runs A and B and E6.1), `§11c` (the model is the Tier column on every `agent()`; shards run on `opus`). No `§12` default was overruled by the operator. **Lead's choices, logged in `progress.md`:** (1) a card that returns `partial` or `declined` is dispatched again inside the same run, up to 2 more times, with the earlier report in the prompt (a new agent, never a resume), so a lane does not stand still until the whole run returns; (2) a decline that proves the premise already true is closed by the next agent under the lead's standing ruling (`workflow-instruction.md §8`); (3) the lead's RED is a cheap read-only check of the pre-change tree, because the full acceptance command of most cards needs a build or a test that does not exist yet; the agent runs the full command first (procedure step 3); (4) a `data` lock was added beside the three tokens for the seven data cards; (5) locks are taken in one fixed order so two cards cannot wait on each other.
- **Does not cover:** the dry run uses a fake `agent()`: it proves the script parses, every one of 85 cards settles, the RED refusal works and the model is set; it does not prove a real agent obeys the prefix. The cargo limit is proven for the script's semaphore only; shard agents hold no cargo slot and are told to run none. The 56 RED checks are cheap presence checks, not the cards' acceptance commands (0 of 56 is the full command). Runs C and D (28 cards: E4.*, E6.2 – E6.MC, E7.*) have no RED yet; the lead records them before run 2. Shards for E1.4 and E4.13 are not defined yet (their populations do not exist until E1.3 and E1.7). Pre-launch item 9 expects a `.worktrees/release-check` tree; it does not exist yet (`scripts/verify.sh --release` makes it), which is not a second writer.
- **Status:** complete
- **Remainder:** n/a
- **Retro events emitted:** 1 correction (P-5: `--help` exits 1; the flag is `-h`)
- **Discovered cards:** none
- **Next-cycle plan:** start run 1 (`runTag: r1`): C1, E0.*, E1.*, E2.*, E3.*, E5.*, E8.*, E6.1.

## Pre-launch checklist output (`workflow-instruction.md §1`)

```text
## 1
KANBAN_OK
## 2
1
## 3 P-1
ok
## 4
github.com
  ✓ Logged in to github.com account <redacted> (/home/ubuntu/.config/gh/hosts.yml)
  - Active account: true
  - Git operations protocol: https
  - Token: <token>
  - Token scopes: 'gist', 'read:org', 'repo', 'workflow'
## 5
0
/home/ubuntu/workspace/repos/codex/.worktrees/tranche-45
## 6
ok
## 7 P-3
2
36
## 7 P-4
pcgen-oracle: OK 7f818006e371188e5717fd18d74d18a420747fc6 /home/ubuntu/workspace/repos/pcgen
export PCGEN_CORPUS_ROOT=/home/ubuntu/workspace/repos/pcgen/data
export PCGEN_REPO_DIR=/home/ubuntu/workspace/repos/pcgen
44
## 7 P-5
help exit 1
openjdk version "25" 2025-09-16 LTS
## 8
/dev/sda1       1.5T  365G  1.1T  26% /
## 9
/home/ubuntu/workspace/repos/codex                        dbf1b52b66 [develop]
/home/ubuntu/workspace/repos/codex/.worktrees/tranche-45  87b4b4ea02 [tranche-45]
## 10
status: accepted — operator, 2026-12-03: "approved". The author's defaults of §5 stand unless the operator overrules one (decisions.md §12).
## P-9
-rw-rw-r-- 1 ubuntu ubuntu 83109747 Dec  3 09:36 /home/ubuntu/workspace/repos/codex/graphify-out/graph.json
## cards
85
16
## misc
24
Mem:             122          13          65           0          45         109
0
87b4b4ea02 HEAD@{2026-12-03 14:03:08 -0500}: commit: docs(stc-45): Fable tier for the lead, the merge checks and seven hard cards (operator ruling)
8ae281a265 HEAD@{2026-12-03 13:56:09 -0500}: commit: docs(stc-45): operator approves the scope; go wide - five lanes start after C0
c6c42c5bee HEAD@{2026-12-03 13:48:49 -0500}: commit: docs(stc-45): the spell override by caster kind is an operator ruling, not a default
stc44-ci-quick.log
stc44-guard-logs
stc44-guest-trial
stc44-speed-e12-verify-quick.log
stc44-speed-logs
stc44-tests-logs
stc44-tests-shards
```

P-5 note: `--help` exits 1 (`unknown option --`); `bash scripts/pcgen-run-character.sh -h` exits 0. The check in `technical-requirements.md` is corrected in this commit.

## Placeholder gate output (`workflow-instruction.md §9`): 64 lines

Every match is class (a) or (b) of §9: the tokens found are `<card-id>` 14, `<epic>` 11, `<lane>` 8, `<slug>` 7, `<run>` 7, `<text>` 6, `<name>` 6, `<symbol>` 4, `<card>` 4, `<sha>` 3, `<n>` 3, `<file>` 3, `<book>` 3, and 24 more kinds with 2 or 1 each, all in §9's list (`awk '{while (match($0,/<[a-z_-]*>/)) {print substr($0,RSTART,RLENGTH); $0=substr($0,RSTART+RLENGTH)}}' | sort | uniq -c`). Class (c): 0.

```text
docs/stc/stc-45-abilities-feedback/acceptance-and-verification.md:59:| E0.6 – E0.9 | `test -s $PKG/artifacts/epic_0/<file>.tsv` for the four census files, and each census's `--check` | exit 0 |
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:36:- **First concrete build value:** `0.45.<run>`, `<run>` = the GitHub run number of the first publish after E7.5
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:75:Every `agent()` prompt starts with this block, byte-identical except the bound values `<card-id>`, `<lane>`,
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:81:- export RETRO_ACTOR=stc45-<card-id>
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:83:- ONE WRITER PER TREE. Your lane's tree is /home/ubuntu/workspace/repos/codex/.worktrees/stc45-<lane>
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:86:      git -C /home/ubuntu/workspace/repos/codex worktree add -b stc45/<lane> \
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:87:          /home/ubuntu/workspace/repos/codex/.worktrees/stc45-<lane> origin/tranche-45
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:90:- export CARGO_TARGET_DIR=/home/ubuntu/cargo-target/stc45-<lane>   # one per lane per source tree; NEVER under
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:120:          | tee $PACKAGE/artifacts/<epic>/<card-id>/files_you_own.txt
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:121:  and `graphify query "<symbol>"` from /home/ubuntu/workspace/repos/codex (read-only) for callers the script does
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:136:  `nohup <cmd> > <log> 2>&1 & echo $! > <pidfile>` and poll inside this turn.
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:147:  cd /home/ubuntu/workspace/repos/codex/.worktrees/stc45-<lane> && test -d docs && test -d scripts \
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:169:command and its scope, and that `artifacts/<epic>/<card-id>/files_you_own.txt` exists and was written before the
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:179:`docs/retro/schema.json`; `python3 scripts/retro.py help <type>`.
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:205:   run with parallel lanes;** start a new run with `START=<card>`.
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:290:8. **Receipt** to `artifacts/<epic>/<card-id>_cycle_receipt.md` (§7). Update the card's `kanban.md` row and append a
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:327:- **(a) schema or command tokens** a running card binds: `<card-id>`, `<lane>`, `<sha>`, `<n>`, `<epic>`,
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:328:  `<value>`, `<cmd>`, `<log>`, `<pidfile>`, `<type>`, `<file>`, `<card>`, `<path>`, `<list>`, `<text>`, `<slug>`,
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:329:  `<description>`, `<command>`, `<epic-start>`, `<stage>`, `<major>`, `<build>`, `<run id>`,
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:330:  `<book>`, `<symbol>`, `<class>`, `<level>`, `<sub-tab>`, `<name>`, `<note>`, `<item>`, `<character>`, `<owner>`,
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:331:  `<repo>`, `<paths>`, and the words `<textarea` and `<itself>` that are not placeholders;
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:332:- **(b) a deferred value with a named resolution point:** `<run>` in `0.45.<run>` → the GitHub run number of the
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:333:  first publish after E7.5 merges (§0); `<slug>` in `tests/fixtures/pcg_characters/<slug>/` → E1.4's build rows;
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:340:1. `python3 scripts/retro.py summary --since <epic-start> --json`; fold the counts and any key that fired more
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:377:   `gh pr create --base develop --head tranche-45`; wait inside the turn on `gh pr checks <n> --watch`, under `scripts/wait_for.py` with a limit.
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:379:   `tranche-45 → develop` (`gh pr merge <n> --merge`), then watches the `develop` run of
docs/stc/stc-45-abilities-feedback/workflow-instruction.md:392:| Never resume a parallel script | new run with `START=<card>` | `progress.md ## Run handle` |
docs/stc/stc-45-abilities-feedback/intake.md:23:- own once-only prerequisite: 2 sites (Vigilante Talent ~ Environment Weapon, ~ Harsh Judgment). The record's own `!PREABILITY:1,...,<itself>` is converted as the gate of its own `BONUS:ABILITYPOOL` line, so a character who holds the record never meets it.
docs/stc/stc-45-abilities-feedback/intake.md:53:- **What the Custom tab has today:** a grant with a target of `ability:<name>`, `hit_points` or `skill_points` (`apps/desktop/src-tauri/src/character_custom.rs`, the check that prints "use ability:<name>, hit_points or skill_points"). So skill points already follow the ruling. Feats, ability picks and spells do not: they have no grant target.
docs/stc/stc-45-abilities-feedback/intake.md:90:    7. The Starfinder data has the same pool shape the Pathfinder census reads (a rule that targets a `Pool` with a count, `granted_by` a class at a level, and `offers`), in `data/starfinder-1e/sheet_rules/<book>/ability/`, `pool_option/` and `_pool_members.json`. So a Starfinder census can be built. The Pathfinder backend (`abilities.rs`) and census (`class_census.rs`) read the Pathfinder package only.
docs/stc/stc-45-abilities-feedback/intake.md:147:  - Plain `<textarea>` fields are in 7 non-test files: `grep -rIl "<textarea" apps/desktop/src --include=*.tsx | grep -v test`.
docs/stc/stc-45-abilities-feedback/intake.md:156:- **The file:** `~/workspace/outbox/codex/samples/Olaf Dazzlespark Boddason.pcg` (the operator, 2026-12-03). It is outside the repo. PCGen `6.08.00 RC8`. Its class lines: `grep -a "^CLASS:" "<file>"` prints `Skald|LEVEL:8` and `Shifter|LEVEL:1`; `grep -a -c "^SPELLNAME:"` prints 18 and `grep -a -c "^EQUIPNAME:"` prints 71. A second sample, `Aonghus Macleod.pcg`, is in the same folder.
docs/stc/stc-45-abilities-feedback/intake.md:162:- **The message:** `<item> is worn, and this path holds no numbers for it`, for: Light Steel Shield (Base), Backpack (Masterwork), Bag of Holding (Type II), Celestial Armor, Outfit (Cold-Weather), Helmet, Muleback Cords, Pouch (Belt), Ring of Protection +2. It is printed once under "baseline combat totals" and once under "selected skill modifiers".
docs/stc/stc-45-abilities-feedback/intake.md:171:- **Evidence the list is short, not the character wrong:** all six are in the repo's own spell-list data for later books. For each name, `grep -rl "<name>" data/rules_tables/*/spell_list/SPELL_LIST.json` prints: Allegro, Chord of Shards, Masterwork Transformation → `ultimate_magic`; Blistering Invective, Compel Hostility → `ultimate_combat`; Tap Inner Beauty → `inner_sea_gods`. Not confirmed: that each file lists the spell for the Bard.
docs/stc/stc-45-abilities-feedback/intake.md:211:- **Fetched 2026-12-03**, the operator: *"grab all the ones you can find and stick them in that same local samples folder"*. 36 files are in `~/workspace/outbox/codex/samples/github/<owner>__<repo>/<path in the repo>` (`find ~/workspace/outbox/codex/samples/github -name "*.pcg" | awk 'END{print NR}'` prints 36). They are outside the repo and stay there. Read from each file's `GAMEMODE:`, `VERSION:` and `CLASS:` lines:
docs/stc/stc-45-abilities-feedback/intake.md:308:Read from the Aonghus file's `EQUIPNAME:` lines and our data, 2026-12-03 at `acccebcff8`. For a name, `find data/sheet_rules -iname "*<name>*" | wc -l`:
docs/stc/stc-45-abilities-feedback/epic-breakdown.md:78:agent's first write and saves the output to `artifacts/<epic>/<card-id>/files_you_own.txt`; the card's
docs/stc/stc-45-abilities-feedback/epic-breakdown.md:166:one attack value per iterative attack; `file <character>.pdf` says PDF for each. The receipt lists every value
docs/stc/stc-45-abilities-feedback/epic-breakdown.md:193:PDF under `tests/fixtures/pcg_characters/<slug>/`. A build PCGen refuses is fixed in the row, not left out.
docs/stc/stc-45-abilities-feedback/epic-breakdown.md:449:**Acceptance:** `python3 scripts/book_onboarding_check.py <book>` (*new*, with a test) prints, for a book not yet
docs/stc/stc-45-abilities-feedback/scope-draft.md:53:| Custom grant targets | 3 kinds (`ability:<name>`, `hit_points`, `skill_points`) | `apps/desktop/src-tauri/src/character_custom.rs:302-310` |
docs/stc/stc-45-abilities-feedback/README.md:46:| Target version | `0.45.0`; the publish stamps `0.45.<run>` |
docs/stc/stc-45-abilities-feedback/README.md:92:`<major>.<package number>.<build>`: `0.45.<run>`, where `<run>` is the GitHub run number of the first publish
docs/stc/stc-45-abilities-feedback/receipts.md:24:**Path:** `artifacts/<epic>/<card-id>_cycle_receipt.md`, where `<epic>` is `cycle_0` for C0, C1 and `epic_0` …
docs/stc/stc-45-abilities-feedback/receipts.md:25:`epic_8` for E0 – E8. Evidence beside it under `artifacts/<epic>/<card-id>/` (logs, JSON, map files).
docs/stc/stc-45-abilities-feedback/receipts.md:30:# Cycle <card-id> — <epic> / <text>
docs/stc/stc-45-abilities-feedback/receipts.md:32:- **Card ID:** <card-id>   **Model:** opus | sonnet   **RETRO_ACTOR:** stc45-<card-id>
docs/stc/stc-45-abilities-feedback/receipts.md:33:- **Commit SHA(s):** <sha>   **Base SHA:** <sha>   **Lane / tree:** <lane> / <path>
docs/stc/stc-45-abilities-feedback/receipts.md:34:- **Files touched:** <list>, or for a population card the map file and its row count
docs/stc/stc-45-abilities-feedback/receipts.md:36:- **Acceptance criterion (verbatim from epic-breakdown.md):** <text>
docs/stc/stc-45-abilities-feedback/receipts.md:37:- **RED (pre-change command, exit code, failing line quoted; equals the lead's dispatch-log RED):** <text>
docs/stc/stc-45-abilities-feedback/receipts.md:38:- **GREEN (same command, output, `N passed` line):** <text>
docs/stc/stc-45-abilities-feedback/receipts.md:39:- **Figures:** <value> — <text: predicate and denominator> — <command> — <scope: `--workspace`, a crate, or a path> (a second implementation when it moves a baseline)
docs/stc/stc-45-abilities-feedback/receipts.md:42:- **Tests added, with their inventory rows:** <paths>
docs/stc/stc-45-abilities-feedback/receipts.md:57:- **Next-cycle plan:** <text>
docs/stc/stc-45-abilities-feedback/artifacts/README.md:3:Per-epic receipts and evidence. Each dispatched card writes `<epic>/<card-id>_cycle_receipt.md` (schema:
docs/stc/stc-45-abilities-feedback/artifacts/README.md:5:`<epic>/<card-id>/`. Nothing here may hold an operator's sample file, a fetched character file, a character name
docs/stc/stc-45-abilities-feedback/references/README.md:20:| `graphify-out/graph.json` (main checkout; built 2026-12-03 at `dbf1b52b66`) | `graphify query "<symbol>"` for callers, before a card's first write |
docs/stc/stc-45-abilities-feedback/progress.md:33:with parallel lanes is never resumed; a new run starts with `START=<card>`.)
docs/stc/stc-45-abilities-feedback/technical-design.md:15:`graphify query "<symbol>"` before its first write; a line number is a hint, a symbol is the reference.
docs/stc/stc-45-abilities-feedback/technical-design.md:23:builds.tsv ──► generator ──► <slug>.pcg ──► PCGen (pinned) ──► <slug>.values.txt + <slug>.pdf   (committed)
docs/stc/stc-45-abilities-feedback/technical-design.md:48:| Ability pool picks | `ability_budget` (`src/rules_core/ability_budget.rs:277`), via `budget_at_root` (`hub/abilities.rs:151`) | yes (`:295-300`) | `ability_pool:<sub-tab>` |
docs/stc/stc-45-abilities-feedback/technical-design.md:49:| Spells known | each class's `unmet_*_known_spell_conditions` | only for classes with that rule; bypassed by `spellsOutsideClassList` | `spells_known:<class>:<level>` |
docs/stc/stc-45-abilities-feedback/technical-design.md:59:A grant changes a number. That number's derivation text gains "; GM grant +N: <note>". The math block prints the
```
