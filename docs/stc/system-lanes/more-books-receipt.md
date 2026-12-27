# More books lane: receipt

Branch `system/more-books`, cut from `origin/develop` 1c8e757dc9. Pinned PCGen `7f818006e3`
(`git -C "$PCGEN_REPO_DIR" log -1 --oneline`). Three operator rulings of 2026-12-26 are built into the lane tools,
test first; the books they let in are run, gated and committed one by one; three small defects are fixed. No name that
PCGen flags and no guarded word is written here. Step lines: `more-books-progress.md`.

## M1 The by-permission sentence

The ruling: a public statement in a `.pcc` that the book is printed under the open licences "by permission" of the
system's publisher is the ordinary open licence statement, not a private deal.

What the rule found. The permission rule (`book_lane.permission_line_places`) splits a line into sentences and holds a
book for any sentence with a permission word (`book_lane.PERMISSION`) that is not only about art. In
`35e/nitehawk_interactive/shadmar/shadmar.pcc` line 29 (`sed -n 29p "$PCGEN_CORPUS_ROOT/35e/nitehawk_interactive/shadmar/shadmar.pcc"`)
the by-permission sentence itself did not hold the book: it names the "D20 System Trademark Logo Guide", and the word
"Logo" made it an art sentence. The book was held by four other sentences of the same line:

1. "Open Game Content may only be used under and in accordance with the terms of the OGL ..." (the words "used under").
2. "Reproduction or use without the written permission of the publisher is expressly forbidden, except for the
   purpose of review or use consistent with the limited license above." (the reservation of the closed portions).
3. "The mention of or reference to any company or product in these pages is not a challenge to the trademark or
   copyright concerned." (the trademark disclaimer).
4. "... are Registered Trademarks of Wizards of the Coast, and are used with Permission." (the system publisher's
   trademark notice).

The rule built. `book_lane.OPEN_BY_PERMISSION`: a sentence that names the Open Game License and says the book is done
under it "by permission from (or of) Wizards of the Coast". In a line that holds that statement
(`open_by_permission_line`), the statement and the four sentence shapes above (`ORDINARY_LICENCE_SENTENCES`, each
taken from that line) hold no book. Everything else still holds: another permission sentence in the same line, a use
policy, `ISLICENSED:YES`, a permission file, a needed held book, and the four shapes in a line with no by-permission
statement. Sentence 2 is the one judgment in this: it limits use of the closed portions of the printed book only; it
is read as the ordinary reservation that comes with the OGL statement, not as a use policy. If the operator reads it
otherwise, removing that one pattern holds the book again.

Narrowness: over the 11 systems one `.pcc` line has the by-permission shape (test
`OpenLicenceByPermission.test_one_real_line_has_the_by_permission_shape`, pinned PCGen). Books whose hold state the
change moves: 1, 35e_shadmar (scratch comparison of `hold_rules` of `origin/develop`'s `book_lane.py` with this one
over every book `.pcc`; the same set is the M1 part of the status diff below). Under the 5 the brief allows.

