---
title: Wired Integration Stubs Registry
stc_id: GOV-WIRED-INTEGRATION-STUBS-REGISTRY
canonical: true
owner: Todd Hintzmann
scope: universal
status: active
review_state: accepted
last_reviewed_at: 2026-07-22
canonical_source: ~/workspace/repos/codex/docs/governance/wired-integration-stubs-registry.md (this file)
workspace_citation: ~/workspace/governance/docs/wired-integration-stubs-registry.md
supersedes: (none — first issuance)
upstream_targets:
  - ./no-stub-mvp-doctrine.md (parent doctrine; in-repo)
  - ~/workspace/governance/doctrine/no-stub-mvp-doctrine.md (parent doctrine; workspace citation)
  - ~/workspace/governance/agents/CLAUDE.md
  - ~/workspace/governance/agents/AGENTS.md
related_artifacts:
  - ./no-stub-mvp-doctrine.md (parent doctrine; in-repo)
date: 2026-07-20
---

# Wired Integration Stubs Registry

The doctrine of record for any given stub. Per `no-stub-mvp-doctrine.md` §"Stubs are the exception, not the rule," no stub may ship without an entry here.

## How to use this registry

When a stub is proposed (by an operator directive, a planned cycle, or a defensive audit find), the cycle authoring it must:

1. Add a numbered entry below with all required fields filled.
2. Reference the entry from the bundle's `risks-and-open-questions.md` if the stub has a remediation cycle, or document the permanent-exception rationale inline.
3. If the bundle is closed without remediation, the entry remains here indefinitely as a permanent exception, and the audit grep remains scoped to exclude it via `epic-breakdown.md` §"Audit exclusions."

The operator's verbatim directive is required for every entry — exceptions are operator-granted, not self-asserted.

### The `book_stub` kind

Entries #0001 and #0002 are **code-pattern** stubs — a source-code location that returns a
placeholder/`Would ...` value instead of computing a real one. `book_stub` is a different shape:
a **data-completeness gap**, not a code stub. There is no source file "returning" a fake value;
there is a book of PF1 rules content that genuinely has not been ingested into the corpus yet,
and the registry's job is to record that gap honestly (per `book_id`) rather than let it be
silently missing or, worse, backfilled with fabricated data.

`book_stub` entries adapt the same seven-field shape #0001/#0002 use, with the two file-specific
fields swapped for data-specific equivalents:

| #0001/#0002 field | `book_stub` field | Meaning for `book_stub` |
|---|---|---|
| File / line | **Book / manifest path** | `<book_id>` plus its manifest at `data/stubs/<book_id>.json` |
| Stub pattern | **What's missing** | The book has no `data/corpus/<book_id>/` content at all — zero class/spell/equipment/monster records ingested. The manifest's `content_kind_counts: null` is the honest signal (not `0`, which would falsely claim the counting was done and came up empty) |
| Justification (operator verbatim) | *(same field, same requirement)* | Cites the operator directive that scopes future-state books out of this bundle |
| Audit-grep impact | *(same field)* | For `book_stub`, ordinarily "None" — the manifest JSON and registry prose don't contain the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or bundle-tag pattern, so no exclusion is needed. If a book_id or book_name ever collides with a forbidden token, note the exclusion explicitly here |
| Bundle-of-record | *(same field)* | SD-26, Epic 4, plus the criterion number that registered the book |
| Remediation cycle | *(same field)* | Repeats the manifest's own `planned_resolution_bundle` value, so the two stay in sync |
| Status | *(same field)* | `Registered stub <date>` (not `Accepted`, to distinguish a data gap from a granted code-stub exception — both are operator-granted, but `book_stub` entries have no code to "accept") |

Each `book_stub` entry's manifest (`data/stubs/<book_id>.json`) uses the shape specified in
`docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/content-unit-inventory.md §2.1`:
`{book_id, book_name, planned_resolution_bundle, content_kind_counts: null, registered_at: <ISO-8601>}`.

## Registry entries

### 0001 — Browser-preview fallback in character hub runtime

