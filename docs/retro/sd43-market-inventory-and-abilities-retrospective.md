---
canonical: true
owner: sd43-e7.2
purpose: SD-43 (Campaign Codex: Market, inventory and the Abilities tab) retrospective, grounded in the retro log, the package's progress log and its receipts, written at E7.2.
date: 2026-11-29
bundle: SD-43
branch: tranche-43
---

# SD-43 retrospective

SD-43 shipped the one-column gear list with container contents, the Market (buy, sell window, filters, counts,
stats, container sale), the fixed sheet layout on all systems, the House Rules menu, custom-item export/import,
the report API with Anonymous + Handle, the Update menu and Developer tab, the campaign-folder relocation, approved
display names, and the Abilities tab with seven sub-tabs whose grants and prerequisites the engine enforces and the
sheet prints. Every number below carries the command that produced it. Numbers from the retro log come from

```
python3 scripts/retro.py summary --since 2026-11-22 --json
```

whose output at writing is kept in
`docs/release/SD-43-market-inventory-and-abilities/artifacts/epic_7/E7.2/retro-summary.json` (`generated_at`
`2026-11-29T17:15:41Z`; the log keeps growing, so a later re-run reads higher). The window starts at the package's
launch (`git log -1 --format=%ad 314e8c29c5` → 2026-11-22 11:11 -0500, the commit that created `kanban.md`).

## 1. State at writing

