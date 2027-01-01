# More books lane: progress (one line per step and per book)

Start again rule: go on from the first step that is not `done`; a book with a `done` line is skipped. Branch
`system/more-books`, cut from `origin/develop` 1c8e757dc9 (`git rev-parse --short origin/develop`); every commit new
on top. Pinned PCGen `7f818006e3` (`git -C "$PCGEN_REPO_DIR" log -1 --oneline`). No name that PCGen flags and no
guarded word is written here. The receipt of each step is in `more-books-receipt.md`.

- M1 tool: done. The by-permission open licence line holds no book (`book_lane.OPEN_BY_PERMISSION`,
  `ORDINARY_LICENCE_SENTENCES`); test `OpenLicenceByPermission` of `scripts/tests/test_system_lane.py`. Books whose
  hold state changes: 1, 35e_shadmar (receipt M1).
- M2 tool: done. `system_lane.LICENCE_FROM_NEEDING_BOOK` (one entry, the ruling and its date in a comment),
  `licence_source`, `has_licence_line`; the run and `relicense` take the licence fields of the needing book and
  `LICENSE.json` `licence_from` says so; test `LicenceFromTheNeedingBook`, and `OpenByOglText.test_the_real_5e_books`
  moved to the ruled state. Both 5e books now hold no hold rule (receipt M2).
- M3 tool: done. A marked name that is also a rules word no longer holds a book (`book_lane._own_hold_rules`); a
  `LICENSE:` line that claims names still holds; book.json keeps `license.pi_review` `needed` and a new
  `license.pi_review_note` (`book_lane.PI_REVIEW_NOTE`); test `PiReviewBooksComeIn`, and
  `MarkedRulesWordsReason` moved to the ruled state. Of the 16: 12 in, 4 still held by a second reason (receipt M3).
- book 35e_shadmar: done. Records 25 (`find data/pcgen-systems/35e/corpus/35e_shadmar -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 35e_shadmar`); gate: name guard 0 hits, flagged-name check 0 hits, longest path 124.
- book 5e_universal_rules: done. Records 176 (`find data/pcgen-systems/5e/corpus/5e_universal_rules -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 5e_universal_rules`); gate: name guard 0 hits, flagged-name check 0 hits, longest path 96.
- book spycraft_book: done. Records 1296 (`find data/pcgen-systems/spycraft/corpus/spycraft_book -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id spycraft_book`); gate: name guard 0 hits, flagged-name check 0 hits, longest path 158.
- M4 gate finding. The flagged-name check of M6 (`protected_names` and `hits` of
  `scripts/tests/test_system_lane_no_protected_names.py`) hits 12 of the 15 books the rulings let in, so they are left
  out (not committed; each folder was run, gated before its commit, and removed). The hits by book, check and path
  hash: `more-books-left-out.tsv` (`awk -F'\t' 'NR>1{print $1"\t"$2}' docs/stc/system-lanes/more-books-left-out.tsv | sort | uniq -c`).
  What the hits are: names that some other book of the 11 systems marks `NAMEISPI:YES` and that these books ship
  unflagged; in 5 books checked by hand (35e_evil, 35e_gods, 35e_midnight35, spycraft_shadowforce_archer,
  5e_system_reference_document_5_0), 0 of the hit words is a name the book itself (or a book it needs) flags
  (`system_records.split_pi`, scratch `own.py`). The same check over the 192 parked folders of `origin/develop`:
  94 folders with hits, 3824 hit lines (scratch `parked.py`: `hits` over `git ls-tree -r --name-only origin/develop -- data/pcgen-systems`
  grouped by book folder). Operator ruling needed: may a book folder hold a name that only another book flags
  (ruling R1 reads such a name as unflagged), or must the check be 0 over the folder?
- book 5e_system_reference_document_5_0: left out. Name guard 101 hits and 22 file-name hits (guard hashes b751bfb6,
  8d239f1b), flagged-name check 46 lines (`more-books-left-out.tsv`). Its helper book 5e_universal_rules is in.