- **File / line:** `apps/desktop/src/characterHub/characterHubRuntime.ts:17-18`
- **Stub pattern:** Returns `buildPreviewListSurface()` (sample character) when `!hasTauriRuntime()`.
- **Justification (operator verbatim, 2026-07-20):** Browser preview needs a sample character so the Load → sheet flow stays walkable without the desktop backend. The fallback path is the test surface for mappers without a Tauri runtime; the production desktop path uses real `loadListSavedCharacters()`. Permanent exception.
- **Audit-grep impact:** The browser-preview branch's `return buildPreviewListSurface();` is permitted to remain in the diff indefinitely. No defensive cleanup cycle needed.
- **Bundle-of-record:** SD-23 (registry created with the bundle).
- **Remediation cycle:** None — permanent exception.
- **Status:** Accepted 2026-07-20.

### 0002 — `StubAdapter` future-rule-system placeholder

- **File / line:** `apps/desktop/src-tauri/src/stub_adapter.rs` (whole file — doc comment, the `would_render_message` builder, and every trait-method arm that surfaces it via a diagnostic/`error` field/`Err`). Widened 2026-07-21 (criterion 3.4) to also cover the three Tauri command-surface files that now dispatch through `StubAdapter` via `resolve_rule_system_adapter` and assert its exact message in their own tests: `apps/desktop/src-tauri/src/characterHub/appendToCharacter.rs`, `.../recomputeCharacter.rs`, `.../reSaveCharacter.rs` (each file's own `resolve_rule_system_adapter` fn doc comment plus their `*_via_rule_system_routes_unknown_id_to_stub_adapter` tests).
- **Stub pattern:** Every `RuleSystemAdapter` method on `StubAdapter` reports `"Would render for system {system_id}; not yet implemented"` (the wired-integration doctrine's forbidden "Would ..." pattern, matched by the dual-audit grep's `not yet implemented` bucket) instead of computing a real result, for any `rule_system_id` this codebase has not built a real adapter for yet.
- **Justification (operator-pinned, per `docs/release/SD-25-ui-evaluation-defect-closure/epic-breakdown.md` §Criterion 3.3 and `cycles/3_3.md`):** "returns 'Would render for system X; not yet implemented' results. Wired-integration doctrine forbids 'Would …' strings in *shipping code* — this stub gets an entry in `governance/wired-integration-stubs-registry.md` with the operator-granted justification (the future-system rollout is operator-pinned)." Criterion 3.4's Tauri command surface must have a `dyn RuleSystemAdapter` to hand back for a not-yet-built rule system's id rather than refuse to route at all; `StubAdapter` is that seam's honest placeholder until a real adapter for that system lands, at which point that system's real adapter replaces this dispatch entry — it never silently swaps in fabricated data. Criterion 3.4 (2026-07-21) is exactly this foreseen dispatch wiring: `append_to_character`/`recompute_character`/`re_save_character` each resolve an unrecognized `rule_system_id` to `StubAdapter` and their own tests assert its literal message to prove the routing is real, not stubbed out — the same governed stub, now genuinely reached from three new call sites rather than a second stub being created.
- **Audit-grep impact:** any `not yet implemented` / `Would` hit inside `stub_adapter.rs`, or inside the three command files' `resolve_rule_system_adapter` doc comments / `*_routes_unknown_id_to_stub_adapter` test bodies listed above, is permitted to remain in the diff. No defensive cleanup cycle needed for these files; the exclusion is scoped to this named set, not project-wide.
- **Bundle-of-record:** SD-25, Epic 3 "Character Hub as Hub of Hubs," criteria 3.3 (stub definition) and 3.4 (dispatch wiring, widened this entry rather than opening a new one — same stub, no new pattern).
- **Remediation cycle:** None per rule system that never gets a real adapter; superseded per-system the moment that system's real `RuleSystemAdapter` implementation lands (mirrors `Pf1Adapter`'s criterion 3.2 precedent) and criterion 3.4's `resolve_rule_system_adapter` in each command file routes that `rule_system_id` to the real implementation instead.
- **Status:** Accepted 2026-07-21. **Retired for Starfinder 1e 2026-10-04 (SD-37 E4.6)**; the entry stays accepted for every other not-yet-built rule system.
- **SD-37 E4.6 update (2026-10-04) — Starfinder 1e superseded.** Per this entry's remediation clause, the Starfinder 1e adapter landed: `StarfinderAdapter` (`apps/desktop/src-tauri/src/sf_adapter.rs`) implements `RuleSystemAdapter` over the converted Starfinder package (`data/starfinder-1e/sheet_rules`, the E4.1–E4.5 readers). The id is settled as `"starfinder-1e"` — `GameSystem::Starfinder1e.id()`, the desktop landing screen's `RuleSetId` (passed unchanged by `characterHubRuntime.ts`'s `resolveRuleSystemId`) and a Starfinder save envelope's `game_system`. The three command files' private `resolve_rule_system_adapter` copies were replaced by one shared resolver, `apps/desktop/src-tauri/src/rule_system_adapter.rs::resolve_rule_system_adapter` (`"pf1"` → `Pf1Adapter`, `"starfinder-1e"` → `StarfinderAdapter`, any other id → `StubAdapter`); this entry's file list now names that resolver in place of the three removed copies. The bare `"starfinder"` that `stub_adapter.rs`'s own tests and the three `*_routes_unknown_id_to_stub_adapter` tests construct names no system (the resolver matches ids exactly), so those tests still prove the stub seam for an unknown id and were left unchanged. Proof: `rule_system_adapter::tests::starfinder_1e_resolves_to_the_starfinder_adapter_and_its_chassis_is_computed` (RED before E4.6 on the stub's `"Would render for system starfinder-1e; not yet implemented"` diagnostic) and `sf_adapter::tests::*`; receipt `docs/release/SD-37-starfinder-1e/artifacts/epic_4/E4.6_cycle_receipt.md`.
- **SD-38 E0.4 update (2026-10-13) — retired for Cyberpunk RED.** The id `"cyberpunk-red"` (`GameSystem::CyberpunkRed.id()`) now resolves to `CyberpunkAdapter` (`apps/desktop/src-tauri/src/cpr_adapter.rs`) in the shared resolver `rule_system_adapter.rs::resolve_rule_system_adapter`, and `load_saved_character_via_envelope` routes a `game_system = cyberpunk-red` envelope to it (read by `local_store::peek_game_system` before any payload). `CyberpunkAdapter` lists, loads and re-saves characters of the Cyberpunk RED store (`src/rules_core/cpr/store.rs`) and returns the `cpr.stat.*` rows; its Pathfinder-typed methods refuse with a named reason (`cpr_adapter.not_a_pathfinder_chassis`, `cpr_adapter.no_pathfinder_equipment`), never a Would-message. `StubAdapter` no longer answers `"cyberpunk-red"`; this entry stays accepted for the other placeholder rule sets (`solarus-arcanum`, `traveller`, `world-of-darkness`) and any unknown id. Proof: `rule_system_adapter::tests::cyberpunk_red_resolves_to_the_cyberpunk_adapter` (RED before E0.4 on `"Would render for system cyberpunk-red; not yet implemented"`) and `cpr_adapter::tests::*`; receipt `docs/release/SD-38-cyberpunk-red/artifacts/epic_0/E0.4_cycle_receipt.md`.