- **Board:** 84 card rows (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/' docs/release/SD-43-market-inventory-and-abilities/kanban.md | awk 'END{print NR}'`).
  82 `complete` (E7.2, this card, E7.3 and E7.4 among them) and **2 `forwarded`** (E3.33 and E3.34, by the operator's
  ruling of 2026-11-29, section 4): 82 + 2 = 84
  (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/{gsub(/ /,"",$5); print $5}' docs/release/SD-43-market-inventory-and-abilities/kanban.md | sort | uniq -c`
  → 82 complete, 2 forwarded; corrected 2026-11-30, the earlier line summed to 86).
- **Growth:** the package launched with 56 cards (`git show 314e8c29c5:docs/release/SD-43-market-inventory-and-abilities/kanban.md | awk -F'|' '$2 ~ /^ (C|E)[0-9]/' | awk 'END{print NR}'`)
  and closed with 84: 28 added during the run, 23 of them marked `DISCOVERED` in their row
  (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/ && $3 ~ /DISCOVERED/' kanban.md | awk 'END{print NR}'` → 23). By epic
  (same awk, split on `.`, at `314e8c29c5` vs HEAD): E1 12 → 16, E2 6 → 7, **E3 12 → 35**; every other epic unchanged.
  The Abilities epic alone took 23 of the 28 added cards.
- **Time:** 8 calendar days, 2026-11-22 to 2026-11-29, 20 workflow runs (`grep -c '^- \*\*Run [0-9]*\*\*' progress.md` → 20).
  Commits per day on the branch (`git log --format=%ad --date=short origin/develop..HEAD | sort | uniq -c`):
  124, 76, 33, 29, 25, 21, 14, 13. 335 non-merge commits since `origin/develop`, 321 of them with `sd43` in the
  subject (`git log --no-merges --format=%s origin/develop..HEAD | awk '/sd43/' | awk 'END{print NR}'`).

## 2. What the log says

From `retro-summary.json` (193 events, 0 invalid lines, 67 shards):

| Type | Count | Note |
|---|---|---|
| incident | 65 | 883 minutes recorded as lost (`incidents.time_lost_minutes`) |
| verification | 62 | 3 failed runs, all `declared-pi-audit` (fail rate 0.0484) |
| correction | 49 | one subject repeats 3 times: "SD-43 dispatch prefix (THE ORACLE rule)" |
| rework | 10 | |
| deferral | 6 | all 6 still read `open` in the log (section 3) |
| near_miss | 1 | the push one-liner that hid a rebase conflict (E1.MC) |

**Recurring incidents** (`incidents.recurring`): `files-you-own-not-closed` **24**, `fence-exit` 3,
`fence-exit-boundary-type` 3, `fence-exit-ui-smoke-spec` 3, `spec-row-stale-after-ui-move` 2,
`gear-sell-first-click-no-window` 2, `dod-clause-without-owner-card` 2, `run-desktop-black-webview` 2.

**Who was wrong** (`corrections.by_corrector`/`by_subject`): the most-corrected artifacts are our own dispatch
material — the dispatch prefix, the lead's pre-dispatch REDs, card rows and `FILES YOU OWN` lists — not code.
The lead logged 9 corrections against itself. This is the same finding as tranche/7 and SD-42 (AGENTS.md rule 9).

## 3. What went wrong

The operator's verdict on 2026-11-29 (quoted in full in section 5): *"we were talking about being done last
Tuesday … I feel like things got out of hand."* The log and the board show where.

1. **The Abilities scope was measured, then grown card by card instead of re-scoped.** Intake 22c (ruling
   2026-11-22, `c9994e01bd`) changed the Class Features target from "the examples" to "every class- or
   archetype-granted choice". The package kept its 12 E3 cards and let the census discover the rest: E3 grew to 35
   over 7 days, in steps of 1–7 cards per run (G-CL's count line in `acceptance-and-verification.md` lists each
   step: 56 → 57 → 58 → … → 82 → 84). On Tuesday 2026-11-24, the day the operator expected to be done, run 8
   closed at 55 of 70 cards (`progress.md` Run 8); each later run finished cards and found more. **Missing
   control:** a scope ruling that multiplies a population should trigger a re-plan with a measured count and a
   date, not a discovery loop.
   *Note (2026-11-30):* the operator later ruled the growth itself was not the problem ("The scope growth was not the
   problem"; see "Operator conversation" item 1). The missing control is the re-plan at the 7-day line, not the growth.
2. **`FILES YOU OWN` was not closed under the change, 24 times.** The prefix says it in capitals and the incident
   still fired 24 times (rule 8: a warning is not a control). The lead's second-call-site grep was text-only; it
   missed DTO producers, boundary types and the ui-smoke spec.
3. **The census as the acceptance instrument kept moving.** E3.26, E3.27, E3.28, E3.29 and E3.30 each deferred
   census rows to a later card's cause in `UNREACHABLE_CARDS`; the census passing while still printing a card's
   rows made two lead REDs invalid (E3.26, E3.28 declined). Six deferrals are still `open` in the log; E3.13's
   Bloodline one was closed by E3.20's work (`artifacts/epic_3/E3.20_cycle_receipt.md`) but never got a
   resolution event, so the log over-reads open deferrals by at least 1.
4. **Long single-agent runs died on infrastructure.** Run 15 lost two agents to an expired login (work saved as a
   patch by the lead); the E7.1 UI-smoke suite (238 rows, about 3 hours) was run whole twice and the second run
   overwrote the first run's log (Run 18), until the operator ordered only failed rows re-run.
5. **The debug build is too slow to look at.** `run-desktop-black-webview` (first paint ~230 s on a fresh root in
   the debug build) cost two cards their look, and the operator saw the debug build peg the CPU on the Abilities
   sub-tabs. E7.2 checked the **release** build (section 6): it does not hang.

## 4. What did not close

- **E3.33** (42 class-granted choice sites lost to the converted data: PI redaction 35, converter 7; E3.31 later
  made 1 converter site reachable, so the row reads 41) and **E3.34** (6 pool sites behind a gate no character
  can meet) are `forwarded`, by the operator's ruling of 2026-11-29: *"document that work for the next stc package
  - we will address it next time"*. They are `docs/stc/stc-45-abilities-feedback/intake.md` item 1 (SD-44 until the operator made SD-44 test work only on
  2026-11-30), with the census command
  that prints both populations. The Class Features DoD (22c) is therefore **not** fully met in SD-43; it is met
  for every site except these 47 (41 + 6).
- **Forward-scope register §1:** DEF-1 to DEF-4, DEF-6, DEF-7 conditions read 0; DEF-5's condition is met
  (`ls -d docs/stc/stc-44-*/ | awk 'END{print NR}'` → 1, the SD-44 package exists; the feedback round is SD-45 since 2026-11-30); its checker is the operator on
  the alpha after E7.4.

## 5. The operator's notes (2026-11-29, from `progress.md ## Operator replies`)

- Retrospective: *"Ok.  Stay the course.   But I want to point out that we were talking g about being done last
  Tuesday.   We deafinetly need to talk and records some things in our retrospective.  I feel lime things got out
  of hand.    Let's finish up and then talk about it when it's done"* (verbatim, typos kept).
- Promotion: *A* — the lead merges `develop` → `test` as soon as `develop` is green after the SD-43 merge, for this
  one release only (testers' build). The retrospective talk does not hold up the PR or the merge.
- E3.33, E3.34: *"document that work for the next stc package - we will address it next time"*.
- UI smoke (lead note to E7.2): do not run the UI-smoke suite again in E7.2; E7.1's receipt is the UI evidence.

## 6. Closure evidence (E7.2)

The final-acceptance scan, the release-artifact checks and the release-build look are in
`docs/release/SD-43-market-inventory-and-abilities/artifacts/epic_7/E7.2_cycle_receipt.md`. The release-build
Abilities check the operator asked for: on a locally built 0.43.1 release (`.deb` extracted and AppImage, each
on a fresh profile), Elowen Ashgrave's Abilities tab and all seven sub-tabs rendered; Class Features showed
"Loading class features…" at 1 s and its lists by the next look (≤ 4 s); no sub-tab stayed on Loading. The
debug-build hang is not reproduced in the release build; it was not diagnosed (see the receipt's "Does not cover").

## 7. Changes proposed (mechanisms, not warnings)

1. A population-changing ruling re-plans: the lead runs the census, writes the card list **and a date**, and the
   operator accepts the date before dispatch resumes.
2. `FILES YOU OWN` is generated by a script (callers, DTO producers, boundary types, spec rows), not typed.
3. A census-driven card's acceptance is "its rows print 0", tested by a command that exits non-zero while any row
   prints — never a census that passes while printing.
4. Long suites run as resumable shards with a results skeleton, never one 3-hour process.
5. A release-profile look is part of every screen MC, since the debug build is not what testers run.

## Operator conversation (after closure)

Held 2026-11-30, after PR #427 (develop `9c51a0fbb3`, `alpha-v0.43.169-9c51a0fb`) and PR #428 (test `7ec9f650d3`,
`beta-v0.43.170-7ec9f650`). The operator's points, in their words where quoted:

1. **The scope growth was not the problem.** *"The scope of the deliverable dictated that the work get done."*
2. **The line is a 7-day run.** *"There is a point, however, where too much creep without planning becomes a
   problem. I generally draw the line at a 7 day run. Past that and if nothing else the session is 'dirty'. Too
   much context compression. Token cost starts getting very large. And I lose the ability to do fast testing and
   iteration."* SD-43 ran 8 calendar days and 20 workflow runs (`awk '/^- \*\*Run [0-9]*\*\*/' docs/release/SD-43-market-inventory-and-abilities/progress.md | awk 'END{print NR}'` → 20). Control: at planning time, and when a ruling
   multiplies a population (section 7 item 1), a projected run past 7 days stops and is re-planned with the
   operator before dispatch.
3. **The real concern is the test and release process.** *"what concerned me is that the testing and release
   process seems to be growing quite a bit with every release. I'm concerned that this test and release process
   is in need of a review for orphans and streamlining rules to keep things moving expeditiously."* (One spelling
   corrected.) Evidence: E7.2 changed no code and still ran the root suite (8,423 s) and then the desktop suite
   (6,808 s), about 4 h 15 min (`artifacts/epic_7/E7.2_cycle_receipt.md`); the PR check "Test (PR into develop)"
   took 1 h 31 min on PR #427 (`gh pr checks` at E7.4).
4. **Tests are named for their function, not for who made them.** *"I've noticed that there are tons of tests
   named for the SD in which they were born. That is an extremely poor naming standard - we should be naming tests
   for their function, not by what or whom created them."* Measured: 309 of 689 test files are named `sdNN_*`
   (command in `docs/stc/stc-44-test-and-package-hygiene/intake.md` item 3; awk and Python agree).
5. **A test inventory is a standing requirement.** *"we need to maintain an inventory of tests and that we should
   treat that inventory with a requirement that we maintain going forward. Tests need to be added to that inventory
   with the purpose. We need to review that inventory for temporary tests that can be pruned, or at least
   archived."*
6. **Ruling: SD-44 is test work only.** *"SD-44 should be test work only. The other cards that we had kicked to
   SD-44 should be moved to SD-45."* SD-44's scope is `docs/stc/stc-44-test-and-package-hygiene/intake.md` items 2, 3 and 4; E3.33,
   E3.34 and SD-43's feedback round moved to `docs/stc/stc-45-abilities-feedback/intake.md`.
7. **Ruling: code must not name packages.** *"Our code should not be named for or referencing these in any way.
   Doing so would be like building your code around the buildnumber - which changes with every build. If something
   is going to break, i want to know it, i want to fix it. We have done this once before already over the summer but
   seem to have drifted back."* (`docs/stc/stc-44-test-and-package-hygiene/intake.md` item 4.) Clarified the same day:
   comments and documentation may still name a package and link its docs.

The lead's own findings for this conversation:
- The lead did not regenerate the workflow script before runs 18–20, so E3.33 and E3.34 were not dispatched or
  seen in those runs; a verify stage reported E7.1 "unverified" on a receipt-field format, and the lead accepted
  E7.1 on the targeted 5 of 5 rows.
- The E7.1 UI-smoke suite was restarted in full after one failed row, until the operator ordered only the failed
  rows re-run (run 19: 5 of 5 green).
- After closure the lead cleaned up what the bundle left behind: about 137,000 top-level `/tmp` entries (about
  14 GB), the 55 GB SD-43 cargo target, and dead host cron jobs. A daily `/tmp` cleanup job now runs on the Hermes
  host (trantor.lab `docs/runbooks/hermes-tmp-cleanup.md`), so this does not depend on anyone remembering.
- PR #428's "Verify promotion evidence (test)" check failed on missing PR-body keys, as it did on #425, and was
  merged past because it is not required. A check that is always red and always bypassed is a warning, not a
  control; it needs fixing or removing (candidate for SD-44 item 3d).
