# Game system lanes in the cloud: handoff

> **This work is done (note of 2026-12-29).** The steps below are history, not open work. The current state is in
> `docs/stc/system-lanes/README.md`.

Written 2026-12-23 by the session named `STC-48` (link `https://claude.ai/code/session_01REZ5D22W4ywQAzUqaJJaWJ`).
It is old and was compacted many times: trust the files and the commands below over its memory. It answers questions
by message (ListAgents, then SendMessage to `STC-48`).

## The ruling (operator, 2026-12-23)

Quoted in `docs/stc/stc-50-intake.md`, ruling 10. Open game systems of the PCGen data go in this repo. One branch per
system, `system/<folder>`, cut from `tranche-50` (it holds `scripts/book_lane.py`). Data only. **Parked: no pull request,
no merge.** The lanes run in the cloud, because the host is full. The quota window ends Friday 2026-12-25; the goal is
to use it. The operator sorts the branches out later.

## Why the cloud

`uptime` on the host showed load 37 on 24 cores while STC-50 ran. The STC-50 package (session
"STC-50 remaining PF books in lanes", branch `tranche-50`, pull request #461) owns the host. Do not add local lanes.
Do not touch `tranche-50`, its trees, or its pull request.

## The test lane

Cloud task `trig_0133m9Wyc3BRiLkN1zVFjXcg` (system `deadlands`, 5 book files), started 2026-12-23T21:45Z, pushes
`system/deadlands` and a receipt `docs/stc/system-lanes/deadlands.md`. Read its result first:
`RemoteTrigger {action:"list_runs", trigger_id:"trig_0133m9Wyc3BRiLkN1zVFjXcg"}` then `get_run_log`, and
`git ls-remote origin 'refs/heads/system/*'`. Its prompt (read it with `RemoteTrigger get`) is the template for the
wide lanes: fix what its report says was wrong or missing, then reuse it.

## How to start a cloud lane

The `schedule` skill gives the body shape. What worked: `run_once_at` a few minutes ahead (UTC, from `date -u`),
`environment_id` `env_018pYZvwMA4F3kfdBZNVUupG`, model `claude-sonnet-5-5`, two sources
(`https://github.com/electricm0nk/codex`, `https://github.com/PCGen/pcgen`), `clear_mcp_connections: true`,
tools Bash, Read, Write, Edit, Glob, Grep. PCGen pin: `scripts/pcgen-oracle-pin.env`.

## The work list

Sizes: `cd "$PCGEN_CORPUS_ROOT" && for s in *; do echo "$s $(find $s -name '*.pcc' | wc -l)"; done`
(expected about: `35e` 142, `3e` 86, `modern` 55, `deadlands` 5, eight folders with 1 or 2). Which folders are open:
`docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_3/license-sort.md` Table 2 (and Table 1 for the 16 other PF
publishers, which are a candidate too). Not open, never ingest here: `killshot`, `homebrew/my_pathfinder_campaign`,
the 15 unflagged sets of `pathfinder_pfs`. `pathfinder_2e` and `starfinder` are the publisher of the core books: ask
the operator before those. Dreamscarred Press has its own gate (overlay section 9).

Split a big system into lanes by publisher sub-folder (`ls "$PCGEN_CORPUS_ROOT/35e"`), about 10 book files per lane.
Lanes of one system push to the same branch: each lane does `git pull --rebase origin system/<folder>` before its push
and retries; lanes are file-disjoint (one folder per book). If the test lane had to change `scripts/book_lane.py`,
land that change ONCE on a branch `system/_tool` and cut every system branch from it; no wide lane edits the tool.

## Rules every lane prompt carries

- Write only `data/corpus/<system>_<book>/` and one receipt `docs/stc/system-lanes/<system>-<lane>.md`. No shared file.
- Book ids and file names carry no publisher or company name. `LICENSE.json` carries the licence text the licence requires.
- Open content only; Product Identity fields carry the redacted marker (`docs/governance/ogl-pi-blacklist.md`).
  No art, logo, cover or PDF.
- Never `git add -A` or `git add .`; never git stash; never force push; never push to `develop`, `test`, `main` or
  `tranche-50`; no pull request.
- No wide test. The lane check only. Time box 30 minutes per problem, then a todo line in the receipt.
- Every count in a receipt carries its command.

## Not known

- Whether cloud runs draw on the same quota (the operator checks the usage page).
- How many cloud runs may start at once. Start 5, look, then widen.
- Whether the lane tool reads other game systems correctly. Its check was written for PF kinds; a green check on
  another system proves less (AGENTS.md rule 7). The receipts must say what the check does not cover.
- The cloud cannot reach YouTrack. Cards, if wanted, are made from the host afterwards.

## Test lane result (2026-12-23, read from `origin/system/deadlands` commit `3161b56fd7`)

Receipt: `git show origin/system/deadlands:docs/stc/system-lanes/deadlands.md`.

- **The cloud path works.** Branch pushed about 6 minutes after the start (run `cse_01REZ5D2BfUJk1qndP82Le6B`,
  created 21:45:17Z, last event 21:51:09Z). The helper built in 114 s, after one fix: `.cargo/config.toml` forces the
  `mold` linker and the cloud box has none; `RUSTFLAGS="-C link-arg=-fuse-ld=lld"` works. Put that in every prompt.
- **The lane wrote 0 records.** 4 of 5 books got a folder with `book.json` and `LICENSE.json` only. The lane tool makes
  only a few kinds itself and finds them by PF file names; every other kind is left to the whole-tree generators "at
  the join". For another game system that join does not exist. A green check here proves a manifest, not data.
- One book refused: a file the census classifier cannot name (`scripts/book_inventory_producer.py`).
- The lane changed `scripts/book_lane.py` in two small places and added no test for them.

**So the wide run is not a copy of the test.** A system lane must first make the tools read that system: the file-kind
classifier, the per-kind record writers, and a game-mode entry, then produce records, then count them against PCGen.
That is code work with tests (TDD), one system per branch, and it is what uses the quota well. Order by likeness to
PF, because the writers are PF-shaped: `35e` and `3e` first (same d20 kinds), then `modern`, then the small ones.
Each system branch may change the tools on its own branch; that is why they stay parked. Expect merge conflicts
between system branches in the tools later: the operator has accepted that ("sort out the mess").
Per system: one opus lane makes the tools read it and proves it on 2 books; then sonnet lanes convert the rest.

## Finish before you start (operator, 2026-12-23)

*"Let's make sure that we do this in such a way that if we run out of quota, we are not 20% of the way through 50
things."* The quota is shared with the STC-50 session and may end without warning. Rules:

1. **Few systems in flight, many lanes inside one.** At most 2 systems are open at once. A system is open from its
   first lane until every open book of it has records and a green check, or a todo line. Go wide inside a system (its
   books), not across systems. Order: `35e`, `3e`, `modern`, then the small ones, one at a time.
2. **A book is the unit, and each book is pushed when it is done.** A lane commits and pushes after every book, not at
   its end. A cut then costs at most one book per lane.
3. **Every lane can be run again.** Its first step: skip each book whose folder is on the branch with a green check.
   The same prompt, started again, picks up where the last one stopped.
4. **The tool work of a system lands before its book lanes start**, as one commit on the system branch with its tests.
   If the quota ends in the tool work, the branch holds no half-converted books.
5. **One status file per system**, `docs/stc/system-lanes/<system>-status.md`, made by a command and never by hand
   (a table: book, folder on branch yes/no, record count, check). The lead re-derives it after each wave; it is the
   answer to "how far is this system".
6. **Do not start the next system when less than a full system fits.** Before each new system look at the usage page
   figure the operator reports; when in doubt, finish the open ones and stop.
