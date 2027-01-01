#!/usr/bin/env python3
"""Draft the E4.3 wave-3 line map for sub-causes S1, S2, D2 and F (decisions.md section 22 D-21, D-24).

Two rule lists, both reviewed by hand before use:
  VALUES  identifier-like values (temp names, test case ids, slice tags, fixture names). Every
          occurrence in a file that holds a counted hit is renamed (writer and readers together);
          tests/fixtures and other files that hold the same value are found by `git grep -F` and
          renamed too.
  PROSE   citations inside sentences. Applied only to the lines the guard counts (never to a comment).

Output: JSON lines {sub_cause, path, line, old, new} for apply_prose_map.py, where `old` is the whole
line. Lines a rule could not clear are printed to stderr as `LEFT path:line` for a hand row.

Usage: python3 make_s_map.py HITS.tsv > s-map.jsonl
"""
import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, "scripts")
from package_name_guard import NAME_RE  # noqa: E402

VALUES = [
    # source-slice tags: internal, never serialized (git grep: only code and tests hold them)
    (r"SD17-B-1", "lst-class"), (r"SD17-B-2", "lst-spellcasting-class"), (r"SD17-B-3", "lst-race-ability"),
    (r"SD17-B-4", "lst-spell"), (r"SD17-B-5", "lst-equipment"), (r"SD17-B-6", "lst-metadata"),
    (r"SD17-C", "ir-converter"), (r"SD17-B-\*", "lst-*"),
    # temp-folder names
    (r"sd16-deb-", "update-deb-"), (r"sd16-seed-", "update-seed-"), (r"sd16-e7-f3a-", "update-txn-"),
    (r"sd16-preserve-", "update-preserve-"), (r"sd16-verify-", "update-verify-"),
    (r"sd16-e7-f3b-", "update-txn-rollback-"),
    (r"codex_sd18_preloop_", "codex_compose_preloop_"), (r"sd26-pilot-case-verification-", "pilot-case-verification-"),
    (r"sd26-sparse-cone-shape-", "sparse-cone-shape-"), (r"codex_sd17_c_ir_convert_", "codex_ir_convert_"),
    (r"codex_sd17_b1_martial_class_", "codex_martial_class_"), (r"malformed_sd17_b3\.lst", "malformed_race_ability.lst"),
    (r"codex_sd17_b4_spells_", "codex_spells_"), (r"codex_sd17_b2_spellcasting_class_", "codex_spellcasting_class_"),
    (r"codex-sd26-parity-report-test-", "codex-parity-report-test-"), (r"codex_sd17_include_graph_", "codex_include_graph_"),
    (r"sd33-e3-shape-ledger-fresh-", "shape-ledger-fresh-"),
    (r"\"sd14-", "\"store-"), (r"sd14\.test", "store.test"), (r"sd19-spells-selected-round-trip", "spells-selected-round-trip"),
    # test case ids and package ids that only the test itself reads
    (r"sd20_contract_", "contract_"), (r"sd25_(\w+?)_residue_audit", r"\1_residue_audit"), (r"sd27_pu_", "pu_"),
    (r"sd27_unchained_monk_unarmed", "unchained_monk_unarmed"), (r"sd27_apostrophe", "apostrophe"),
    (r"sd31_w15_quantity", "consumer_quantity"), (r"sd34_wave51_racial_sla_fixture", "racial_sla_fixture"),
    (r"sd27-feat-prereqs", "feat-prereqs"), (r"SD42 Unknown Trinket", "Unknown Test Trinket"),
    (r"SD-34 Mutation Probe", "Mutation Probe"),
    (r"an SD-41 copy", "an older copy"), (r"an SD-41 campaigns\.json", "an older campaigns.json"),
    (r"an SD-41 entry", "an older entry"), (r"an SD-41 file", "an older-format file"),
    (r"pre-SD-41 root", "pre-equipment-sets root"), (r"sd14 saved root", "older saved root"),
    # oracle-harness character names (the oracle export does not compare them)
    (r"PLAYERNAME:SD-37 E7\.1", "PLAYERNAME:sf-parity"), (r"PLAYERNAME:sd35-at-35-e2-005", "PLAYERNAME:sheet-parity"),
    (r"PLAYERNAME:sd-33-e5-remainder-charbuild", "PLAYERNAME:charbuild-remainder"),
    (r"PLAYERNAME:sd35-at-35-e4-002", "PLAYERNAME:bucket-v-parity"), (r"SD33 E2 Fighter", "Parity E2 Fighter"),
    (r"PLAYERNAME:SD-27 Cycle E3\.x", "PLAYERNAME:Parity Pilot"), (r"TABNAME:SD-27 E3\.x PU", "TABNAME:PU"),
    (r"CHARACTERBIO:SD-27 Cycle E3\.x Pathfinder", "CHARACTERBIO:Pathfinder"),
    (r"CHARACTERBIO:SD-27 Cycle E3\.1 PCGen", "CHARACTERBIO:PCGen"), (r"GE-06/SD-26 deterministic", "GE-06 deterministic"),
    # wiring signals, temp names, test fixture values
    (r"display:sd32_simple_filename_kind_ingest", "display:simple_filename_kind_ingest"),
    (r"display:sd32_class_ingest", "display:class_ingest"),
    (r"codex_sd32_ingest_companion_rerun_test", "codex_ingest_companion_rerun_test"),
    (r"codex_sd32_t9_pi_test_", "codex_pi_term_test_"),
    (r"SD15-RR-20260701-001", "RR-20260701-001"),
    (r"governed SD-12 release truth", "governed release truth"),
    (r"The SD-12 control-plane posture consumed by the SD-11 surface", "The release control-plane posture consumed by the feedback surface"),
    (r"the SD-12 integrity gate", "the release integrity gate"), (r"The SD-12 integrity gate", "The release integrity gate"),
    (r"SD-16 AV-UI-7: the shell", "The shell"),
    (r"the pre-SD-42 localStorage campaigns", "the old localStorage campaigns"),
    (r"'SD-43 E3\.10'", "'custom options keep their labels'"),
    (r"# SD-99 Release Notes", "# Release Notes 0.99"), (r"# Release Notes: SD-16 Fixture", "# Release Notes: Fixture"),
    (r"CI-side evidence validator for the SD-16 promotion gates", "CI-side evidence validator for the promotion gates"),
    (r"SD-16 / Tranche 2\.x doctrine requires", "The release doctrine requires"),
    (r"the SD-33 oracle harness", "the oracle harness"),
    (r"two independent SD-31 wave-4 lanes", "two independent wave-4 lanes"),
    (r"`tests/sd27_book_license_record_counts\.rs`'s own", "the book licence record-count test's own"),
    (r"both SD-30 contracts", "both invocation contracts"), (r"BOTH SD-30 invocation", "BOTH invocation"),
    (r"`sd31/racetrait4-` rescue branch", "`racetrait4-` rescue branch"),
    (r"PASS -- SD-31 wave-19 \(", "PASS -- wave-19 ("),
    (r"SD-20 fixture-shape decision", "Fixture-shape decision"), (r"per the SD-20 loop's Epic 4 ask", "per the Epic 4 ask"),
    (r"\(SD-32 E6-F1\)", "(E6-F1)"), (r"SD31-E6-F9-003: the rule", "The rule"), (r" \(SD31-E6-F1-002\)", ""),
    (r"The SECOND sub-seam \(SD31-W16-MONSTER-ABILITY-001\)", "The SECOND sub-seam"),
    (r"and \(SD-31 wave 27\) each", "and (wave 27) each"), (r"and \(SD-31 \"", "and (\""),
    (r'"SD-32 Gate 2 \(`gate-2-engines-f1-f9`', '"Gate 2 (`gate-2-engines-f1-f9`'),
    (r"transcribed from the SD-38 inventory creation\.md", "transcribed from the inventory's creation.md"),
    (r"SD-27 E2\.2 pathfinder_unchained cache", "pathfinder_unchained cache"),
    (r"SD-27 E2\.1 advanced_race_guide cache", "advanced_race_guide cache"),
    (r"SD-26 3\.1 core_rulebook cache", "core_rulebook cache"),
    (r"SD-36 D1\)", "D1)"), (r"SD30-E0-F2, 2026-08-14", "2026-08-14"),
    (r"\(tranche-7-retrospective\\n", "(the tranche 7 retrospective\\n"),
    (r"# SD-39 E9\.1 \(`decisions\.md §25`\)", "# `decisions.md §25`"),
    (r'"SD-32 Decision 21 \(operator ruling ', '"Decision 21 (operator ruling '),
    (r"SD-32 card 15-internal", "card 15-internal"), (r"disposed, SD-32 Decision 21,", "disposed, Decision 21,"),
    (r"# SD-32 Gate 1 — canonical", "# Gate 1 — canonical"),
    (r"Mapping to SD-31's `MEASURE-TWICE\.md`", "Mapping to the `MEASURE-TWICE.md`"),
    (r"Added SD-31 \"", "Added \""), (r"re-derivable \(SD-30 loop-instruction\.md, ", "re-derivable (loop instruction, "),
    (r"# SD-35 AT-35-E4-002 -- the engine twin", "# The engine twin"),
    (r'f"# SD-35 AT-35-E2-005 parity roster', 'f"# Parity roster'),
    (r"'exactly the eight SD-15 primary classes are defined'", "'exactly the eight primary triage classes are defined'"),
    (r"regression evidence receipt with SD-13 progression context", "regression evidence receipt with progression context"),
    (r"programs/codex/plans/spec-domains/SD-13-core-class-race-roster-and-level-10-progression-matrix", "evidence/core-class-race-roster-and-level-10-progression-matrix"),
    (r"must keep major=0, minor=44 \(the SD number\) on tranche-44", "must keep major=0, minor=44 (the release number) on this branch"),
    (r"Primary SD-15 class", "Primary triage class"), (r"recognized SD-15 ", "recognized "),
    (r"operator-entered SD-15 triage", "operator-entered triage"), (r"The primary SD-15 class", "The primary triage class"),
    (r"'SD-15 OPERATOR TRIAGE", "'OPERATOR TRIAGE"), (r"Underlying SD-11 evidence problems", "Underlying feedback evidence problems"),
    (r"\[unrecognized SD-15 ", "[unrecognized "),
    (r"SD-34 AT-34-E3-001\\'s race_trait", "the AT-34-E3-001 race_trait"),
    (r"after the Feats \(SD-43 E3\.11\)", "after the Feats"),
    (r"the floor SD-35 ", "the floor "), (r'"SD-16-feedback-loop-and-self-update-hardening"', '"feedback-loop-and-self-update-hardening"'),
]