- book 35e_evil: left out. Flagged-name check 16 lines and 1 file name; name guard 0.
- book 35e_dragons: left out. Flagged-name check 5 lines; name guard 0.
- book 35e_gods: left out. Flagged-name check 35 lines; name guard 0.
- book 35e_undead: left out. Flagged-name check 7 lines and 1 file name; name guard 0.
- book 35e_questionloyalty: left out. Flagged-name check 6 lines; name guard 0.
- book 35e_midnight35: left out. Flagged-name check 73 lines; name guard 0.
- book 3e_evil: left out. Flagged-name check 16 lines and 1 file name; name guard 0.
- book 3e_dragons: left out. Flagged-name check 5 lines; name guard 0.
- book 3e_gods: left out. Flagged-name check 14 lines; name guard 0.
- book 3e_undead: left out. Flagged-name check 7 lines and 1 file name; name guard 0.
- book spycraft_shadowforce_archer: left out. Flagged-name check 6 lines and 1 file name; name guard 0.
- books held by a second reason (M3, not run): 35e_itck (own permission sentence), 35e_forgedmagic (needs a held
  book with `ISLICENSED:YES`), 3e_hallowedmight (own permission sentence), modern_moderndispatch075 (own permission
  sentence; needs a held book).
- M5 tools: done. (a) `book_inventory_producer.is_monster_race_row`, `d20`: a Humanoid row with `STARTFEATS:` and a
  `TEMPLATE:CHOOSE:` is a race; (b) `system_lane.S15_CONVERSION`: the PCGen data team's conversion line is a Section
  15 entry with no year; (c) `book_lane.race_mod_kind`: a RACE `.MOD` row of another book's record is filed with its
  target (`monster_mod/` for a monster row). Test first: `SmallDefectsM5` (3 tests, red before, green after).
- book 3e_seafarers (M5 a): done. Remade with `python3 scripts/book_lane.py run --again --id 3e_seafarers --pcgen-path <its book.json pcgen_path>`; committed: 2 files changed, 5 insertions(+), 5 deletions(-) (M 1, R 1; `git show --stat HEAD -- data/pcgen-systems/3e/corpus/3e_seafarers` of its commit). Files whose only change was the `ingested_at` stamp of the rerun were put back to HEAD (`git checkout HEAD -- <file>`), so the commit holds only the change the defect explains.
- book 3e_srdmonsters (M5 a): done. Remade with `python3 scripts/book_lane.py run --again --id 3e_srdmonsters --pcgen-path <its book.json pcgen_path>`; committed: 2 files changed, 5 insertions(+), 5 deletions(-) (M 1, R 1; `git show --stat HEAD -- data/pcgen-systems/3e/corpus/3e_srdmonsters` of its commit). Files whose only change was the `ingested_at` stamp of the rerun were put back to HEAD (`git checkout HEAD -- <file>`), so the commit holds only the change the defect explains.
- book 35e_curses (M5 b): done. Remade with `python3 scripts/book_lane.py run --again --id 35e_curses --pcgen-path <its book.json pcgen_path>`; committed: 1 file changed, 3 insertions(+), 2 deletions(-) (M 1; `git show --stat HEAD -- data/pcgen-systems/35e/corpus/35e_curses` of its commit). Files whose only change was the `ingested_at` stamp of the rerun were put back to HEAD (`git checkout HEAD -- <file>`), so the commit holds only the change the defect explains.
- book 35e_sherwood (M5 b): done. Remade with `python3 scripts/book_lane.py run --again --id 35e_sherwood --pcgen-path <its book.json pcgen_path>`; committed: 1 file changed, 3 insertions(+), 2 deletions(-) (M 1; `git show --stat HEAD -- data/pcgen-systems/35e/corpus/35e_sherwood` of its commit). Files whose only change was the `ingested_at` stamp of the rerun were put back to HEAD (`git checkout HEAD -- <file>`), so the commit holds only the change the defect explains.
- book modern_pulpfantasy (M5 c): done. Remade with `python3 scripts/book_lane.py run --again --id modern_pulpfantasy --pcgen-path <its book.json pcgen_path>`; committed: 19 files changed, 19 insertions(+), 19 deletions(-) (R 19; `git show --stat HEAD -- data/pcgen-systems/modern/corpus/modern_pulpfantasy` of its commit). Files whose only change was the `ingested_at` stamp of the rerun were put back to HEAD (`git checkout HEAD -- <file>`), so the commit holds only the change the defect explains.
- book 35e_murchadslegacy_campaign (M5 c): done. Remade with `python3 scripts/book_lane.py run --again --id 35e_murchadslegacy_campaign --pcgen-path <its book.json pcgen_path>`; committed: 1 file changed, 1 insertion(+), 1 deletion(-) (R 1; `git show --stat HEAD -- data/pcgen-systems/35e/corpus/35e_murchadslegacy_campaign` of its commit). Files whose only change was the `ingested_at` stamp of the rerun were put back to HEAD (`git checkout HEAD -- <file>`), so the commit holds only the change the defect explains.
- M4 status: done. `python3 scripts/system_lane_status.py <S> --branch system/more-books` for 5e, spycraft, modern, 3e,
  35e (pinned PCGen, `book_lane_data` on PATH), not edited by hand; 6 files changed
  (`git show --stat <this commit> -- docs/stc/system-lanes`). The 12 books left out at the gate show as not held
  and with no folder (`held` `-`, folder `no`): the status tool holds no gate, so `more-books-left-out.tsv` and this
  file are the record of why they have no folder.
