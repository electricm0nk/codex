---
title: STC-48 — decisions
artifact_type: decisions
bundle_id: STC-48
date: 2026-12-09
---

# STC-48 — decisions

Operator rulings are quoted. Lead choices are marked **(lead)** and the operator may overturn any of them.

**D-1. The board is YouTrack, not `kanban.md`.** Operator, 2026-12-07: card status lives only in YouTrack; the repo keeps the
proof (receipts, test results). An agent moves its card to `In Progress` at the start and `Done` at the end; it asks with
`needs-todd`. The goal was *"far superior visibility into our actions"* and is stated as loose and experimental. The overlay
rule is in `stc-codex-overlay` section 1. Consequence: this package has `youtrack.md` and no `kanban.md`.

**D-2. Intake cards become work cards at package build.** Operator, 2026-12-07: *"I would expect these to get converted into a
working set as determined by the agent building the package."* Intake cards (type `Feature`, tag `STC-NN-intake`) stay as the
operator's list and keep their history. Work cards (type `Task`, subtask of `CODEX-1`) are what runs. A work card links
`relates to` each intake card it serves; an intake card is **closed (`Done`) as soon as its work cards are made**, with a comment that names them (operator, 2026-12-09: intake cards stay off the board in the first ruling; on the board is fine, but they close when the execution cards are created). The operator moves an intake
card between packages by changing its tag.

**D-3. The ten books are the ten largest by record count (lead; operator: "A, keep them", 2026-12-09).** Command, with the
six kinds summed per book: `awk -F'\t' '$1=="paizo"&&$4=="none"{print $7+$8+$9+$10+$11+$12"\t"$3}' docs/stc/stc-45-abilities-feedback/artifacts/epic_0/book-census.tsv | sort -k1,1nr -k2,2 | head -10`.
The census counts files and not records, and does not count traits, deities, domains, templates or companions
(`stc-45-abilities-feedback/artifacts/epic_0/E0.5_cycle_receipt.md`, "Does not cover"). The ranking is therefore an estimate;
E0.2 re-derives it. **The ten are fixed**: if E0.2 would change the ranking, E0.2 reports it and the set stays.

**D-4. Paizo OGL only; the license default (operator, 2026-12-09).** *"Only the ones that are not OGL"* go in a private repo;
OGL publishers may live in this repo but must use the pack model, which is not ready before STC-46 is done and more likely
not until a few releases later. For the license sort: if the result is unclear and the data is already in PCGen, treat it as
OGL; exclude only on something very obvious in the PCGen files; data sets users add to PCGen that PCGen does not ship are not
OGL. For this package: nothing from another publisher is ingested.

**D-5. Heroes of Golarion stays; its OGL page is not checked (operator, 2026-12-09).** Its PCGen file has no `ISOGL:YES` flag
(the other nine have it) but carries the OGL text. *"Keep it, do not check the book's OGL page first, just roll with it."*
A record under a third-party copyright line follows the existing rule: it is left out.

**D-6. Launch waits for STC-47 to be merged (lead).** The book tools live only on branch `tranche-47`:
`git cat-file -e origin/develop:scripts/book_onboarding_check.py` fails, and `git merge-base --is-ancestor 7da9ca6a6a
origin/develop` says no; `git branch -r --contains 7da9ca6a6a` lists only `origin/tranche-47` and three `origin/stc47/*`
lane branches (2026-12-09). STC-47's card E4.11 is the first real use of them and is `todo` on that branch.
STC-48 shares files with STC-47 (the book table, the count pins); two packages writing them at once is the failure the
overlay forbids. E0.1 checks the gate with commands.

**D-7. The ten book cards run one after the other, in this order (lead):** Adventurer's Armory (equipment only, proves the
path), Technology Guide, Monster Hunter's Handbook, Animal Archive (races), Martial Arts Handbook, Advanced Class Origins,
Occult Origins, Haunted Heroes Handbook, Heroes of Golarion, Blood of the Beast (largest, 832 changes to records of other
books). Reason: every book writes the same shared files, and `data/sheet_rules/_*` are rewritten by the converter. The
operator said speed is not the aim.