DASH_FILES = {"scripts/observer/pf1e_dashboard_producer.py", "scripts/book-ingest-workflow.py",
              "scripts/tests/test_pi_redaction.py"}
DASH = [
    # dashboard-internal workchannel and manifest ids (scripts/observer; readers: the dashboard page by
    # id, book-ingest-workflow.py, test_pi_redaction.py; the dashboard JSON is regenerated by the producer)
    (r'"SD-27 \(ARG \+ PU\)"', '"ARG + PU"'), (r'"SD-28 \(Ultimate\)"', '"Ultimate"'),
    (r'"SD-29 \(Bestiary\)"', '"Bestiary"'), (r'"SD-30 \(Adventure\+\)"', '"Adventure+"'),
    (r'"SD-27"', '"arg-pu"'), (r'"SD-28"', '"ultimate"'), (r'"SD-29"', '"bestiary"'), (r'"SD-30"', '"adventure"'),
    (r"sd27_book_pre_build", "arg_pu_book_pre_build"), (r"sd28_book_pre_build", "ultimate_book_pre_build"),
    (r"sd29_book_pre_build", "bestiary_book_pre_build"), (r"sd30_book_pre_build", "adventure_book_pre_build"),
    (r"operator-gated on SD-27 closing cleanly", "operator-gated on the ARG + PU channel closing cleanly"),
    (r"operator-gated on SD-28 closing cleanly", "operator-gated on the Ultimate channel closing cleanly"),
    (r"operator-gated on SD-29 closing cleanly", "operator-gated on the Bestiary channel closing cleanly"),
    (r"\[sd27-workflow\]", "[book-ingest-workflow]"), (r'f"sd27\.\{book_id\}', 'f"book-ingest.{book_id}'),
    (r'"SD-27 workflow driver', '"Book-ingest workflow driver'),
    (r'BUNDLE="\$\{BUNDLE:-SD-27\}"', 'BUNDLE="${BUNDLE:-}"'),
]

