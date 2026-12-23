# Game system lanes in the cloud: handoff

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