**D-8. Model tiers (lead).** Per the operator's global rule of 2026-09-29: Opus 5.5 is the standard workhorse; Sonnet 5.5 for
well-specified mechanical work; Haiku 4.5 for narrow housekeeping. Book cards and the independent check: `opus`. Preflight,
census, the full run, the closure scan, architecture docs: `sonnet`. Sweep, PR, graphify: `haiku`. Every `agent()` call sets
its `model` on the same line.

**D-9. The cloud run is shelved (operator, 2026-12-09).** The idea (low-priority, conflict-free work running quietly in the
cloud) waits for the pack model. Paizo books in this repo are not conflict-free: each touches shared files.

**D-10. The two legacy wire values go last and need the testers (operator rulings of 2026-12-02 and 2026-12-06).** They are
intake items 1 and 3 of the old `stc-48-intake.md`. Precondition: the testers are on 0.45 or newer; **not met on 2026-12-06**.
E4.1 and E4.2 check it and, if unmet, ask with `needs-todd`. They sit after the books so a waiting question stops only the
tail (`workflow-instruction.md §8`).

**D-11. `needs-todd` stops what depends on the card, not the whole run (lead; this reads the chassis rule narrowly).** The
chassis says a filed blocker "pauses the bundle". Here a question stops every card that depends on the blocked card
(`youtrack.md §3`) and the closure; a card with no dependency on it continues. It authorises no cycle to go past the blocked
card. If the operator wants the full pause, say so and `workflow-instruction.md §8` changes.

**D-12. Names (lead).** The repo is public. The package names the Paizo books the way the existing data folders do. No other
publisher or game is named; PF and SF are allowed. `scripts/name_term_guard.py --scan-stdin` runs on the package diff before
the commit.

**D-13. Closed bundles are not reopened.** Faults found in STC-45, STC-46 or STC-47 work become cards here or in the open
package that owns the file (`stc-lifecycle-routing`).

**D-14. The YouTrack process is itself a result of this run (operator, 2026-12-09).** The operator asked for a special note: document how the YouTrack process works, or does not work, in the retrospective log, for discussion after the run. Mechanism, not a warning: every agent logs a retro event `note` with tag `youtrack` each time a YouTrack step works, fails, needs a workaround, or costs time (`workflow-instruction.md §2.6` step 8); the lead's reconcile logs its fixes the same way; E5.2 has a required section built from those events; E5.1 fails if the section is missing.

## Late requirement of 2026-12-11: the sheet form (E6)

**D-15. CODEX-82 is in STC-48 (operator, 2026-12-11).** The operator said the requirement *"belongs in either 48 or 49"* and
let the STC-49 lead choose; that lead chose STC-48 (the work is backend: pack crate, checker, print; STC-49 is frontend
only; STC-47 changes `apps/desktop/src-tauri/src/print/mod.rs` and STC-48 already waits for STC-47). The operator then told
this lead to put it in the package and make the cards. The requirement, verbatim: *"The outbox folder from which you sourced
the rules also has a pdf of a character sheet. We need to use this as our template."* The handover file is outside the repo
because it names the pack (`references/README.md`).

**D-16. "Template" means: fill the PDF form (lead; NOT yet confirmed by the operator).** Three readings exist (CODEX-82):
fill the publisher's PDF form; copy its arrangement in the pack's grid layout; draw it the same in the app's own print. The
STC-49 lead and this lead both pick the first: exact look, least new drawing code. The operator has not said which. E6.1
holds the question (`needs-todd` on CODEX-83, asked 2026-12-11). **E6.2 to E6.5 do not start without the answer.** If the
answer is "copy the arrangement", E6 leaves this package (pack work only). If it is "draw it the same", E6 is planned again.

**D-17. The publisher's file never enters this repo (hard rule from the handover).** Not the PDF, not its art, not its
font, not its field names; tests included. Tests and the example pack use a small form that a script in this repo builds.
The repo says "Pack A". Mechanism, not a warning: audit 6 of `workflow-instruction.md §6` fails a card whose diff adds any
other `.pdf` file; the name guard (`scripts/name_term_guard.py`) already scans the pack folders.