PROSE = [
    (r"a sibling SD-32 card-11 T2b lane's", "a sibling lane's"),
    (r"this cycle's own SD-32 card-11 T2b lane", "this race-onboarding lane"),
    (r"SD-32 card-11 T2b(?: lane)?'s", "the race-onboarding lane's"),
    (r"SD-32 card[- ]11 T2b(?: lane)?", "the race-onboarding lane"),
    (r"is SD-31 Epic 1-F2's batch", "is in the 2026-08-15 race batch"),
    (r"48 SD-31 Epic 1-F2 Bestiary 2 batch", "48-row 2026-08-15 Bestiary 2 race batch"),
    (r"SD-31 Epic 1-F2's Bestiary 2 batch", "the 2026-08-15 Bestiary 2 race batch"),
    (r"SD-31 Epic 1-F2's", "the 2026-08-15 race batch's"),
    (r"SD-31 Epic 1-F2", "the 2026-08-15 race batch"),
    (r"SD-31 Epic 6-F4", "the APG race investigation"),
    (r"SD-31 wave-24's Rougarou", "the Rougarou batch"),
    (r"SD-31 wave-24's", "the Rougarou batch's"), (r"SD-31 wave-24", "the Rougarou batch"),
    (r"SD-31 wave-29", "wave 29"), (r"SD-31 wave 26", "wave 26"),
    (r"SD-33 Epic 6's", "the"), (r"SD-33 Epic 6", "the Skinwalker fold"),
    (r"SD-29 `decisions\.md` (\d+)", r"`decisions.md` \1"),
    (r"SD-29 decisions\.md", "decisions.md"), (r"SD-29's race-trait", "the race-trait"),
    (r"\(SD-29 QA finding", "(QA finding"),
    (r"SD-32 `decisions\.md", "`decisions.md"), (r"SD-32 decisions\.md", "decisions.md"),
    (r"\(SD-32 T12 Epic 8 row 18 cycle 15, ", "("), (r"\(SD-32 T12 Epic 8, ", "("),
    (r"SD-32 T9 onboarding's \(card 11\)", "the book-onboarding pass's"),
    (r"SD-32 T9 onboarding card 11 group C", "the book-onboarding pass, group C"),
    (r"SD-32 T9 onboarding", "the book-onboarding pass"), (r"SD-32 T9 residual", "the book-onboarding residual"),
    (r"SD-32 Gate 0 book-onboarding", "the Gate 0 book-onboarding"), (r"SD-32 Gate 0", "the Gate 0 book-onboarding pass"),
    (r"\(SD-32 operator ruling,", "(operator ruling,"), (r"\(SD-32, `decisions", "(`decisions"),
    (r"SD-32 `decisions", "`decisions"), (r"SD-32's frozen", "the frozen"), (r"SD-32 Epic 3's", "the"),
    (r"SD-34 waves", "waves"), (r"SD-34 wave", "wave"), (r"widened again SD-34", "widened again"),
    (r"the SD-34 nine", "the first nine"),
    (r"(the exact )?Wizard SD-24 ", r"\1Wizard "), (r"the exact SD-24 Wizard", "the exact Wizard"),
    (r"exactly the SD-24 Wizard", "exactly the Wizard"),
    (r"SD-25 criterion 7\.N's web second-source pass \(register A16 / Open Blocker #2\)",
     "the web second-source pass (register A16)"),
    (r"the SD-25 criterion 7\.N honest ceiling", "the web second-source honest ceiling"),
    (r"a prior SD-25 estimate", "a prior estimate"),
    (r"until SD-27's cross-book", "until the cross-book"), (r"the 2 SD-27 future-state books", "the 2 future-state books"),
    (r"SD-27 \(decisions\.md §28 defect 1\)", "The race-seam fix (decisions.md §28 defect 1)"),
    (r"now that SD-27 wired one", "now that one is wired"),
    (r"SD-22 Epic [34] already", "the class chassis work already"), (r"the SD-22 hand-modelled roster", "the hand-modelled roster"),
    (r"Bestiary 1's SD-22 (roster|half)", r"Bestiary 1's hand-modelled \1"), (r"the SD-22 bootstrap", "the bootstrap"),
    (r"SD-18's Core-Rulebook-only scope", "the Core-Rulebook-only scope"),
    (r"SD-19's unpopulated", "the unpopulated"), (r"check on SD-21 E7\.30\)", "check on E7.30)"),
    (r"the SD-29 round 8 chassis complement", "the round 8 chassis complement"),
    (r"SD-37 E7\.1: engine fields", "Engine fields"),
    (r" \(SD-43 E2\.4\)", ""),
    (r"tests/sd13_(\w+?)_level(\d+)_progression\.rs", r"the \1 level-\2 progression test"),
]

