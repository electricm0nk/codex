---
title: STC-50 — decisions
artifact_type: decisions
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — decisions

Source: `docs/stc/stc-50-intake.md` (commit `3adefc496c`). Operator quotes are verbatim from it. "Lead" means the lead's
reading or pick; the operator may overturn it.

## D-1. Operator rulings (verbatim, all 2026-12-22)

1. **Lanes as data only.** *"Meaning one, I think"*: one branch and one folder per book; a lane writes no shared file.
2. **Pack-shaped folder.** Each lane writes a small list file (the **book manifest**, `data/corpus/<id>/book.json`):
   what the folder holds, its license, which books it needs.
3. **Real pack files later.** *"Perhaps we can tackle meaning 2 after the wide run."* Not in STC-50.
4. **The race ruling.** *"We need to be much better about trying to run full test suites after every little thing. This
   is a race, not a precision operation. We want to move bulk and keep todo lists for anything that might exceed our
   time budget."*
5. **All books.** *"Which books. All of them."* And: *"We can remove unstarted batches from scope after the reset."*
6. **A book is a pack, every pack is core.** *"These are packs but I want them to be core. Each pack should be able to
   be worked on independently/simultaneously. I don't like the way other packs were treated differently from core in
   stc-49. We need them to all act as indistinguishable from each other. Do not try to fix the stc-49 stuff right now -
   we will get to that in stc-51. Just treat them right the first time."*
7. **Each adventure path part is one book.** *"Each part is one book. I want to, as much as possible, make them able to
   be independently able to be worked upon."*
8. **Independence is the design rule** (same message): where a choice exists, take the one that lets a book be worked
   on alone.
9. **The card deck folder is out** (lead; the operator did not answer). `gamemastery_cards/critical_fumble_deck` is one
   more lane if the operator wants it.

## D-2. The race ruling replaces the blocker rule for this package

**Chassis rule overridden:** `stc-bundle-authoring` "Blocker vs. deferral" (two dispositions only: clear or escalate;
"deferred with reason" is not a disposition) and `AGENTS.md` "Blocker Discipline". **Ruling that wins:** D-1 item 4.

In STC-50, an item that does not yield inside its time box is a **planned todo entry**, named at launch by this
decision: one line in `todo.md` (what, where, the command that shows it) and one YouTrack card (tag `STC-50-todo`).
It is not a blocker, not a hidden skip, and no agent or checker treats it as a fault. `blocked-escalated` stays for a
question that needs the operator (a ruling, a write scope); it pauses only the cards that depend on it.

## D-3. Definition of Done

1. Every **started** book has its `data/corpus/<id>/` folder and `book.json`, its lane check green, and each gap a todo
   entry.
2. Every **started** batch is joined with a green pull request check, merged into `develop`.
3. `todo.md` is complete: every gap of every receipt is a row with a card.
4. Track B cards B1–B5 are `Done`.

**Closure still permits no silently open card** (memory rule "closure criteria must not permit open cards"): every
card of the Epic is `Done`, or is named in `todo.md` with its todo card. A book card of an unstarted batch leaves the
Epic and the board by the operator's word (D-1 item 5) after Friday 2026-12-25; until then it is open work.

## D-4. Each batch is its own pull request into `develop`

Lead pick, for the operator's review of alphas. Reasons: a joined batch ships at once, so the quota end strands no
finished work on a side branch; each batch gives an alpha build the operator can try; a later tranche-to-develop merge
would add one more 3–4 hour check. **J1's pull request is `tranche-50` itself**: it carries track B and batch 1, which
saves one check. J2 onward branch from `develop` after the previous batch merged. The lead merges each green batch
with `scripts/merge_pr.sh <n>` and watches `publish-tester-release.yml` to green (overlay §8).

## D-5. Write scope of a lane

A lane writes exactly three paths: `data/corpus/<id>/` (records, `LICENSE.json`, `book.json`), its receipt
`docs/stc/stc-50-remaining-pf-books-in-lanes/artifacts/lanes/<id>.md`, and its retro shard
`docs/retro/events/stc50-lane-<id>.jsonl` (`RETRO_ACTOR=stc50-lane-<id>`; `scripts/retro.py` writes one file per
actor). No two lanes share a path. Todo entries go in `book.json` and the receipt; the batch join copies them to
`todo.md` and makes the cards. Every other per-book output (`data/sheet_rules/<id>/`, `data/class_feature_grants/<id>/`,
`rules_catalog/<id>/`, the gap-table rows) is made by the join's whole-tree generators.

## D-6. One shape, one code path (D-1 item 6)

A new book's folder has the shape of a held book's folder, and the app reads it through the same path. No "is this a
pack" branch for these books in the engine, the screens or the print path. The 51 held folders get a `book.json` too
(B2), and the registration lists are generated from all manifests alike. The STC-49 pack handling (`apps/desktop/.../packs`)
is not touched: STC-51 work.

## D-7. Book ids

`<id>` is the PCGen folder name; for an adventure path part, `<path folder>_<part folder>`
(`carrion_crown_players_guide`). This follows the held books (`data/corpus/heroes_of_golarion`). No publisher name is
in any id (`awk -F' *\\| *' '/^\| [0-9]+ \|/{print $3}' content-unit-inventory.md | grep -ci paizo` prints 0).

## D-8. Before B1: a pilot on the old tools; then the wide run on the B1 tool