- M6 checks: done (commands and results: `more-books-receipt.md` M6). Name guard over the diff, the commit messages,
  the path list and each commit: 0 hits, 0 refused. Package name guard exit 0, baseline unchanged. Longest path 240
  (develop's own), under `data/pcgen-systems` 200. `data/corpus` untouched. Flagged-name check over
  `docs/stc/system-lanes/` and every added or renamed data file: 0 hits. Seven unit test files: 221 passed.
  `cargo check -p codex-ingest` exit 0. Test inventory ok. Verify stages `name-terms`, `test-inventory`,
  `package-name-guard`, `package-name-guard-selftest`, `doc-links`: PASS. Not run (AGENTS.md rule 10): the slow tier,
  the full suite, the release check.
- M7 docs: done. `README.md`: the three rulings under "Decided rulings" with the date and the option chosen; open
  questions now the flagged-name check over book folders (new) and the private-deal lists (69 rows); totals
  table made again from the status files; the defects section says what was fixed. `more-books-pull-request.md`:
  the text of one pull request into `develop` (not opened). `more-books-receipt.md`: the receipt of M1 to M6.
- End: no pull request opened, nothing merged. 3 books added, 12 left out at the flagged-name gate (ruling needed,
  README open question 1), 4 still held by a second reason, 6 parked books made again for the defects.

MORE BOOKS LANE: DONE

## Part 2

Start again rule for part 2: go on from the first step below that is not `done`; a book with a `done` line is
skipped. Operator ruling R1 (2026-12-25) settles open question 1: a name a book ships unflagged is kept; only the
names its own files flag are hidden. The flagged-name check of part 1 stays a gate for tool files, tests, docs and
receipts, not for book folders.

- P1 book gate: done. `python3 scripts/book_lane.py gate --id <id>` (`book_lane.own_flag_gate`, `name_hash`): the
  names the book's own files flag `NAMEISPI:YES` in no record name, key, description, record key or file name
  (with `s`, `es`, `'s`); a flagged rules word (ruling M3) a hit only in the records its own rows make, counted by
  hash elsewhere; prints path and name hashes only, exit 1 on a hit. Test first: `OwnFlagGateP1` of
  `scripts/tests/test_system_lane.py` (3 tests, red before: no `own_flag_gate`, no `gate` command; green after).
  Over the 3 books of part 1: 35e_shadmar 0 hits, 0 kept; 5e_universal_rules 0 hits, 0 kept; spycraft_book 0 hits,
  4 kept uses of 1 rules word (hash 12d264de) (`python3 scripts/book_lane.py gate --id <id>`).
- P3 tool: done (run before P2, so the 11 books are written once with it). `license.pi_rules_words` becomes
  `pi_rules_words_count` and `pi_rules_word_hashes` (`book_lane.name_hash`); the todo entry lists the hashes and
  its command (`grep -rn 'NAMEISPI:YES' <book folder>`) names no word. Test first: `RulesWordsStayInTokens` moved to
  the new state (red before: `pi_rules_words` found; green after). Parked books with the old field: 1
  (`git grep -l '"pi_rules_words"' HEAD -- 'data/pcgen-systems/*book.json' | wc -l`), spycraft_book.
- book spycraft_book (P3): done. `python3 scripts/book_lane.py run --again --id spycraft_book --pcgen-path <its
  book.json pcgen_path>`; files whose only change was the `ingested_at` stamp put back to HEAD (1296); committed:
  `book.json` only. Check yellow, gate 0 hits.
- P4 tool: done (before P2). (a) `system_lane.decode`, `is_mac_roman`: a non UTF-8 file whose only high bytes are
  the Mac Roman dashes and quotes (0xD0-0xD5) and no byte of 0x80-0x9F is read as Mac Roman; 35e_shadmar's
  `OGL.txt` holds bytes d2 d3 d5 only (`python3 -c 'import sys;b=open(sys.argv[1],"rb").read();print(sorted({hex(c) for c in b if c>127}))' "$PCGEN_CORPUS_ROOT/<its folder>/OGL.txt"`).
  (b) `book_lane.designation_lines`, `book_notice`: a `.pcc` INFOTEXT:/LICENSE: line with a Designation of Product
  Identity is carried in LICENSE.json `notice` (the field H3 uses for a book's permission lines), from the
  designation to the end of the line, the book's own flagged names hidden; in the run and in `license`. Test first:
  `ShadmarFixesP4` (3 tests, red before, green after). Parked books with such a `.pcc` line: 1, 35e_shadmar (scratch
  grep of the 11 systems' `.pcc` files for the designation phrase, by book id against `data/pcgen-systems`).
  The brief's check `git grep -l $'\xef\xbf\xbd' HEAD -- data/pcgen-systems '*LICENSE.json' | wc -l` gives 0: the
  wrong character is not U+FFFD but a Mac Roman apostrophe read as Windows-1252 (U+00D5). The check for that:
  `git grep -l -E 'Õ|Ò|Ó' 0a54ac329f^ -- 'data/pcgen-systems/*LICENSE.json' | wc -l` gave 2: 35e_shadmar and
  darwins_world_2_dw2_terrors (its `OGL.txt` byte d5 only); after: 0.
- books 35e_shadmar, darwins_world_2_dw2_terrors (P4): done. `python3 scripts/book_lane.py license --id <id>`; only
  LICENSE.json changed (35e_shadmar: the apostrophe and the `notice`, 2 names hidden by the marker, 0 flagged names
  left in it; the other: the apostrophe). Name guard over the diff: 0 hits.
- P5 tool: done (before P2). The todo entries on the COPYRIGHT lines (third-party lines, Section 15 lines that hold a
  flagged name) name the `.pcc` that supplies the licence (`system_lane.licence_source`, ruling M2) in `where` and
  `command`. Test first: `LicenceFromTheNeedingBook.test_the_real_helper_is_written_with_the_needing_books_licence`
  (red before: its own `.pcc` in the command; green after).
- book 5e_universal_rules (P5): done. `python3 scripts/book_lane.py run --again --id 5e_universal_rules --pcgen-path
  <its book.json pcgen_path>`; stamp-only files put back; committed: `book.json` only (1 todo entry, 2 lines). Check
  yellow; name guard 0 hits.
- book 35e_dragons (P2): done. Records 147 (`find data/pcgen-systems/35e/corpus/35e_dragons -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 35e_dragons`); no hold reason, no `ISLICENSED:YES`; gate 0 hits, 0 kept (`python3 scripts/book_lane.py gate --id 35e_dragons`); name guard diff and path list 0 hits; longest path 144.
- book 35e_evil (P2): done. Records 244 (`find data/pcgen-systems/35e/corpus/35e_evil -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 35e_evil`); no hold reason, no `ISLICENSED:YES`; gate 0 hits, 31 kept uses of 3 rules word(s) (`python3 scripts/book_lane.py gate --id 35e_evil`); name guard diff and path list 0 hits; longest path 131.
- book 35e_gods (P2): done. Records 296 (`find data/pcgen-systems/35e/corpus/35e_gods -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 35e_gods`); no hold reason, no `ISLICENSED:YES`; gate 0 hits, 0 kept uses of 0 rules word(s) (`python3 scripts/book_lane.py gate --id 35e_gods`); name guard diff and path list 0 hits; longest path 112.
- book 35e_undead (P2): done. Records 172 (`find data/pcgen-systems/35e/corpus/35e_undead -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 35e_undead`); no hold reason, no `ISLICENSED:YES`; gate 0 hits, 74 kept uses of 1 rules word(s) (`python3 scripts/book_lane.py gate --id 35e_undead`); name guard diff and path list 0 hits; longest path 141.
- book 35e_questionloyalty (P2): done. Records 123 (`find data/pcgen-systems/35e/corpus/35e_questionloyalty -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 35e_questionloyalty`); no hold reason, no `ISLICENSED:YES`; gate 0 hits, 5 kept uses of 1 rules word(s) (`python3 scripts/book_lane.py gate --id 35e_questionloyalty`); name guard diff and path list 0 hits; longest path 142.
- book 35e_midnight35 (P2): done. Records 2009 (`find data/pcgen-systems/35e/corpus/35e_midnight35 -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 35e_midnight35`); no hold reason, no `ISLICENSED:YES`; gate 0 hits, 29 kept uses of 1 rules word(s) (`python3 scripts/book_lane.py gate --id 35e_midnight35`); name guard diff and path list 0 hits; longest path 177.
- book 3e_dragons (P2): done. Records 146 (`find data/pcgen-systems/3e/corpus/3e_dragons -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 3e_dragons`); no hold reason, no `ISLICENSED:YES`; gate 0 hits, 0 kept uses of 0 rules word(s) (`python3 scripts/book_lane.py gate --id 3e_dragons`); name guard diff and path list 0 hits; longest path 141.
- book 3e_evil (P2): done. Records 272 (`find data/pcgen-systems/3e/corpus/3e_evil -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 3e_evil`); no hold reason, no `ISLICENSED:YES`; gate 0 hits, 31 kept uses of 3 rules word(s) (`python3 scripts/book_lane.py gate --id 3e_evil`); name guard diff and path list 0 hits; longest path 128.
- book 3e_gods (P2): done. Records 295 (`find data/pcgen-systems/3e/corpus/3e_gods -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 3e_gods`); no hold reason, no `ISLICENSED:YES`; gate 0 hits, 0 kept uses of 0 rules word(s) (`python3 scripts/book_lane.py gate --id 3e_gods`); name guard diff and path list 0 hits; longest path 109.
- book 3e_undead (P2): done. Records 172 (`find data/pcgen-systems/3e/corpus/3e_undead -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id 3e_undead`); no hold reason, no `ISLICENSED:YES`; gate 0 hits, 74 kept uses of 1 rules word(s) (`python3 scripts/book_lane.py gate --id 3e_undead`); name guard diff and path list 0 hits; longest path 138.
- book spycraft_shadowforce_archer (P2): done. Records 344 (`find data/pcgen-systems/spycraft/corpus/spycraft_shadowforce_archer -mindepth 2 -name '*.json' | wc -l`), check yellow (`python3 scripts/book_lane.py check --id spycraft_shadowforce_archer`); no hold reason, no `ISLICENSED:YES`; gate 0 hits, 4 kept uses of 2 rules word(s) (`python3 scripts/book_lane.py gate --id spycraft_shadowforce_archer`); name guard diff and path list 0 hits; longest path 196.
- book 5e_system_reference_document_5_0 (P2): not converted, as the brief says; it waits for an operator ruling on
  its name guard hits (README open question 1). No hold reason and no `ISLICENSED:YES`. A run into a scratch repo
  (`python3 scripts/book_lane.py run --id 5e_system_reference_document_5_0 --pcgen-path <its .pcc> --repo <scratch>`,
  not committed) and a scratch reader of the guard's own matcher (`name_term_guard.line_hits` over every string of
  every JSON file and every path) give 2 guard hashes: 8d239f1b, 121 uses (22 file names, 22 record keys in
  `data.key` and 22 in `source.record_key`, 22 `KEY` tokens, 21 `TYPE` tokens, 4 descriptions, 4 `DESC`
  tokens, 1 name, 1 `BONUS`, 1 `DEFINE`, 1 `ABILITY` of a class line); b751bfb6, 2 uses (1 description and its
  `DESC` token). 0 uses in `book.json`, `LICENSE.json` or a licence line. What the context shows: 8d239f1b is an
  ordinary English word, the rules name of a class feature of the SRD; b751bfb6 is two ordinary neighbouring words
  of a description that the guard joins (it tests each pair of neighbouring words too). Neither is a product or
  company name as far as the context shows. By hash, field and count: `more-books-left-out.tsv`
  (`awk -F'\t' 'NR>1{n[$3]+=$5} END{for (h in n) print h, n[h]}' docs/stc/system-lanes/more-books-left-out.tsv`).
  The rows of part 1 for the 11 books (the flagged-name check, no longer a gate for book folders) are gone from
  that file; they stay in its history (`git show 79925ee369:docs/stc/system-lanes/more-books-left-out.tsv`).
- P6 tool: done. `system_lane_status.left_out`, `LEFT_OUT_FILE`: a book of `more-books-left-out.tsv` shows its
  reason in a new last column `left out`, is no `--todo` line and is counted (`left out N`) in the totals. Test
  first: `StatusLeftOutReason` (red before: no `left_out` key; green after).
- P6 status: done. `python3 scripts/system_lane_status.py <S> --branch system/more-books` for 35e, 3e, spycraft, 5e,
  darwins_world_2 (pinned PCGen, `book_lane_data` on PATH), not edited by hand; `<S>-private-repo.tsv` unchanged for
  all 5. Totals (`grep '^Totals' docs/stc/system-lanes/<S>-status.md`): 35e folders 82, held 54, left out 0, records
  28948; 3e folders 68, held 12, left out 0, records 19266; spycraft folders 2, records 1640; 5e folders 1, left out
  1 (its reason in the row), records 176; darwins_world_2 folders 2, records 1336; check red 0 on each.
- P6 README: done. Open question 1 moved to "Decided rulings" with the R1 quote and its date (2026-12-25); the new
  open question 1 is the fifth edition rules book's name guard hits, by hash and count; totals table made again
  from the status files (206 folders, 77 held, 1 left out, 68552 records, the command beside it); the defects
  section names the part 2 fixes.
- P6 pull request text: done. `more-books-pull-request.md` rewritten for the whole branch (both parts): books in
  by system with commands, tool changes, checks with commands and results, what the book gate covers and does not,
  the books still held or left out and why, what was not checked. Not opened.
- P7 gates: done (commands and results in `more-books-pull-request.md` "Checks and results"). Repo name guard over
  the diff, the commit messages, the path list and each commit: 0 hits, 0 refused, no allow entry added. Package
  name guard: one rise found (`package_path_read 0 -> 1`, a literal docs folder path in `StatusLeftOutReason`),
  fixed in the test by a new commit; then PASS, baseline unchanged. Test inventory ok, 1457 rows, no test file
  added. Longest path 240 (develop's own), under `data/pcgen-systems` 200 (develop's own), longest added 196.
  Scope diff (`data/corpus apps .github Cargo.toml Cargo.lock`) empty; no Rust file changed. Lane unit tests
  (seven files): 228 passed. Verify stages `name-terms`, `test-inventory`, `package-name-guard`,
  `package-name-guard-selftest`, `doc-links`: exit 0. Book gate over the 14 added books: 0 hits each. Tool-file
  flagged-name check over the 80 files of `docs/stc/system-lanes/`: 0 hits. Not run (AGENTS.md rule 10): the slow
  tier, the full suite, the release check. One retro correction logged (the brief's replacement-character check).
- End of part 2: no pull request opened, nothing merged. 11 books added in part 2 (14 on the branch), 1 left out
  waiting for an operator ruling (README open question 1), 4 still held by a second reason; 4 parked books made
  again for the part 2 fixes (spycraft_book, 5e_universal_rules, 35e_shadmar, darwins_world_2_dw2_terrors).

MORE BOOKS LANE PART 2: DONE