# Hand rows (D-24): a citation split across a string continuation, by (path, line): (old, new).
HAND = {
    ("apps/desktop/src-tauri/src/race_trait_picker.rs", 1166): ("(4 original, SD-29 \\", "(4 original, \\"),
    ("apps/desktop/src-tauri/src/race_trait_picker.rs", 1169): ("closed by SD-29's \\", "closed by the \\"),
    ("crates/codex-ingest/src/bin/gen_feat_gap_tables.rs", 83): ("— SD-35 `AT-35-E6-003-SWEEP` cycle 3,", "— the ingest-vocabulary sweep (cycle 3),"),
    ("crates/codex-ingest/src/bin/ingest_apg_race_traits.rs", 789): ("414 -> 421 by SD-32 \\", "414 -> 421 by the race-onboarding \\"),
    ("crates/codex-ingest/src/bin/ingest_apg_race_traits.rs", 790): ("card-11 T2b lane, 2026-08-23", "lane, 2026-08-23"),
    ("crates/codex-ingest/src/pcgen_import/formula_interpreter_corpus_wide.rs", 894): ("(SD-35 AT-35-E2-005's \\", "(the AT-35-E2-005 \\"),
    ("crates/codex-ingest/src/pcgen_import/formula_interpreter_corpus_wide.rs", 912): ("booked SD-33's already-computed", "booked the already-computed"),
    ("scripts/architecture-truth-up.sh", 27): ('BUNDLE="${BUNDLE:-SD-27}"', 'BUNDLE="${BUNDLE:-$(basename "${BUNDLE_DIR:-unnamed}")}"'),
    ("scripts/graphify-update.sh", 28): ('BUNDLE="${BUNDLE:-SD-27}"', 'BUNDLE="${BUNDLE:-$(basename "${BUNDLE_DIR:-unnamed}")}"'),
    ("scripts/observer/pf1e_dashboard_producer.py", 3861): ("not `held` (SD-32 \"", "not `held` (\""),
    ("src/rules_core/race_resolver.rs", 2959): ("+ SD-32 card-11 \\", "+ the race-onboarding \\"),
    ("src/rules_core/race_resolver.rs", 2960): ("T2b lane's 18", "lane's 18"),
    ("src/rules_core/race_resolver.rs", 3238): ("(SD-29 \\", "(\\"),
    ("src/rules_core/race_resolver.rs", 3326): ("+ SD-31 \\", "+ the \\"),
    ("src/rules_core/race_resolver.rs", 3327): ("wave-24's Rougarou (", "Rougarou batch ("),
    ("src/rules_core/rules_catalog/monster_chassis.rs", 923): ("`origin/tranche/12` —", "the then-current release branch —"),
    ("tests/corpus_catalogs/duergar_invisibility_sla_reaches_a_player_via_monster_codex.rs", 274): ("and (SD-32 \\", "and (the race-onboarding \\"),
    ("tests/corpus_catalogs/duergar_invisibility_sla_reaches_a_player_via_monster_codex.rs", 275): ("card-11 T2b lane, 2026-08-23)", "lane, 2026-08-23)"),
    ("tests/race_rules/alternate_racial_traits_are_never_inert.rs", 325): ("+ SD-33 \\", "+ the \\"),
    ("tests/race_rules/alternate_racial_traits_are_never_inert.rs", 326): ("Epic 6's 45 folded", "45 folded"),
    ("tests/race_rules/race_size_resolution.rs", 215): ("the original 6, SD-31 \\", "the original 6, the \\"),
    ("tests/race_rules/race_size_resolution.rs", 216): ("Epic 1-F2, plus", "2026-08-15 race batch, plus"),
}
SKIP_PATHS = {"scripts/transcribe_monster_tables.py"}  # a docstring the citation rule would empty


