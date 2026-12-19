# CODEX-191 cycle receipt

Card ID: CODEX-191 (found in CODEX-170). Status: complete.
YouTrack: CODEX-191 State Done (read back by REST after the write); comments: 3 (start, decision, closing); tag `todd-review` with the decision block at the top of the description (read back).
Found cards: none.
Commits on `stc48/found-CODEX-191` (`git log --grep 'found CODEX-191' origin/tranche-48` after landing): code, data regeneration, test text, this receipt. Base: origin/tranche-48 `2e1bbe0d4b`.
Write scope (lead grant 2026-12-17, the run 3 serial steps): the six files under Change and `data/sheet_rules/**`. No version file changes (D-27). `data/corpus` is not regenerated: no PF corpus generator reads `PinnedTree` (`grep -rln 'PinnedTree::load\|build_index(' --include=*.rs crates src apps` names only sheet-rule code, its tests, and `bin/sf_corpus.rs`, which is the SF corpus).

## Criterion
The YouTrack description: "load the plain rows of the 10 unconverted books into the pinned tree as `.MOD` targets only (or onboard those books), then regenerate data/sheet_rules so the 29 records converted from a support-file .MOD row get their plain row's tokens. Option 1 vs 2 is a book-scope decision."

## Decision (away rule, tag `todd-review`, block at the top of the card description)
Option 1. Reason: PCGen loads a support file only beside the book its `.pcc` line names (`ABILITY:support/botb_feats_bog.lst|PRECAMPAIGN:1,INCLUDES=Bastards of Golarion`, in the blood_of_the_beast `.pcc`), and applies its `.MOD` rows to that book's rows. Reading those books' plain rows as targets gives exactly PCGen's object. Onboarding 10 books (option 2) changes the package's book scope, which the operator set ("the ten books stay", `progress.md` Operator replies, 2026-12-09).

## Cause and fix
`PinnedTree` loads only the books in `system_books::BOOK_DIRS`. A `.MOD` row in a support file of a converted book whose plain row is in another book had no target, so `plain_targets_of_mod_records` found none, and the record held only its own `.MOD` row's tokens. `blood_of_the_beast:feat:divert_harm` had no prose, no prerequisites and no `granted_by`. Its two `closure_rows` were the same `.MOD` row twice.

Fix (option 1):
- `crates/codex-ingest/src/pcgen_import/sheet_rule/closure.rs`: new `ForeignRows` (plain rows only, `_pfs/` excluded, first wins by `(family, CATEGORY, KEY)`), held in the new field `PinnedTree::foreign`. It is built when the directory-read (PF) tree loads: `foreign_rows` reads every `PRECAMPAIGN:...,INCLUDES=<name>` of the converted books' `.pcc` files (`required_campaigns`). It finds each name's directory by the `CAMPAIGN:` line of the `.pcc` files under the system's own subtree (`campaign_name`). A name that two directories declare is skipped and never guessed, and so is a directory that is already converted. None of those rows goes into `files` or any other index, so no code that walks `files` sees them. New `PinnedTree::mod_target_cite` returns `mod_target`'s row as `(rel_path, line)`, or else the foreign plain row, with the same key, `.MOD`-shape and overlay checks. `closure` reads the base row's text from `foreign.rows` when the cite is not a tree file. It then reads every `.MOD` row of the key as before. `walk_lst` now calls a new `walk_files(dir, ext)`.
- `crates/codex-ingest/src/pcgen_import/sheet_rule/mod.rs`: `plain_targets_of_mod_records` works on cites `(rel_path, line)` through `mod_target_cite`. It still checks that the record is the only claimant of the plain row. `build_index` starts the closure from that cite.
- `convert.rs`, `ctx.rs`, `prereq.rs`, `weapon_membership.rs`: each test-only `PinnedTree { .. }` literal gets `foreign: Default::default()`.

