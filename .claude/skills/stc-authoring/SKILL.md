---
name: stc-authoring
description: Pointer only. STC bundle authoring and auditing for this repo is governed by the global stc-bundle-authoring chassis skill plus the stc-codex-overlay skill. Use when authoring, filling in, or auditing an STC package under docs/stc/.
---

# STC Authoring (pointer)

This repo-local skill no longer carries its own rules. Load, in order:

1. `stc-bundle-authoring` (the chassis: 13-file set, ordering, receipts, status vocabulary).
2. `stc-codex-overlay` (the Codex binding: branches, dispatcher, licence handling, oracle pin).

Packages live at `docs/stc/stc-NN-<description>/`. The interface contract is
`docs/governance/STC-Skill-Creation.md`.