def counted_lines(hits):
    out = defaultdict(set)
    for line in open(hits).read().splitlines()[1:]:
        p, l, c, m = line.split("\t")
        if c in ("string_or_data", "other_identifier"):
            out[p].add(int(l))
    return out


def sub_all(rules, text):
    for pat, rep in rules:
        text = re.sub(pat, rep, text)
    return text


def main():
    hits = counted_lines(sys.argv[1])
    files = set(hits) | {p for p, _ in HAND}
    lits = [re.sub(r"\\(.)", r"\1", pat) for pat, _ in VALUES if "(" not in pat.replace("\\(", "")]
    args = ["git", "grep", "-lF"] + [x for lit in lits for x in ("-e", lit)]
    g = subprocess.run(args + ["--", ".", ":!docs", ":!*.md", ":!archived-tests"],
                       capture_output=True, text=True).stdout.split()
    files.update(g)  # second holders of the same value (fixtures, sibling tests)
    files.update(DASH_FILES)
    rows = []
    for p in sorted(files):
        lines = Path(p).read_text(errors="replace").split("\n")
        for i, t in enumerate(lines, 1):
            if p in SKIP_PATHS:
                break
            counted = i in hits.get(p, ())
            if not counted and t.lstrip().startswith(("#", "//", "*", "/*")):
                continue  # comments are not edited (epic-breakdown E4.3)
            new = sub_all(VALUES, t)
            if p in DASH_FILES:
                new = sub_all(DASH, new)
            if (p, i) in HAND:
                o, n = HAND[(p, i)]
                assert o in new, (p, i, o)
                new = new.replace(o, n)
            if counted:
                new = sub_all(PROSE, new)
                if re.search(r"\. SD-", t):
                    new = re.sub(r"\. the\b", ". The", new)
                if NAME_RE.search(new):
                    print(f"LEFT {p}:{i}", file=sys.stderr)
            if new != t:
                rows.append({"sub_cause": "S", "path": p, "line": i, "old": t, "new": new})
    for r in rows:
        print(json.dumps(r, ensure_ascii=False))


if __name__ == "__main__":
    main()
