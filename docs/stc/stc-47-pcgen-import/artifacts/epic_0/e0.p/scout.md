# E0.P scout (read-only). SHA read: 3a216e24f594b8cff09bb3ae44bff231732ea41b (origin/tranche-47)
Base check: b7de7a56a5 is an ancestor (exit 0). Row E0.P `todo`; E0.1, E0.2, E0.3 `complete`. No run-plan.md yet (RED reproduces: file absent, exit 1).

## What still holds
- STC-45 script at docs/stc/stc-45-abilities-feedback/artifacts/epic_0/e0.p/project_runs.py (144 lines, copy at $HAND/project_runs_s45.py); `python3 -I ... --self-test` prints `self-test ok` (ran it).
- Path math holds at the new location (PKG = parents[3], REPO = PKG.parents[2]); board() column indices hold (id f[1], tier f[3], status f[4], lane f[6], cargo f[7], run f[9]).
- Board: 58 cards (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'`); runs A 8, B 25, C 20, D 5. One `lead` tier row (C0, complete). C0 starts with C+digit: it MUST be a row of the run table (acceptance diff), though unpriced.
- E4.13b = 4268 rows (populations.tsv). Model rule max(longest lane, slot-h/3) holds.
- STC-45's latest measured price (run-plan §0b, E8.MC): no n=17 median 18.1 min; 1 n=59 median 122.3; all n=9 median 130.9 (earlier: 16.7/116.9/127.6). Constants: PCGen txt 45.0 s, pdf 61.2 s, book 2 h (estimate), publish 3475 s.
- Seven-day rule text: workflow-instruction.md §12.2; decisions §5.10 (line 217): narrow, never widen.

## What moved (count 6)
1. "10,735 rows" is STC-45's figure. E0.3's table is 10,993 rows over 76 mechanisms, 23 cards (`awk -F'\t' 'NR>1{s+=$2}END{print s}' e0.3/populations.tsv`); E4.13 cards alone 10,873 over 22 (E4.8's 120 is the other). E4.13b = 4268 = 38.9% of the 10,993... (4268/10993 = 0.388; of the 10,873 = 0.393).
2. Cargo column values are none/desktop/root/all (8/8/3/39), not no/1/all. The script's cargo_class would price desktop/root as `1`... it maps only "all"/"no"; "none" must map to no, desktop+root to 1.
3. Output format: acceptance counts lines `^Run [ABCD]: .*(ok|passes 7 days at)` = exactly 4. Script prints lowercase `run A:` and a separate `run C passes 7 days at N` line. Re-point: print `Run X: ...` once per run, ending `ok` or `passes 7 days at <n> ...`; no other line may start `Run [ABCD]:`.
4. E4.13 is no longer "discovered cards via --e413": 22 E4.13 cards exist on the board (a-q, n1-n5, l1, l2) with rows in populations.tsv. Replace the `e413_cards` filler with per-card cost by rows (rows -> cycles 1..6) and a table of cycles per card with break-even. Run C now has 20 cards; the STC-45 Run C of 38.5 h / 108-card break-even does not carry.
5. RUN_START_SHA 093d0279ce is STC-45's; STC-47's is b7de7a56a5 (C0). STC-47 card receipts live at artifacts/epic_N/<id>_cycle_receipt.md and artifacts/cycle_0/C1_...; glob `artifacts/*/<id>_cycle_receipt.md` still matches. Measured cards so far: C1, E0.1, E0.2, E0.4, E0.3 (n=5; lead's note: A1 11,052 s 0/7 closed, A2 4,469 s 2, A4 6,928 s 2, E0.1 landed in 122 s). Wall time per card from git will be inflated by blocked runs A1-A3; plan must say so.
6. E0.3 gate times (e0.3/gates.txt): codex-ingest pcg_import_parity 6 passed in 23.91 s (root); desktop `pcg_import_parity_desktop_` 12 passed in 1636.02 s. STC-45's IMPORT_CMP 9.18/7 s is obsolete; D-30: guest has no apps/desktop/node_modules.

## File list
Write: docs/stc/stc-47-pcgen-import/artifacts/epic_0/run-plan.md; artifacts/epic_0/e0.p/{project_runs.py, projection.txt, files_you_own.txt}. Test inventory row only if a new test file is added (STC-45 has no inventory row for the copy; self-test is inline, none needed unless logic gets a separate test file).
run-plan.md rules from the acceptance diff: every board id (58, incl. C0, E0.MC, E4.13) exactly once as a first-column table cell; no other table row may start with a C/E+digit id.

## RED command
cd docs/stc/stc-47-pcgen-import (repo root): `test -f docs/stc/stc-47-pcgen-import/artifacts/epic_0/run-plan.md` -> exit 1, no output. Matches the lead's RED.

## Open questions (D-14 default for each)
- Cycles-per-row rule (rows -> 1..6 cycles): no measurement exists. Default: 1 cycle per 700 rows band-based (or similar), flagged ESTIMATE in text; first closed E4.13 card is the measurement (12.2).
- Whether to price `desktop`/`root` cargo as class `1`: default yes (single workspace, one slot), `all` = 3 slots.
- Running-time of the E4.13 desktop parity gate (1636 s per run) as a per-cycle floor for any card whose gate is the desktop parity: default add it to the E4.13 cycle price.
- Operator waits and STC-46 load not modelled (card's Does-not-cover); use `scripts/run_tests.sh --usage` at plan time.
