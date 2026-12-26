# Rulings lane: the tools after the operator rulings of 2026-12-25, and every system run again

Parked branches only (no pull request, no merge). Pinned oracle PCGen `7f818006e3`
(`git -C "$PCGEN_REPO_DIR" log -1 --oneline`). Commands assume `export PCGEN_REPO_DIR=<pcgen checkout>
PCGEN_CORPUS_ROOT=<pcgen checkout>/data` and `book_lane_data` on PATH (built once with
`RUSTFLAGS="-C link-arg=-fuse-ld=lld" cargo build --locked --release -p codex-ingest --bin book_lane_data`; no crate
change in this lane). BASE `50868e6006` (`git merge-base origin/tranche-50 origin/system/modern`). No name that PCGen
flags is written here.

## Part 1: step T (the tools, on `system/modern`)

`rerun-progress.md` did not exist (`git show origin/system/modern:docs/stc/system-lanes/rerun-progress.md`: does not
exist), so the lane started at T0.

- T0 `093cc6f4ae`: the tool files of `system/fantasy_craft` `0741f2095d`, files only
  (`git diff --name-only BASE origin/system/fantasy_craft -- scripts crates docs/testing`: 17 files, 7 of them
  different from `system/modern`). The six unit files `142 passed, 2 skipped` (the 2 skips: no PCGen checkout in that
  shell; with it set, all ran in the next steps); `python3 scripts/test_inventory.py check`
  `ok: 1453 units = 1453 inventory rows`.
- T1 `8d0ea9a3c2` (R1), T2 `2f15f04a18` (R3), T3 `489c7f6b99` (R2, R4), T4 a `f970a65c33`, T4 b `8c2689de86`,
  T4 c `1d6d05bc66`, T4 d `7e21d20942`.

### T1 (R1): rules removed, found by reading the tools

| rule | file, function | what it did |
|---|---|---|
| `many unmarked names` hold | `book_lane._own_hold_rules`, `UNMARKED_NAMES_OVER`; `system_records.unmarked_names` | held a book with more than 1 capitalised word in no SRD row |
| designation hold | `book_lane.designation_files`, `designation_terms`, `designation_hits`, `DESIGNATION`, `DESIGNATION_TEXT`, `TEXT_FILE` | held a book whose rows hold a term a folder text designates closed or Product Identity |
| K1 deity names book-wide | `system_records.book_kind_names`, `KIND_RULE_TAGS`, used by `split_pi` | redacted every deity name (name, KEY, OUTPUTNAME) in every record of the book |
| deity rename in the writers | `ingest_simple_filename_kinds.NAME_ALWAYS_PI_KINDS`, switched off for a system book by `book_lane.unflagged_names_kept` | renamed every deity record (`codex_generated_name`) |
| modern B5 `None` exception | `system_records.restore_no_deity`, `NO_DEITY_NAMES`, its branch in `finish_book` | undid the rename for a `None` row (no longer needed: nothing is renamed) |
| fixed Pathfinder term list in the writers | `normalized_term_hit`, `blacklist_term_hit_including_concatenated` in the 4 writer modules (and `ingest_ability.scrub_blacklist_pi_tokens` through them), switched off for a system book by `book_lane.unflagged_names_kept` | renamed a record or hid a token or description holding a term of `pi_scrub.PI_BLACKLIST_TERMS` |
| the same list in the lane's own pass | `system_records._blacklist_scrub` (used by `finish_tokens`, `write_mod_records`, `_scrub_lines`) | hid a `.MOD`, `.COPY=` or class-line token holding such a term |
| hand list rows about names | data, not code: `docs/stc/system-lanes/35e-holds.tsv` (only hand list on any branch: `for b in <11>; do git ls-tree --name-only origin/system/$b docs/stc/system-lanes/ \| grep holds; done`) | 19 of its 21 rows give a name or setting reason; the 2 rows with a licence or permission reason are kept (step S, `35e`) |

Kept, not a name rule: `book_lane.third_party_names` (it only labels a unit that was not written; it holds and hides
nothing); `INV.THIRD_PARTY_LEFT_OUT` (a fixed list of Pathfinder unit ids; no system id is in it); `pi_review needed`
from a `LICENSE:` line that claims names (kept by T3).
Pathfinder and Starfinder keep the term list and the deity rename: the switch is made only inside
`make_system_records` (system books). Tests changed that pinned the old rules (said in the commit):
`HoldRules::test_each_rule` and `::test_status_held_column_count_and_todo` (the designation book is not held; held
10 -> 9; the hand list row of the fixture now has a licence reason), `KindRuleNames` (now: an unflagged deity is
kept, a flagged one is redacted everywhere), `NoDeityRow` (the other deity is not renamed), `UnmarkedNamesHold` ->
`NoHoldForUnmarkedNames`, `SmallSystemEntries::test_the_real_books` (no count); new `NoFixedBlacklistInSystemBooks`.
Red first: 6 failed (`python3 -m pytest scripts/tests/test_system_lane.py -k "HoldRules or NoHoldForUnmarked or
KindRuleNames or NoDeityRow or NoFixedBlacklist"`), each on the old rule.