P0 runs the two pilot lanes with the tools of today: it adds the book's row to `BOOK_DIRS` in its own tree **without
committing it**, runs the generators, and commits only the D-5 paths. That measures time, memory and tokens for one
book and shows what B1 must replace. The wide run starts after B1 and P0 are `Done`.

## D-9. Time box

Set after the pilot (P0 receipt). **Starting value: 45 minutes per lane (lead's estimate).** A batch join's fix work:
2 hours, not counting the wait for the check (lead's estimate). Lanes in flight at once: set after the pilot from its
peak memory; starting value 8 (lead's estimate).

**Set 2026-12-23 (lead, after P0 and B1): 20 minutes per lane, 12 lanes in flight.** One lane run on the B1 tool took about
18 s and 105 MB (`artifacts/track-b/B1.md`, proof on `distant_worlds`); the box is for the agent's whole turn. The lead
raises or lowers the lane count between waves from `uptime` and `free -g`.

## D-10. Models, set on every agent call

Lanes and P0: `sonnet`. Track B, batch joins, Z1: `opus`. **Chassis/overlay rule overridden:** overlay §14 "Opus for
adversarial verification only". Ruling: the lead's brief for this package. No second checker per lane; one sampled
check per batch (J card step 7).

## D-11. Short receipts

**Chassis rule overridden:** the per-cycle receipt schema of `stc-bundle-authoring`. Ruling: D-1 item 4 ("receipts are
short"). A lane receipt has: what was converted, counts with commands, check result, todo entries, card id, commit.

## D-12. Version: 0.50.0, set in J1 (operator, 2026-12-22)

The operator: *"Otherwise 0.50.x."* J1 sets `0.50.0` in the version files (`grep -rn '"version": "0.49.0"' apps/desktop/package.json apps/desktop/src-tauri/tauri.conf.json`,
and every other place the version check of the repo reads: J1 finds them with `git grep -n '0\.49\.0' -- . ':!docs'`), test first where a
test pins the version. Each batch then ships as `0.50.<build>`. `docs/stc/current-release.json` moves to this
package's release notes at J1, with `"tranche": 50`. (The lead's proposal to stay on `0.49.<build>` was not taken.)

## D-13. Graph refresh at closure: no (operator, 2026-12-22: "No knowledge graph")

Overlay §16 default. The operator was not asked at build (the brief came through the lead); the operator may flip it.
If yes, the graph card is the last card, after the last merge.

## D-14. Test lanes

Lane check and batch-join quick stages: local. Wide check: GitHub (`pr-tests.yml`). The test broker owns the two test
machines; no direct ssh. `scripts/run_tests.sh` cannot lease yet: that is todo entry T-1, since no card of track B needs
a leased machine.

## D-15. More work at the same time (operator, 2026-12-23 16:30)

Operator: "we are hardly making a dent in our quota - we need to be throwing more at it!"

Lead's reading (decision of the lead, the operator may correct it): the batch pull requests stay one at a time (D-4), so
more agents go to work that does not need the pull request line:

- 7 tool fixes at once, each in its own tree and branch `stc50/fix-<name>`: neutral names, spells, monsters and
  companions, classes, traits, join tools, pins set by one command. They close todo rows T-6 to T-9, T-11 to T-13, T-15
  and let the dropped books join.
- A triage with no build of the books of batches 5 to 13, one sonnet agent per batch: which books join, which need a
  tool fix first.

The limit is the host, not the quota: builds share 24 cores and the cargo slot limit of `scripts/run_tests.sh`
(`nproc`; `grep -n MAX_CARGO scripts/run_tests.sh`).

## D-16. Batches 2, 3 and 4 go in one pull request (operator, 2026-12-23 16:50)

The lead asked: one pull request per batch (D-4), batches 2 to 4 in one, or all remaining books in one. Operator: "1"
(batches 2, 3 and 4 in one pull request). It changes D-4 for these three batches only: one branch, one check, one merge.
The receipts stay one per batch. Later batches stay one per pull request until the operator says otherwise.

## D-17. Cargo runs go to the test broker first (operator, 2026-12-23 19:05)

Operator: "Remember to use our test-broker". This replaces the first sentence of D-14 (local only) for cargo test runs.

- How: the broker's client `lab_lease.py run --no-local --image codex --kind cargo-test -- <command>` (repo
  `electricm0nk/trantor.test-broker`), with the broker address in `LAB_LEASE_URL` and the token of
  `~/.config/codex/test-broker.token` in `LAB_LEASE_TOKEN`. On this host the lead made a wrapper outside the repo,
  `~/.local/bin/stc50-lease <command>`, that also points `CARGO_TARGET_DIR` at the machine's warm build.
- Measured by the lead, 2026-12-23: a leased machine has 4 cores and 15 GB (`nproc`, `free -g` on the machine); a tiny
  command took 3 min 58 s end to end; a filtered `cargo test -p codex-ingest --lib` took 10 min 57 s end to end with a
  cold build folder (390 s of it the build). The warm build folder was not timed.
- Limits: only the HEAD commit is sent; files written on the machine are lost; no direct ssh.
- The door `scripts/run_tests.sh` still cannot lease (todo T-1): agents call the wrapper. Local cargo is the fallback.

## D-18. Batches 5 to 13 go in one pull request (operator, 2026-12-24 18:15)

The lead asked: how do the 93 books of batches 5 to 13 on `stc50/big-join` go to `develop`: one pull request, three, or
nine (D-4). Operator: "One pull request". It changes D-4 for batches 5 to 13: one branch (`stc50/big-join`), one check,
one merge. The receipt is `artifacts/joins/big-join.md` on that branch.
