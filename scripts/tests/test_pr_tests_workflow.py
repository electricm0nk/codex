"""The PR check (.github/workflows/pr-tests.yml): root and desktop sweeps as two parallel jobs, a docs-only
PR skips them, and one always-run job reports the result of the five jobs it checks (root, desktop,
desktop-slow, script-tests, pack-a).

Runs the shell the workflow ships (the `changes` step with a fake `gh`, the report step with the needs
results in env), so the predicate and the verdict tested here are the ones CI runs.

    python3 -m unittest -v scripts/tests/test_pr_tests_workflow.py
"""
import os, shutil, subprocess, tempfile, unittest
from pathlib import Path

import yaml

REPO = Path(__file__).resolve().parents[2]
WF = yaml.safe_load((REPO / ".github/workflows/pr-tests.yml").read_text())
JOBS = WF["jobs"]
REPORT_NAME = "Test (PR into develop)"
PACK_A_WF = yaml.safe_load((REPO / ".github/workflows/pack-a-tests.yml").read_text())
WORKFLOWS = sorted((REPO / ".github/workflows").glob("*.yml"))
ROOT_SWEEP = "cargo test --locked --workspace --no-fail-fast"
DESKTOP_SWEEP = "cargo test --locked --no-fail-fast"
SCRIPT_TESTS = "python3 -m unittest scripts/tests/test_*.py"
PACK_A_TEST = "packs::character::tests::pack_a_character_made_through_every_step_prints_only_engine_row_numbers"


def runs(job):
    return " \n".join(s.get("run", "") for s in JOBS[job]["steps"])


def step(job, step_id):
    return next(s for s in JOBS[job]["steps"] if s.get("id") == step_id)


def classify(files, count=None):
    """Output lines the `changes` step writes to GITHUB_OUTPUT for a PR changing `files`."""
    with tempfile.TemporaryDirectory() as d:
        gh = Path(d, "gh")
        listing = "".join(f + "\n" for f in files)
        gh.write_text("#!/bin/sh\ncat <<'EOF'\n" + listing + "EOF\n")
        gh.chmod(0o755)
        out = Path(d, "out")
        out.write_text("")
        env = dict(os.environ, PATH=f"{d}:{os.environ['PATH']}", GITHUB_OUTPUT=str(out),
                   GITHUB_REPOSITORY="o/r", PR="1", GH_TOKEN="x")
        subprocess.run(["bash", "-eo", "pipefail", "-c", step("changes", "classify")["run"]], env=env, check=True,
                       capture_output=True)
        return dict(l.split("=", 1) for l in out.read_text().split())


def write_scope(body, fail=False):
    """(exit code, output, gh's arguments) of the write-scope step for a PR with this body. It runs on a repo whose
    HEAD is a merge commit, as the checkout of a pull request is, and whose PR changes one Starfinder data file."""
    with tempfile.TemporaryDirectory() as d:
        repo, gh, args = Path(d, "repo"), Path(d, "gh"), Path(d, "args")
        gh.write_text(f'#!/bin/sh\necho "$@" > {args}\n' + ("exit 1\n" if fail else f"cat {d}/body\n"))
        gh.chmod(0o755)
        Path(d, "body").write_text(body)
        (repo / "scripts").mkdir(parents=True)
        for f in [*(REPO / "scripts").glob("*.py"), REPO / "scripts/owner-map.toml"]:
            shutil.copy(f, repo / "scripts")

        def git(*a):
            subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", *a], cwd=repo, check=True,
                           capture_output=True)
        git("init", "-q", "-b", "develop")
        git("add", "scripts")
        git("commit", "-qm", "base")
        git("checkout", "-qb", "pr")
        (repo / "data/starfinder-1e").mkdir(parents=True)
        (repo / "data/starfinder-1e/x.json").write_text("{}")
        git("add", "data")
        git("commit", "-qm", "change")
        git("checkout", "-q", "develop")
        git("commit", "-q", "--allow-empty", "-m", "develop moves on")
        git("merge", "-q", "--no-ff", "-m", "merge", "pr")
        # depth 2, as the step's checkout has it
        git("clone", "-q", "--depth", "2", repo.as_uri(), str(Path(d, "shallow")))
        env = dict(os.environ, PATH=f"{d}:{os.environ['PATH']}", GITHUB_REPOSITORY="o/r", PR="7", GH_TOKEN="x",
                   PYTHONDONTWRITEBYTECODE="1")
        env.pop("PR_BODY", None)
        done = subprocess.run(["bash", "-eo", "pipefail", "-c", step("changes", "write-scope")["run"]], env=env,
                              cwd=Path(d, "shallow"), capture_output=True, text=True)
        return done.returncode, done.stdout + done.stderr, args.read_text()