### T2 (R3)

Removed `scripts/srd_pi_terms.txt`, `system_records.srd_pi_terms`, `term_forms`, `srd_pi_term_forms`,
`SRD_PI_TERMS_FILE`, `TERM_ENDINGS`, their use in `split_pi`, the `book.json` field `license.srd_pi_terms` (and the
terms are no longer subtracted from `license.pi_names`); the guard `test_system_lane_no_protected_names.py` no longer
lists the term file. Tests removed (they pinned the list): `SrdPiTerms`, `SrdReservedPersonNames`, `FixedTermEndings`,
`SystemTermSections`; new `NoFixedTermList` (red first: `True is not false`, the file existed). No test file added or
removed: `python3 scripts/test_inventory.py check` `ok: 1453 units = 1453 inventory rows`. `LICENSE.json` had no
term field (`grep -n srd_pi scripts/book_lane.py` after the change: none).

### T3 (R2, R4)

Kept with their tests green (`HoldRules`, `CopyrightPermission`, `BookPiList`, `PiGateInTheCheck`,
`MarkedRulesWordsReason`, `PrecampaignNamedNeeds`, `KindRuleNames`): hiding of flagged names, also book-wide and in
needs (`split_pi`, `pi_gate`); holds `ISLICENSED:YES`, permission and policy sentences (`INFOTEXT:`, `LICENSE:`,
`COPYRIGHT:`, artwork sentences aside), not open content, homebrew, another game mode, a need that is held,
`pi_review needed`, a hand list row. New: `book_lane.private_deal_places` / `private_deal` and
`system_lane_status.private_rows` / `render_private`: `python3 scripts/system_lane_status.py <S>` writes
`docs/stc/system-lanes/<S>-private-repo.tsv` (columns `id`, `pcgen_path`, `where` = `<file>:<line> (<rule>)`,
`hold` = `own` or `need <id>`). Test `PrivateRepoList` (2; red first: `no attribute 'private_deal_places'` and the
file missing).

### T4

- (a) `book_inventory_producer` (`CLASS_SUB_HEADS`): a `SUBCLASS:`, `SUBCLASSLEVEL:`, `SUBSTITUTIONCLASS:` or
  `SUBSTITUTIONLEVEL:` line under a `CLASS:` row of the book takes the class-line reason (`... (in its class record:
  data.class_lines)`), not the tag-headed reason (`... not ingested`). Test `ClassSubLinesNotTagHeaded` (red first:
  4 lines under the tag-headed reason).
- (b) Counted first by scratch `racecount.py` (appendix) over the own RACE files of every `.pcc` of the system:
  gaslight `CR and no MONSTERCLASS 6, both 30, MONSTERCLASS and no CR 0, neither 14` (2 files); darwins_world_2
  `1, 54, 0, 0` (3 files); modern for comparison `33, 406, 55, 22` (17 files). Entry `race_rule: monsterclass` for
  both. Test `SmallSystemEntries` (red first: `None != 'monsterclass'`).
- (c) Over the 11 system folders, the `.lst`/`.pcc` files that are not UTF-8: `sagaborn_rpg` 2, others 0 (scratch
  `python3` decode of every file). `system_lane.decode`/`read_file` (UTF-8, else Windows-1252, a byte it leaves
  undefined as U+FFFD), used by the lane readers, the enumeration (`CP1252_FALLBACK`, on only inside
  `book_lane.run_system`) and the writers' row readers (patched for a system book only). `book.json`
  `files.read_as_windows_1252` lists the files and a todo line says so; no other file changes. Test
  `Windows1252Files` (red first: `UNCLASSIFIED_FILES`).
- (d) Test `SingleValueThroughTheRun`: a RACE `.MOD` row and a `.COPY=` row through `run_system` give one `CR`
  value each. Green with no code change; a scratch mutation (`is_single_value('CR')` forced False) makes it fail
  (1 failure), so it can fail.

### T5

- Added in step S1 (found when the status ran on a clean branch), `56055fcb4e`: `system_lane_status.py --branch <name>`
  (default `system/<S>`) names the `origin/` branch whose folders the column `folder on origin/system` reads, so
  `system/35e-clean` and `system/deadlands-clean` are read, not the old branches. Test `StatusBranchOption` (red
  first: `unexpected keyword argument 'branch'`).

