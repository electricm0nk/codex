#!/usr/bin/env python3
"""Tests for scripts/merge_pr.sh: merge first, clean up only when GitHub says MERGED.

    python3 -m unittest -v scripts/tests/test_merge_pr.py

Fake `gh` and `git` programs on PATH record every call to a log and answer from a JSON state file, so no test
here reaches GitHub, the network or the real repository.
"""
import json, os, subprocess, tempfile, unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "merge_pr.sh"

FAKE_GH = r'''#!/usr/bin/env python3
import json, os, subprocess, sys
st_path = os.environ["FAKE_STATE"]; st = json.load(open(st_path))
open(os.environ["FAKE_LOG"], "a").write("gh " + " ".join(sys.argv[1:]) + "\n")
a = sys.argv[1:]
if a[:2] == ["pr", "view"]:
    if st["state"] == "MERGED" and st.get("view_fails_after_merge"):
        sys.exit(1)
    pr = {"state": st["state"], "headRefName": st["head"], "mergeable": st["mergeable"], "headRefOid": st["oid"],
          "isCrossRepository": st.get("cross", False)}
    fields = a[a.index("--json") + 1].split(",")
    doc = json.dumps({k: pr[k] for k in fields})
    sys.exit(subprocess.run(["jq", "-r", a[a.index("--jq") + 1]], input=doc, text=True).returncode)
if a[:2] == ["pr", "checks"]:
    for name, status in st["checks"]:
        print(f"{name}\t{status}\t1m\thttps://example.invalid/{name}")
    sys.exit(0 if all(s == "pass" for _, s in st["checks"]) else 8)
if a[:2] == ["pr", "merge"]:
    if st["merge_ok"]:
        if not st.get("merge_noop"):
            st["state"] = "MERGED"; json.dump(st, open(st_path, "w")); sys.exit(0)
    print("X Pull request is not mergeable: the merge commit cannot be cleanly created.", file=sys.stderr)
    sys.exit(1)
sys.exit(3)
'''

FAKE_GIT = r'''#!/usr/bin/env python3
import json, os, sys
st = json.load(open(os.environ["FAKE_STATE"]))
open(os.environ["FAKE_LOG"], "a").write("git " + " ".join(sys.argv[1:]) + "\n")
a = sys.argv[1:]
if a[:2] == ["rev-parse", "--show-toplevel"]:
    print(st["toplevel"]); sys.exit(0)
if a[:3] == ["worktree", "list", "--porcelain"]:
    print(f"worktree {st['toplevel']}\nHEAD 1111\nbranch refs/heads/develop\n")
    if st.get("worktree"):
        print(f"worktree {st['worktree']}\nHEAD {st.get('wt_oid', st['oid'])}\nbranch refs/heads/{st['head']}\n")
    sys.exit(0)
if a[0] == "-C" and a[2:4] == ["status", "--porcelain"]:
    print(st.get("dirty", ""), end=""); sys.exit(0)
if a[:2] == ["worktree", "remove"]:
    sys.exit(0)
if a[:3] == ["show-ref", "--verify", "--quiet"]:
    sys.exit(0 if st.get("local_branch", True) else 1)
if a[0] == "rev-parse":
    print(st.get("local_oid", st["oid"])); sys.exit(0)
if a[:2] == ["branch", "-D"]:
    sys.exit(0)
if a[0] == "ls-remote":
    rc = st.get("ls_rc", 0 if st.get("remote_branch", True) else 2)
    if rc == 0:
        print(f"{st.get('remote_oid', st['oid'])}\trefs/heads/{st['head']}")
    sys.exit(rc)
if a[0] == "push":
    sys.exit(0)
sys.exit(5)
'''


