---
canonical: true
owner: operator
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
artifact_type: risks-and-open-questions
date: 2026-12-05
status: planning
---

# STC-46 Risks and Open Questions

## §1 Risks, ranked

| # | Risk | Effect | Control |
|---|---|---|---|
| 1 | A guarded game name or book content lands in this public repo | the thing the operator ruled out (`decisions.md §1`) | E0.1's name guard in verify and in every card's audit; the prefix's NO GAME NAMES and NO BOOK CONTENT; receipts carry counts only; the lead runs the guard on each card's diff |
| 2 | A key leaks into a log, an error, a receipt or a commit | a private repo opened to anyone | `keyring` only (D-10); E5.4's log test; G-K; the Pack A test never runs on a guest |
| 3 | Pack A's build steps need a screen piece the plan does not have | E6.2 stalls | E1.3 maps all 7 Pack A steps to pieces before any screen work; a missing piece fails the checker, so it shows in Run A |
| 4 | Pack A's formulas need a shape the grammar lacks | E3 stalls | E1.2 parses all 13 Pack A formulas in Run A |
| 5 | STC-45 changes the files this design cites | wrong paths at launch | launch after STC-45 merges (P-1); C0 re-reads every cited line on the cut branch |
| 6 | The new crates' tests are not run by verify or the PR check | green that tested nothing (the PR-gate memory: root `cargo test` skips `crates/*`) | E2.6's `packs-full` stage; E3.MC checks both crates run |
| 7 | The pack path breaks a built-in system | the "not a month" rule broken | no card writes `data/` or a built-in module; E0.3 baseline; E6.MC compares |
| 8 | A test skips when the secret is missing, and green means nothing | a hole | R-12: it fails; G-5 proves it |
| 9 | The Pack A changes stray past D-4 | a pack repo changed without a ruling | E4.MC's diff review; R-17 |
| 10 | Size: the formula engine and the screens grow past the plan | the 7-day line | E0.P's projection; the 1.5 rule |

## §2 Open questions (answered 2026-12-06: Q-3 to Q-6 the defaults stand; Q-7 yes; Q-1 and Q-2 open)

| # | Question | Default if not answered |
|---|---|---|
| Q-1 | Grant D-4: write scope in the Pack A repo for E4 (rules 1.0 fields, maker, licence, layout, shared checker, release v0.2.0)? | **none — not given yet (operator, 2026-12-06): they hold E4.1 and E6.5, not launch** (P-4) |
| Q-2 | Add `PACK_A_REPO` and `PACK_A_TOKEN` as CI secrets (P-6), and the local values (P-5)? | **none — not given yet (operator, 2026-12-06): they hold E4.1 and E6.5, not launch**; the lead can give the exact `gh secret set` lines |
| Q-3 | Objective 3 (two game systems at once with no conflicts): is "the new folders are separate, and Pack A's work lives in its own repo" enough proof for this package? | yes; a two-pack proof comes with Pack B on the pack path |
| Q-4 | D-9: a pasted key now, GitHub sign-in later? Sign-in now needs an OAuth app the operator registers | key now |
| Q-5 | D-14: creation only; growth after creation later? | creation only |
| Q-6 | Accept the other defaults of `decisions.md §5`? | accepted as written |
| Q-7 | Merge Run 0 to `develop` early (E0.MC), so STC-47 cuts its branch from a `develop` that already holds 0.46, the name guard and the `packs-full` stage? An alpha 0.46 then publishes with the interim notes | yes; with no, the second package to merge fixes the shared lines |

## §3 Not self-healable (a card returns `blocked-escalated`)

- A guarded word, book content or a key is found in a commit on `tranche-46` (it needs a history decision).
- Pack A cannot meet the rules without a change outside D-4.
- A Pack A creation step needs a screen piece the operator has not agreed to (a new kind of screen).
- The checker would have to accept something the trust ruling refuses.
- STC-47 or another live package writes a file in §3's file-touch sets, other than the shared list of
  `epic-breakdown.md §0` (Cross-bundle).
- The full verify is red at the base (E0.3) in a way that is not this package's.