- The six unit files (`python3 -m pytest scripts/tests/test_system_lane.py scripts/tests/test_system_records.py
  scripts/tests/test_book_lane.py scripts/tests/test_system_lane_trial.py scripts/tests/test_book_inventory_producer.py
  scripts/tests/test_system_lane_no_protected_names.py -q`): `142 passed` at `7e21d20942`.
- Pathfinder and Starfinder: `python3 scripts/book_inventory_producer.py --check --out
  docs/work-inventory.pathfinder-1e-added.json` `OK docs/work-inventory.pathfinder-1e-added.json books=23`.
  Every change of step T acts only for a system book (`system` flag of the enumeration, `make_system_records`,
  `run_system`), so no Pathfinder writer output changes; no Pathfinder book was run end to end.

## Appendix (scratch, not committed)

- `racecount.py <system>...`: every row of every own RACE file of the system's `.pcc` (not a comment, not a
  `TAG:` header, not `.MOD`/`.FORGET`), counted by `CR:` and `MONSTERCLASS:`.

## Part 2: every system run again (step S)

Per system, the receipt `docs/stc/system-lanes/<S>-rerun.md` on its branch. Before: the totals line of the status file
on the branch before this lane; after: `git show origin/system/<branch>:docs/stc/system-lanes/<S>-status.md | grep
'^Totals'` (folders on branch, held, records); private repo: `git show origin/system/<branch>:docs/stc/system-lanes/
<S>-private-repo.tsv | awk 'NR>3' | wc -l`. Held counts every `.pcc` with a hold reason (campaigns, homebrew and other
game modes too).

| system | branch | books on the branch before | after | held | private repo | records |
|---|---|---|---|---|---|---|
| 35e | `system/35e-clean` | 62 | 74 | 62 | 50 | 25964 |
| deadlands | `system/deadlands-clean` | 0 | 5 | 0 | 0 | 1713 |
| 3e | `system/3e` | 10 | 65 | 15 | 8 | 18476 |
| modern | `system/modern` | 15 | 43 | 9 | 9 | 12185 |
| darwins_world_2 | `system/darwins_world_2` | 0 | 2 | 0 | 0 | 1336 |
| sidewinder | `system/sidewinder` | 0 | 2 | 0 | 0 | 919 |
| spycraft | `system/spycraft` | 0 | 0 | 2 | 0 | 0 |
| gaslight | `system/gaslight` | 0 | 1 | 0 | 0 | 1907 |
| sagaborn_rpg | `system/sagaborn_rpg` | 0 | 1 | 0 | 0 | 543 |
| 5e | `system/5e` | 0 | 0 | 2 | 0 | 0 |
| fantasy_craft | `system/fantasy_craft` | 0 | 0 | 1 | 1 | 0 |
| **all** | | 87 | 193 | 91 | 68 | 63043 |

- One more tool fix during step S, on this branch and carried to every system branch: `ffb51fa4e5` (a single-value
  token written twice in its own row keeps the later value in a merge; found by the 35e S4 check, 2 records).
- S6 (R5): `git push origin --delete system/35e` and `... system/deadlands` were refused (HTTP 403). No other way was
  tried. `system/35e` and `system/deadlands` keep their old history; the clean work is on `system/35e-clean` and
  `system/deadlands-clean`: the operator deletes the two old branches and pushes the clean ones in their place.
- Open questions for the operator, from the receipts: the books held only as `pi_review needed` for a flagged name that is also a rules word (no other hold rule, or held only through a need held that way): 7, 35e_dragons, 35e_evil, 35e_questionloyalty, 35e_midnight35, 3e_dragons, 3e_evil, spycraft_book (fix lane 5 F7; derived by
  `python3 -c 'import os,sys;sys.path.insert(0,"scripts");import book_lane as L,system_lane as S,system_records as SR;c=os.environ["PCGEN_CORPUS_ROOT"];o=lambda r:bool(r) and all(k=="pi" and t.startswith("pi_review needed (marked rules word") for k,t in r);[print(S.book_id(c,p)) for s in S.SYSTEMS for d,_,fs in sorted(os.walk(os.path.join(c,s))) for f in sorted(fs) if f.endswith(".pcc") for p in [os.path.relpath(os.path.join(d,f),c)] if (lambda own,nd:(o(own) and not nd) or (not own and nd and all(o(L.own_hold_rules(c,q)) for q in nd)))(L.own_hold_rules(c,p),[q for q in SR.needed_pccs(c,p) if L.own_hold_rules(c,q)])]'`
  on the tools of fix lane 5, pinned PCGen). The 14 books once listed here as held only by a `LICENSE:` line all carry `ISLICENSED:YES` too (R4); `pi_review needed` books with marked rules words (35e 12, 3e 7, modern 2, spycraft 2); the 5e
  `universal_rules` book (no licence lines at all) that the SRD 5.0 book needs.
