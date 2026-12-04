"""Selftest for scripts/package_name_guard.py.

One fixture per language. Each fixture puts the same package name in a comment
(never counted) and in code: an identifier, a string, a function or test name
and a package-path read (counted). The fixtures never spell a package name
literally: `@N@`, `@n@`, `@p@`, `@s@` and `@g@` are replaced at run time, so this file
holds no package name for the guard or the identifier audit to find.
"""

import json
import re
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

import package_name_guard as guard  # noqa: E402

NAME = "S" + "D-7"          # the upper-case form with a dash
IDENT = "s" + "d7_"         # the identifier prefix form
PATH = "docs/" + "release/"  # a package path
STC = "docs/" + "stc/"      # the package root the release pointer lives in (decisions.md section 8)
GLOB = "tran" + "che-*"     # a branch glob a workflow triggers on

FN = guard.FUNCTION
ID = guard.IDENTIFIER
ST = guard.STRING
PR = guard.PATH_READ
FILE = guard.FILE_NAME


def fill(text):
    return (text.replace("@N@", NAME).replace("@n@", IDENT)
            .replace("@p@", PATH).replace("@s@", STC).replace("@g@", GLOB))


def counts(rel, text):
    hits = guard.scan_text(rel, fill(text))
    out = {}
    for h in hits:
        if h.cls in guard.COUNTED_CLASSES:
            out[h.cls] = out.get(h.cls, 0) + 1
    return out


RUST = r'''// @N@ comment line
/// doc comment @n@x
/* block @N@
   still @p@ comment /* nested @N@ */ still comment @N@ */
fn @n@check() {
    let s = "@N@ text";
    let p = "@p@x/y.json";
    let r = r#"raw "quoted" @N@"#;
    let t = '"';
    @n@helper();
    let q = "@p@@N@-a/b.json";
    let ok = "@s@current-release.json";
}
fn f<'a>(v: &'a str) -> &'a str { "@N@" }
'''

TS = r'''// @N@ comment
/* @N@ */
describe("@N@ behaviour", () => {
  it('@n@case works', () => {
    const x = `@N@ tmpl`;
    const y = @n@value + 1;
    const u = "http://x"; // @N@ trailing comment
    const z = "@p@a.json";
  });
});
function @n@make() {}
'''

TSX = r'''// @N@
export function @n@Panel() {
  return <div title="@N@">{/* @N@ */}</div>;
}
'''

MJS = r'''// @N@ comment
import data from "../@p@a.json";
export const LABEL = "@N@";
'''

PY = r'''# @N@ comment
"""Module doc @N@."""
def @n@check():
    """Doc @N@ here."""
    x = "@N@ value"
    y = """multi
    @N@ line"""
    w = (
        """@N@ inside brackets"""
    )
    z = '@p@a.json'
    return @n@helper(x)  # @N@ trailing
'''

SH = r'''#!/usr/bin/env bash
# @N@ comment
echo "${#arr[@]}" "@N@ msg"
@n@run() {
  local x='@N@'
  cat "@p@a.json"
}
function @n@other {
  :
}
cat <<'EOF'
heredoc @N@ body
EOF
@n@run   # @N@ trailing
'''

YML = r'''# @N@ comment
name: "@N@ job"
on:
  push:
    branches: [@g@]
jobs:
  a:
    run: |
      # @N@ shell comment
      cat @p@x.json   # @N@
      echo don't @N@
'''

JSON = '{"a": "@N@", "b": "@p@x", "c": "# @N@ not a comment"}\n'

TOML = r'''# @N@
name = "@n@crate"   # @N@
path = "@p@a.toml"
'''


TXT = '''# @N@ fixture header comment
  # @N@ indented comment
provenance=@N@-x
path=@p@a.json # not a comment mid-line
'''

HTML = '''<!-- @N@ html comment -->
<script>
  // @N@ js comment in html
  const url = "http://x/@N@";
  /* @N@ */
</script>
<p>@N@</p>
'''