def verdict(**results):
    env = dict(os.environ, **{k.upper(): v for k, v in results.items()})
    return subprocess.run(["bash", "-eo", "pipefail", "-c", runs("report")], env=env, capture_output=True).returncode


class Shape(unittest.TestCase):
    def test_root_and_desktop_are_separate_jobs_that_wait_only_for_the_classifier(self):
        self.assertIn(ROOT_SWEEP, runs("root"))
        self.assertNotIn("cargo test --locked --workspace", runs("desktop"))
        desk = [s for s in JOBS["desktop"]["steps"] if s.get("run", "").strip() == DESKTOP_SWEEP]
        self.assertEqual([s.get("working-directory") for s in desk], ["apps/desktop/src-tauri"])
        for j in ("root", "desktop"):
            self.assertEqual(JOBS[j]["needs"], "changes")
            self.assertIn("needs.changes.outputs.code == 'true'", JOBS[j]["if"])

    def test_root_job_runs_its_slow_tier_after_its_sweep(self):
        cmds = [s.get("run", "").strip() for s in JOBS["root"]["steps"]]
        tier = "python3 scripts/slow_tier.py run root"
        self.assertIn(tier, cmds)
        self.assertGreater(cmds.index(tier), cmds.index(ROOT_SWEEP))

    def test_desktop_slow_tier_runs_as_two_side_by_side_parts_outside_the_desktop_job(self):
        self.assertNotIn("slow_tier.py", runs("desktop"))
        job = JOBS["desktop-slow"]
        self.assertEqual(job["strategy"], {"fail-fast": False, "matrix": {"part": [1, 2]}})
        self.assertEqual(job["needs"], "changes")
        self.assertEqual(job["if"], JOBS["desktop"]["if"])
        self.assertIn("python3 -u scripts/slow_tier.py run desktop --part ${{ matrix.part }}/2",
                      [s.get("run", "").strip() for s in job["steps"]])

    def test_desktop_slow_job_copies_the_desktop_setup_and_one_part_saves_the_cache(self):
        job, desk = JOBS["desktop-slow"], JOBS["desktop"]
        self.assertEqual(job["env"], desk["env"])
        self.assertEqual(job["runs-on"], desk["runs-on"])
        setup = desk["steps"][:[s.get("run", "").strip() for s in desk["steps"]].index(DESKTOP_SWEEP)]
        cache = next(s for s in job["steps"] if s.get("uses", "").startswith("Swatinem/rust-cache"))
        self.assertEqual(cache["with"].pop("save-if"), "${{ matrix.part == 1 }}")
        self.assertEqual(job["steps"][:len(setup)], setup)

    def test_root_job_runs_the_packs_full_stage_after_its_sweep(self):
        cmds = [s.get("run", "").strip() for s in JOBS["root"]["steps"]]
        stage = "bash scripts/verify.sh --local --only packs-full"
        self.assertIn(stage, cmds)
        self.assertGreater(cmds.index(stage), cmds.index(ROOT_SWEEP))

    def test_root_job_checks_that_the_starfinder_rule_tree_is_fresh_after_its_sweep(self):
        # --profile test: the profile the sweep built, so the step compiles as little as it can
        check = "cargo run --locked --profile test -p codex-ingest --bin sheet_rule_convert -- --system starfinder-1e --check"
        cmds = [s.get("run", "").strip() for s in JOBS["root"]["steps"]]
        self.assertIn(check, cmds)
        self.assertGreater(cmds.index(check), cmds.index(ROOT_SWEEP))

    def test_script_tests_job_runs_every_script_test_and_the_import_parity_tests(self):
        job = JOBS["script-tests"]
        self.assertEqual(job["needs"], "changes")
        self.assertEqual(job["if"], JOBS["root"]["if"])
        self.assertNotIn("continue-on-error", job)
        cmds = [s.get("run", "").strip() for s in job["steps"]]
        parity = "python3 -m unittest discover -s scripts/oracle_harness/pcg_import_parity -p 'test_*.py'"
        for cmd in (SCRIPT_TESTS, parity):
            [s] = [s for s in job["steps"] if s.get("run", "").strip() == cmd]
            self.assertNotIn("continue-on-error", s)
        self.assertGreater(cmds.index(SCRIPT_TESTS), next(i for i, c in enumerate(cmds) if "fetch-pcgen-oracle.sh" in c))

    def test_script_tests_job_has_the_full_history_the_oracle_and_pinned_packages(self):
        # a test reads files of old commits with `git show`; without the oracle whole classes skip
        steps = JOBS["script-tests"]["steps"]
        checkout = next(s for s in steps if s.get("uses", "").startswith("actions/checkout"))
        self.assertEqual(checkout["with"], {"fetch-depth": 0})
        oracle = next(s for s in JOBS["root"]["steps"] if "fetch-pcgen-oracle.sh" in s.get("run", ""))
        self.assertIn(oracle, steps)
        for package in ("jsonschema", "pyyaml"):
            self.assertRegex(runs("script-tests"), rf"pip install .*\b{package}==\d")

    def test_frontend_steps_stay_in_the_pr_check(self):
        self.assertIn("npm run typecheck", runs("desktop"))
        self.assertIn("npm test", runs("desktop"))

    def test_every_pr_checks_the_test_inventory_before_any_sweep(self):
        self.assertIn("python3 scripts/test_inventory.py check", runs("changes"))
        self.assertNotIn("if", JOBS["changes"])

    def test_every_pr_runs_the_package_name_ratchet_against_the_committed_baseline(self):
        cmd = "python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json"
        self.assertIn(cmd, runs("changes"))
        self.assertTrue((REPO / "scripts/package_name_guard_baseline.json").is_file())

    def test_report_job_always_runs_and_keeps_the_check_name(self):
        r = JOBS["report"]
        self.assertEqual(r["name"], REPORT_NAME)
        self.assertEqual(r["if"], "always()")
        self.assertEqual(sorted(r["needs"]), ["changes", "desktop", "desktop-slow", "pack-a", "root", "script-tests"])
        self.assertEqual([j for j in JOBS.values() if j.get("name") == REPORT_NAME], [r])