### 0003 — `book_stub`: `advanced_race_guide` not yet ingested

- **Book / manifest path:** `advanced_race_guide` — `data/stubs/advanced_race_guide.json`
- **What's missing:** No `data/corpus/advanced_race_guide/` content exists. This PF1 sourcebook (Advanced Race Guide) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `advanced_race_guide` is the pilot instance, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `advanced_race_guide.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.1 (kind definition, this pilot entry) — the remaining 20 future-state books land under criteria 4.2-4.22, each opening its own numbered entry following this same shape.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** `"Resolved"` 2026-07-27 (SD-27 Cycle E2.1). Real `data/corpus/advanced_race_guide/` cache built: 92 spell + 200 equipment + 187 feat records (479 total), all Shape B v1 with `license` populated (479/479 `"OGL"`, 0 redactions — heuristic PI screen, operator-reviewable per `docs/governance/ogl-pi-blacklist.md`). `data/stubs/advanced_race_guide.json`'s `content_kind_counts` updated from `null` to the real map. Racial-trait, race-builder, and class-ability-formula content (`arg_abilities_class.lst`, `arg_abilities_race.lst`, `arg_abilities_builder.lst`, `arg_races.lst`, `arg_races_companion.lst`, `arg_templates.lst`) deliberately out of this cache's scope — no book in this repo, including Core Rulebook, has ever represented that content shape in Shape B JSON. See `tests/race_rules/advanced_race_guide_corpus_cache_shape.rs` and `artifacts/epic_2/advanced_race_guide_pre_build-cycle_receipt.md` / `advanced_race_guide_verify-cycle_receipt.md`. Was: Registered stub 2026-07-22.

### 0004 — `book_stub`: `adventurers_guide` not yet ingested