TSX_APOSTROPHE = r'''export function A() {
  return <p>It's the sheet</p>;
}

/**
 * @N@ doc comment after JSX text with apostrophes
 */
function B() { return 'x'; }
'''


class PerLanguage(unittest.TestCase):
    def test_an_apostrophe_in_jsx_text_does_not_turn_a_later_doc_comment_into_code(self):
        # A JS '...' or "..." string never crosses a line end, so JSX prose cannot open one.
        self.assertEqual(counts("apps/a.tsx", TSX_APOSTROPHE), {})

    def test_a_freemarker_comment_is_a_comment_and_its_output_text_still_counts(self):
        text = "<#ftl encoding=\"UTF-8\" >\n<#-- @N@ header\n     still @N@ comment -->\nNAME=@N@ ${pc.name}\n"
        self.assertEqual(counts("scripts/x.txt.ftl", text), {ST: 1})

    def test_line_comment_data(self):
        self.assertEqual(counts("tests/fixtures/a_input.txt", TXT), {ST: 1, PR: 1})

    def test_html(self):
        self.assertEqual(counts("scripts/observer/a.html", HTML), {ST: 2})

    def test_rust(self):
        self.assertEqual(counts("src/a.rs", RUST), {FN: 1, ST: 3, ID: 1, PR: 2})

    def test_typescript(self):
        self.assertEqual(counts("apps/a.ts", TS), {FN: 3, ST: 1, ID: 1, PR: 1})

    def test_tsx(self):
        self.assertEqual(counts("apps/a.tsx", TSX), {FN: 1, ST: 1})

    def test_mjs(self):
        self.assertEqual(counts("scripts/a.mjs", MJS), {ST: 1, PR: 1})

    def test_python(self):
        self.assertEqual(counts("scripts/a.py", PY), {FN: 1, ST: 3, ID: 1, PR: 1})

    def test_shell(self):
        self.assertEqual(counts("scripts/a.sh", SH), {FN: 2, ST: 3, ID: 1, PR: 1})

    def test_shell_by_shebang(self):
        self.assertEqual(counts("scripts/run-it", SH), {FN: 2, ST: 3, ID: 1, PR: 1})

    def test_yaml(self):
        self.assertEqual(counts(".github/workflows/a.yml", YML), {ST: 3, PR: 1})

    def test_json(self):
        self.assertEqual(counts("data/a.json", JSON), {ST: 2, PR: 1})

    def test_toml(self):
        self.assertEqual(counts("crates/x/Cargo.toml", TOML), {ST: 1, PR: 1})

    def test_a_lock_file_integrity_hash_is_not_a_package_name(self):
        lock = '{"integrity": "sha512-1prg2gv44sYfpHscP26uLT/ePrh0mlmVwMSoSd3zYKQ92Ab3jPRLzyCnpyOCQLJbK+YdNs4HvMRqMNYdy4pMhA=="}\n'
        self.assertEqual(counts("apps/desktop/package-lock.json", lock), {})
        self.assertEqual(counts("apps/desktop/package-lock.json", '{"name": "foo' + 'S' + 'd3"}\n'), {ST: 1})

    def test_only_the_moved_release_pointer_is_allowed(self):
        self.assertEqual(guard.RELEASE_POINTER, fill("@s@current-release.json"))
        self.assertEqual(counts("src/p.rs", 'let a = "@s@current-release.json";\n'), {})
        self.assertEqual(counts("src/p.rs", 'let a = "@p@current-release.json";\n'), {PR: 1})

    def test_comment_hits_are_kept_but_not_counted(self):
        hits = guard.scan_text("src/a.rs", fill(RUST))
        self.assertEqual(sum(1 for h in hits if h.cls == guard.COMMENT), 6)
        self.assertNotIn(guard.COMMENT, guard.COUNTED_CLASSES)

    def test_comment_only_file_counts_zero(self):
        text = fill("// @N@\n/* @p@x */\n")
        counted = [h for h in guard.scan_text("src/a.rs", text) if h.cls in guard.COUNTED_CLASSES]
        self.assertEqual(counted, [])

    def test_the_guard_does_not_count_itself(self):
        src = (HERE.parent / "package_name_guard.py").read_text()
        counted = [h for h in guard.scan_text("scripts/package_name_guard.py", src)
                   if h.cls in guard.COUNTED_CLASSES]
        self.assertEqual(counted, [])


