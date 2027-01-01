# Tool fix: neutral names free of blacklisted terms

Branch `stc50/fix-neutral-names` from `origin/tranche-50` (`bd00293914`). Race ruling D-2: narrow tests only.

## The defect

A record whose name is Product Identity ships under a neutral name built from its coordinates:
`Codex-Named Unit (<kind>_<book id>_<file>_<line>)`. Three book ids hold a blacklisted term
(`src/rules_core/pi_screening.rs` `PI_BLACKLIST_TERMS`): `dungeons_of_golarion`, `bastards_of_golarion`,
`cheliax_empire_of_devils`. Their neutral names then carry the term, and `declared-pi-audit`
(`BLACKLIST-TERM-SHIPPED` on `data.key` and `data.name`) fails (J2 decision 9, J3 decision 1, J4 decision 1).
And `gen_feat_gap_tables` had no neutral rename for a feat whose own name holds a term: it hard-stopped on
champions_of_purity `cop_feats.lst:11` (J4 decision 2).

`cities_of_golarion` passes only because it has no neutral-named record in `data/corpus`
(`grep -rl "Codex-Named Unit" data/corpus/cities_of_golarion | wc -l` prints 0). It is not a mechanism.

## The fix

Every writer of a neutral name goes through one of two twins (`grep -rn 'NAME_PREFIX} (\|NAME_PREFIX} ({' scripts src crates`
finds only these two formats): `scripts/codex_neutral_name.py` (the lane ingests: `ingest_simple_filename_kinds`,
`ingest_ability`, `ingest_generic_kind`, ...) and `src/rules_core/codex_neutral_name.rs` (the Rust generators:
`gen_equipment_gap_tables`, `cache_gen::class_feature`, `equipment_gap`, the converter, ...).

1. Both twins now replace each blacklisted term in the coordinate id with `pi` (`without_terms` /
   `_without_terms`): a term of 6 letters or more wherever it stands, a shorter one as a whole `_`-bounded word
   (the two ways the screen finds a term). `cheliax_empire_of_devils` -> `pi_empire_of_devils`,
   `dungeons_of_golarion` -> `dungeons_of_pi`. An id with no term is unchanged byte for byte. Decision: `pi`, not
   the term's index (the Rust and Python term lists hold the same set in a different order, so an index would
   differ between the twins) and not the book's short code (no writer has it at hand).
2. `gen_feat_gap_tables`: a feat whose key or name holds a term (`pi_screening::any_term_hit`) is renamed to
   `neutral_key("feat", <book>, <file>, <line>)` (`rename_blacklisted`; parse_lst now keeps the line). A
   `NAMEISPI:YES` feat is still dropped, as before.
3. `cache_gen::feat_gap`: a renamed row carries no real name to search the `.lst` for, so `find_neutral_citation`
   cites it at the file and line its key names; otherwise `find_citation` as before.

Decision: the fix sits in the shared twins (join side and lane side at once), so the next generator run makes
clean names. The lane data already on the branches holds the old names; the fix-up below remakes them.

## How a join uses it

For each of the three books, right after `git checkout origin/stc50/book/<id> -- data/corpus/<id>` and before
the generators:

```
export PCGEN_CORPUS_ROOT=$HOME/workspace/repos/pcgen/data PCGEN_REPO_DIR=$HOME/workspace/repos/pcgen
export PATH=$HOME/cargo-target/stc50-lane-tool/bin:$PATH
find data/corpus/<id> -name 'codex_named_unit_*.json' -delete
python3 scripts/book_lane.py run --id <id> --pcgen-path "$(python3 -c "import json;print(json.load(open('data/corpus/<id>/book.json'))['pcgen_path'])")"
python3 scripts/ingest_race_trait_generic.py --remediate --book <id>
python3 scripts/book_lane.py check --id <id>
```

The deleted files are exactly the lane's neutral-named records; the lane run remakes them under the new name
(the ingests rewrite every unit not held). The `--remediate` line is for bastards_of_golarion (see "Not covered").
Then the join as usual. Pins and lists that move:

- champions_of_purity: put its `BookInput` back in `gen_feat_gap_tables.rs`, `BookSpec` in
  `cache_gen/feat_gap.rs` and its `feats_all.rs` chain entry (J4 took them out); `gen_feat_gap_tables` no longer
  stops and prints `1 record(s) renamed under a neutral name`; the feat gap pins move by its rows
  (`python3 scripts/book_counts.py --write`).
- `sheet_rule_convert --write` renames the converter's own neutral ids of books whose id holds a term: 28
  occurrences in 20 files under `data/sheet_rules`
  (`git grep -c -E "codex_named_unit_[a-z_]*(cities_of_golarion|heroes_of_golarion|andoran_birthplace)" -- data/sheet_rules | awk -F: '{s+=$2} END{print s, NR}'`),
  for example `codex_named_unit_feat_cities_of_golarion_cog_feats_lst_12` -> `..._feat_cities_of_pi_cog_feats_lst_12`.
  No test pins one of them (`git grep -n -E "(cities_of_golarion|heroes_of_golarion|andoran_birthplace_of_freedom)_[a-z]+_lst" -- '*.rs' '*.py' ':!data/sheet_rules'` prints nothing).

