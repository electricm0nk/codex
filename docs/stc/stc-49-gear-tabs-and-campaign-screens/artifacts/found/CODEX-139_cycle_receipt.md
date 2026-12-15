# Cycle receipt: CODEX-139, with the whole corpus loaded the first class list, the first feat picker and a sheet reload are slow

- **Card ID:** CODEX-139 (found by E6.2, CODEX-73). Relates to CODEX-73.
- **Status:** complete, by branch (b) of the card's "Done when", with one small fix from branch (a). The slow
  paths are named and timed (below). The equipment resolver cost is fixed; it was 1-11 % of each slow path, not
  the cause. The rest is the engine compute. Decided without the operator (tag `todd-review`, the block at the top
  of the card): the longer smoke waits that CODEX-73 set stay, and a later speed card does the compute.
- **Base:** `origin/tranche-49` at `16c1a33344`, rebased onto `02348d8efc`; branch `stc49/CODEX-139`, worktree
  `.worktrees/stc49-CODEX-139` (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0).
- **Commits:** `d5f736663a` (the fix and its tests), and this receipt's commit (receipt, `progress.md` line, retro event).
- **Build scope:** the unit tests of the changed module only (AGENTS.md rule 10):
  `cargo test --locked -p codex --lib equipment_resolver::tests::` through `scripts/run_tests.sh` on guest `test-02`.
  Not the workspace or desktop suites: the pull request check runs those. The desktop binary compiled with the
  change in the release timing probe (below) and in the smoke run's dev build.
- **YouTrack:** `Done`, read back after the change (see the end). Comments by this card: 5 (start; RED with the
  first times; GREEN with the attribution; the "Decided without the operator" decision; Done). Tag `todd-review`.
- **Found cards:** none.
- **Smoke rows this change breaks or needs (for E6.2):** none breaks. No wait is changed (the card forbids it).
  `create-character-render`, `open-seed-aldric`, `sheet-action-add-feat` run on a guest with the fix: see "In the app".
- **Does not cover:** see the section of that name at the end.

## Which command is slow, how long, on which corpus

All numbers come from one ignored scratch test (`zz_timing_probe`, never committed) in the desktop crate's test
module. It times, in one process and in this order: the sheet bundle build (`corpus_fixture_bundle()`), 20
resolves of a hit and of a miss, `build_class_creation_roster()` twice (what `list_class_creation_roster` serves),
`seed_default_characters_at` (every starter), `load_saved_character_at_root` on Aldric twice, and
`list_feats_for_character_at_root` on Aldric twice. Corpus: the checkout's whole `data/corpus` (41 entries, 32
books with `_settled/equipment.json`, 8,152 equipment records: `for f in data/corpus/*/_settled/equipment.json; do
python3 -c "import json,sys;print(len(json.load(open(sys.argv[1]))['records']))" $f; done | awk '{s+=$1;n++} END{print n, s}'`);
the sheet bundle holds 7,345 records after the fixture's names are kept (the probe prints `records=7345`).

Command: `scripts/run_tests.sh -- bash -c 'cd apps/desktop/src-tauri && cargo test [--release] --locked --bin
codex-desktop zz_timing_probe -- --ignored --nocapture'`. Logs on the dev box: `~/c139-probe1.log`, `~/c139-base.log`,
`~/c139-green3.log`.

| Step | Dev box, test profile (opt-level 1), load ~30 | Dev box, `--release`, load ~30 | Guest test-01, `--release`, before the fix (base `02348d8efc`) | Guest test-02, `--release`, after the fix |
|---|---|---|---|---|
| first class roster (`list_class_creation_roster`) | 678.2 s | 560.3 s | 183.2 s (0 resolves) | 177.1 s |
| roster, second call (cached) | 6.3 ms | 3.7 ms | 1.2 ms | 1.1 ms |
| seed every starter | 160.5 s | 113.1 s | 21.2 s (2.40 s in 8,563 resolves) | 16.7 s |
| load Aldric, first / second | 28.3 s / 19.7 s | 19.3 s / 15.1 s | 4.39 s / 3.12 s (42 ms in 118 resolves each) | 3.99 s / 2.97 s |
| feat list for Aldric, first / second | 2.75 s / 2.56 s | 2.46 s / 2.37 s | 0.52 s / 0.57 s (10 ms in 22 resolves each) | 0.42 s / 0.41 s |
| 20 resolves, hit / miss | 43.3 ms / 188.4 ms | 33.1 ms / 104.1 ms | 8.9 ms / 22.9 ms | 8.5 ms (includes the one lookup build) / 3.7 µs |

- The resolver share (column 4) comes from a counter and a timer around `resolve_equipment_pair`, added only in a
  scratch worktree (`.worktrees/stc49-CODEX-139-base`, removed). Its call count is the same before and after.
- **Release against dev:** the release build is only 1.2-1.5 times faster than the test profile here, so a tester
  waits about as long as the smoke. The dev app (`tauri dev`) builds at opt-level 0, slower again; not timed.
- **Machines:** the dev box has 24 cores at load ~30 (shared with other lanes); the guests have 4 cores each and
  sit on one host. Columns 4 and 5 are two guests, not one; read the after column as "the same size", not as a
  precise gain.

