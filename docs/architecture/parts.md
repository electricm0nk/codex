# Parts: how several sessions work on this repo at one time

> Scope: the page a fresh session starts from, also one in the cloud that sees nothing but this repo. What a part
> is, the parts, how to start, which checks to run, who owns shared files, and how the work comes together.
> Source of the parts: `scripts/owner-map.toml`, read by `scripts/owner_map.py`. Where this page and the map differ,
> the map is right.

## What a part is

A part is a named set of files that one session may write alone. The map gives every tracked file exactly one owner:
it is a list of globs, and the first rule that matches a file wins. There are three kinds.

- **part**: one session writes it. Two sessions never hold the same part.
- **shared**: several parts need these files. Each shared part has one owner. Every other session asks for a change
  (see [Shared files](#shared-files)).
- **record**: packages, retrospectives, release notes. A session writes only its own package folder and its own event
  file there.

A session may hold more than one part, if its task says so. A book is a part (`pf1e-book:<book>`), and so is a parked
game system (`parked:<system>`). A new book or system needs no new rule.

**A part says who may write. It does not say what compiles.** All code builds as two Cargo workspaces, so a changed
function can break another part. Only the pull request check shows that.

## The parts

"Owner" is the line of work that holds the part. A line is one session, or one session with helpers below it. Files
per part: `python3 scripts/owner_map.py count`. The exact globs: `scripts/owner-map.toml`.

| Part | Kind | What is in it | Owner |
|---|---|---|---|
| `converter` | shared | the PCGen reader and the sheet-rule converter (`crates/codex-ingest` without the import), the book and ingest scripts | data line |
| `pf1e-join` | part | the trees the whole-tree generators write: `data/sheet_rules`, `data/rules_tables`, the rules catalog | data line |
| `pf1e-book:{book}` | part | one Pathfinder book: `data/corpus/{book}` | one book session, below the data line |
| `parked:{system}` | part | one parked game system: `data/pcgen-systems/{system}`. No engine reads it | one session per system, below the data line |
| `pf1e-engine` | part | the Pathfinder engine and its tests: the rest of `src/rules_core` and of `tests` | engine line |
| `pf1e-screens` | part | the Pathfinder screens and their commands: the rest of `apps/desktop/src` and `apps/desktop/src-tauri/src` | screens line |
| `pf1e-print` | part | the Pathfinder printed sheet: the blocks and layouts in `apps/desktop/src-tauri/src/print` | screens line |
| `pf1e-import` | part | the import of a PCGen character file, and its parity tests | import line |
| `rule-packs` | part | rule packs: the checker, the formula engine, the pack screens, `docs/packs` | packs line |
| `campaigns` | part | campaigns and the game master's tools | packs line |
| `starfinder-1e` | part | Starfinder: its data, engine files, screens and print layout | other systems line |
| `third-builtin` | part | the third built-in system: its data, engine, screens and print layout | other systems line |
| `app-shell` | shared | the app's frame: start, settings, update, feedback, the print frame, the system adapter, the sheet-rule reader, saved characters, the screen-test harness | shell line |
| `tools` | shared | scripts, workflows, test lists, root files, `AGENTS.md`, these pages | shell line |
| `records` | record | `docs/stc`, `docs/retro`, `docs/release`, archives | each session its own files; the lead the rest |

Three things the map cannot see:

- It reads names, not content. `apps/desktop/src-tauri/src/character_hub.rs` belongs to `pf1e-screens` and holds a few
  branches for other systems.
- Some files are placed only by a catch-all rule ("no other part claims it").
  `python3 scripts/owner_map.py catch-all` lists them. A new file of another system that shows up there needs its own
  rule.
- `validate` fails on a tracked file with no rule and on a glob that matches nothing. Run it after you add or move a
  folder.

## Start

Do these steps in order. They need GitHub and nothing of the operator's machine.

1. **Read** `AGENTS.md`, this page, then the task you were given. Then only what your part's row below names.
2. **Know your part.** Your task names it. `python3 scripts/owner_map.py place <file>...` prints the owner of any file,
   also of one you have not made yet.
3. **Branch** from the base: `origin/develop`, or the branch your task names. Then that branch stands for
   `origin/develop` in every command on this page. Use a tree of your own, and
   `git fetch origin && git checkout --no-track -b <your branch> <base>`, so that your branch never pushes to the base.
   Read `AGENTS.md` again after the checkout: the copy your session loaded at its start is the one of the default
   branch. `git status --porcelain` must print nothing before your first write.
4. **Tools.** On a fresh box run `bash scripts/cloud_setup.sh`. It installs the compiler, the `mold` linker, the
   desktop libraries, and Rust and Node when they are missing or too old; then it checks each one. Exit 0: you can
   build. `bash scripts/cloud_setup.sh --check` installs nothing and names what is missing. It needs Ubuntu 24.04 and
   root, or `sudo` without a password. Where `mold` cannot be installed, install `lld` and
   `export RUSTFLAGS="-C link-arg=-fuse-ld=lld"`.
5. **PCGen data**, only for a check marked "PCGen" below:
   `eval "$(bash scripts/fetch-pcgen-oracle.sh --quiet)"`. It fetches the pinned commit and sets the two paths.
6. **Write a failing test first**, then the smallest change.
7. **Check, commit, push** your own branch. Push often: a session can end without warning.

What a cloud session does not have, and what to do:

| Not there | Do this |
|---|---|
| YouTrack and Vault | Write your status in your receipt. The lead moves the card. |
| The operator's sample characters | Tests that read them skip. Say in the receipt that they did not run. |
| The test machines | `scripts/run_tests.sh` runs the command where you are. No setting is needed. |
| Global skills, memory, the operator's own rules | All rules are in this repo: `AGENTS.md`, `docs/governance`, this page. |
| The name-guard hook at push | `git fetch origin && git diff -U0 origin/develop... \| python3 scripts/name_term_guard.py --scan-stdin` before a push. |
| PCGen data of the parked systems | The pinned fetch does not bring it. Work on `parked:*` needs a full PCGen checkout at the commit in `scripts/pcgen-oracle-pin.env`. |

## Checks

Every session runs these four, whatever its part:

```bash
git fetch origin
python3 scripts/owner_map.py check --part <part> --base origin/develop --package docs/stc/<your package folder>
python3 scripts/owner_map.py validate
python3 scripts/affected_tests.py --base origin/develop
```

- The first is the write-scope check. Run it before your first commit and before every push. Exit 0: every changed
  file is yours. Exit 1: it names each foreign file and its owner. Take the change out and ask the owner. Exit 2: a
  wrong part name or base. Your package folder and a new event file of your own are always allowed; to go on with an
  event file that is in the base already, set `RETRO_ACTOR` to its name (the pull request check cannot know that name,
  so a second pull request writes its events under a new one). The check reads the map of the base commit,
  so a change of the map in your own branch does not widen your part.
- The last one prints the tests that read your change. Run them through the door: `scripts/run_tests.sh -- <command>`.
  Exit 75 means no free slot, run it again. Exit 77 means the run is too wide: take a narrower one.
- **Time.** The first build is cold. On a cloud box with 4 cores the desktop crate took about 10 minutes, and one
  changed line then about 1 minute (one run of the `pf1e-print` check, 2027-01-02). Start it in the background with a
  log file, and read on while it runs.
- The picker can print the guarded short word of the third built-in system inside a test filter. Before you paste its
  output into a receipt, write `<guarded word>` in its place, or the name guard stops the push.
- If the base moves while you work, merge it into your branch before your last checks, never a rebase.
- Do not run the slow tier, the full set or a release check. The pull request check runs them (`AGENTS.md` rule 10).

Then the check of your part, in the next section. It is a first, narrow check that shows that your tree builds and
your part works. It does not replace the tests the picker prints.

## Each part: what to read, its check, its start text

**The start text.** Give a fresh session this text, with the two gaps filled, and then the part's own "Start" line:

```text
Work on the part <part> of this repo. Read AGENTS.md, then docs/architecture/parts.md, and follow its section
"Start". You may write only files that `python3 scripts/owner_map.py place <file>` gives to <part>, your receipt and
your event file. Need another file: write the change down under "Shared changes asked for" in your receipt and go on
with other work. Run the part's check before your first change and again before each push. Push your own branch; never
push to develop, test or main. Your task: <task, with its done-when list>.
```

`$DESK` below stands for one long command. Set it once:

```bash
DESK="cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop --"
```

### `converter`

- **Read:** [corpus-ingest.md](./corpus-ingest.md).
- **Check** (PCGen): `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --lib -- pcgen_import::sheet_rule::`
- **Start:** You also hold `pf1e-join`. A converter change rewrites the tree `data/sheet_rules`: write it with the
  program, never by hand, and commit the code and the data together.

### `pf1e-join`

- **Read:** [corpus-ingest.md](./corpus-ingest.md), [rules-data-tables.md](./rules-data-tables.md); for a batch of
  books the join recipe, `docs/stc/stc-50-remaining-pf-books-in-lanes/workflow-instruction.md`, section 5.
- **Check:** `scripts/run_tests.sh -- cargo run --locked -p codex --bin rules_tables_package -- --check`, and (PCGen)
  `scripts/run_tests.sh -- cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --check`
- **Start:** One join at a time. The generators have no option for one book and rewrite whole trees, and the join
  also moves count pins that sit in other parts. So a join is a pull request of its own with the line
  `Write-scope: lead <reason>`.

### `pf1e-book:{book}`

- **Read:** the help text of `python3 scripts/book_lane.py --help`; `docs/governance/ogl-pi-blacklist.md`.
- **Check** (PCGen): build the helper once, then check the book:

  ```bash
  scripts/run_tests.sh -- cargo build --locked --release -p codex-ingest --bin book_lane_data
  export BOOK_LANE_DATA="${CARGO_TARGET_DIR:-target}/release/book_lane_data"
  python3 scripts/book_lane.py check --id <book>                # before the join
  python3 scripts/book_lane.py check --id <book> --after-join   # a book that is in develop already
  ```

- **Start:** Write only `data/corpus/<book>/`. Your part name is `pf1e-book:<book>`. Push the branch and open no pull
  request: the data line takes the branch into the next join. Many of a book's records are made only at that join;
  the helper lists them in the book's `book.json`.

### `parked:{system}`

- **Read:** `docs/stc/system-lanes/README.md`.
- **Check** (a full PCGen checkout, see "Start"): the helper of `pf1e-book`, then
  `python3 scripts/book_lane.py check --id <book id>` for each book you changed. It prints
  green, or yellow when units are named in a todo line; red fails.
- **Start:** Records only. No engine reads them, so a green check proves that the records are complete against PCGen,
  not that a player can use them. Push the branch and open no pull request.

### `pf1e-engine`

- **Read:** [rules-engine.md](./rules-engine.md).
- **Check** (PCGen: two of its tests fail without it): `scripts/run_tests.sh -- cargo test --locked -p codex --lib`
- **Start:** The screens line calls your functions. Add a function or a field; do not rename or remove one in the same
  pull request. The sheet-rule reader (`src/rules_core/sheet_rule.rs`) is `app-shell`, not yours.

### `pf1e-screens`

- **Read:** [desktop-app.md](./desktop-app.md).
- **Check:** `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm ci --silent && npm run typecheck && npm test'`;
  for the Rust side `scripts/run_tests.sh -- $DESK feat_catalog::` (or the module you change)
- **Start:** You also hold `pf1e-print`. `character_hub.rs` is the file with the most traffic: one card at a time. A
  new command needs a line in `main.rs`, which is `app-shell`: ask for it first. Tests of the screens say nothing
  about how a page looks: a screen criterion needs the built app.

### `pf1e-print`

- **Read:** [desktop-app.md](./desktop-app.md), "Print: blocks, looks, layouts".
- **Check:** `scripts/run_tests.sh -- $DESK print::`. The filter also runs the print tests of other systems, and it
  leaves out the slow tests (`ignored` in the result line), which the pull request check runs.
- **Start:** The frame (`apps/desktop/src-tauri/src/print/*.rs`) and the golden files are `app-shell`. You own the
  blocks and the Pathfinder layout. A print criterion needs the printed page, not only the test.

### `pf1e-import`

- **Read:** [pcg-import.md](./pcg-import.md).
- **Check** (PCGen): `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --lib -- pcg_import::`
- **Start:** The character files in the repo are your test set. The operator's own files are not in the cloud, so say
  which real shapes your change did not meet. A difference to PCGen that an operator ruling covers stays as it is.

### `rule-packs`

- **Read:** [rule-packs.md](./rule-packs.md), `docs/packs/README.md`.
- **Check:** `scripts/run_tests.sh -- cargo test --locked -p codex-pack -p formula-sheet`
- **Start:** A pack is data and never holds a program. No game word goes into `crates/codex-pack` or
  `crates/formula-sheet`, and no brand name of another publisher anywhere.

### `campaigns`

- **Read:** [persistence.md](./persistence.md), "`campaign/`: the campaign folder".
- **Check:** `scripts/run_tests.sh -- cargo test --locked -p codex --lib -- campaign::`
- **Start:** Campaign folders are the player's own files. A change of the format needs a migration and a test that an
  old folder still opens.

### `starfinder-1e`

- **Read:** [desktop-app.md](./desktop-app.md), "Starfinder 1e surface"; [corpus-ingest.md](./corpus-ingest.md),
  "The Starfinder 1e converter".
- **Check:** `scripts/run_tests.sh -- cargo test --locked -p codex --lib -- sf_`, and (PCGen)
  `scripts/run_tests.sh -- cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --system starfinder-1e --check`
- **Start:** `data/starfinder-1e` is written by the converter. Its Starfinder files (`sf_*`) are yours, the shared
  converter is not: ask the data line.

### `third-builtin`

- **Read:** the system's section in [desktop-app.md](./desktop-app.md) and in [corpus-ingest.md](./corpus-ingest.md).
- **Check:** the system's short folder word is a guarded word, so the command finds it:

  ```bash
  W=$(basename src/rules_core/c?r)
  python3 "scripts/${W}_manifest_check.py" --all
  scripts/run_tests.sh -- cargo test --locked -p codex --lib -- "rules_core::$W::"
  ```

- **Start:** Its records were typed from the book by hand and have no PCGen source. Do not write the system's name or
  short word in new text.

### `app-shell`

- **Read:** [desktop-app.md](./desktop-app.md), "Rule-system adapter seam"; [persistence.md](./persistence.md).
- **Check:** `scripts/run_tests.sh -- $DESK rule_system_adapter:: update::`
- **Start:** Every line waits for you. Answer the requests of the other lines before your own work, one small pull
  request each. A change of the saved character needs a test that an old save still loads.

### `tools`

- **Read:** [testing.md](./testing.md), [release-pipeline.md](./release-pipeline.md).
- **Check:**

  ```bash
  python3 scripts/test_inventory.py check
  python3 scripts/check_doc_links.py
  python3 -m unittest scripts/tests/test_owner_map.py scripts/tests/test_affected_tests.py
  ```

- **Start:** You hold the workflows, the door and the map. A change of `Cargo.toml`, `.cargo/config.toml` or
  `scripts/verify.sh` makes every test run again: batch them. Only you change `scripts/owner-map.toml`.

### `records`

- **Check:** `python3 scripts/check_doc_links.py`
- **Start:** A session writes its own package folder (the `--package` of the scope check) and its own file
  `docs/retro/events/<name>.jsonl`. Nobody edits a closed package.

## Shared files

`app-shell` and `tools` have one owner, the shell line. `converter` has one owner, the data line. **Nobody else
changes a shared file, not even one line.** How to get a change:

1. Write it in your receipt under "Shared changes asked for": the file, the exact change as a diff, why, and what
   waits for it. Push. In your pull request, if you have one, repeat it as a comment.
2. The lead gives it to the owner. The owner does requests before its own work, in a small pull request of its own.
3. Go on with work that does not need it. When the change is in `develop`, merge `develop` into your branch.

A file that two open requests touch is changed once, by the owner, for both.

Some lists are written by nearly every session: the test inventory (`docs/testing/test-inventory.tsv` and its page),
the slow-test list (`scripts/slow-tier.tsv`) and the screen-test list (`apps/desktop/scripts/ui-smoke/spec.json`).
They are in `tools`, so the scope check calls them foreign. A new test file needs its inventory row in the same
commit, and so does a Rust source file that gets its first `#[test]`. So put a new test into a file that has tests
already, where you can. Where you cannot, ask the lead before you write it. `python3 scripts/test_inventory.py check`
shows a missing row; the four checks do not. `python3 scripts/owner_map.py place docs/testing/test-inventory.tsv` shows if this still holds.

## How work comes together

- **Code parts** (engine, screens, print, import, packs, campaigns, the built-in systems, the shared parts): each line
  opens its own pull request into `develop`. Small and often: a branch that is days old conflicts.
- **Data parts** (`pf1e-book:*`, `parked:*`): the session pushes its branch and opens no pull request. The data line
  joins the branches, runs the whole-tree generators once, and opens one pull request for all.
- **The pull request body** needs exactly one line `Write-scope: <part> docs/stc/<your package folder>` (several parts:
  a space between them). The check fails without it, and on a file outside. A join or a package pull request writes
  `Write-scope: lead <reason>`, which is not checked. After you edit the body, re-run the failed jobs: an edit alone
  starts no run.
- **The gate** is the check "Test (PR into develop)". Merge only when it is green, and only with
  `scripts/merge_pr.sh <number>`. The lead merges. A session does not merge its own work unless its task says so.
- **After a merge** every open branch merges `develop` before its next push. Never a rebase of a pushed branch, never
  a force push.
- **A change that needs two parts** goes in two pull requests, the one that adds first (an engine function), the one
  that uses it second (the screen). Only when that cannot work does the lead give one session both parts for one card.

## What this page does not cover

- One part was built, checked and pushed by a fresh cloud session that started from this page: `pf1e-print`, on
  2027-01-02. The other parts were not tried there. Their commands name no file of the operator's machine.
- That cloud box had Rust and Node already. The steps of `scripts/cloud_setup.sh` that install them ran in an empty
  Ubuntu 24.04 container only.
- The map says who may write a file. It does not find a broken caller in another part.
- How many cloud sessions and pull request checks can run at the same time is not known.

## See also

[getting-started.md](./getting-started.md) for tools and commands, [testing.md](./testing.md) for what each test
protects, [overview.md](./overview.md) for what the program is.