**D-18. OVERTURNED by D-25 (operator, 2026-12-14): the pack limit is 500 MB and the form ships as it is; CODEX-137 built it. The text below is the record of what was decided before.** ~~The 50 MB pack limit stays; the pack carries a smaller copy (lead; question to the operator on CODEX-83).~~ The
PDF is 58,079,950 bytes (`ls -l`, 2026-12-11); a pack file may be 50 MB (`docs/packs/safety.md`, "The limits"). A limit
change is a **major** rules version (`docs/packs/versions.md`: a major "may ... change a limit"), which makes every pack
maker update. Adding a member type is a minor (1.0 to 1.1: it "only adds"). So E6 adds the PDF member under the same
50 MB, and making the copy smaller is pack-repo work.

**D-19. E6 has the last number and does not run last (lead).** Renumbering closure (E5) to make room would rename six
live YouTrack cards for no gain. E6.1 starts after E0.1. E6.1 to E6.5 run one after the other, beside the book cards.
E2.2 (the full check) waits for E6.5, so the full check still runs after the last write that can move a figure. E5 is
still the end.

**D-20. E6 is backend and docs only (lead).** It writes: `crates/codex-pack/`, `apps/desktop/src-tauri/src/packs/`,
`apps/desktop/src-tauri/src/print/` only if the fill needs it, `apps/desktop/src-tauri/Cargo.toml` and its lock file,
`docs/packs/`, `docs/architecture/rule-packs.md`, the pack tests under `scripts/tests/`, and the test inventory. It adds no
screen and no Print control: the existing print command (`pack_print`) takes the new path by itself. Reason: STC-49 card
CODEX-81 changes the screens that find and open saved pack characters; two packages in those files means a rebase for
the second.

**D-21. The licence must allow the PDF to travel in the pack (open; operator).** The handover says the operator must
confirm this; it is a new question beside the pack's own licence line. Asked on CODEX-83. On "no", E6 stops: an app that
fills a form the pack may not carry has no use. The app-side feature itself carries no publisher content either way.

**D-22. At the go, the lead asks nothing (operator, 2026-12-11).** *"If there is a merge conflict, you should address it
autonomously, and then start the run. I'm on the road and can't answer questions. Even if I were able to, all my answers
would be - go figure it out."* Step 1 of the go is a pull of `develop` into the worktree (operator, same day). The rule is in
`workflow-instruction.md §0`. It does not change `needs-todd` for the rulings only the operator can give (licence, the
testers' version): those cards wait, and every card that does not depend on them runs.

## The work STC-47 left (E7, 2026-12-14)

**D-23. The import rows, names and review findings STC-47 left are in STC-48, as Epic E7 (lead, 2026-12-14; carded by
E0.3).** The lead's line in `progress.md ## Operator replies`: *"the work STC-47 moved here (`docs/stc/stc-48-intake.md`:
the 436 difference rows as packets R1 to R11) gets its cards from a first intake step of the run; the packets run after the
E6 chain, before E2.2."* STC-47 moved the work by its decisions §7.13 to §7.15. Intake card CODEX-89; work cards
CODEX-90…100 (`youtrack.md §3`). How E0.3 placed it (decided without the operator, may be overturned; comment with
`needs-todd` on CODEX-88):
- **Run order.** E7.11 (R11) first and alone, T-1 first inside it. Then two at a time (beside one book card: the three cargo
  lanes of `workflow-instruction.md §2.1`). E7.9 after E7.5 and E7.6, E7.10 after E7.9 (shared files). E7.2 after E1.10:
  it regenerates `data/sheet_rules/**` and `data/corpus/**`, which every E1 card writes, so a regeneration after the last
  book also covers the ten new books. E7.7 after E7.1 and E7.2. All of E7 before E2.2.
- **T-3 and the two feat-index rows of R10 go to E7.8 (R8).** They are the same question (which record a shared name
  means) in the same files (`sheet_rule.rs`, `feat_prereqs.rs`); the intake allows "inside R8". This keeps one writer per file.
