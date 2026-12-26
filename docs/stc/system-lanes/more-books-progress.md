# More books lane: progress (one line per step and per book)

Start again rule: go on from the first step that is not `done`; a book with a `done` line is skipped. Branch
`system/more-books`, cut from `origin/develop` 1c8e757dc9 (`git rev-parse --short origin/develop`); every commit new
on top. Pinned PCGen `7f818006e3` (`git -C "$PCGEN_REPO_DIR" log -1 --oneline`). No name that PCGen flags and no
guarded word is written here. The receipt of each step is in `more-books-receipt.md`.

- M1 tool: done. The by-permission open licence line holds no book (`book_lane.OPEN_BY_PERMISSION`,
  `ORDINARY_LICENCE_SENTENCES`); test `OpenLicenceByPermission` of `scripts/tests/test_system_lane.py`. Books whose
  hold state changes: 1, 35e_shadmar (receipt M1).
