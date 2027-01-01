# Scout record: languages, and the text on the printed page

Cycle 0 of STC-51, 2026-12-27. Read-only pass: no build, no test and no app was run. Each claim has a status
(proven, likely, guess) and its evidence. The operator's samples are outside the repo: "the first sample (Skald 8 /
Shifter 1)" and "the second sample (Swashbuckler 10 / Gunslinger 1)".
Scope source: `docs/stc/stc-51-intake.md` (items 5, 6, 13, 14, 16).

## Findings: item 16 (two feat descriptions missing on paper)

1. **Proven (by reading the code and the data).** The print matches a feat to its rules text by label, and the saved
   feat name is not the converted rule's label for these two feats. Feats are saved as bare names. The print looks for
   a sheet line whose label equals that name. The converted rule of Combat Expertise is labelled
   "Combat Expertise (AC)" and Slashing Grace "chosen weapon damage". No line matches, so the words are empty. The
   line itself exists, with prose. It is not a second corpus record, not the pick and not a custom-feat path.
   Evidence: `apps/desktop/src-tauri/src/print/blocks/feats.rs:22`, `:67`;
   `python3 -c "import json;[print(d['id'],'|',d['label'],'|',bool(d.get('prose'))) for f in ['core_rulebook/feat/combat_expertise','advanced_class_guide/feat/slashing_grace'] for d in json.load(open('data/sheet_rules/'+f+'.json'))]"`;
   `src/rules_core/sheet_rule.rs:2791`; `grep -n -i 'combat_expertise\|slashing' src/rules_core/display_name.rs` -> nothing;
   `crates/codex-ingest/src/pcg_import/catalog.rs:86`.
2. **Proven.** Consistent with the report: of the second sample's 8 feats, exactly the 2 whose rule label differs from
   the name miss; all 5 feats of the first sample have label equal to name.
   Evidence: `grep -a -c '^ABILITY:FEAT' <second sample>` -> 8; the label scan of `data/sheet_rules/*/feat/*.json`.
3. **Likely.** The same cause hides the text of every feat whose converted rule is labelled with its first bonus or a
   reworded name, on any character. The scout's floor: 71 of the 2446 feat rules that have a same-slug corpus record
   have a label that differs from the corpus name; 1634 more were not compared. **These three figures are an estimate
   here: the scratch script that gave them was not kept, so no command in this record re-derives them.** Named cases
   include Alertness, Acrobatic, Athletic, Deceitful, Persuasive, Stealthy, Point-Blank Shot, Rapid Shot, Deadly Aim,
   Two-Weapon Fighting and the three Armor Proficiency feats. A guess, not checked: the same label join hides class
   and spell text.
   Evidence: `grep -n 'line.label' apps/desktop/src-tauri/src/print/blocks/*.rs` -> `feats.rs:67`, `feats.rs:163`, `spells.rs:281`.
4. **Proven.** The existing print test cannot catch this: it repeats the same label join to pick the words it expects,
   so a feat that misses expects no words and passes.
   Evidence: `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs:2384`, in the test at `:2337`.

## Findings: item 13 (the total under the skills table)

5. **Proven.** The "total at the bottom" is the word "Total", printed as a caption under the totals column in an extra
   grid row of the skills look. It is not a sum. A weaker second candidate: the lines "Ranks with no Skills panel
   total:", printed only when a ranked skill has no panel total.
   Evidence: `apps/desktop/src-tauri/resources/print/looks/skills.typ:52`, `:60`;
   `apps/desktop/src-tauri/src/print/blocks/skills.rs:43`, `:56`. No test asserts the caption.

## Findings: item 14 (languages on paper)

6. **Proven.** Languages print as their own block under the portrait on page 1. The Bio section's list holds the
   character details and the rest text. The move is one placed line from the sheet list to the Bio list. The Bio box
   is off by default, so after the move a default print carries no languages.
   Evidence: `apps/desktop/src-tauri/src/print/layout/pf1e.rs:27`, `:64`; `print/blocks/core.rs:376-377`;
   `print/mod.rs:70-71`; `apps/desktop/src/settings/printSections.ts:16`. Pins that move: `print_golden.rs:236-250`
   (the page-1 block list, 13 entries); `print_pf_blocks.rs:1327`, `:1331`, `:1802-1846`, `:1860`, `:1885`, `:3906`;
   `print/golden/block_vocabulary.json:40`; `print_proof.rs:76-90`.

## Findings: items 5 and 6 (languages on the screen)

7. **Proven.** There is no separate Biography component. The Biography tab is an inline free-text tab in the sheet's
   tab switch; a languages field goes in that branch. The left-rail details panel is the other candidate.
   Evidence: `apps/desktop/src/characterHub/CharacterSheet.tsx:634`, `:4563-4567`, `:691`.
8. **Likely.** After a Languages edit the Skills panel line does not update in the same session: the commit handler
   refreshes only the detail, and the engine records that feed the known languages reload only when the character
   changes. A second field fed from the same records would stay stale until the sheet is reopened. The biography blur
   already uses a publish that updates both.
   Evidence: `CharacterSheet.tsx:3822-3831`, `:2926`, `:3810-3814`; the screen-test row `sheet-languages-stored-aldric`
   (`apps/desktop/scripts/ui-smoke/spec.json:6118`) reopens the character before it reads the line.
9. **Likely.** The cut text is the one-line input: a single-line input cannot wrap. The paragraph above it wraps.
   Smallest fix: a wrapping text area with the same commit on blur. Dropping the paragraph would break the screen-test
   row, which reads it as body text.
   Evidence: `CharacterSheet.tsx:566-568`, `:569-579`, `:651-661`.
10. **Proven.** The bonus-slot text is added whenever the Intelligence modifier is above 0 and never counts filled
    slots; it says "not yet selectable" above an editable field. STC-40 kept the count off paper and said the
    TypeScript rule goes; the rule is still in the code. Proposed: delete the text.
    Evidence: `CharacterSheet.tsx:449-455`; `docs/stc/stc-40-pf-sheet-design/decisions.md:460`, `:475`;
    `print_pf_blocks.rs:1822`.

## Intake corrections

1. Item 16: both guesses are wrong (the second corpus record plays no part; the pick is not the cause). The cause is
   the label join at `feats.rs:67`, and the fix reaches many feat records, not two.
2. Item 5 note: the grep names `CharacterSheet.tsx` and one other create form, not one file
   (`grep -rn -i 'languages' apps/desktop/src --include='*.tsx' | grep -v -E 'test|fixture|packs/' | awk -F: '{print $1}' | sort | uniq -c`).
3. Item 5: there is no "Biography screen component"; the Biography tab is inline in `CharacterSheet.tsx`.
4. Item 6: the paragraph line wraps; the part that cannot show the whole list is the one-line input under it. Read
   from the code, not from a screenshot.
5. Item 14: the languages print under the portrait. After the move they print only when the Bio box is ticked, and
   it is off by default.
6. STC-40's decision that the bonus-slot rule goes was not carried out.

## Unknowns

- The feat-text cause is proven by reading only; the failing test is the run proof.
- Whether languages should still print on the default print after the move. Needs an operator answer.
- Whether "Biography" means the Biography tab or the details panel. The proposal takes the tab.
- Whether the screen's Feats or Abilities tab hides the same feats' text. Not looked up.
- Whether class lines and spells lose text through the same label join, and on how many records. Not counted.
- Whether the cut text the operator saw is the input or the paragraph. By the code it is the input.