class MergePr(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        d = Path(self.tmp.name)
        (d / "bin").mkdir()
        for name, body in (("gh", FAKE_GH), ("git", FAKE_GIT)):
            p = d / "bin" / name
            p.write_text(body)
            p.chmod(0o755)
        self.state, self.log = d / "state.json", d / "calls.log"
        self.log.write_text("")
        self.env = {**os.environ, "PATH": f"{d / 'bin'}:{os.environ['PATH']}",
                    "FAKE_STATE": str(self.state), "FAKE_LOG": str(self.log)}

    def tearDown(self):
        self.tmp.cleanup()

    def run_merge(self, **over):
        st = {"state": "OPEN", "head": "tools/x", "mergeable": "MERGEABLE", "oid": "abc123",
              "checks": [["build", "pass"], ["docs", "skipping"]], "merge_ok": True,
              "toplevel": "/repo", "worktree": "/repo/.worktrees/x"}
        st.update(over)
        self.state.write_text(json.dumps(st))
        r = subprocess.run(["bash", str(SCRIPT), "42"], env=self.env, capture_output=True, text=True)
        return r, self.log.read_text().splitlines()

    def deletes(self, calls):
        return [c for c in calls if " worktree remove" in c or " branch -D" in c or "--delete" in c]

    def test_merge_fails_no_delete_of_any_kind(self):
        r, calls = self.run_merge(merge_ok=False)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("gh pr merge 42 --merge", calls)
        self.assertEqual(self.deletes(calls), [], calls)

    def test_pending_or_failed_checks_no_merge(self):
        for status in ("pending", "fail"):
            r, calls = self.run_merge(checks=[["build", "pass"], ["tests", status]])
            self.assertNotEqual(r.returncode, 0, status)
            self.assertFalse([c for c in calls if c.startswith("gh pr merge")], calls)
            self.assertEqual(self.deletes(calls), [])

    def test_not_open_or_not_mergeable_no_merge(self):
        for over in ({"state": "CLOSED"}, {"mergeable": "CONFLICTING"}):
            r, calls = self.run_merge(**over)
            self.assertNotEqual(r.returncode, 0, over)
            self.assertFalse([c for c in calls if c.startswith("gh pr merge")], calls)

    def test_merged_clean_worktree_removes_tree_and_both_branches(self):
        r, calls = self.run_merge()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("git worktree remove /repo/.worktrees/x", calls)
        self.assertIn("git branch -D tools/x", calls)
        self.assertIn("git push --force-with-lease=refs/heads/tools/x:abc123 origin --delete refs/heads/tools/x", calls)
        merge_at = calls.index("gh pr merge 42 --merge")
        self.assertTrue(all(calls.index(c) > merge_at for c in self.deletes(calls)))

    def test_merged_dirty_worktree_is_kept(self):
        r, calls = self.run_merge(dirty=" M file.py\n")
        self.assertNotEqual(r.returncode, 0)
        self.assertFalse([c for c in calls if " worktree remove" in c or " branch -D" in c], calls)
        self.assertIn("MERGED", r.stdout)
        self.assertIn("kept", r.stdout)

    def test_local_branch_ahead_of_pr_head_is_kept(self):
        r, calls = self.run_merge(worktree=None, local_oid="def456")
        self.assertNotEqual(r.returncode, 0)
        self.assertFalse([c for c in calls if " branch -D" in c], calls)

    def test_remote_branch_already_gone_is_success(self):
        r, calls = self.run_merge(remote_branch=False)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertFalse([c for c in calls if "--delete" in c])

    def test_protected_branch_merges_but_skips_cleanup(self):
        for head in ("develop", "test", "main", "tranche-x"):
            r, calls = self.run_merge(head=head)
            self.assertEqual(r.returncode, 0, head + r.stdout + r.stderr)
            self.assertIn("gh pr merge 42 --merge", calls)
            self.assertEqual(self.deletes(calls), [], head)
            self.assertIn("cleanup skipped", r.stdout)

    def test_fork_pr_merges_but_touches_no_branch_or_tree(self):
        r, calls = self.run_merge(head="feature", cross=True, worktree="/repo/.worktrees/feature")
        self.assertIn("gh pr merge 42 --merge", calls)
        self.assertEqual(self.deletes(calls), [], calls)
        self.assertIn("fork", r.stdout)

    def test_remote_branch_moved_after_merge_is_kept(self):
        r, calls = self.run_merge(remote_oid="newer999")
        self.assertEqual(r.returncode, 3, r.stdout)
        self.assertFalse([c for c in calls if "--delete" in c], calls)

    def test_remote_ls_is_exact_ref(self):
        r, calls = self.run_merge()
        ls = [c for c in calls if c.startswith("git ls-remote")]
        self.assertTrue(ls and all(c.endswith(" refs/heads/tools/x") for c in ls), calls)

    def test_worktree_at_other_commit_is_kept(self):
        r, calls = self.run_merge(wt_oid="other777", local_oid="other777")
        self.assertEqual(r.returncode, 3, r.stdout)
        self.assertFalse([c for c in calls if " worktree remove" in c or " branch -D" in c], calls)

    def test_worktree_is_the_running_tree_is_kept(self):
        r, calls = self.run_merge(worktree="/repo")
        self.assertEqual(r.returncode, 3, r.stdout)
        self.assertFalse([c for c in calls if " worktree remove" in c or " branch -D" in c], calls)

    def test_no_checks_or_checks_unreadable_no_merge(self):
        r, calls = self.run_merge(checks=[])
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertFalse([c for c in calls if c.startswith("gh pr merge")], calls)

    def test_state_unreadable_or_still_open_after_merge_no_delete(self):
        for over in ({"view_fails_after_merge": True}, {"merge_noop": True}):
            r, calls = self.run_merge(**over)
            self.assertEqual(r.returncode, 1, over)
            self.assertIn("gh pr merge 42 --merge", calls)
            self.assertEqual(self.deletes(calls), [], over)

    def test_ls_remote_network_failure_is_not_success(self):
        r, calls = self.run_merge(ls_rc=128)
        self.assertEqual(r.returncode, 3, r.stdout)
        self.assertFalse([c for c in calls if "--delete" in c], calls)

    def test_empty_field_does_not_shift_the_next(self):
        r, calls = self.run_merge(head="")
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertIn("head=", r.stdout)
        self.assertIn("mergeable=MERGEABLE", r.stdout)

    def test_bad_argument_changes_nothing(self):
        r, calls = self.run_merge()
        self.log.write_text("")
        r = subprocess.run(["bash", str(SCRIPT), "abc"], env=self.env, capture_output=True, text=True)
        self.assertNotEqual(r.returncode, 0)
        self.assertEqual(self.log.read_text(), "")


if __name__ == "__main__":
    unittest.main()