Every book the permission rule held before (its own sentence, or a needed book's), and its state on this branch
(62 books: scratch `m1table.py`, the hold rules of this branch, names hidden by `system_lane_status.hide_names`):

| book id | state on this branch, by rule |
|---|---|
| 35e_masterworkqualities | still held: ISLICENSED:YES, own permission or policy sentence, permission file |
| 35e_ironmight | still held: own permission or policy sentence |
| 35e_completeeldritch | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 35e_itck | still held: own permission or policy sentence |
| 35e_tome_of_horrors | still held: own permission or policy sentence, hand list |
| 35e_shadmar | in |
| 35e_edge_of_anarchy | still held: own permission or policy sentence, needs a held book |
| 35e_seven_days_to_the_grave | still held: own permission or policy sentence, needs a held book |
| 35e_escape_from_old_korvosa | still held: own permission or policy sentence, needs a held book |
| 35e_a_history_of_ashes | still held: own permission or policy sentence, needs a held book |
| 35e_skeletons_of_scarwall | still held: own permission or policy sentence, needs a held book |
| 35e_crown_of_fangs | still held: own permission or policy sentence, needs a held book |
| 35e_curse_of_the_crimson_throne_players_guide | still held: own permission or policy sentence, needs a held book |
| 35e_legacy_of_fire_players_guide | still held: own permission or policy sentence, needs a held book |
| 35e_burnt_offering | still held: own permission or policy sentence, needs a held book |
| 35e_the_skinsaw_murders | still held: own permission or policy sentence, needs a held book |
| 35e_the_hook_mountain_massacre | still held: own permission or policy sentence, needs a held book |
| 35e_fortress_of_the_stone_giants | still held: own permission or policy sentence, needs a held book |
| 35e_sins_of_the_saviors | still held: own permission or policy sentence, needs a held book |
| 35e_spires_of_xin_shalast | still held: own permission or policy sentence, needs a held book |
| 35e_rise_of_the_runelords_players_guide | still held: own permission or policy sentence, needs a held book |
| 35e_shadow_in_the_sky | still held: own permission or policy sentence, needs a held book |
| 35e_children_of_the_void | still held: own permission or policy sentence, needs a held book |
| 35e_the_armageddon_echo | still held: own permission or policy sentence, needs a held book |
| 35e_endless_night | still held: own permission or policy sentence, needs a held book |
| 35e_a_memory_of_darkness | still held: own permission or policy sentence, needs a held book |
| 35e_descent_into_midnight | still held: own permission or policy sentence, needs a held book |
| 35e_sdpg | still held: own permission or policy sentence, needs a held book |
| 35e_pathfinder_campaign_setting | still held: own permission or policy sentence |
| 35e_dmgk | still held: own permission or policy sentence |
| 35e_gmm_d1_crown_of_the_kobold_king | still held: own permission or policy sentence |
| 35e_gmm_d0_hollows_last_hope | still held: own permission or policy sentence |
| 35e_pfm_d1_5_revenge_of_the_kobold_king | still held: own permission or policy sentence |
| 35e_[redacted PI e9103e28]_echoes_of_glory | still held: own permission or policy sentence |
| 35e_pathfinder_character_traits | still held: own permission or policy sentence |
| 35e_sevenabjurations | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 35e_sevenconjurations | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 35e_sevendivinations | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 35e_sevenenchantments | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 35e_sevenevocations | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 35e_sevenillusions | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 35e_sevenmorespellsofpower | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 35e_sevenspellsofmischief | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 35e_sevenstrangespells | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 35e_sevensummonersspells | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 35e_seventransmutations | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 3e_oathbound | still held: ISLICENSED:YES, own permission or policy sentence, permission file |
| 3e_eldritch | still held: ISLICENSED:YES, pi_review, own permission or policy sentence |
| 3e_eldritch2 | still held: ISLICENSED:YES, pi_review, own permission or policy sentence, needs a held book |
| 3e_hallowedmight | still held: own permission or policy sentence |
| 3e_demonfane | still held: ISLICENSED:YES, own permission or policy sentence, permission file |
| 3e_itck | still held: own permission or policy sentence |
| 3e_relicsrituals | still held: ISLICENSED:YES, own permission or policy sentence, permission file |
| modern_ds_oql | still held: ISLICENSED:YES, own permission or policy sentence |
| modern_bnc | still held: needs a held book |
| modern_bng_ivs | still held: needs a held book |
| modern_modernmilitary | still held: needs a held book |
| modern_bng_soldiers | still held: needs a held book |
| modern_waronterror | still held: needs a held book |
| modern_moderndispatch006 | still held: needs a held book |
| modern_moderndispatch075 | still held: own permission or policy sentence, needs a held book |
| modern_blood_and_secrets | still held: own permission or policy sentence |

Counts (`awk -F'|' 'NR>2{print $3}'` over the table): in 1; still held 61. "pi_review" in a row is the `LICENSE:`
claim rule, which M3 keeps.

Test: `OpenLicenceByPermission` (6 tests) of `scripts/tests/test_system_lane.py`, red before (2 failed: the line still
held the book; `no attribute 'open_by_permission_line'`), green after.

## M2 The fifth edition helper book

The ruling: the book at `5e/wizards_of_the_coast/universal_rules/_universal_rules.pcc` has no licence line; the PCGen
data team wrote it; treat it as open content under the licence of the book that needs it.

The rule built. `system_lane.LICENCE_FROM_NEEDING_BOOK` (one entry, with the ruling and its date in a comment);
`has_licence_line` (an `ISOGL:`, `ISLICENSED:`, `COPYRIGHT:` or `LICENSE:` line, or an OGL text file in its folder);
`licence_source` (for a listed book with no licence line, the first open book of its system that needs it);
`open_basis` gives "licence of the book that needs it, <id> (<that book's basis>)". The run (`book_lane._run_system`)
and `relicense` take the licence fields (`license_split`, `license_notice`, the Section 15) of that book;
`LICENSE.json` gets `licence_from` (`book`, `pcgen_path`, `ruling`) and its `open_game_content` says so in plain
words; `book.json` `license.licence_from` names the book. A book off the list, or with no open book that needs it,
stays not open (tests).

The licence lines of the rules book's `.pcc`, `5e/wizards_of_the_coast/srd5/_system_reference_document_5.0.pcc`, field
by field (`grep -n -E '^(ISOGL|ISLICENSED|COPYRIGHT|LICENSE|INFOTEXT)' <that .pcc>`):

- `ISOGL:` none. `ISLICENSED:` none. `LICENSE:` none.
- `COPYRIGHT:` line 18: `Copyright 2016, Wizards of the Coast, Inc.`
- `COPYRIGHT:` line 19: `System Reference Document 5.0 Copyright 2016, Wizards of the Coast, Inc.; Authors Mike Mearls, Jeremy Crawford, Chris Perkins, Rodney Thompson, Peter Lee, James Wyatt, Robert J. Schwalb, Bruce R. Cordell, Chris Sims, and Steve Townshend, based on original material by E. Gary Gygax and Dave Arneson.`
- `COPYRIGHT:` line 20: `PCGen dataset conversion for "System Reference Document 5.0" Copyright 2016, PCGen Data team (Including, but not limited to Andrew "Legacyking" Maitland, Wemes, Quonic, NGuill, Bahamut Dragon, Paul "Nylanfs" Grosse)`
- `INFOTEXT:` lines 23 and 68: a description and `Supports 6.06.00`; no licence words.
- Its open basis: the OGL text file `OGL.txt` in its own folder (`system_lane.open_basis`).

The helper's `LICENSE.json` carries those 3 lines and the 1 line `OGL.txt` adds (`section_15_sources`
`{"OGL.txt": 1, "pcc_copyright_lines": 3}`: `python3 -c "import json;print(json.load(open('data/pcgen-systems/5e/corpus/5e_universal_rules/LICENSE.json'))['section_15_sources'])"`).