**The slow paths, named:**
1. `list_class_creation_roster` on its first call: `class_census::class_roster_reasons` sweeps every census class at
   every level through `build_pilot_headless_receipt`. 183 s in a release build on a 4-core guest, 0 equipment
   resolves. The startup warm-up (`main.rs`) starts it at launch, so a tester who opens Create within about three
   minutes waits for the rest.
2. Seeding the starters at first launch (`seed_default_character_if_needed`): 21 s release, 11 % of it in the
   resolver before the fix.
3. Each sheet load (`load_saved_character`): 3-4 s release, 1 % in the resolver. Every Bio blur, Market Buy, Drop
   and Load that reloads the sheet pays it.
4. The feat list (`list_feats_for_character`): about 0.5 s release; small next to the sheet reload around it.

## The fix (small, safe)

`resolve_equipment_pair` (`src/rules_core/equipment_resolver.rs`) copied and sorted every equipment record of the
bundle on each call (`records_by_kind`), then scanned it up to four times. It now reads an `EquipmentLookup` built
once per bundle on its first resolve: the records' positions in the same order (by provenance, then insertion, a
stable sort), and the first rank of each identity, name and normalized name, plus every rank of each normalized
identity for the legacy-slug pass. `SourcePackageContent` holds it in a `OnceLock` field (`pub(crate)`), cleared by
`push`. Every pass returns the same record as before: the identity pass takes the lower rank of `needle` and
`item_id`, as the scan did.

Overlap with STC-48: `git diff --name-only origin/develop...origin/tranche-48` names `equipment_resolver.rs` (one
count in a test, line 917: `8_468` -> `8_779`) and not `source_content.rs`. `git log origin/tranche-48 --
src/rules_core/equipment_resolver.rs` shows no change to `resolve_equipment_pair`. tranche-48 does not fix this; the
two changes touch different lines.

## Tests: red, then green

New tests in `equipment_resolver.rs` (no new test file, so no inventory row):
- `resolving_an_item_costs_less_than_copying_the_equipment_list`: one resolve of `item:longsword` over every book's
  equipment must cost less than a quarter of one `records_by_kind(Equipment)` copy, both timed in the same test, so
  a loaded host moves both sides.
- `every_identity_resolves_to_the_first_record_in_provenance_order`: population, every identity of every book's
  settled equipment; each resolves to the same record (`ptr::eq`) as the first one `records_by_kind` lists. It is
  the proof that the order did not change.

RED, guest test-02, with only the tests written:

```
test rules_core::equipment_resolver::tests::resolving_an_item_costs_less_than_copying_the_equipment_list ... FAILED
one resolve 528.811µs, one copy of the equipment list 360.7µs
test result: FAILED. 13 passed; 1 failed; 1 ignored
```

The resolve cost more than the copy, because it made the copy: the stated reason.

Two attempts before the lookup stayed red (a linear scan without the copy: `one resolve 1.210241ms`; the same with
an allocation-free name compare: `one resolve 900.904µs`). A scan that cannot stop early is no faster than the copy.

GREEN, guest test-02: `test result: ok. 14 passed; 0 failed; 1 ignored` (the ignored one is the existing slow
`the_two_lookups_agree_on_every_catalog_key_but_the_one_pinned_collision`).

## In the app

`scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=c139
node scripts/ui-smoke/run.mjs --only create-character-render,open-seed-aldric,sheet-action-add-feat --out ~/smoke-c139'`,
guest test-01, at `d5f736663a`. Log `~/smoke-c139.log` on the dev box. Result: 3/3 PASS (`create-character-render`, `open-seed-aldric`, `sheet-action-add-feat`), `SMOKE_EXIT=0`, real store untouched (count and sha256 equal). The rows keep the waits CODEX-73 set; the pass proves the fix breaks no screen, not that the old waits would hold.

## Audits (section 6 of the workflow instruction)

1. Bundle-tag leaks (`git diff origin/develop... -- . ':!docs/stc' | grep -nE ...`): nothing printed.
2. No-stub, on this card's diff: nothing printed.
3. Name guard: `name-terms: stdin 212 lines, 0 hits`, exit 0.
4. Wired integration (the four checks, on this card's diff `HEAD~1...HEAD` of the fix commit): `OK_NO_TOKENS`,
   `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope: `src/rules_core/equipment_resolver.rs`, `src/rules_core/source_content.rs`, this receipt,
   `progress.md`, a retro event. A found card has no lane; the dispatch allows a Rust change with the STC-48 check above.

## Does not cover

- The cause of the remaining time. The resolver is ruled out by measurement (1-11 %); which part of the compute
  dominates is not found: no sampling profiler may run here (`perf_event_paranoid` 4 on the dev box and the guests).
- The dev app's own build (opt-level 0) was not timed; only opt-level 1 and 3.
- The before and after release columns ran on two different guests; the gain per step is not a precise figure.
- Pre-CODEX-122 times (empty corpus folder) were not re-measured.
- The rows `sheet-bio-deity-moves-melee`, `sheet-gear-drop-not-carried`, `open-seed-elowen` were not run here.

## Later speed card (what it must do)

Profile `class_census::class_roster_reasons` and `load_saved_character` with a sampling profiler on a machine where
one may run; find the dominant function; cache it, or generate the class roster at build time beside the corpus
bundle (it is a pure function of the corpus). Then put the smoke waits back to their old values and run those rows.
