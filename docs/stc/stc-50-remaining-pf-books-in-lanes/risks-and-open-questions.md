---
title: STC-50 — risks and open questions
artifact_type: risks-and-open-questions
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — risks and open questions

## Risks

| # | Risk | What we do |
|---|---|---|
| R-1 | The converter is whole-tree: a book's rows change other books' files, so a lane's data can pass alone and fail at the join | converter once per join; a book that still fails after one fix round leaves the batch as a todo entry |
| R-2 | Track B's size is not measured. B2 (generated Rust registration) may be the largest card | B1 first; the lanes need only B1; J1 waits for B2 and B3; the lead re-plans if B2 passes a day |
| R-3 | One PR check per batch is 3 to 4 hours (STC-48 retro §6), and joins are serial, so the batch count by Friday is small: about 4 to 6 if run around the clock (estimate, not measured) | J(n+1) prepares while J(n)'s check runs; unstarted batches leave by the operator's word |
| R-4 | Cloud lanes are possible for track A only: the repos are public, a cloud agent has no YouTrack and no broker access | not planned; only if the P0 measure says the host is the limit |
| R-5 | The host's memory may shrink (intake) | lanes in flight are set from P0's peak memory and read again at each wave |
| R-6 | A generator rewrites files outside the lane's folder (STC-48: `generator-rewrites-held-books`, 3 events) | the lane scope check; restore and log |
| R-7 | A lane check that passes is narrow: it does not prove the app shows the book, only that the data is counted and licensed | the join's PR check and one sampled book per batch; the receipt says what the check does not cover |

## Open questions for the operator

- **OPEN-1. Version** (D-12): stay `0.49.<build>` (pick) or `0.50.0` in J1.
- **OPEN-2. Graph refresh at closure** (D-13): no (default) or yes.
- **OPEN-3. Cards waiting** (`forward-scope-register.md`): which, if any, join STC-50.
- **OPEN-4. The card deck** (D-1 item 9): out (lead), or one more lane.
- Intake Q3 (where lanes run) is answered by R-4 and D-9; Q4 (one-book converter) by `technical-design.md §2` (not
  needed: the join runs it); Q5 (tool changes) by B4, B5 and todo T-1.