- **Book / manifest path:** `adventurers_guide` — `data/stubs/adventurers_guide.json`
- **What's missing:** No `data/corpus/adventurers_guide/` content exists. This PF1 sourcebook (Adventurer's Guide, Paizo, 2017) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `adventurers_guide` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `adventurers_guide.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.3.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0005 — `book_stub`: `beginner_box` not yet ingested

- **Book / manifest path:** `beginner_box` — `data/stubs/beginner_box.json`
- **What's missing:** No `data/corpus/beginner_box/` content exists. This PF1 sourcebook (Beginner Box, Paizo, 2011) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `beginner_box` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `beginner_box.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.2.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0006 — `book_stub`: `bestiary_2` not yet ingested

- **Book / manifest path:** `bestiary_2` — `data/stubs/bestiary_2.json`
- **What's missing:** No `data/corpus/bestiary_2/` content exists. This PF1 sourcebook (Bestiary 2, Paizo, December 2010) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `bestiary_2` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `bestiary_2.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.5.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0007 — `book_stub`: `bestiary_3` not yet ingested

- **Book / manifest path:** `bestiary_3` — `data/stubs/bestiary_3.json`
- **What's missing:** No `data/corpus/bestiary_3/` content exists. This PF1 sourcebook (Bestiary 3, Paizo, January 2012) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `bestiary_3` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `bestiary_3.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.4.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0008 — `book_stub`: `bestiary_4` not yet ingested

- **Book / manifest path:** `bestiary_4` — `data/stubs/bestiary_4.json`
- **What's missing:** No `data/corpus/bestiary_4/` content exists. This PF1 sourcebook (Bestiary 4, Paizo, October 2013) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `bestiary_4` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `bestiary_4.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.6.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0009 — `book_stub`: `bestiary_5` not yet ingested

- **Book / manifest path:** `bestiary_5` — `data/stubs/bestiary_5.json`
- **What's missing:** No `data/corpus/bestiary_5/` content exists. This PF1 sourcebook (Bestiary 5, Paizo, December 2015) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `bestiary_5` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `bestiary_5.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.7.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0010 — `book_stub`: `bestiary_6` not yet ingested

- **Book / manifest path:** `bestiary_6` — `data/stubs/bestiary_6.json`
- **What's missing:** No `data/corpus/bestiary_6/` content exists. This PF1 sourcebook (Bestiary 6, Paizo, May 2017) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `bestiary_6` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `bestiary_6.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.8.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0011 — `book_stub`: `bonus_bestiary` not yet ingested

- **Book / manifest path:** `bonus_bestiary` — `data/stubs/bonus_bestiary.json`
- **What's missing:** No `data/corpus/bonus_bestiary/` content exists. This PF1 sourcebook (Bonus Bestiary, Paizo, June 2009) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `bonus_bestiary` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `bonus_bestiary.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.9.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0012 — RETIRED 2026-08-18: `core_essentials` is not a book

> **Retired, not deleted.** `data/stubs/core_essentials.json` no longer exists, so this can
> no longer be a live `book_stub` registration — the registry's own divergence gate
> (`tests/source_audits/stub_registry_matches_stub_manifests.rs`) fails on a registered id with no
> artifact. The heading deliberately drops the `book_stub` marker the gate parses, which
> retires the registration while keeping the operator justification below on the record.
>
> **Why the artifact went away:** operator ruling, SD-31 `decisions.md §9` (2026-08-16) —
> *"there is no such book in pathfinder 1e as 'core essentials' … it should be removed from
> scope and ignored"*. PCGen's `core_essentials/` is a packaging bundle whose `.lst` files
> each declare their own real source book. The ruling's condition — *"we can safely ignore
> that if we ingest all the real books"* — binds: nothing was dropped, every record was
> re-attributed to the book its own file header names. The 2009 justification below is
> superseded by that ruling, not contradicted by it: it correctly described a book-shaped
> gap under the belief that Core Essentials was a book.

The original entry, verbatim:


- **Book / manifest path:** `core_essentials` — `data/stubs/core_essentials.json`
- **What's missing:** No `data/corpus/core_essentials/` content exists. This PF1 sourcebook (Core Essentials, Paizo, August 2009) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `core_essentials` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `core_essentials.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.10.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0013 — `book_stub`: `horror_adventures` not yet ingested

- **Book / manifest path:** `horror_adventures` — `data/stubs/horror_adventures.json`
- **What's missing:** No `data/corpus/horror_adventures/` content exists. This PF1 sourcebook (Horror Adventures, Paizo, August 2016) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `horror_adventures` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `horror_adventures.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.11.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0014 — `book_stub`: `monster_codex` not yet ingested