def git(root, *args):
    subprocess.run(["git", "-C", str(root), *args], check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


class WholeRepo(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        root = Path(self.tmp.name)
        files = {
            "src/@n@mod.rs": "fn plain() {}\n",
            "tests/@N@-folder/a.rs": "// @N@ only a comment\n",
            "tests/@N@-folder/b.rs": "fn b() { let _ = \"@N@\"; }\n",
            "docs/@N@/x.rs": "fn @n@skipped() {}\n",
            "notes/@n@x.md": "@N@ in markdown\n",
            "src/ptr.rs": "const P: &str = \"@s@current-release.json\";\n",
            "scripts/read.py": "open('@p@x/y.json')\n",
        }
        for rel, body in files.items():
            p = root / fill(rel)
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(fill(body))
        git(root, "init", "-q")
        git(root, "add", ".")
        self.root = root

    def tearDown(self):
        self.tmp.cleanup()

    def test_scan_repo_counts_names_and_skips_docs_and_markdown(self):
        report = guard.summarize(guard.scan_repo(self.root))
        self.assertEqual(report["by_class"], {FILE: 2, ST: 1, PR: 1, FN: 0, ID: 0})
        self.assertEqual(report["total"], 4)
        self.assertEqual(report["by_top_folder"], {"scripts": 1, "src": 1, "tests": 2})
        self.assertEqual(report["comment_hits_not_counted"], 1)

    def test_the_archived_tests_folder_is_not_counted(self):
        before = guard.summarize(guard.scan_repo(self.root))
        for rel, body in {
            "archived-tests/tests/@n@old.rs": "fn @n@old() { let _ = \"@N@\"; }\n",
            "archived-tests/INVENTORY.tsv": "@p@x/y.md\t@N@\n",
        }.items():
            p = self.root / fill(rel)
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(fill(body))
        git(self.root, "add", ".")
        after = guard.summarize(guard.scan_repo(self.root))
        self.assertEqual(after["total"], before["total"])
        self.assertEqual(after["by_class"], before["by_class"])

    def test_cli_writes_json_and_exits_zero(self):
        out = Path(self.tmp.name) / "out.json"
        proc = subprocess.run(
            [sys.executable, str(HERE.parent / "package_name_guard.py"),
             "--root", str(self.root), "--json", str(out)],
            capture_output=True, text=True)
        self.assertEqual(proc.returncode, 0, proc.stderr)
        data = json.loads(out.read_text())
        self.assertEqual(data["total"], 4)
        self.assertIn("does_not_cover", data)
        self.assertIn("total counted: 4", proc.stdout)

    # The ratchet: --baseline <file> fails when any counted class rises above the file's by_class.
    def ratchet(self, rel, body):
        baseline = Path(self.tmp.name) / "baseline.json"
        guard_py = str(HERE.parent / "package_name_guard.py")
        subprocess.run([sys.executable, guard_py, "--root", str(self.root), "--json", str(baseline)],
                       check=True, capture_output=True)
        p = self.root / rel
        if body is None:
            p.unlink()
        else:
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(fill(body))
        git(self.root, "add", "-A")
        return subprocess.run([sys.executable, guard_py, "--root", str(self.root), "--baseline", str(baseline)],
                              capture_output=True, text=True)

    def test_ratchet_fails_when_one_package_name_is_added_in_code(self):
        proc = self.ratchet("src/added.rs", "fn plain() { @n@helper(); }\n")
        self.assertNotEqual(proc.returncode, 0, proc.stdout)
        self.assertIn(f"{ID}: 0 -> 1", proc.stdout)

    def test_ratchet_passes_when_the_name_is_added_only_in_a_comment(self):
        proc = self.ratchet("src/added.rs", "// @N@ and @p@x/y.json\nfn plain() {}\n")
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_a_legacy_wire_value_is_listed_with_its_retirement_not_counted(self):
        # decisions.md section 20: the update file keeps one old-form notes label until 0.47.
        legacy = next(v for v in guard.LEGACY_WIRE_VALUES if v.startswith("docs/"))
        retire = guard.LEGACY_WIRE_VALUES[legacy]
        self.assertEqual(retire, "retire in 0.47")
        before = guard.summarize(guard.scan_repo(self.root))
        p = self.root / "scripts" / "label.py"
        p.write_text(f"LABEL = '{legacy}'\nOTHER = '{fill('@p@x/release-notes.md')}'\n")
        git(self.root, "add", ".")
        hits = guard.scan_repo(self.root)
        after = guard.summarize(hits)
        self.assertEqual(after["by_class"][PR], before["by_class"][PR] + 1)  # OTHER only
        self.assertEqual([lv for lv in after["legacy_wire_values"] if lv["value"] == legacy],
                         [{"value": legacy, "retire": retire, "hits": ["scripts/label.py:1"]}])
        proc = subprocess.run([sys.executable, str(HERE.parent / "package_name_guard.py"),
                               "--root", str(self.root)], capture_output=True, text=True)
        self.assertIn(f"{legacy}  retire in 0.47  (1: scripts/label.py:1)", proc.stdout)

    def test_legacy_wire_names_are_listed_not_counted(self):
        # decisions.md section 21 (D-16, D-20): ids and labels installed apps and published evidence carry.
        names = [v for v in guard.LEGACY_WIRE_VALUES if not v.startswith("docs/")]
        self.assertTrue(names)
        before = guard.summarize(guard.scan_repo(self.root))
        p = self.root / "scripts" / "ids.py"
        p.write_text("".join(f"V{k} = '{v}'\n" for k, v in enumerate(names)))
        git(self.root, "add", ".")
        after = guard.summarize(guard.scan_repo(self.root))
        self.assertEqual(after["by_class"], before["by_class"])
        listed = {lv["value"]: lv["hits"] for lv in after["legacy_wire_values"]}
        for k, v in enumerate(names):
            self.assertEqual(listed[v], [f"scripts/ids.py:{k + 1}"], v)

    def test_a_listed_detector_input_file_is_skipped_and_the_same_text_elsewhere_counts(self):
        # decisions.md section 21 (D-18): files whose test inputs are package names by design.
        self.assertTrue(guard.DETECTOR_INPUTS)
        for rel, reason in guard.DETECTOR_INPUTS.items():
            self.assertTrue((HERE.parents[1] / rel).is_file(), rel)
            self.assertTrue(reason.strip(), rel)
        listed = next(iter(guard.DETECTOR_INPUTS))
        before = guard.summarize(guard.scan_repo(self.root))
        for rel in (listed, "scripts/other_detector_test.sh"):
            p = self.root / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(fill("x='@N@'\n"))
        git(self.root, "add", ".")
        after = guard.summarize(guard.scan_repo(self.root))
        self.assertEqual(after["by_class"][ST], before["by_class"][ST] + 1)

    def test_ratchet_passes_when_a_count_falls(self):
        proc = self.ratchet("scripts/read.py", None)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn(f"{PR}: 1 -> 0", proc.stdout)


class FileNames(unittest.TestCase):
    """The repo's own test and source file names carry no package number (archived-tests/ keeps old names)."""

    def test_no_tracked_source_or_test_file_name_carries_a_package_number(self):
        repo = HERE.parents[1]
        files = subprocess.run(["git", "ls-files", "-z"], cwd=repo, capture_output=True, check=True,
                               text=True).stdout.split("\0")
        tagged = [f for f in files
                  if f and not f.startswith("archived-tests/") and re.search(r"\.(rs|py|ts|tsx|mjs)$", f)
                  and re.search(r"(^|[_-])s" r"d[0-9]+", f.rsplit("/", 1)[-1].lower())]
        self.assertEqual(tagged, [], f"{len(tagged)} file names carry a package number")


if __name__ == "__main__":
    unittest.main()