- **No release check in E7.10.** The R10 row asks for a full `verify.sh --release` run; `AGENTS.md` rule 10 forbids one
  before the pull request. The selftest of the release branch is the proof.
- **The sample folder (R10 item 3) needs the operator's files.** The away rule cannot make them; E7.10 asks with
  `needs-todd`, and only that item waits.
- **Four owner paths in the intake text were wrong** and are corrected in `epic-breakdown.md §5` (E0.3 receipt).
- **Item 5 of the intake file is not here.** It says the monster, kit and racial-hit-dice classes past the first three go
  to "a later package": CODEX-101, `Feature`, tag `STC-49-intake`, no parent, not on the board.
- **Branch `stc47/mix` gets no card.** Its fix (the unchained flurry attack count in a multiclass mix, `565f2ce125` test,
  `a68293e830` fix) is already in `develop` as `1b8f3a57d1` with its own test
  (`unchained_monk_flurry_in_a_mix_reads_the_total_base_attack_bonus`); its third commit (`15566a6ee8`) raises a floor,
  which is E2.2's job. The branch is not merged or deleted here.

## The sheet form's follow-up (E6.6–E6.8, 2026-12-14)

**D-24. One widget, check boxes and groups are in STC-48, as E6.6 to E6.8 (design step of 2026-12-14; decided without the
operator, may be overturned; `todd-review` on CODEX-132).** The Pack A lead's reading of the real form (comment of
2026-12-11, posted on CODEX-82 on 2026-12-14) never reached E6: E6.1–E6.5 fill text fields by full name only, and a map entry
on a check box stops the print. The operator's ruling of 2026-12-14, passed on by the pack lead: *the app work comes first,
then the pack follows*; he had seen the pack's release still print the app's drawn sheet. Why here and not in a later
package:
- The files are E6's (D-20), already this package's and written by no other card; STC-49 is frontend only.
- Rules 1.1 exists only on `tranche-48` (`git tag --contains bfb78724d0` → nothing; `git merge-base --is-ancestor bfb78724d0
  origin/develop` → exit 1). Done here, the widget and group shapes join 1.1 before any build carries it; done later, the
  pack maker would build against a 1.1 that cannot fill the form and then move to a 1.2. So this is **1.1 extended, not
  1.2** (`technical-design.md §8.1` choice 8). E6.6 checks the tag line again first.
- The package is open: E7 and the books still run, and E2.2 has not started, so the full check still runs after the last
  write. E2.2 and E5.1 now wait for E6.8 too.
Choices inside it (`technical-design.md §8.1`): a widget is named by (field name, widget index), not by (page, position);
a single check box is a group of one; a number a group cannot show prints on the added page with a warning; the change
only adds (a `fields` entry on a check box still stops the print and is not made a checker refusal). **Marks drawn at a
page position where the form has no field are out** (the pack lead calls them optional; they are the free placement the
package's non-goals already leave out, `scope-draft.md §3`): CODEX-135, `Feature`, tag `STC-49-intake`, no parent. The
pack size limit is not touched (D-18; CODEX-83 holds the question). If the operator overturns D-24, E6.6–E6.8 move to a
later package, E2.2 depends on E6.5 again, and Pack A cannot fill its check boxes until that package lands.

## D-25. The pack limit is 500 MB; D-18 is overturned (operator, 2026-12-14)
Todd ruled on 2026-12-11 that the pack limit goes up to 500 MB (the hand-over outside the repo records it). D-18 (written before that line was in the hand-over) and E6.1's pick kept 50 MB. Todd, 2026-12-14: *"the update to 500mb was previously discussed and agreed upon."* Card CODEX-137 builds it. The pack ships its form as it is; no smaller copy is needed.

Built by CODEX-137 (E6-limit receipt). Two choices it made without the operator (`todd-review` on CODEX-137): **the sheet
form gets a limit of its own, 100 MB** (`MAX_FORM_BYTES`, `ReadError::FormTooLarge`): the form check loads the whole PDF,
so its size bounds the checker's memory; 100 MB holds the 58,079,950-byte form with room. **The raise stays rules 1.1**
(no 1.2): a higher limit only accepts more, so by `docs/packs/versions.md` it is a minor-class change, which now says a
minor may raise a limit and only a lower limit is a major; 1.1 is in no build yet (D-24), so it joins 1.1 as D-24's
shapes did. An older app refuses a larger pack by its own limit.

## D-26. Card E6.7 closes without a local full desktop stage (AGENTS.md rule 10, operator test rule 2026-12-14)
The criterion "`bash scripts/verify.sh --only desktop` passes" on CODEX-133 is waived in its local form. The operator's test
rule of 2026-12-14 (AGENTS.md rule 10) says: run only the tests that read the changed files; the pull request check runs the
desktop suite. The desktop stage was run once at `d34a053e8b` (1479 passed, 1 failed; the one failure was CODEX-125, now fixed);
the E6.7 files have not changed since (`git diff --name-only 19ce74310a d79df07c2f -- apps/desktop/src-tauri/src/packs docs/packs`
prints nothing); the failing test and `packs::` were re-run green at `d79df07c2f`. Decided without the operator; may be overturned.

## D-27. The package ships as 0.49.<build>; there is no 0.48 (2026-12-16)

STC-49 merged first. `develop` holds `0.49.0` (`git show origin/develop:apps/desktop/src-tauri/tauri.conf.json | grep '"version"'`),
and this branch holds the same since the merge of `develop`. A version never goes back (STC-47 `decisions.md` D-19). So this
package changes no version file; the build number tells its builds from STC-49's.

The STC-49 session relayed this as the operator's ruling of 2026-12-16 (comment on CODEX-1, written by that session, not
first-hand). The repo facts alone give the same result.