class Concurrency(unittest.TestCase):
    def test_the_root_sweep_runs_every_suite_after_a_failure(self):
        self.assertIn(ROOT_SWEEP, [s.get("run", "").strip() for s in JOBS["root"]["steps"]])

    def test_every_pull_request_workflow_cancels_its_superseded_run(self):
        for f in WORKFLOWS:
            wf = yaml.safe_load(f.read_text())
            on = wf.get(True, wf.get("on"))
            if not any(k in on for k in ("pull_request", "pull_request_target")):
                continue
            c = wf.get("concurrency") or {}
            self.assertIs(c.get("cancel-in-progress"), True, f.name)
            # keyed per PR: under pull_request_target github.ref is the base branch, shared by every PR
            self.assertTrue("github.ref" in c["group"] or "pull_request.number" in c["group"], f.name)
            if "pull_request_target" in on:
                self.assertIn("pull_request.number", c["group"], f.name)


class PackA(unittest.TestCase):
    def test_pack_a_job_runs_the_end_to_end_test_with_both_secrets_after_the_classifier(self):
        job = JOBS["pack-a"]
        self.assertEqual(job["needs"], "changes")
        self.assertIn("needs.changes.outputs.code == 'true'", job["if"])
        self.assertEqual(job["uses"], "./.github/workflows/pack-a-tests.yml")
        self.assertEqual(job["secrets"], {"PACK_A_REPO": "${{ secrets.PACK_A_REPO }}", "PACK_A_TOKEN": "${{ secrets.PACK_A_TOKEN }}"})

    def test_pack_a_workflow_runs_the_one_test_by_name_and_needs_its_pass_line(self):
        on = PACK_A_WF[True] if True in PACK_A_WF else PACK_A_WF["on"]
        self.assertEqual(sorted(on["workflow_call"]["secrets"]), ["PACK_A_REPO", "PACK_A_TOKEN"])
        [job] = PACK_A_WF["jobs"].values()
        self.assertEqual(job["env"], {"PACK_A_REPO": "${{ secrets.PACK_A_REPO }}", "PACK_A_TOKEN": "${{ secrets.PACK_A_TOKEN }}"})
        run = " ".join(s.get("run", "") for s in job["steps"])
        self.assertIn(f"cargo test --locked --bin codex-desktop {PACK_A_TEST} -- --ignored --exact", run)
        self.assertIn("test result: ok. 1 passed", run)

    def test_the_named_test_exists_and_is_ignored_by_a_plain_run(self):
        src = (REPO / "apps/desktop/src-tauri/src/packs/character.rs").read_text()
        name = PACK_A_TEST.rsplit("::", 1)[1]
        self.assertRegex(src, r'#\[ignore = "[^"]*PACK_A_REPO[^"]*"\]\s*fn ' + name + r"\(")