## Figures
- Records converted from a `.MOD` row outside `_pfs/` whose plain row has no record and is not among the record's own `closure_rows`: 78 -> 49 (`python3 -I m191.py`, script below; run at base `2e1bbe0d4b` and at the data commit). The 29 that closed are exactly the card's: 9 ability, 8 class_feature, 12 feat. Their plain rows were in the 10 books (weapon_masters_handbook 5, blood_of_shadows 9, dragon_empires_primer 3, blood_of_angels 3, magical_marketplace 2, alchemy_manual 2, cohorts_and_companions 2, bastards_of_golarion 1, dungeoneers_handbook 1, ranged_tactics_toolbox 1; the `target books:` line of the script at base). After the fix the script's `target books:` line lists only converted books (core_essentials 21, core_rulebook 20, advanced_class_guide 5, pathfinder_unchained 2, advanced_players_guide 1). Those 49 are the many-claimant rows CODEX-170 left on purpose (`Default`, `Bloodline Tracker`, `Archetype Display` and the like).
- Changed record files: 29 (`git diff --name-only origin/tranche-48...HEAD -- data/sheet_rules | grep -v '/_' | wc -l`). Each one's `closure_rows[1]` is now the plain row in the other book (29 of 29, checked with a `json.load` loop over those files). For example, `divert_harm` cites `botb_feats_bog.lst:8` and then `bastards_of_golarion/bog_feats.lst:16`, and now carries prose, 5 prerequisites and 5 `granted_by`.
- Converter run: `cargo run -q --locked -p codex-ingest --bin sheet_rule_convert -- --write`, 11 min 20 s. It printed 20 kind lines summing to 108482 records, all `refused=0` (`awk` over the run's log).
- Defect lists, new rows: `unresolved-references` +21, all `martial_arts_handbook:ability:weapon_trick_*`. The plain rows in weapon_masters_handbook grant `Special Ability|Weapon Trick ~ <name>` rows that exist only in that unconverted book, so no record holds them. `undeclared-in-pinned-tree` +1 (`blood_of_the_beast:feat:blinding_flash: BlindingFlashDC`, a variable declared in its book). `literal-in-prose` +1 (`rogue_talent_focusing_attack: aspect (%LIST)`). Command: `git diff origin/tranche-48...HEAD -- data/sheet_rules/_defects`. These are honest rows of option 1: the book is not converted. Option 2 (onboarding) would close them, and the decision block names this.
- `data/sheet_rules/_tokens.json`: token counts move with the 29 records (`git diff --stat`: 58 lines).

## Tests (TDD)
- New unit tests in `closure.rs` (an existing test module, so no new test file and no inventory row):
  - `a_mod_rows_plain_target_in_an_unconverted_book_is_read_first`: the foreign target is found by cite, a row of another key finds none, the row stays out of `files`, and the closure cites the plain row and then the own `.MOD` row, with the plain row's `BONUS` read.
  - `a_pcc_names_the_campaigns_it_requires`: `PRECAMPAIGN` on its own line and on include lines, two `INCLUDES=` in one clause, a negated clause ignored, `CAMPAIGN:` with a tab.
  - Updated: `plain_targets_of_mod_records`' test in `mod.rs` maps cites, not `RowRef`s.
- Red: at base the two tests do not compile, because `ForeignRows`, `mod_target_cite`, `required_campaigns` and `campaign_name` do not exist. That is a compile red, not an assertion red. A second red came on the first run: the fixture's `.MOD` row had no `CATEGORY=FEAT|` and failed on `left: None` (fixture shape fixed to the real row, `botb_feats_bog.lst:8`).
- Green: `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --lib pcgen_import::sheet_rule::` -> `157 passed; 0 failed; 1 ignored` (local: test-01 and test-02 refused ssh).

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` at the data commit, exit 0: `39 changed files; 93 test files picked`. 13 "run now" commands; 200 slow tests are left to the PR check (desktop `codex_desktop` 115, `sheet_rule_convert_gate` 22, `codex` lib 41, and others). The full output is re-derived by the command.

Run of the 13 commands, each through `scripts/run_tests.sh -- bash -c "<command>"` (local; both guests refused ssh; exit 75 retried): see the table "Picked test run" below.

## Picked test run (code state `610854b699`, local; `passed`/`failed` = sums of the `test result:` lines of each log)
| # | command (cut) | exit | result |
|---|---|---|---|
| 1 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- character_hub:: class_catalog:: ...` | 0 | 706 passed, 0 failed, 115 ignored (slow) |
| 2 | `cargo test -p codex --bin class_census` | 0 | 1 passed |
| 3 | `cargo test -p codex --lib -- rules_core::ability_budget:: ...` | 0 | 427 passed, 0 failed |
| 4 | `cargo test -p codex-ingest --bin corpus_literal_sweep` | 0 | 13 passed |
| 5 | `cargo test -p codex-ingest --bin sheet_rule_convert` | 0 | 3 passed |
| 6 | `cargo test -p codex-ingest --bin v06_corpus_trap_report` | 0 | 9 passed |
| 7 | `cargo test -p codex-ingest --lib -- pcg_import::fixtures_tests:: ... pcgen_import::sheet_rule:: ...` | 0 | 217 passed, 0 failed, 1 ignored (the two new tests `... ok`) |
| 8 | `cargo test -p codex --test corpus_catalogs -- sheet_rule_book_collision_census::` | 0 | 1 passed |
| 9 | `cargo test -p codex --test source_audits -- rendered_prose_has_no_ingest_vocabulary::` | 0 | 1 passed |
| 10 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --test packaged_resources` | 0 | 2 passed |
| 11 | `cargo test -p codex-ingest --test ability_pool_picks --test class_proficiency_line_gate ...` (the picker's 1119-character list) | 0 | 128 passed, 0 failed |
| 12 | `python3 -m unittest .../structural_diff_test.py scripts/tests/test_token_coverage.py` | 0 | `Ran 67 tests ... OK` |
| 13 | `(cd apps/desktop && npm test -- src/characterHub/raceCreationCoverage.test.ts src/characterHub/rulesAndFeaturesSection.test.ts)` | 1, then 0 | first run: no `node_modules` in the new tree; after `npm ci`: `2/2 test files passed` |

## Audits (diff against origin/tranche-48)
1. Bundle-tag leaks: no output.
2. No-stub tokens (crates src apps scripts, case-insensitive): no output.
3. Name guard: `git diff origin/tranche-48... | python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 710 lines, 0 hits`, exit 0. Book titles in the first test text were changed to neutral names (`Book A` and so on) in `610854b699`.
4. PI: `bash scripts/verify.sh --local --only pi-sweep` -> `PASS pi-sweep (17 hits over src/rules_core/rules_catalog (1) + data/rules_tables (16), 16 baseline rows, 0 package stamps disagree)`. `--only declared-pi-audit` -> `PASS (clean)`.
5. Wired integration, the four checks (paths widened with `crates/**/*.rs`): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. E6 PDF: not an E6 card.

## Does not cover
- The 49 many-claimant records. They read only their own row, as CODEX-170 decided.
- Rows of an unconverted book that the plain row grants or names (the 21 weapon tricks, 1 variable). They are defect rows, not records.
- `.MOD` rows of the unconverted books themselves. Only the converted tree's `.MOD` rows are applied to a foreign plain row. PCGen would also apply that book's own `.MOD` rows of the key. None of the 29 is known to need one, but this was not measured.
- SF. The `.pcc`-read tree (`load_converted_books`) gets no foreign rows. No SF record of this shape was measured.
- The slow tier (`sheet_rule_convert_gate` and the other slow tests). They run in the PR check, per AGENTS.md rule 10.

## The measurement script (`m191.py`)
Run from the repo root with `python3 -I`; reads `$PCGEN_CORPUS_ROOT` (default `~/workspace/repos/pcgen/data`). `-v` lists each record and its target.
```python
import json,os,glob,collections,sys
root=os.environ.get('PCGEN_CORPUS_ROOT',os.path.expanduser('~/workspace/repos/pcgen/data')).rstrip('/')+'/'
cache={}
def lines(p):
    if p not in cache:
        try: cache[p]=open(root+p,encoding='utf-8',errors='replace').read().split('\n')
        except OSError: cache[p]=[]
    return cache[p]
recrows=set(); modrecs=[]
for f in glob.glob('data/sheet_rules/*/*/*.json'):
    try: d=json.load(open(f))
    except ValueError: continue
    for r in d if isinstance(d,list) else []:
        cr=(r.get('provenance') or {}).get('closure_rows') or []
        if not cr or '#' in r['id']: continue
        p,n=cr[0].rsplit(':',1); recrows.add((p,int(n)))
        L=lines(p); first=L[int(n)-1].split('\t')[0] if int(n)<=len(L) else ''
        if first.endswith('.MOD') and '/_pfs/' not in p: modrecs.append((r['id'],p,first,set(cr)))
idx=collections.defaultdict(list)
for p in glob.glob(root+'pathfinder/**/*.lst',recursive=True):
    rel=p[len(root):]
    if '/_pfs/' in rel: continue
    for i,l in enumerate(lines(rel),1):
        if not l or l.startswith('#'): continue
        f=l.split('\t'); name=f[0].strip()
        if name.endswith('.MOD') or '.COPY=' in name or not name: continue
        key=next((x[4:] for x in f if x.startswith('KEY:')),name)
        cat=next((x[9:] for x in f if x.startswith('CATEGORY:')),'')
        idx[key.upper()].append((rel,i,cat.upper()))
aff=collections.Counter(); books=collections.Counter(); out=[]
for rid,p,first,cr in modrecs:
    nm=first[:-4]; cat=''
    if nm.startswith('CATEGORY=') and '|' in nm: cat,nm=nm[9:].split('|',1)
    cands=[c for c in idx.get(nm.upper(),[]) if (not cat or c[2]==cat.upper())]
    if cands and not any((c[0],c[1]) in recrows for c in cands) and not any(f'{c[0]}:{c[1]}' in cr for c in cands):
        aff[rid.split(':')[1]]+=1
        for c in cands: books[c[0].split('/')[3] if c[0].count('/')>3 else c[0]]+=1
        out.append((rid,p,[f'{c[0]}:{c[1]}' for c in cands]))
print('records whose own row is a .MOD (outside _pfs/):',len(modrecs))
print('of them, plain target row has no record and is not read:',sum(aff.values()),dict(aff))
print('target books:',dict(books))
if '-v' in sys.argv:
    for o in out: print(*o)
```
The script from CODEX-170's receipt now prints 915 and 179. It reads `closure_rows[0]`, which since `5f1170c89a` is the record's own row, and it does not check whether the plain row is cited. So it no longer measures this, and `m191.py` adds that check.
