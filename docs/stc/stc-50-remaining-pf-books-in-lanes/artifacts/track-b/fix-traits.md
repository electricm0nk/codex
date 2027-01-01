# Tool fix "traits": the trait kind, and the file lists from book.json

Branch `stc50/fix-traits` from `origin/tranche-50` at bd00293914. Files: `scripts/book_lane.py`,
`scripts/book_registry.py`, `scripts/tests/test_book_lane.py`, `scripts/tests/test_book_registry.py`, this receipt.
No Rust changed, no cargo build run.

## How a held book got its traits

The held `trait_generic/` folders (`ls -d data/corpus/*/trait_generic`: advanced_players_guide, inner_sea_gods,
inner_sea_races, ultimate_campaign, ultimate_psionics; 487 records, `ls data/corpus/*/trait_generic/*.json | wc -l`)
were written by `scripts/ingest_generic_kind.py --kind trait --ledger <ledger>` (commit 11a84bced5, "run
ingest_generic_kind --kind trait"). It is Python, reads an inventory and a `no_record` ledger, and handles Product
Identity by itself (a `NAMEISPI:YES` or blacklisted name ships under a neutral name, a blacklisted token is
redacted). The trait pool (`src/rules_core/trait_pool.rs`) reads `data/corpus/*/trait_generic/` for every book. So
the lane tool is the right place, and no per-book list exists for the kind.

## What changed

1. **Lane makes the trait kind.** `make_records` runs `ingest_generic_kind --kind trait` the same way as
   `ingest_ability` and `ingest_race_trait_generic` (the lane's one-book inventory and ledger).
2. **Adventure-path parts find their folder.** The three ingests look a book's PCGen folder up by its name. An
   adventure-path id (`carrion_crown_players_guide`) is not its folder name (`players_guide`), so every unit was
   silently unresolved. The lane now gives each ingest the book's own folder. Before the change, 20 adventure-path lane
   books held 0 of their ability units and 1 held 0 race traits; legacy_of_fire_players_guide held 13 of 13
   (the loop over `origin/stc50/book/*` whose `pcgen_path` holds `/adventure_path/`, printing `kinds.ability` and
   `kinds.race_trait` held/pcgen from each `book.json`). Of the 78 lane books with trait units (1318 units), 20 are
   adventure-path players' guides (`for r in $(git for-each-ref --format='%(refname:short)' 'refs/remotes/origin/stc50/book/*'); do id=${r#origin/stc50/book/}; git show $r:data/corpus/$id/book.json | python3 -c "import json,sys;m=json.load(sys.stdin);k=m['kinds'];'trait' in k and print(k['trait']['pcgen'],m['pcgen_path'])"; done`, then `wc -l`,
   `awk '{s+=$1}END{print s}'`, `grep -c players_guide`).
3. **`book_lane.py make --id <id> --kind <k> [--kind ...]`.** This is the join-side command. It works on a lane
   folder that already exists, and takes the path from its `book.json`. It makes only the named Python kinds
   (`MADE_KINDS`: the simple kinds, ability, race_trait and trait) for the units not held. It runs `book_lane_data`
   when it is on PATH, then recounts `book.json` and `LICENSE.json`. It refuses any other kind.
4. **`book.json` names each kind's files.** `kinds.<k>.files` lists the files the kind's units come from,
   relative to the book folder, sub-folder included. The inventory carries only the file name. `run` and `make` write
   it.
5. **`book_lane.py files --id <id> --kind <k> ...`.** Prints `<kind>\t<corpus path>` from `book.json`, for the
   join's by-hand gap rows (`BookInput` in `gen_feat_gap_tables.rs` and `gen_equipment_gap_tables.rs`, `BookSpec` in
   `cache_gen/feat_gap.rs`). A feat or equipment unit can sit in a file of another type (disciples_doctrine
   `dd_abilities_class*.lst`). The gap generators read every row of a listed file as that kind, so such a file
   prints as a `# ... not a feat file` line and is not listed.
6. **The class feature anchor comes from book.json.** `book_registry.py` `derived_fields` takes `file` (the
   `class_feature_primary_files` row) from `kinds.class_feature.files`: the top-level `*abilities_class*` file if
   there is one, otherwise the first sub-folder one with its folder (`support/boa_abilities_class_acg.lst`). Both
   readers join it to the book folder: `resolve_book_file` in class_feature.rs and `generate_all` in
   class_feature_grants.rs. Before this change, the row was derived only when the top level held exactly one such
   file, so blood_of_angels printed a todo.
7. **`run` keeps `book.json` `registry`.** This closes J1's todo "`book_lane.py run` drops `book.json` `registry`".

## Tests (TDD)

Red first, each for its reason. With the oracle env set,
`cd scripts && python3 -m unittest tests.test_book_lane.KindFiles tests.test_book_lane.TraitLane tests.test_book_registry.PrimaryFileFromTheManifest`
gave 4 failures and 2 errors: no `trait_generic` folder, `files` an invalid choice, `file` None. After the change,
7 OK. Then `python3 -m unittest tests.test_book_lane tests.test_book_registry tests.test_book_counts`: 28 OK.
`python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`: PASS (exit 0).
`python3 scripts/test_inventory.py check`: `ok: 1448 units = 1448 inventory rows`. No new test file, so no new
inventory row.

## Proof on real books (not committed)

In this tree I checked out 6 lane folders (`git checkout origin/stc50/book/<id> -- data/corpus/<id>`). On each I ran
`book_lane.py make --id <id> --kind trait` with `PATH=$HOME/cargo-target/stc50-lane-tool/bin:$PATH`, then
`book_lane.py check --id <id>`. Afterwards the folders were taken out of the index and deleted, and
`git status --porcelain` lists only the 4 scripts.

| Book | trait held/PCGen after (`ls data/corpus/<id>/trait_generic \| wc -l`) | lane check |
|---|---|---|
| faction_guide | 29/29 | green |
| divine_anthology | 37/37 | green |
| carrion_crown_players_guide (adventure path) | 6/6 | green |
| blood_of_angels | 20/20 | green |
| disciples_doctrine | 13/13 | green |
| arcane_anthology | 7/7 | green |

Five records checked by hand against the PCGen line (`sed -n <line>p` of the cited file):

| Record | PCGen line | Agrees |
|---|---|---|
| faction_guide `trait_faithful_feedback` | `pcfg_abilities.lst:25` | name, KEY, CATEGORY Special Ability, TYPE Trait.BasicTrait.FaithTrait, PREMULT, DESC; OGL |
| faction_guide neutral `..._lst_13` | `pcfg_abilities.lst:13` `NAMEISPI:YES` | neutral name (declared PI, as held ultimate_campaign traits); TYPE CombatTrait, PRECLASS Barbarian=1, DESC "rage ... 3 additional rounds" |
| faction_guide neutral `..._lst_26` | `pcfg_abilities.lst:26` | TYPE FaithTrait, DESC "+1 trait bonus ... necromancy" |
| faction_guide neutral `..._lst_43` | `pcfg_abilities.lst:43` | TYPE SocialTrait, DESC "+1 trait bonus on Bluff or Intimidate" |
| carrion_crown_players_guide `chance_savior` | `ccpg_abilities.lst:8` | CATEGORY, TYPE Trait.CampaignTrait, PREMULT, DESC, BONUS:COMBAT\|INITIATIVE\|2\|TYPE=Trait, SOURCEPAGE p.12 |

`files` on the real books: arcane_anthology prints `support/arca_feats_pop.lst` (feat) and
`_pfs/pfs_arca_equip_general.lst` (equipment). divine_anthology prints `support/da_feats_ism.lst` and
`support/da_equip_magic_items_isg.lst`. disciples_doctrine prints `dd_feats.lst` and puts its two
`dd_abilities_class*.lst` files on `#` lines. `derived_fields` gives blood_of_angels `support/boa_abilities_class_acg.lst`
and divine_anthology `da_abilities_class.lst`.

## How a join uses it

The oracle env is set (`eval "$(bash scripts/fetch-pcgen-oracle.sh --quiet)"`), and the prebuilt `book_lane_data`
is on PATH.

1. After the checkout loop of section 5, for each book in the batch:
   `python3 scripts/book_lane.py make --id <id> --kind trait`. Add `--kind ability --kind race_trait` for an
   adventure-path part. This writes `data/corpus/<id>/trait_generic/` and `kinds.*.files`, recounts `book.json` and
   `LICENSE.json`, and keeps `registry`. It takes about 40 to 60 s a book, measured on the 6 books above. Lane
   branches made from now on get traits from `run` itself.
2. `python3 scripts/book_registry.py --join <ids>`. The `class_feature_primary_files` row is now derived for a
   book whose abilities_class files are in a sub-folder or several.
3. The by-hand gap rows: `python3 scripts/book_lane.py files --id <id> --kind feat --kind equipment`. Copy the
   non-`#` paths into `BookInput.files` and the feat `BookSpec.files`. A `#` line stays out; it is a todo entry.
4. Then the generators, the converter and `book_counts.py` as before. Traits need no list and no generator: the
   trait pool and the converter read `trait_generic/`. Pins that count trait records move by their failing test,
   as other by-hand pins do. None is in `book_counts.py` `BY_HAND` today (`grep -n -i trait scripts/book_counts.py`
   prints nothing).
5. Rerunning `book_lane.py run` per book (J3 decision 4) no longer needs `registry` saved and put back.

## Decisions (made without the operator)

1. Traits are made in the lane tool, by the ingest the held books used. No new writer was added.
2. The adventure-path folder fix is in the lane, not in the three ingests: it is one line in a file this task owns,
   and the ingests' own resolution is unchanged for their whole-tree runs.
3. The feat and equipment gap rows stay by hand, fed by `files`. Making them generated blocks would touch three
   shared Rust files while other joins (J2 to J4 prep branches) hold hand rows for the same books. A generated row
   would duplicate those rows.
4. The 7 disciples_doctrine "feat" units in `dd_abilities_class*.lst` are `CATEGORY:Special Ability` rows (for
   example `dd_abilities_class_iswg.lst:8`, Variant Channeling). Listing their files would turn every class feature
   row of the file into a feat gap row, so `files` leaves them out on a `#` line.

## Not covered

- No join was run. The converter, the trait pool and the sheet-rule pins were not run on lane trait records. A
  test that pins a trait count will move at the join.
- `ingest_simple_filename_kinds` (template, domain, ...) got no adventure-path folder fix: it takes `--pcgen-root`
  and was not read. Adventure-path lane books with those kinds may still hold 0 of them.
- An id with a blacklisted term (bastards_of_golarion, cheliax_empire_of_devils) gets neutral trait names that
  embed the id, the same defect J3 names for ability.
- The `files` filter is a file-name word (`feat`, `equip`). A real feat file named otherwise would print as `#`.
- Class feature units in files without `abilities_class` in the name are still dropped by
  `units_from_inventory_json` (its `EXTRA_CLASS_FEATURE_SOURCE_FILES` allowlist). None was seen in the 6 books.
- Only 6 of the 127 lane branches were run. The other 72 trait books are untested.

## Todo entries

- Gap rows still by hand, now from `book_lane.py files` | `gen_feat_gap_tables.rs`, `gen_equipment_gap_tables.rs`,
  `cache_gen/feat_gap.rs` | `python3 scripts/book_lane.py files --id <id> --kind feat --kind equipment`
- disciples_doctrine 7 feat units are Special Ability rows in abilities files: an inventory kind question |
  `scripts/book_inventory_producer.py` | `python3 scripts/book_lane.py files --id disciples_doctrine --kind feat`
- Simple kinds in adventure-path parts unresolved? | `scripts/ingest_simple_filename_kinds.py` |
  `python3 scripts/book_lane.py run --id <ap id> --pcgen-path <path>` and read `kinds` in book.json