- **Book / manifest path:** `monster_codex` — `data/stubs/monster_codex.json`
- **What's missing:** No `data/corpus/monster_codex/` content exists. This PF1 sourcebook (Pathfinder Player Companion: Monster Codex, Paizo, November 2014) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `monster_codex` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `monster_codex.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.13.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0015 — `book_stub`: `mythic_adventures` not yet ingested

- **Book / manifest path:** `mythic_adventures` — `data/stubs/mythic_adventures.json`
- **What's missing:** No `data/corpus/mythic_adventures/` content exists. This PF1 sourcebook (Pathfinder Roleplaying Game: Mythic Adventures, Paizo, August 2013) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `mythic_adventures` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `mythic_adventures.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.14.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0016 — `book_stub`: `occult_adventures` not yet ingested

- **Book / manifest path:** `occult_adventures` — `data/stubs/occult_adventures.json`
- **What's missing:** No `data/corpus/occult_adventures/` content exists. This PF1 sourcebook (Pathfinder Roleplaying Game: Occult Adventures, Paizo, July 2015) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `occult_adventures` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `occult_adventures.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.15.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0017 — `book_stub`: `pathfinder_unchained` not yet ingested

- **Book / manifest path:** `pathfinder_unchained` — `data/stubs/pathfinder_unchained.json`
- **What's missing:** No `data/corpus/pathfinder_unchained/` content exists. This PF1 sourcebook (Pathfinder Unchained, Paizo, April 2015) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `pathfinder_unchained` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `pathfinder_unchained.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.16.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** `"Resolved"` 2026-07-27 (SD-27 Cycle E2.2). Real `data/corpus/pathfinder_unchained/` cache built: 17 feat + 42 equipment records (59 total), all Shape B v1 with `license` populated (59/59 `"OGL"`, 0 redactions — heuristic PI screen, operator-reviewable per `docs/governance/ogl-pi-blacklist.md`). `data/stubs/pathfinder_unchained.json`'s `content_kind_counts` updated from `null` to the real map. This book adds no new spells (`pu_spells.lst` is 100% commented out — honest absence, not a missed content-kind). Class-ability-formula content (`pu_abilities_class.lst`), skill content (`pu_skills.lst`), and template content (`pu_templates.lst`) deliberately out of this cache's scope — no established Shape B content-kind precedent exists for any of these, for any book. See `tests/corpus_catalogs/pathfinder_unchained_corpus_cache_shape.rs` and `artifacts/epic_2/pathfinder_unchained_pre_build-cycle_receipt.md` / `pathfinder_unchained_verify-cycle_receipt.md`. Was: Registered stub 2026-07-23.

### 0018 — `book_stub`: `ultimate_campaign` not yet ingested

- **Book / manifest path:** `ultimate_campaign` — `data/stubs/ultimate_campaign.json`
- **What's missing:** No `data/corpus/ultimate_campaign/` content exists. This PF1 sourcebook (Ultimate Campaign, Paizo, May 2013) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `ultimate_campaign` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `ultimate_campaign.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.17.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0019 — `book_stub`: `ultimate_combat` not yet ingested

- **Book / manifest path:** `ultimate_combat` — `data/stubs/ultimate_combat.json`
- **What's missing:** No `data/corpus/ultimate_combat/` content exists. This PF1 sourcebook (Pathfinder Roleplaying Game: Ultimate Combat, Paizo, January 2011) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `ultimate_combat` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `ultimate_combat.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.18.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0020 — `book_stub`: `ultimate_equipment` not yet ingested

- **Book / manifest path:** `ultimate_equipment` — `data/stubs/ultimate_equipment.json`
- **What's missing:** No `data/corpus/ultimate_equipment/` content exists. This PF1 sourcebook (Pathfinder Roleplaying Game: Ultimate Equipment, Paizo, August 2012) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `ultimate_equipment` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `ultimate_equipment.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.19.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0021 — `book_stub`: `ultimate_intrigue` not yet ingested

- **Book / manifest path:** `ultimate_intrigue` — `data/stubs/ultimate_intrigue.json`
- **What's missing:** No `data/corpus/ultimate_intrigue/` content exists. This PF1 sourcebook (Pathfinder Roleplaying Game: Ultimate Intrigue, Paizo, April 2016) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `ultimate_intrigue` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `ultimate_intrigue.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.20.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0022 — `book_stub`: `ultimate_magic` not yet ingested