class Classify(unittest.TestCase):
    def test_docs_and_markdown_only_skip_the_sweep(self):
        self.assertEqual(classify(["docs/a/b.json", "README.md", "apps/desktop/NOTES.md"])["code"], "false")

    def test_any_other_file_runs_the_sweep(self):
        for f in ("src/lib.rs", ".github/workflows/pr-tests.yml", "docs.rs", "scripts/x.md.py", "mdocs/x"):
            self.assertEqual(classify(["docs/a.md", f])["code"], "true", f)

    def test_an_empty_listing_runs_the_sweep(self):
        self.assertEqual(classify([])["code"], "true")

    def test_the_api_file_cap_runs_the_sweep(self):
        self.assertEqual(classify([f"docs/{i}.md" for i in range(3000)])["code"], "true")


class WriteScope(unittest.TestCase):
    def test_a_body_with_no_line_fails_and_says_what_to_add(self):
        code, out, _ = write_scope("Just text.")
        self.assertNotEqual(code, 0)
        self.assertIn("Write-scope: lead <reason>", out)

    def test_the_right_part_passes_and_a_wrong_part_names_the_file_and_its_owner(self):
        code, out, _ = write_scope("Text.\n\nWrite-scope: starfinder-1e\n")
        self.assertEqual(code, 0, out)
        code, out, _ = write_scope("Write-scope: rule-packs")
        self.assertEqual(code, 1)
        self.assertIn("data/starfinder-1e/x.json belongs to starfinder-1e, outside rule-packs", out)

    def test_lead_with_a_reason_passes(self):
        self.assertEqual(write_scope("Write-scope: lead the package pull request")[0], 0)

    def test_the_body_is_read_from_the_api_at_run_time_and_a_failed_read_fails_the_step(self):
        self.assertEqual(write_scope("Write-scope: starfinder-1e")[2].split(), ["api", "repos/o/r/pulls/7", "--jq", ".body"])
        self.assertNotEqual(write_scope("Write-scope: lead x", fail=True)[0], 0)

    def test_the_body_reaches_the_script_as_data_only(self):
        code, out, _ = write_scope("$(echo pwned >&2)`echo pwned >&2`\"; echo pwned; \"\nWrite-scope: starfinder-1e")
        self.assertEqual(code, 0, out)
        self.assertNotIn("pwned", out)
        self.assertNotIn("pull_request.body", (REPO / ".github/workflows/pr-tests.yml").read_text())
        self.assertNotIn("${{", step("changes", "write-scope")["run"])

    def test_the_checkout_holds_the_base_commit_and_the_step_always_runs(self):
        steps = JOBS["changes"]["steps"]
        checkout = next(s for s in steps if s.get("uses", "").startswith("actions/checkout"))
        self.assertEqual(checkout["with"], {"fetch-depth": 2})
        scope = step("changes", "write-scope")
        self.assertGreater(steps.index(scope), steps.index(checkout))
        self.assertNotIn("if", scope)
        self.assertNotIn("continue-on-error", scope)


class Report(unittest.TestCase):
    def test_code_pr_passes_only_when_every_job_passes(self):
        ok = dict(changes="success", code="true", root="success", desktop="success", desktop_slow="success",
                  script_tests="success", pack_a="success")
        self.assertEqual(verdict(**ok), 0)
        for job in ("root", "desktop", "desktop_slow", "script_tests", "pack_a"):
            for bad in ("failure", "cancelled", "skipped"):
                self.assertNotEqual(verdict(**dict(ok, **{job: bad})), 0, (job, bad))

    def test_docs_only_pr_passes_with_every_job_skipped(self):
        skipped = dict(changes="success", code="false", root="skipped", desktop="skipped", desktop_slow="skipped",
                       script_tests="skipped", pack_a="skipped")
        self.assertEqual(verdict(**skipped), 0)
        for job in ("desktop_slow", "script_tests"):
            self.assertNotEqual(verdict(**dict(skipped, **{job: "success"})), 0, job)

    def test_the_report_reads_the_result_of_every_job_it_needs(self):
        [s] = JOBS["report"]["steps"]
        self.assertEqual({v for k, v in s["env"].items() if k != "CODE"},
                         {"${{ needs.%s.result }}" % j for j in JOBS["report"]["needs"]})

    def test_a_failed_classifier_fails_the_check(self):
        for c in ("failure", "cancelled"):
            self.assertNotEqual(verdict(changes=c, code="", root="skipped", desktop="skipped", desktop_slow="skipped",
                                        script_tests="skipped", pack_a="skipped"), 0)


if __name__ == "__main__":
    unittest.main()