Result: 5e_universal_rules written (176 records, check yellow). 5e_system_reference_document_5_0 is no longer held but
is left out at the gate (M4).

Tests: `LicenceFromTheNeedingBook` (5 tests), red before (`no attribute 'licence_source'`; the real run refused the
book as not open), green after. `OpenByOglText.test_the_real_5e_books` pinned the old state (the helper not open); it
now pins the ruled state (its own basis none, no licence line, its source the SRD book, open).

## M3 The `pi_review` books

The ruling: bring them in; hide the flagged name in its own record only (name, key, description, file name), as for
every other book; a normal rules word of the system elsewhere stays.

The 16 (README open question 2's command:
`for S in 35e 3e modern spycraft; do grep '^| [a-z0-9_]* | [a-z0-9_]*/' docs/stc/system-lanes/$S-status.md | awk -F'|' '$13 ~ /^ pi_review needed/ {print $2}'; done`
on `origin/develop`: 16 ids). Each had only "marked rules word(s)" as its `pi_review` part, no `LICENSE:` claim.

The rule built. `book_lane._own_hold_rules`: a marked name that is also a rules word no longer holds a book. A
`LICENSE:` line that claims names still holds (it names names that no `NAMEISPI:` mark lists, so there is nothing to
hide them by; every such book also has `ISLICENSED:YES`: 17 of 17 over the 11 systems, scratch count of
`system_records.license_notice` `needed` against the `ISLICENSED:` value). The run already hid such a name in its own record only
(`RulesWordsStayInTokens`); it keeps `license.pi_review` `needed`, `pi_rules_words` and the todo line, and now also
`license.pi_review_note` (`book_lane.PI_REVIEW_NOTE`: the ruling, its date, the count, own record only).

