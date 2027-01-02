# Release pipeline

> Scope: how a commit on `develop` or `main` becomes a tagged, schema-validated tester release, and how branches get promoted between channels. The public `campaign-codex.org` site is not built or deployed from this repo: it lives in `electricm0nk/codex-web`, which deploys it to Cloudflare Pages.
> Merge pass: **2026-10-07, `tranche/17` merged with `develop` @ `fd68740f60` (PR #396)** (SD-37 E7.9a): the job list and bundled-resources paragraph below carry both branches' changes; the version prefix is `0.17` (tranche/17's bump).
> Last verified: **2027-01-02 against `tranche-52` (STC-52)** for the version stamp (`0.52`), the three version files (`0.52.0`), the bump history and the release-notes pointer example. Earlier: **2026-12-06 against `tranche-47` (STC-47 C1)** for the version stamp (`0.47`), the three version files (`0.47.0`) and the legacy-note retirement version (`0.48`). Earlier: **2026-12-06 against `tranche-45` (STC-45 E7.3)** for the version stamp (`0.45`), the three version files (`0.45.0`), the bump history and the release-notes pointer example (tranche 45). Earlier: **2026-12-03 against `tranche-44` (STC-44 E5.2)** for the release-notes pointer example (tranche 44, `docs/stc/`), the release-notes CI contract (no path pattern), the legacy wire values, the `check-release-manifest.yml` globs and the `buildVersionTriple` guard tests. Earlier: **2026-11-29 against `tranche-43` (SD-43 E7.3)** for the version stamp (`0.43`), the bump history and the release-notes pointer example (tranche 43). Earlier pass: **2026-11-20 against `tranche-22` (`fc465cddd1`, SD-42 E5.3)** for the version stamp (`0.22`), the bump history, the Linux publish job's `container: ubuntu:22.04`, the glibc floor gate (`tools/release/check_glibc_floor.py`) and `linux-build-check.yml`. Earlier: **2026-11-16 against `tranche-21` (`be27ecc83d`, SD-41 E5.3)** for the version stamp (`0.21`: `publish-tester-release.yml` stamp line, the three version files, `buildVersionTriple.test.ts`) and the bump history. Earlier: **2026-11-14 against `tranche-20` (`2fd74a5c15`, SD-40 E5.4)** for the version stamp (`0.20`), the bump history and the PR-time notes check in `check-release-manifest.yml`. Earlier: **2026-11-07 against `tranche-19` (`e5c7415d7f`)** for the publish jobs' sidecar steps and the installer contents. Earlier: **2026-10-15 against `tranche-18` (`9d23977679`, SD-38 closure truth-up)** for the version stamp (`0.18`), the
> `tranche-18` bump history and the bundled resources (Cyberpunk RED corpus added). Earlier: **2026-10-07 against `tranche/17` (`b99c3d4b02`, SD-37 closure truth-up)** for the version stamp (`0.17`),
> the Windows job (NSIS bundle only), the bundled resources and the Starfinder data size. Everything else in this document
> (manifest scripts, branch-promotion gates, the PR-time workflows) was last verified 2026-09-20 against
> `tranche/16` and not re-derived this pass beyond the paths it cites.
> Last verified: **2026-10-07 against branch `tranche-16-ui` (base `develop` @ `157873a67e`)** — the
> stamp, notes-selection, manifest and consistency-gate sections were re-derived against the workflow
> and tools. Step/job names are cited rather than line numbers, which drift on a 1,000+ line
> workflow file.
> Maintenance: updated at SD closure — see [README.md](./README.md) §Maintenance contract

## Overview

Two independent systems live under `.github/workflows/`:

1. **Publish** (`publish-tester-release.yml`): turns a push to `develop` or `main` into a multi-platform GitHub Release with a schema-validated update manifest, and (conditionally) advances the `update-index` branch's channel pointer.
2. **Promotion**: a chain of branch-source guards and an evidence gate control which branch may open a PR into which downstream branch (`develop` → `test` → `main`), independent of the publish workflow.

Systems 1 and 2 share doctrine constants (tranche id, required notes sections) but are enforced by separate code paths kept in sync by hand — see [The release-line and promotion ids](#the-release-line-and-promotion-ids) below.

```mermaid
flowchart LR
    feature["feature/*"] -->|PR| develop
    develop -->|"allow-only-develop-into-test.yml\n(source must be develop)"| test
    test -->|"allow-only-test-into-main.yml\n(source must be test)"| main
    develop -->|push| PublishAlpha["publish-tester-release.yml\nchannel=alpha (prerelease)"]
    main -->|push| PublishStable["publish-tester-release.yml\nchannel=stable"]
    PublishAlpha --> UpdateIndex["update-index branch\nchannels/alpha.json"]
    PublishStable --> UpdateIndex2["update-index branch\nchannels/stable.json"]
```
*The three independent flows a commit on `develop`/`main` can trigger — branch promotion, a tester release, and (main only) a site deploy.*

## The publish pipeline (`publish-tester-release.yml`)

Trigger: `push` to `develop` or `main`. `develop` publishes to the `alpha` channel (prerelease); `main` publishes to `stable`; `beta` is reserved — no workflow trigger publishes it today.

Job graph (job names verified against the file's own `needs:` declarations):

```mermaid
flowchart TD
    stamp --> publish_linux["publish-tester-release (linux)"]
    stamp --> publish_macos["publish-tester-release-macos"]
    stamp --> publish_windows["publish-tester-release-windows"]
    test --> publish_linux
    test --> publish_macos
    test --> publish_windows
    stamp --> finalize
    test --> finalize
    publish_linux --> finalize
    publish_macos --> finalize
    publish_windows --> finalize
```
*`stamp` and `test` declare no `needs:` of their own and run in parallel; every downstream job fans in from both.*

- **`stamp`**: checks out, derives `VERSION="0.52.${GITHUB_RUN_NUMBER}"`, and rewrites `apps/desktop/package.json` and `apps/desktop/src-tauri/tauri.conf.json` in place. The stamped files are uploaded as the `stamped-sources` artifact so every downstream job reads the exact same version. `upload-artifact` strips the two files' common parent (`apps/desktop`), so every consumer must download it with `path: apps/desktop` — see [Stamp delivery](#stamp-delivery).
- **`test`**: `cargo test --locked` at repo root, `cargo test --locked` in `apps/desktop/src-tauri`, `npm run typecheck` and `npm test` in `apps/desktop`. All three platform-publish jobs `needs: [test, stamp]`, so a red test run blocks every artifact build.
- **`publish-tester-release`** (linux): runs on `ubuntu-latest` inside `container: ubuntu:22.04` (with `APPIMAGE_EXTRACT_AND_RUN=1`, so the AppImage tooling runs without FUSE, and a Rust cache key of its own, `ubuntu-22.04-container`), so every Linux binary it ships is linked against glibc 2.35 whatever the host image is; it installs its apt packages, `git` and the build tools among them, as root without `sudo`, before checkout so `actions/checkout` finds `git`. It downloads the stamped sources, first builds the `pcg_import` sidecar (`cargo build --release --locked -p codex-ingest --bin pcg_import`, copied to `apps/desktop/src-tauri/binaries/pcg_import-<target triple>`), then runs `npx tauri build --config src-tauri/tauri.sidecar.json --bundles deb,appimage --ci` (which itself runs `apps/desktop`'s `build` npm script — and therefore `scripts/gen-corpus-bundle.mjs` — before `vite build`; see [desktop-app.md](./desktop-app.md)), takes the host-only libraries out of the AppImage (`Drop host libraries from the AppImage`: `tools/release/drop_host_libraries.py` drops the bundled `libwayland-client.so.0`, which shadowed a newer host copy so the host's EGL driver failed to load and the window stayed blank, repacks with the AppImage's own runtime and the bundler's cached appimagetool, and `--check` fails if any is left; `linux-build-check.yml` runs the same step and keeps its AppImage three days as a run artifact), stages the `.deb`/`.AppImage` into `release-staging/`, runs the **glibc floor gate** (`Gate Linux glibc floor`: `python3 tools/release/check_glibc_floor.py --deb … --appimage …`, which unpacks both, scans every ELF under `usr/bin/` with `objdump -T`, prints `<name> max GLIBC_<v> floor 2.35 OK|ABOVE` per binary, and exits 1 on any `ABOVE` and 2 on a missing input or no ELF; `GLIBC_FLOOR = "2.35"` in that script is the one place the floor is stated — the workflows name the image, never the number), writes a `provenance.json` receipt, resolves the release notes ([How the notes are chosen](#how-the-release-notes-are-chosen)), generates `update-manifest.json` (with the `.deb`'s `linux_deb` block), validates it, runs the [consistency gate](#the-consistency-gate), computes checksums, and uploads everything as the `platform-linux` artifact. Before building it runs `tools/release/assert_version_stamp.py`. It does **not** call `gh release create` itself.
- **`publish-tester-release-macos`** and **`publish-tester-release-windows`** mirror this on `macos-latest` / `windows-latest` (including the stamp download and `assert_version_stamp.py`), each building its own target's `pcg_import` sidecar first and passing `--config src-tauri/tauri.sidecar.json` to `tauri build`, building `.app`/`.dmg` and the NSIS `.exe` (`--bundles nsis`; no `.msi` in CI) respectively, uploading `platform-macos` / `platform-windows` artifacts. Neither is code-signed (macOS DMG ships unsigned; Windows testers click through SmartScreen). The Windows job does not run on every channel; see [Which platforms build on which channel](#which-platforms-build-on-which-channel).
- **`finalize`** has its own job `if`: it runs only when `test`, `stamp`, the linux job and the macOS job all succeeded, the run was not cancelled, and the Windows job either succeeded or was skipped. A failed platform job stops the release; a skipped Windows job does not. It is the single writer of the GitHub release, the unified `update-manifest.json`, and the `update-index` branch push. It downloads whichever platform artifacts succeeded (`continue-on-error: true` per download — a missing platform does not fail the run), rebuilds a unified manifest with whichever optional platform blocks are present (the `.deb` is required), validates it twice, runs the consistency gate with `--fetch-notes` **before** the release exists, creates the GitHub release with `gh release create`, then emits and pushes the channel index. It also downloads `stamped-sources` so the gate can compare the manifest against the stamped build files.

### Which platforms build on which channel

| Branch (channel) | Linux | macOS | Windows |
|---|---|---|---|
| `develop` (alpha), push | yes | yes | no |
| `develop` (alpha), manual run with `include_windows` ticked | yes | yes | yes |
| `test` (beta) | yes | yes | yes |
| `main` (stable) | yes | yes | yes |

The Windows job's `if` is `github.ref_name == 'test' || github.ref_name == 'main' || (github.event_name == 'workflow_dispatch' && inputs.include_windows)`.

**The button.** GitHub > Actions > "Publish tester release" > "Run workflow". Pick branch `develop` and tick `include_windows`. Or run `gh workflow run publish-tester-release.yml --ref develop -f include_windows=true`. A manual run is a normal alpha release: it stamps, tags, publishes and moves `channels/alpha.json` like a push does (the channel-index steps accept `push` and `workflow_dispatch`). A manual run on any other branch than `develop`, `test` or `main` fails in `scripts/release/resolve-channel.sh`, as a push would.

**The trade-off.** An alpha release built without Windows has no `windows_nsis` block. A Windows install on the alpha channel then gets no update from it: the app marks the release ineligible with the reason "this release publishes no Windows installer for a Windows install" (`apps/desktop/src/update/eligibility.ts`) and the Install button stays off. `finalize` logs a `::notice::` for this on `develop` and a `::warning::` on `test` and `main`. A break that only hits the Windows build first shows on `test`, not on `develop`.

### Version stamp

`VERSION="0.52.${GITHUB_RUN_NUMBER}"` is the sole place the build number is minted; every other consumer reads `needs.stamp.outputs.version`. The three files that must carry a matching `<major>.<tranche-base>.<build>` triple are `apps/desktop/package.json`, `apps/desktop/src-tauri/tauri.conf.json`, and `apps/desktop/src-tauri/Cargo.toml` — as of this verification all three are committed at **`0.52.0`** (`node -p "require('./apps/desktop/package.json').version"`, `node -p "require('./apps/desktop/src-tauri/tauri.conf.json').version"`, `grep '^version' apps/desktop/src-tauri/Cargo.toml`). The three files are kept at the tranche's `.0` placeholder and the stamp step overwrites `package.json` / `tauri.conf.json` at publish time with the real build number (it does not touch `Cargo.toml`).

Versioning semantics (`docs/stc/stc-22/decisions.md:52`, `apps/desktop/src/release/buildVersionTriple.test.ts`):
- **major**: stays `0` until the first publish to `main`.
- **tranche-base** (the `52` in `0.52.x`): bumped only when a new `tranche/N` branch is cut for the next bundle — explicitly *not* at a bundle's own closure while still on the same tranche branch. Advances to date, most recent first: `0.9` (tranche/9, SD-29) → … → `0.15` (tranche/15, SD-35) → `0.16` (tranche/16, SD-36) → `0.17` (tranche/17, SD-37) → `0.18` (`tranche-18`, SD-38) → `0.19` (`tranche-19`, SD-39) → `0.20` (`tranche-20`, SD-40) → `0.21` (`tranche-21`, SD-41) → `0.22` (`tranche-22`, SD-42) → `0.43` (`tranche-43`, SD-43) → `0.44` (`tranche-44`, STC-44) → `0.45` (`tranche-45`, STC-45) → `0.46` (`tranche-46`, STC-46) → `0.47` (`tranche-47`, STC-47) → `0.49` (`tranche-49`, STC-49; no stamp was ever `0.48`) → `0.50` (`tranche-50`, STC-50) → `0.51` (`tranche-51`, STC-51) → `0.52` (`tranche-52`, STC-52).
- **build**: the monotonic `GITHUB_RUN_NUMBER`.

#### Stamp delivery

The `stamped-sources` artifact holds `package.json` and `src-tauri/tauri.conf.json`; `actions/upload-artifact` strips their common parent directory, so a download without a `path` unpacks them at the **repo root** and leaves the files `tauri build` reads untouched (the manifest would then say `0.16.140` while the binary says `0.16.0`). Therefore:

- every platform job and `finalize` downloads the artifact with `path: apps/desktop`;
- `tools/release/assert_version_stamp.py --repo-root . --version <stamped>` runs immediately before each build and fails if either file differs (and says so when stamped copies sit at the repo root, the signature of this exact mistake);
- `tools/release/verify_release_consistency.py` re-checks, before the release is created, that the manifest, the staged `.deb`/AppImage names and `dpkg-deb -f Version` all carry the stamped version ([The consistency gate](#the-consistency-gate)).

`Cargo.toml` is still not stamped, so `CARGO_PKG_VERSION` stays at `0.<tranche>.0` in a published build. Anything that shows or records the running version must use Tauri's `app.package_info().version` (which reads `tauri.conf.json`): the installed-state seed (`update/seed.rs`) and `load_backend_health` do; do not reintroduce `env!("CARGO_PKG_VERSION")` for display.

The build label surfaced in the desktop UI is `Codex <version>` — `formatWorkbenchBuildLabel` in `apps/desktop/src/testerWorkbench/status/createWorkbenchStatus.ts` (`BUILD_PREFIX = 'Codex'`).

Guard tests that keep the three files and the fixtures honest:
- `apps/desktop/src/release/buildVersionTriple.test.ts` — asserts `package.json`, `tauri.conf.json`, and `Cargo.toml` versions are identical and match `^\d+\.\d+\.\d+$`, that the triple starts with `0.22.` on `tranche-22`, **and** that the workflow's stamp reuses the repo files' own `major.tranche` while taking its build position from `GITHUB_RUN_NUMBER` (a relationship check, not two independent literals).
- `apps/desktop/src/releaseChecks/buildLabelFixtureFreshness.test.ts` — asserts named fixture files carry the *current* `Codex <version>-test` label literal. Re-derive the exact file/occurrence count at each tranche cut with `git grep -l '0\.16\.0-test' -- apps/desktop/src` — this is the sweep a version bump is easy to miss (per [conventions.md](./conventions.md)'s `AGENTS.md` §Concurrency and Measurement guidance: `grep -o` is not trustworthy for occurrence counts here; use `awk '{n+=gsub(/PATTERN/,"")} END{print n}'`).

### Manifest generation + dual validation

`scripts/release/write_release_manifest.py` builds `update-manifest.json` against `schemas/update/update-manifest.schema.json`. It hard-codes `TRANCHE_ID = "codex-desktop"` (the release line) and `SCHEMA_VERSION = "1.1.0"` (`SCHEMA_VERSION_WITH_DEB = "1.2.0"`, used whenever a `.deb` is staged; `SCHEMA_VERSION_WITH_NSIS = "1.3.0"`, used whenever the Windows NSIS installer is staged, which also sets `eligibility.windows_install`), computes the AppImage's sha256/size from the file on disk (`_appimage_identity`), and accepts complete-triple-or-nothing `--linux-deb-*` / `--windows-msi-*` / `--macos-dmg-*` flag sets (`_optional_platform_block`) so a partial platform block can never be emitted. A staged `.deb` produces the `linux_deb` block and sets `eligibility.deb_install: true`; the workflow passes `--required-install-kind any` because both the AppImage and the `.deb` can self-update. Manifest schema 1.2.0 is purely additive: 1.0.0 and 1.1.0 manifests still validate.

Each publish job's manifest is checked twice, by two different scripts:
1. `scripts/release/validate_manifest.py --manifest update-manifest.json --schema schemas/update/update-manifest.schema.json` — pure `jsonschema.Draft202012Validator` check against the wire schema.
2. `tools/release/check_release_manifest_against_dev_schema.py update-manifest.json` — re-validates against the same schema, then re-runs `tools/release/check_release_manifest.py`'s `_coherence_check` (tranche_id / release-notes binding) against the manifest, with the notes file that `docs/stc/current-release.json` names (`tools/release/check_release_manifest.py` normally validates the *legacy* `tools/release/release-manifest.schema.json` shape, not the dev `schemas/update/` shape — the dev-schema shim exists because those two schemas disagree, see below).

The `finalize` job repeats both validations against the unified manifest.

### The consistency gate

Schema validity says a manifest is well-formed, not that it is true. `tools/release/verify_release_consistency.py --repo-root . --staging release-staging [--fetch-notes]` compares the manifest against the things it describes and reports every disagreement (exit 2):

1. `apps/desktop/package.json` and `src-tauri/tauri.conf.json` carry the manifest version (the stamp reached the build).
2. `linux_appimage.name` contains the version.
3. `linux_deb`: the staged file matches the manifest's sha256 and size, and `dpkg-deb -f` reports `Package: codex` and `Version:` equal to the manifest version. `linux_appimage` and `windows_nsis` (when present): the staged file matches the manifest's sha256 and size, and the installer's name contains the version.
4. `release_notes_hash` is the sha256 of the file at `release_notes_path`, and that file is not a closure placeholder.
5. With `--fetch-notes`: the bytes served at `release_notes_url` hash to `release_notes_hash`. This is exactly the check the desktop app performs before showing notes.

The linux job runs it without `--fetch-notes`; `finalize` runs it with `--fetch-notes` before `gh release create`. Its own tests, and those of the other release tools, run in CI from `release-tooling-tests.yml`.

### Tag forms

Two tag strings coexist by design:

| Form | Shape | Used by |
|---|---|---|
| `MANIFEST_TAG` | `${channel}/v${VERSION}-${SHORT_SHA}` (e.g. `alpha/v0.17.96-a1b2c3d4`) | Satisfies `schemas/update/update-manifest.schema.json`'s `tag` pattern `^(alpha\|beta\|stable)/.+$`; stored as the manifest's `tag` field and as the mirror path under `manifests/<MANIFEST_TAG>/` on `update-index`. |
| `RELEASE_TAG` | `${channel}-v${VERSION}-${SHORT_SHA}` (e.g. `alpha-v0.17.96-a1b2c3d4`) | The actual `gh release create` tag and the URL path segment (GitHub tags cannot contain `/` without becoming a nested ref, so the slash is replaced with a hyphen). |

Both are computed twice, identically: once in the linux publish job, once in `finalize`'s own `resolve` step — `finalize`'s computation is the one the actual `gh release create` uses.

### Channel-index emit + push

After `gh release create` succeeds, `finalize` prepares and pushes a channel-index pointer to the **protected `update-index` branch**:

- `tools/release/emit_channel_index.py` reads a schema-valid `update-manifest.json`, validates it, cross-checks `manifest.channel == args.channel`, and emits `channels/<channel>.json` validated against `schemas/update/channel-index.schema.json`.
- The `Update channel index on update-index branch` step does a hard reset + fetch/checkout (or orphan-create if the branch doesn't exist yet), writes the channel-index JSON and a full manifest mirror under `manifests/<MANIFEST_TAG>/update-manifest.json`, commits as `github-actions[bot]`, and pushes `HEAD:update-index`.

### The fail-loud gate

Both the emit and push steps are gated by `hashFiles('docs/stc/stc-16/tranche-*/manifest.yaml') != ''`. If no file matches that glob, a dedicated step (`Assert channel-index gate preconditions`) fails the whole job loudly instead of letting the channel-index steps silently no-op — the step's own `::error::` message names exactly this failure mode.

## Branch promotion chain

```mermaid
flowchart LR
    fb["feature/*"] --> develop
    develop -->|"alpha"| test
    test -->|"beta"| main
    main -->|"stable"| main2["(published)"]
```
*`feature/* → develop (alpha) → test (beta) → main (stable)`.*

Enforcement is layered:

1. **GitHub-side branch protection** (not visible in-repo except as documented intent in `.github/branch-protection-rulesets/`) blocks direct pushes to the protected branches.
2. **`allow-only-*` workflows** run on `pull_request_target`:
   - `.github/workflows/allow-only-develop-into-test.yml` — PRs into `test` must come from this repo's `develop` branch (not a same-named fork branch). Its `restore-develop-branch` job fires on `delete` of the `develop` ref and re-creates `develop` from `test` — a self-healing guard against `develop` ever being deleted.
   - `.github/workflows/allow-only-test-into-main.yml` — PRs into `main` must come from `test`; symmetric `restore-test-branch` job, which is why `test` is a durable, self-healing release gate and should never be deleted by hand even when it looks stale — deleting it triggers the very restore job that recreates it from `main`.
   - Both delegate the actual check to `bash tools/ci/branch-promotion-guard.sh` via `EXPECTED_SOURCE`/`SOURCE_BRANCH`/`HEAD_REPO`/`BASE_REPO` env vars.
3. **`tools/ci/branch-promotion-guard.sh`** defines `verify_promotion_source()`: rejects when `head_repo != base_repo` (forks) or `source_branch != expected`. It is sourceable (for unit tests) or directly runnable (as the Action step body). Unit tests live at `tools/ci/test_branch_promotion_guard.sh` (moved here from *tests/sd16-e5-f1/test_branch_promotion_guard.sh*, a path that no longer exists, by SD-36 Epic C2's test-side rewrite); the guard script's own header states: "Both the GitHub Actions workflows and the unit tests MUST exercise the same `verify_promotion_source` function. Drift between this file and the workflows fails the test suite."
4. **`.github/workflows/promotion-gates.yml`** — runs on `pull_request_target` into `test` or `main`, and is the evidence-rich self-blocking gate:
   - Determines the lane (`test` → `beta`, `main` → `stable`).
   - Runs `python3 scripts/release/check_promotion_evidence.py --self-test` first — the CI job fails immediately if the checker's own built-in test suite is red, before it ever evaluates a real PR.
   - Fetches the PR body via REST (because `pull_request_target`'s event payload can truncate long bodies), resolves the most recent alpha/beta release via REST, and (stable lane only) downloads `provenance.json` from the most recent beta release's assets.
   - Runs `python3 scripts/release/check_promotion_evidence.py --lane <beta|stable> ...` and captures `gate_report.txt`.
   - Posts/updates a single PR comment (marker `<!-- promotion-gate-evidence -->`) and sets a commit status with context `promotion-gates/promotion-gate` (before 0.44: `sd16-e5-f3a/promotion-gate`; no branch requires it, checked with `gh api` 2026-12-02) — this is what branch protection is expected to require.
   - Fails the job (`exit 1`) when the gate is blocked.
5. **`.github/workflows/check-release-manifest.yml`** — a PR-time gate, scoped by `paths:` filters: `tools/release/**`, `apps/desktop/src/testerWorkbench/update/**`, `apps/desktop/src/operatorTriage/**`, `release-manifest.json`, `**/release-notes.md`, `docs/stc/current-release.json`, `scripts/tranche/validate-tranche-notes.py`, and the two workflow files themselves. It first runs the publish lane's two notes commands (`tools/release/resolve_release_notes.py --repo-root .`, then `scripts/tranche/validate-tranche-notes.py` on the path it prints), so a PR cannot merge notes the publish would refuse. If a `release-manifest.json`-shaped file changed, it runs `tools/release/check_release_manifest.py` against every changed manifest and posts a failure-summary comment on failure. **Two of the six globs are still stale**: `apps/desktop/src/sd16/**` and `apps/desktop/src/sd17/**` resolve to nothing in this checkout (`sd16/`'s subdirectories moved to `apps/desktop/src/feedback/` and `apps/desktop/src/update/` in 2026-08-10's `06d926e90`; `sd17/` never existed here) — the `testerWorkbench/update` and `operatorTriage` globs were fixed since the last pass (they used to read `sd11/update/**`/`sd15/**`), but the `sd16`/`sd17` globs were not; this workflow's own YAML is out of `docs/architecture/`'s write scope, so this is recorded here as a known, narrower gap rather than corrected in place.
6. **`.github/workflows/full-test-lane.yml`** (was `tranche-3-ci.yml`) — run on demand only (`workflow_dispatch`). Its `tranche/3` push and pull_request triggers and the slice-PR base guard were removed when that branch closed (STC-44 `decisions.md` §21 D-19); the workflow and job names stay because required checks are named by them. It runs the same test+typecheck+test lane as the publish workflow's `test` job and validates any touched `release-notes.md` via `check_release_manifest.py`. No workflow file is named for a tranche.

### `scripts/release/promote-alpha-to-beta.sh` / `promote-beta-to-stable.sh`

Local, human-run helpers (not invoked by any workflow) that evaluate the same doctrine gates as `check_promotion_evidence.py` but against real `gh` calls, and print (or write to `--body-out`) a ready-to-paste PR body carrying the `tranche_id:` / `release_notes_path:` / evidence keys the CI gate expects. Both source `scripts/release/_lib-gates.sh` for shared helpers. Neither script ever calls `gh pr create` — `scripts/release/test-promotion-gates.test.sh`'s final assertion greps a full log of every `gh` invocation across the suite for the literal `pr create` and fails if found.

## How the release notes are chosen

The publish workflow no longer names a notes file. `docs/stc/current-release.json` (`{"tranche": 52, "notes_path": "docs/stc/stc-52-pathfinder-fixes-and-system-parts/release-notes.md", "channel_manifest": "docs/stc/stc-16/tranche-2.5/manifest.yaml"}`) is the pointer, and `tools/release/resolve_release_notes.py --repo-root .` is the only reader: it fails if the pointer is missing, if its `tranche` differs from the app's `0.<tranche>.x` version, if the path is not a relative `<folder>/release-notes.md` inside the repo, or if the file is missing, empty or still carries closure-placeholder text ("Populated at closure"). The workflow validates the resolved file with `scripts/tranche/validate-tranche-notes.py` (seven required sections), hashes it into the manifest, and sets `release_notes_url` to the **commit-pinned raw file** — `https://raw.githubusercontent.com/<repo>/<GITHUB_SHA>/<notes_path>` — so the bytes the app fetches are the bytes that were hashed. The URL must not be the GitHub release's HTML page: that can never hash to the markdown's digest, and the app would report notes as unavailable. The pointer and the tranche bump change in the same commit at closure; see `docs/release/template/template.md §6 step 1a`.

## The release-notes CI contract

No schema pins the notes to a folder (STC-44 `decisions.md` §20 R2):

- `schemas/update/update-manifest.schema.json` — has no `release_notes_path`. `scripts/release/write_release_manifest.py` writes none; its header says: "The manifest carries no notes label: the app reads the notes from release_notes_url and checks release_notes_hash." Update files published before 0.49 still carry the label; `apps/desktop/src/update/parseUpdateManifest.ts` drops it before it checks the file against the schema.
- `tools/release/release-manifest.schema.json` — `"pattern": "^[^/].*/release-notes\\.md$"`: any relative `<folder>/release-notes.md`.

The seven required release-notes section headers are asserted in `tools/release/check_release_manifest.py`'s `REQUIRED_NOTES_SECTIONS`:

```python
REQUIRED_NOTES_SECTIONS = [
    "Summary",
    "User-Visible Changes",
    "Defects Fixed",
    "Operational Notes",
    "Verification Evidence",
    "Known Issues",
    "Update Eligibility",
]
```

The same seven headers (as literal `## `-prefixed strings, order-checked) are independently re-declared in `scripts/release/check_promotion_evidence.py`'s `REQUIRED_NOTE_SECTIONS` and `scripts/release/_lib-gates.sh`'s `REQUIRED_NOTE_SECTIONS` bash array — three separate lists kept in sync by convention, not shared import (the Python promotion-gate checker is deliberately stdlib-only).

### The player part

The notes of `docs/stc/current-release.json` also hold one section `## What changed for a player`, between "Summary" and "User-Visible Changes", with one fenced block a program can read:

````markdown
```json player-changes
[
  {"system": "pathfinder-1e", "since": "0.51.209", "text": "Every feat prints its rules text."}
]
```
````

- Exactly three keys per object. `system`: an id of a built-in system, `rule-packs` or `all`. `since`: `0.<package number>` (the first build of that line) or `0.<package number>.<build>`; the package number is the one in the notes' `bundle_id`. `text`: one line in player words, 300 characters at most, with no card, package or decision id, no repo path and no code mark.
- `[]` means that nothing changed for a player. A missing section, a second block or a block in another section fails.
- `scripts/tranche/validate-tranche-notes.py` checks it, so the pull request check (`check-release-manifest.yml`) and the build (`publish-tester-release.yml`) both refuse notes without it. It is not in the three lists above. The checker reads the system ids from `GameSystem::id` in `src/rules_core/game_system.rs` at run time; if it cannot read every id it fails.
- To lift the block out: `awk '/^```json player-changes$/{f=1;next} /^```$/{f=0} f' <release-notes.md>`.

## The release-line and promotion ids

Both ids are named by function. Installed apps are on 0.45 or newer, whose schemas accept any `tranche_id` string, so no old id is kept for them.

1. **`tranche_id` is written as `"codex-desktop"`**: `scripts/release/write_release_manifest.py`'s `TRANCHE_ID`; the channel index copies it from the update file (`tools/release/emit_channel_index.py`).
2. **The promotion-evidence id is `codex-promotion`**: `scripts/release/check_promotion_evidence.py`'s `TRANCHE_ID` and `scripts/release/_lib-gates.sh`'s `TRANCHE_ID` write and check it in the promotion PR body. A change to it touches both files, `scripts/release/test-promotion-gates.test.sh` and the checker's embedded `_t_*` self-tests.

## Installer contents and size

Bundle targets, per `tauri.conf.json`: `deb`, `appimage` (Linux), `msi`, `nsis` (Windows; CI builds only `nsis`), `app`, `dmg` (macOS). The `pcg_import` sidecar is `bundle.externalBin` through `tauri.sidecar.json`, passed with `--config` only at bundling; the print fonts and Typst templates are compiled into the binary and are not bundle resources (see [desktop-app.md](./desktop-app.md)). Bundled resources: `resources/authoring_workbench/guard-stance-package/`, `resources/corpus_fixtures/` (small hand-authored fixtures), `resources/corpus_bundle/` mapped to `data/corpus/` inside the package, and the rules engine's own runtime reads: `data/sheet_rules/`, `data/starfinder-1e/sheet_rules/`, `data/cyberpunk-red/corpus/` (the Cyberpunk RED corpus, `git ls-files data/cyberpunk-red | awk 'END{print NR}'` → 55 tracked files), `data/rules_tables/` (13,291,625 bytes by `du -sb data/rules_tables`; the Starfinder tree is part of the 17,717 tracked files under `data/starfinder-1e`, `git ls-files data/starfinder-1e | awk 'END{print NR}'`), `data/class_feature_grants/`, `data/equipment_types.json`, `data/converted/record_vars.json`, and two files under `tests/fixtures/rules_core/` (the shared sweep fixture and the multiclass mix panel) that the class roster reads. The engine reads these through `support::paths::repo_root()`, which a packaged app redirects with `set_data_root` at startup (see [desktop-app.md](./desktop-app.md)); `apps/desktop/src-tauri/tests/packaged_resources.rs` lays out exactly what `tauri.conf.json` bundles and fails if the engine reads anything else — the sanitized runtime corpus mirror described in [desktop-app.md](./desktop-app.md)'s "The corpus-bundle build step". That bundle alone is **64 MiB** across **14,029** JSON files (`du -sh apps/desktop/src-tauri/resources/corpus_bundle/`; `find … -name '*.json' | wc -l`) — the dominant contributor to installed size alongside the Tauri/WebView2/webkit runtime itself. No installer artifact from a real `tauri build` run was inspected for this pass (that would mean running a build, out of this doc-only pass's scope) — the 64 MiB corpus-bundle figure is the one concretely re-derivable number; total installer size per platform is not independently re-verified here.

## Scripts and tools inventory

| File | What it does | Invoked by |
|---|---|---|
| `scripts/release/_lib-gates.sh` | Shared bash helpers (`validate_release_notes`, `known_issues_has_marker`, `release_url_for_tag`, `is_valid_evidence`, `emit_pr_body`, `report_gate_outcome`, `deliver_body`) for the two promote-*.sh scripts. | Sourced by `promote-alpha-to-beta.sh`, `promote-beta-to-stable.sh`. |
| `scripts/release/check_promotion_evidence.py` | CI-side evidence validator for the beta/stable promotion gates; emits JSON report + `GATE=ready\|blocked`. Has a built-in `--self-test` harness. | `.github/workflows/promotion-gates.yml`. |
| `scripts/release/promote-alpha-to-beta.sh` | Local helper: evaluates the 5 alpha→beta gates against real `gh` state and prints/writes the AV-BR-6 PR body. Never calls `gh pr create`. | Run manually by an operator. |
| `scripts/release/promote-beta-to-stable.sh` | Local helper: evaluates the 6 beta→stable gates (including provenance.json download) and prints/writes the PR body. | Run manually by an operator. |
| `scripts/release/validate_manifest.py` | Validates an `update-manifest.json` against `schemas/update/update-manifest.schema.json` via `jsonschema`. | `publish-tester-release.yml` (linux publish job and `finalize`). |
| `scripts/release/write_release_manifest.py` | Builds and writes a schema-conformant `update-manifest.json`, computing AppImage/deb/MSI/DMG sha256+size from disk (schema 1.2.0 with a `linux_deb` block when a `.deb` is staged; 1.3.0 with a `windows_nsis` block when the NSIS installer is staged). | `publish-tester-release.yml` (linux publish job and `finalize`). |
| `scripts/release/test-promotion-gates.test.sh` | Bash self-test for `promote-alpha-to-beta.sh` / `promote-beta-to-stable.sh` against a stubbed `gh`. | Run manually; not wired into any workflow. |
| `scripts/release/__tests__/test-write-release-manifest.test.sh` | Bash self-test for `write_release_manifest.py` / `validate_manifest.py` round-trip, including a malformed-sha256 negative case. | Run manually. |
| `scripts/tranche/validate-tranche-notes.py` | Validates a tranche manifest YAML + its bound release-notes.md (required sections, order, non-empty, and the player part). | `publish-tester-release.yml`'s `Resolve and validate tranche release notes` step; `check-release-manifest.yml`. |
| `scripts/tranche/tests/test_validate_tranche_notes.py` | `unittest`-based test suite for `validate-tranche-notes.py`. | `release-tooling-tests.yml`. |
| `tools/ci/branch-promotion-guard.sh` | Defines `verify_promotion_source()`; sourceable for tests or directly runnable as the Action step body. | `allow-only-develop-into-test.yml`, `allow-only-test-into-main.yml`; unit-tested by `tools/ci/test_branch_promotion_guard.sh`. |
| `tools/ci/test_branch_promotion_guard.sh` | Unit tests for `verify_promotion_source()` — moved here from the `sd16-e5-f1` test directory by SD-36 Epic C2. | Run manually; the same function it tests is exercised live by the `allow-only-*` workflows. |
| `tools/release/check_release_manifest.py` | Validates release-manifest.json files against the legacy `tools/release/release-manifest.schema.json` shape plus tranche_id/release_notes_path coherence against the working tree. | `check-release-manifest.yml`, `full-test-lane.yml`. |
| `tools/release/check_release_manifest_against_dev_schema.py` | Validates a manifest against the dev `schemas/update/update-manifest.schema.json` shape, then re-runs `check_release_manifest.py`'s `_coherence_check`. | `publish-tester-release.yml` (both the linux job's "Validate release manifest (gate)" step and `finalize`). |
| `tools/release/resolve_release_notes.py` | Resolves the current tranche's notes path from `docs/stc/current-release.json`; fails on a tranche mismatch, missing/empty file or placeholder text. | `publish-tester-release.yml` (linux job, `finalize`); `release-tooling-tests.yml`. |
| `tools/release/check_glibc_floor.py` | The glibc floor gate: the highest `GLIBC_` symbol version each shipped Linux ELF needs (ELF paths, `--deb`, `--appimage`) against `GLIBC_FLOOR`; exit 1 above it, 2 on no input. | `publish-tester-release.yml` (linux job, after staging), `linux-build-check.yml`. |
| `tools/release/test_check_glibc_floor.py` | `pytest` suite for the gate (a 0.21.153-shaped fixture → `ABOVE`, a 2.34 fixture → `OK`, `/bin/true`, a missing path → 2) and the drift check that `publish-tester-release.yml`'s Linux job and `linux-build-check.yml` name the same `image:` and apt list. | `release-tooling-tests.yml`. |
| `tools/release/drop_host_libraries.py` | Drops the host-only libraries (`HOST_LIBRARIES`: `libwayland-client.so.0`) from a built AppImage and repacks it with its own runtime; `--check` exits 1 if one is still bundled, 2 on a bad input or failed tool. | `publish-tester-release.yml` (linux job, after the build), `linux-build-check.yml`. |
| `tools/release/test_drop_host_libraries.py` | `pytest` suite: runtime size from the ELF head, the drop list, `--check` exit codes, the repack through a stand-in appimagetool (own runtime, opened modes), the refusal of a repack that still holds the library, and the step order in both Linux workflows. | `release-tooling-tests.yml`. |
| `tools/release/assert_version_stamp.py` | Fails unless `apps/desktop/package.json` and `tauri.conf.json` carry the stamped version. | Every platform job, immediately before `tauri build`. |
| `tools/release/verify_release_consistency.py` | Cross-checks manifest vs stamped files, staged artifacts, deb metadata, notes hash and (with `--fetch-notes`) the served notes bytes. | `publish-tester-release.yml` (linux job; `finalize` with `--fetch-notes`). |
| `tools/release/test_resolve_release_notes.py`, `test_assert_version_stamp.py`, `test_verify_release_consistency.py`, `test_write_release_manifest.py` | `pytest`/`unittest` suites for the four tools above (the consistency tests build real `.deb`s with `dpkg-deb`). | `release-tooling-tests.yml`. |
| `tools/release/emit_channel_index.py` | Emits and validates a `channels/<channel>.json` pointer from a schema-valid manifest. | `publish-tester-release.yml`'s `finalize` job. |
| `tools/release/release-manifest.schema.json` | The legacy release-manifest schema (`schema_version: "v1"`, `platform_artifacts` array, linux-only). | Consumed by `check_release_manifest.py`. |
| `tools/release/test_check_release_manifest.py` | `unittest` suite for `check_release_manifest.py`. | Run manually. |
| `tools/release/test_check_release_manifest_against_dev_schema.py` | `unittest` suite for the dev-schema shim. | Run manually. |
| `tools/release/test_emit_channel_index.py` | `unittest` suite for `emit_channel_index.py`. | Run manually. |

All Python validators that call `jsonschema.validate`/`Draft202012Validator` need the `jsonschema` pip package (pinned to `4.21.1` in CI). It is already importable in this workspace (`python3 -c "import jsonschema"` exits 0).

## Workflow trigger and permissions summary

| Workflow | Trigger | Top-level `permissions:` | Concurrency group |
|---|---|---|---|
| `publish-tester-release.yml` | `push` to `develop`, `test`, `main`; `workflow_dispatch` (input `include_windows`, boolean, default false) | `contents: write` | none declared |
| `promotion-gates.yml` | `pull_request_target` → `test`, `main` | `{}` (job grants its own: `contents: read`, `pull-requests: write`, `issues: write`, `statuses: write`) | none declared |
| `allow-only-develop-into-test.yml` | `pull_request_target` → `test`, `delete` | `{}` (the `restore-develop-branch` job grants `contents: write`) | none declared |
| `allow-only-test-into-main.yml` | `pull_request_target` → `main`, `delete` | `{}` (the `restore-test-branch` job grants `contents: write`) | none declared |
| `check-release-manifest.yml` | `pull_request` → `develop`, `test`, `main` (path-filtered) | `contents: read`, `pull-requests: read` | none declared |
| `full-test-lane.yml` | `workflow_dispatch` | `contents: read`, `pull-requests: read` | `full-test-lane-${{ github.ref }}`, `cancel-in-progress: true` |
| `linux-build-check.yml` | `workflow_dispatch`, and `pull_request` / `push` path-filtered to the two Linux build workflows and `tools/release/check_glibc_floor.py` | `contents: read` | none declared |
| `release-tooling-tests.yml` | `pull_request` and `push` to `develop` (path-filtered: `tools/release/**`, `scripts/release/**`, `scripts/tranche/**`, `src/rules_core/game_system.rs`, `schemas/update/**`, `docs/stc/current-release.json`, the publish workflow) | `contents: read` | none declared |

`publish-tester-release.yml` remains the only workflow that runs on every commit to `develop`/`main` with no `concurrency:` block — two pushes to `develop` in quick succession can run two full `finalize` jobs concurrently, each pushing to the shared `update-index` branch (mitigated only by each push being a fast-forward-or-fail `git push origin HEAD:update-index`, not by the workflow itself serializing runs). `full-test-lane.yml` is the only workflow with an explicit `concurrency:` group.

## How to extend

**Add a new tranche-specific CI workflow** (worked example: what a hypothetical `tranche-16-ci.yml` would need, following the old `tranche-3-ci.yml` shape, now `full-test-lane.yml` — none exists for any open tranche):
1. Add a `pull_request`/`push` trigger scoped to the one branch (never `develop`); `full-test-lane.yml` holds the jobs to copy.
2. Reuse the same `test`+`typecheck`+`test` lane `publish-tester-release.yml`'s `test` job runs, so the two never silently diverge.
3. Add the `docs/release/**/manifest.yaml`/`release-notes.md` validation step via `check_release_manifest.py`, matching `full-test-lane.yml`'s own step.
4. Give it its own `concurrency:` group (`tranche-N-${{ github.ref }}`, `cancel-in-progress: true`) so it doesn't inherit `publish-tester-release.yml`'s lack of one.

**Bump the tranche-base version at a new tranche cut**: update `apps/desktop/package.json`, `apps/desktop/src-tauri/tauri.conf.json`, and `apps/desktop/src-tauri/Cargo.toml` (and `Cargo.lock`'s `codex-desktop` entry) to the new `0.<N>.0`, the stamp step's `VERSION="0.<N>.${GITHUB_RUN_NUMBER}"` literal, and `docs/stc/current-release.json` (`tranche` and `notes_path`) together, in the same commit (`resolve_release_notes.py` fails the publish if the pointer and the app version disagree); re-run `git grep -l '0\.<old>\.0-test' -- apps/desktop/src` and move every hit, then confirm `buildLabelFixtureFreshness.test.ts` still names a file that actually carries the new literal.

**Add a required release-notes section**: it must be added to all three lists at once — `tools/release/check_release_manifest.py`'s `REQUIRED_NOTES_SECTIONS`, `scripts/release/check_promotion_evidence.py`'s `REQUIRED_NOTE_SECTIONS`, and `scripts/release/_lib-gates.sh`'s bash array — plus every fixture release-notes.md the promotion-gate test suite reads.

## Pitfalls

- **The release-line and promotion ids are two separate values** — see "The release-line and promotion ids" above; changing one does not change the other.
- **A `paths:` filter that names a moved directory silently stops firing** — `check-release-manifest.yml`'s `sd16/**`/`sd17/**` globs are the live example: they resolve to nothing today, so a change under the app's real `feedback/`/`update/` directories that should trigger this gate does not, unless it also happens to touch one of the filter's still-live globs. Whenever a directory this filter names gets renamed, update the filter in the same commit.
- **Line-number citations in this doc rot fast.** `publish-tester-release.yml` is 1,000+ lines and grows every bundle; this pass deliberately cites step/job names instead of line ranges for exactly that reason. Do not reintroduce line-number citations without expecting them to be wrong again within a tranche or two.
- **`GITHUB_RUN_NUMBER` is monotonic repo-wide, not per-branch** — a build number is never reused across channels, but it also never resets, so "build 42" on its own says nothing about which tranche it came from; always read it alongside the `major.tranche` prefix.

## Related docs

- [testing.md](./testing.md) — the full verification command set, including the standalone scripts referenced in the inventory table above.
- [overview.md](./overview.md) — system-level architecture context.
- [conventions.md](./conventions.md) — repo-wide coding and doc conventions.
- [status.md](./status.md) — current SD/tranche state.
- [desktop-app.md](./desktop-app.md) — the corpus-bundle build step this pipeline's `tauri build` step depends on.
