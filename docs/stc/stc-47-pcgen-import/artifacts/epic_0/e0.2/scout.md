# E0.2 scout (read-only)
SHA read: 3bdb823931fd204b0c7d9a82555ac66969533dd6 (origin/tranche-47); base ancestor check OK. Kanban: C0 complete, E0.2 todo -> go.
PCGen pin read via $PCGEN_CORPUS_ROOT (scripts/pcgen-oracle-pin.env).

## Still holds
- Committed population is 55 .pcg: `git archive origin/tranche-47 tests/fixtures/pcg_characters | tar -x` then find -name '*.pcg' | wc -l -> 55 (denominator: 55 files). Their ABILITY lines are `ABILITY:FEAT|...` (345) and `ABILITY:Class|...` (4); none Trait -> 0 trait-naming files, as the card says.
- Book census exists: docs/stc/stc-45-abilities-feedback/artifacts/epic_0/book-census.tsv (187 lines incl header; columns publisher,line,folder,mapped,...). `mapped` is `none` for books we do not hold (e.g. paizo/adventure_path/carrion_crown -> none).
- Chance Savior is in the pinned PCGen data: pathfinder/paizo/adventure_path/carrion_crown/players_guide/ccpg_abilities.lst, `CATEGORY:Special Ability  TYPE:Trait.CampaignTrait`. Book not held (mapped=none) -> row says `ruling needed` (D-6); name is public in STC-45 progress.md:192.
- Trait category in PCGen: `ABILITYCATEGORY:Traits ... CATEGORY:Special Ability TYPE:Trait`. Our holdings: data/corpus/<book>/trait_generic/*.json, 487 records in 5 books (aps 90, inner_sea_gods 115, inner_sea_races 96, ultimate_campaign 154, ultimate_psionics 32) (`git ls-tree -r --name-only origin/tranche-47 data/corpus | grep /trait_generic/`).
- Trait-named kanban chain: E0.P and E0.MC depend on E0.2; E4.13n4 consumes it.

## What moved (5 claims)
1. $CODEX_SAMPLE_DIR and $CODEX_OPERATOR_PCG are UNSET in this scout's shell, so the 38 + 1 files and the "94 of 94" figure are unverified here. The build stage must run local with them set; `--check` must refuse when unset (card already requires this).
2. Trait line shape: fixtures write `ABILITY:<cat>|TYPE:<t>|CATEGORY:<c>|KEY:<name>` (no `ABILITY:Traits|<name>|` shape seen in the 55). The name is the `KEY:` field. The card's awk `/^ABILITY:[^|]*Trait/` only matches first-field category. Parser must accept both: field 1 contains "Trait" (case-fold) OR `CATEGORY:` contains Trait; name = `KEY:` value, else the next positional field. Samples decide; the build must print per-shape counts, no names.
3. "Does our data hold a record of that name": 131 of 487 trait_generic records have name `Codex-Named Unit (trait_<book>_<file>_lst_<n>)` (PI-redacted; `git grep -h '^    "name":' origin/tranche-47 -- 'data/corpus/*/trait_generic/*' | grep -c Codex-Named` -> 131; 346 real names). A name lookup cannot match those. Default: match on folded `data.name`; report the redacted-name count of the held set in the receipt as a not-covered limit (a trait held only under a redacted name reads "missing").
4. Source-book lookup: the pinned PCGen data is under pathfinder/paizo/<line>/<book>/ ; census key is (publisher,line,folder). Map the .lst's path to that triple; a trait with no path match gets book `unknown`, held `no`.
5. No salt mechanism exists for names in the repo (scripts/name_term_hashes.txt is STC-46's, read-only). Needs a salt: default below.

## File list (card's Files, closed)
scripts/oracle_harness/trait_census.py ; scripts/tests/test_trait_census.py ; docs/testing/test-inventory.tsv row + test-inventory.md render ; docs/stc/stc-47-pcgen-import/artifacts/epic_0/missing-traits.tsv ; receipt under artifacts/epic_0/e0.2/. Locks: lane-inst-b only (tokens none). scripts/tests listing at origin has no entry named *trait*; run files_you_own.py for the tree.

## RED
`test -f scripts/oracle_harness/trait_census.py` -> exit 1 at origin/tranche-47 (`git cat-file -e origin/tranche-47:scripts/oracle_harness/trait_census.py` fails; verified absent in ls-tree). Reproduces.

## Open questions and D-14 defaults (lead defaults)
- Q1 salt: default a fixed in-script label (e.g. "census-v1") + sha256 truncated to 12 hex; a name is never written. Chance Savior row may carry its name (public).
- Q2 matching fold: lowercase, strip non-alphanumerics; count folded-only matches separately in the receipt.
- Q3 a trait naming no .lst source in the pin: book `unknown`, `ruling needed`.
- Q4 racial trait lines (ABILITY:Race...) are not counted; receipt states so.
- Q5 TSV determinism: sort by hash; `--check` re-runs and diffs; `a = b + c`.
- Q6 the `awk` second count of `a` must read the same 94 files; operator file read with a path argument only, never printed.
