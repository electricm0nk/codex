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