## Proof

Tests (red first, then green):

- `scripts/tests/test_codex_neutral_name.py` `BookIdHoldingABlacklistTermTest` (2 tests): red with
  `AssertionError: 'Golarion' is not None`, green after. `python3 -m unittest scripts/tests/test_codex_neutral_name.py scripts/tests/test_declared_pi_shipping_defect2_regen.py scripts/tests/test_ingest_ability_pi_rename.py scripts/tests/test_ingest_simple_filename_kinds.py`: 48 tests OK (1 skipped).
- `src/rules_core/codex_neutral_name.rs` `no_blacklisted_term_survives_in_the_neutral_name`: red
  (`left: Some("Golarion")`), green after. `scripts/run_tests.sh -- cargo test -p codex --lib -- rules_core::codex_neutral_name:: rules_core::pi_screening::`: 59 passed.
- `gen_feat_gap_tables` `a_feat_whose_name_holds_a_blacklisted_term_ships_under_its_neutral_name` and
  `cache_gen::feat_gap` `a_neutral_named_row_is_cited_at_the_file_and_line_its_key_names`: written with the code
  (their red is a compile error, the functions did not exist). **Not run**: `scripts/run_tests.sh -- cargo test -p codex-ingest --lib --bin gen_feat_gap_tables -- feat_gap pi_screen_tests` waited 40 minutes for a host cargo slot and was stopped at the time box. The feat rename is not proven on a compiled run, nor on the real `cop_feats.lst:11` (the book's `BookInput` exists only on `origin/stc50/batch-4-prep`).

Real books (lane data checked out into this tree, fix-up run, then removed): dungeons_of_golarion,
bastards_of_golarion, cheliax_empire_of_devils. Deleted and remade 1, 10 and 3 neutral-named records; `book_lane.py check`
green for each. Every `data` string of their 53 records screened with `pi_scrub.blacklist_term_hit_including_concatenated`:
0 hits over the 53 records (a `glob` over `data/corpus/<id>/**/*.json` without `book.json`, `LICENSE.json`, `_*`). Before the `--remediate` line: 1 hit, `half_orc_mountain.json` (see "Not covered"). The Rust stage `bash scripts/verify.sh --local --only declared-pi-audit` was not run (it builds `codex-ingest` in another profile; host cargo slots were full).

Five records against the PCGen lines (`awk 'NR==<line>' <file>` in `$PCGEN_CORPUS_ROOT`):

| Record (new key) | PCGen line | Agrees |
|---|---|---|
| `language_dungeons_of_pi_dung_languages_lst_3` | `dung_languages.lst:3`, `NAMEISPI:YES` | cited line, 2 of 2 tokens, PI-REDACTED |
| `ability_pi_empire_of_devils_ceod_abilities_lst_13` | `ceod_abilities.lst:13`, `NAMEISPI:YES` | cited line, 7 of 7 tokens, PI-REDACTED |
| `ability_pi_empire_of_devils_ceod_abilities_lst_17` | `ceod_abilities.lst:17`, `NAMEISPI:YES`, name holds a term | cited line, 7 of 7 tokens, PI-REDACTED |
| `template_pi_empire_of_devils_ceod_templates_lst_12` | `ceod_templates.lst:12`, no `NAMEISPI`, name holds a term | cited line, 3 of 3 tokens, PI-REDACTED |
| `template_bastards_of_pi_bog_templates_lst_27` | `bog_templates.lst:27`, `NAMEISPI:YES` | cited line, 5 of 5 tokens, PI-REDACTED |

Each row: the record's `source.path`/`source.line` read back from the `.lst`, `NAMEISPI:YES` in that line, the name
column screened, the token count of the row against `data.raw_tokens` (a script over the five files, names not printed).

## Not covered

- bastards_of_golarion `race_trait_generic/half_orc_mountain.json`: its `TEMPLATE` raw token names a language
  that holds a term. The lane's race-trait writer screens only the description, not every raw token
  (`scripts/ingest_race_trait_generic.py` main path; its `--remediate` path does screen them). The fix-up runs
  `--remediate`, which redacts the token; the writer itself is not changed here (todo).
- Equipment of dungeons_of_golarion (the 2 equipment records J2 saw) is made by `gen_equipment_gap_tables` at the
  join: it uses the fixed Rust twin, proven by the unit test, not run on the real book here (its `BookInput` rows
  are a join edit).
- A term split across two coordinate parts (`ab_salom` from book and file) or hidden by an OCR fold is not
  replaced; the unit tests cover the three real ids only. A term inside a `.lst` file name is replaced, the
  converter's `source_row_suffix` join on that name then does not match (no such file today).
- Two book ids that differ only in their blacklisted words, with the same file name and line, would share a neutral
  name. None today.
- `NAMEISPI:YES` feats are still dropped by `gen_feat_gap_tables` (faction_guide 1, agents_of_evil 4: J2 todo).
- No desktop test, no slow tier, no full set (ruling D-2); the PR check runs them.