What follows:
- `docs/stc/current-release.json` still moves to this package's release notes at closure (D-19: the last merge sets it).
- The notes "retire in 0.48" (`grep -n 'retire in' scripts/package_name_guard.py scripts/tests/test_package_name_guard.py`)
  name a version that will not exist. Card E4.2 removes those values in this package. If E4.2 does not run, closure changes
  the note to the next version that will exist.
- Release notes use the headings the validator asks for
  (`python3 scripts/tranche/validate-tranche-notes.py --release-notes-path <notes>`), checked before the pull request.


## D-28. An item's spell is read at its level on the class lists of the item's date (R4-5, card E7.9, 2026-12-17)
CRB Magic Items, "Saving Throws Against Magic Item Powers": an item spell's DC is 10 + the spell's level + the modifier of
the minimum score that casts that level. The rule does not say which class list gives the level. Codex took the lowest
level on any list (`lowest_spell_level`), so a later book that prints a spell lower moved an older item's DC: the Core
Rulebook's Helm of Telepathy read Detect Thoughts at 1st (the Psychic's list, Occult Adventures, 2015-07) and DC 11.
**Ruling:** the level is the spell's lowest on the lists of the classes printed by the item's book's date
(`book_source_date`; a list's table is named by its class's book; the Advanced Race Guide additions count from 2012-06). A
book with no date, or a spell no list of that date holds, keeps the lowest level on any list. The helm reads 2nd on every
Core Rulebook list: DC 10 + 2 + 1 = 13. Code: `item_spell_level` in
`src/rules_core/pilot_compute/spellcasting/spell_use.rs`; tests
`an_item_spell_is_read_at_its_level_on_the_class_lists_of_the_items_date` and
`an_item_spell_that_states_no_dc_takes_ten_plus_its_level_plus_the_lowest_casting_scores_modifier`.
The 4 ruled helm rows (druid, mesmerist, paladin, psion; PCGen 10) are re-ruled at Codex 13 in `explained_desktop.tsv`
(`awk -F'\t' '$2=="spell.helmoftelepathy.0.detectthoughts.dc"{print $1,$3,$4}' scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv`
-> 4 lines, `10 13`), and `ruled_rows.tsv` carries the same ruling for that field.
Other options: (b) keep the lowest on any list (today; DC 11); (c) the Sorcerer/Wizard list first (DC 13 here, but an
item with only a divine spell has no answer). Decided without the operator (away rule); may be overturned. If overturned
to (b), `item_spell_level` goes back to `lowest_spell_level` and the 4 rows go back to Codex 11.