- **Book / manifest path:** `ultimate_magic` — `data/stubs/ultimate_magic.json`
- **What's missing:** No `data/corpus/ultimate_magic/` content exists. This PF1 sourcebook (Pathfinder Roleplaying Game: Ultimate Magic, Paizo, May 2011 — SOURCESHORT `UM`, a 256-page hardcover guide to the art of magic covering new spellcasting-class options, arcane discoveries, ki tricks, alchemist mutagens, oracle mysteries, and channel-energy options) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `ultimate_magic` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `ultimate_magic.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.21.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

### 0023 — `book_stub`: `ultimate_wilderness` not yet ingested

- **Book / manifest path:** `ultimate_wilderness` — `data/stubs/ultimate_wilderness.json`
- **What's missing:** No `data/corpus/ultimate_wilderness/` content exists. This PF1 sourcebook (Pathfinder Roleplaying Game: Ultimate Wilderness, Paizo, Nov 2017 — SOURCESHORT `UW`, covering the shifter base class, druidic sects and rituals, new archetypes, ranger/hunter companion options, and wilderness-survival character options) has not been ingested into the corpus at all — zero class, spell, equipment, or other content-kind records. `content_kind_counts: null` in the manifest (not `0`) because no counting pass has run against this book; `null` means "not yet measured," `0` would falsely claim measurement happened and found nothing.
- **Justification (operator verbatim, 2026-07-21 17:39:26):** Per `docs/release/SD-26-ingest-strategy-and-rule-system-plumbing/README.md §3`, the operator directive establishes that the JSON cache split "honors the operator's 'in-scope books no stubs, future-state books knowingly stub' doctrine" — the 4 in-scope PF1 books (Core Rulebook, Advanced Player's Guide, Advanced Class Guide, Bestiary 1) get real JSON cache builds with no stubs (Epic 3), while the 21 future-state PF1 books, of which `ultimate_wilderness` is one, are registered as known, honest gaps rather than silently missing or fabricated (Epic 4). Same operator directive, same timestamp, establishes the scope-cross posture generally (`README.md §5`, "Why scope-cross").
- **Audit-grep impact:** None. `ultimate_wilderness.json`'s field names and values, and this entry's prose, contain none of the dual-audit's forbidden code tokens (`STUB`/`MOCK`/`placeholder`/`not yet implemented`/`todo`/`fixme`/`hack`) or the bundle-tag pattern. No exclusion needed.
- **Bundle-of-record:** SD-26, Epic 4 "Book Stub Manifest," criterion 4.22.
- **Remediation cycle:** `SD-27` — matches the manifest's own `planned_resolution_bundle` field. Resolved 2026-07-27 (SD-27 Cycle 2.0, operator-pinned): the bundle number is now committed. Per `docs/release/SD-27-future-state-book-content-ingestion/decisions.md §2`.
- **Status:** Registered stub 2026-07-23.

(All 21 future-state `book_stub` entries (#0003-#0023) are now registered — the 21-book list from `content-unit-inventory.md §2.2` is fully covered (`advanced_race_guide` done by 4.1, `adventurers_guide` done by 4.3, `beginner_box` done by 4.2, `bestiary_2` done by 4.5, `bestiary_3` done by 4.4, `bestiary_4` done by 4.6, `bestiary_5` done by 4.7, `bestiary_6` done by 4.8, `bonus_bestiary` done by 4.9, `core_essentials` done by 4.10, `horror_adventures` done by 4.11, `monster_codex` done by 4.13, `mythic_adventures` done by 4.14, `occult_adventures` done by 4.15, `pathfinder_unchained` done by 4.16, `ultimate_campaign` done by 4.17, `ultimate_combat` done by 4.18, `ultimate_equipment` done by 4.19, `ultimate_intrigue` done by 4.20, `ultimate_magic` done by 4.21, `ultimate_wilderness` done by 4.22). Criterion 4.12 is confirmed orphaned per `content-unit-inventory.md`'s "Pre-existing count discrepancy" note (the bundle's original 22-book miscount) and closes as a no-op — no 22nd book exists to register against it. Entries 0024-000n reserved for any other operator-directed exceptions. Any accidental stub found by the per-cycle audit goes into `risks-and-open-questions.md` as a Wired Integration Cleanup candidate, not here — the registry is operator-granted only.)