Second hold reasons (`book_lane.hold_reason` on this branch):

| book | state |
|---|---|
| 35e_dragons, 35e_evil, 35e_gods, 35e_undead, 35e_questionloyalty, 35e_midnight35 | in by the rule; left out at the gate (M4) |
| 3e_dragons, 3e_evil, 3e_gods, 3e_undead | in by the rule; left out at the gate (M4) |
| spycraft_book | in; written (1296 records, check yellow) |
| spycraft_shadowforce_archer | in by the rule; left out at the gate (M4) |
| 35e_itck | still held: its own permission sentence (line 25: proper names used with the author's permission) |
| 3e_hallowedmight | still held: its own permission sentence (line 21, the same shape) |
| modern_moderndispatch075 | still held: its own permission sentence (line 31) and a needed held book |
| 35e_forgedmagic | still held: it needs a held book with `ISLICENSED:YES` (R4) |

The two spycraft `.pcc`, read line by line
(`grep -n -E '^(ISOGL|ISLICENSED|COPYRIGHT|LICENSE|INFOTEXT|PRECAMPAIGN|EXTRAFILE|#EXTRAFILE)' <.pcc>`):
`spycraft/crafty_games/spycraft/spycraft/spycraft.pcc`: `ISOGL:YES` (line 16); `COPYRIGHT:` lines 17 (the OGL v1.0 of
2000), 18 (the PCGen data team's conversion) and 22 ("Included artwork is Product Identity and is included by
permission. Copyright 2008, ..."): an art-only sentence, which holds no book and no image is written; no `ISLICENSED:`,
no `LICENSE:`, no `INFOTEXT:`; `#EXTRAFILE:` lines name `OGL.txt` and a help page, no permission file.
`.../shadowforce_archer/shadowforce_archer.pcc`: `ISOGL:YES` (line 17); `COPYRIGHT:` lines 18 to 22 (the OGL, the
SRD, one other d20 game's book, the core rules book, the data team's conversion) and 26 (the same art-only sentence);
`PRECAMPAIGN:` the core rules book; no `ISLICENSED:`, `LICENSE:` or permission file. Its other d20 book line is a
third-party `COPYRIGHT:` line, which the run names as a todo line (`license.third_party_copyright_lines`). No R4
reason in either. The folders hold two `.jpg` covers; no image is ever written.

Tests: `PiReviewBooksComeIn` (1 test), red before (the book held), green after. `MarkedRulesWordsReason` pinned the
hold of spycraft_book; it now pins that no `pi_review` reason holds it and that no reason names the words.

## M4 Convert

15 books came out of the holds (`git diff -U0 origin/develop...HEAD -- 'docs/stc/system-lanes/*-status.md' | awk -F'|' '/^\+\|/ && $13 ~ /^ - *$/' | wc -l`):
M1 1, M2 2, M3 12. Each was run (`python3 scripts/book_lane.py run --id <id> --pcgen-path <.pcc>`), staged and gated
before its commit: the name guard over its staged diff and its path list, the flagged-name check of M6 over its files
and file names, the longest path.

Written and committed, one commit each: 35e_shadmar (25 records), 5e_universal_rules (176), spycraft_book (1296);
1497 records (`for b in 35e/corpus/35e_shadmar 5e/corpus/5e_universal_rules spycraft/corpus/spycraft_book; do find data/pcgen-systems/$b -mindepth 2 -name '*.json' | wc -l; done`).
Each check yellow (`python3 scripts/book_lane.py check --id <id>`), none red.

Left out: 12, the flagged-name check hits their files (`more-books-left-out.tsv`, by book, check and path hash). One of
them, 5e_system_reference_document_5_0, also has name guard hits (101 lines, 22 file names; guard hashes b751bfb6 and
8d239f1b), so it stays out whatever the ruling on the other check. What the flagged-name hits are: names some other
book marks `NAMEISPI:YES` and these books ship unflagged; in 5 of the 12 checked (35e_evil, 35e_gods, 35e_midnight35,
spycraft_shadowforce_archer, the SRD 5 book), 0 of the words hit is a name the book or a book it needs flags
(scratch `own.py`, `system_records.split_pi`). The same check over the 192 parked folders of `origin/develop`: 94
folders hit, 3824 lines (scratch `parked.py`). This is the open question in `README.md`.

Status tables made again with `python3 scripts/system_lane_status.py <S> --branch system/more-books` for 5e, spycraft,
modern, 3e, 35e; not edited by hand.

## M5 Small defects

(a) Two 3e elf races in `monster_generic`. Rule `d20` (`book_inventory_producer.is_monster_race_row`): a row with
`RACETYPE:Humanoid`, `STARTFEATS:` and a `TEMPLATE:CHOOSE:` is a race. Among the RACE rows of 3e, 35e and
sagaborn_rpg that the `CR:` clause made monsters (25 rows, scratch survey), only the two elf rows have all three
(Orc rows without a template choice, psicrystals with `RACETYPE:Construct` stay monsters). README command after: 0
paths. Remade: 3e_seafarers, 3e_srdmonsters; each commit `2 files changed, 5 insertions(+), 5 deletions(-)`: the
record moved from `monster_generic/` to `race_generic/` (same data) and `book.json` kind counts.

(b) One Section 15 entry not taken from the text file. `system_lane.S15_CONVERSION`: a line that starts "PCGen
dataset conversion for" is a Section 15 entry though it names no year (35e_curses) or prints it with five digits
(35e_sherwood). Over every parked book, the books whose `LICENSE.json` `section_15` the change moves: 2, the two
(scratch: `section_15_parts` of each `book.json` `pcgen_path` against its `LICENSE.json`). Remade: each commit
`1 file changed, 3 insertions(+), 2 deletions(-)` (`LICENSE.json`: the line added, the text file's count +1).

(c) Race `.MOD` rows not filed with their target. `book_lane.race_mod_kind`: a RACE `.MOD` row of another book's
record is filed in the kind of its target row (the first RACE row of that name or `KEY:` in the book's loaded files,
then `copy_base_files`): `monster_mod/` when the system's race rule makes it a monster. The scratch lookup over every
parked `race_mod/` folder gives monster targets in modern_pulpfantasy 19 and 35e_murchadslegacy_campaign 1, the
figures of the brief; 5 other books' race `.MOD` rows all target races. Remade: modern_pulpfantasy `19 files changed,
19 insertions(+), 19 deletions(-)` (19 renames `race_mod/` to `monster_mod/`, `mod_of.kind` `monster`);
35e_murchadslegacy_campaign `1 file changed, 1 insertion(+), 1 deletion(-)` (`git show --stat <commit>`).

The wider change of a rerun: every rerun also gave each unchanged record a new `ingested_at` stamp (up to 685 files a book;
none in 35e_murchadslegacy_campaign, whose changed records are `.MOD` records with no stamp). Nothing else changed beyond the defect (scratch `wider.py`: each changed file compared with HEAD with
`ingested_at` set aside: only the moved records, `book.json` of (a), `LICENSE.json` of (b)). No trailing-space or
redaction-marker change came up. The stamp-only files were put back to HEAD (`git checkout HEAD -- <file>`), so each
commit holds only the change the defect explains; nothing was edited by hand.

Tests: `SmallDefectsM5` (3 tests), red before, green after.

## M6 Checks (on the head with the docs)

- Name guard: `git diff origin/develop...HEAD | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`:
  exit 0, 0 hits. Commit messages (`git log --format=medium origin/develop..HEAD | ...`): 0 hits. Path list
  (`git diff --name-only origin/develop...HEAD | python3 scripts/name_term_guard.py --scan-stdin --plain`): 0 hits.
  Each commit as the pre-push hook reads it (`git show --format=medium --first-parent -m <c> | ...` over
  `git rev-list origin/develop..HEAD`): 0 refused.
- Package name guard: `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`:
  exit 0, `package_path_read 0`, `total counted: 0`; the baseline file unchanged
  (`git diff --name-only origin/develop...HEAD -- scripts/package_name_guard_baseline.json`: empty).
- Longest path: 240 on the branch, develop's own (`git ls-tree -r --name-only HEAD | awk '{print length($0)}' | sort -rn | head -1`);
  under `data/pcgen-systems` 200 (`... HEAD -- data/pcgen-systems ...`), the cap.
- `data/corpus` untouched: `git diff --stat origin/develop...HEAD -- data/corpus`: empty.
- Flagged-name check (`protected_names`, `hits` of `scripts/tests/test_system_lane_no_protected_names.py`, read fresh
  from the pinned data): `docs/stc/system-lanes/` 0 hits; the files this branch adds or renames under
  `data/pcgen-systems` (`git diff --name-only --diff-filter=AR origin/develop...HEAD -- data/pcgen-systems`) 0 hits;
  their paths 0 hits. The changed `book.json`/`LICENSE.json` of M5 passed the same gate before their commits.
- Unit tests (pinned PCGen, `book_lane_data` on PATH): `python3 -m pytest -q scripts/tests/test_system_lane.py
  scripts/tests/test_system_records.py scripts/tests/test_book_lane.py scripts/tests/test_system_lane_trial.py
  scripts/tests/test_book_inventory_producer.py scripts/tests/test_system_lane_no_protected_names.py
  scripts/tests/test_name_term_guard.py`: 221 passed, none skipped.
- `cargo check -p codex-ingest` (`RUSTFLAGS=""`, own build folder): exit 0. No Rust file changed.
- `python3 scripts/test_inventory.py check`: `ok: 1457 units = 1457 inventory rows` (no test file added).
- `scripts/verify.sh --local --only <stage>`: `name-terms`, `test-inventory`, `package-name-guard`,
  `package-name-guard-selftest`, `doc-links`: each PASS.

## Not checked (AGENTS.md rule 7)

- The slow tier, the full suite and the release check were not run (rule 10); the PR check is the gate.
- The 12 left-out books were run but not reviewed record by record; their records are not on the branch.
- The by-permission rule is proved on the one real line and invented lines; a future `.pcc` with the same statement
  and a different reservation sentence would still be held (the shapes are exact).
- The elf rule is proved on the parked data of the pinned PCGen; it was not checked against any other source.
- The `ingested_at` stamps of the reruns were put back; a later full rerun of those six books will stamp again.
- One slip of form: while staging the M5 books the lane ran `git add -A -- <book folder>` (path-limited) once; the
  stage was reset and made again with `git add -- <book folder>` before any commit, and the staged list was the same
  (`cmp` of the two `git diff --cached --name-status` lists).
