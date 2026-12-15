#!/usr/bin/env python3
"""The test picker: which tests read the files a batch changed, as commands to copy (AGENTS.md rule 10).

  affected_tests.py [--base <ref>] [--json] [files...]    pick the tests; it prints commands, it never runs them
                                                          (files are relative to the repo root, not the current dir)
  affected_tests.py backtest [--commits N] [--ref <ref>]  how often the picker finds the tests real commits changed

With no files it reads `git diff --name-only <base>...HEAD` (default base origin/develop) plus uncommitted and
untracked files. Exit 0: a list (empty for a docs-only change); 3: FULL, a changed file most tests read (the BROAD
table below), so the batch runs the full set once; 2: bad input.

Rules, the smallest set that is honest:
  1 a changed test file runs its own target (a Rust integration module runs as `--test <target> -- <module>::`)
  2 a Rust source file runs the unit tests of its module path, and every test file of its package (or of a package
    that depends on it) that names the module: by its path (`a::b`), its last two segments, or, inside its own
    package, its leaf as a qualifier (`b::`) when no other module of the package has that leaf, and, for a module
    three or more segments deep, its parent's path (`a::b` for `a::b::c`: a test of the parent's facade reaches
    the child through it); a package's src/lib.rs or src/main.rs, which names every module, is picked only when
    it changes itself. A changed src/lib.rs (a library crate root, which may hold the whole crate) runs every Rust
    test of its package and every test of a dependent package that names the crate (`codex_pack::`); a changed
    src/main.rs or src/bin/ root runs its whole target
  3 a data file runs the tests and `verify.sh` stages that name its path, its path inside its package, its file name
    or a directory above it
  4 a Python or shell script runs its `test_<name>` file and the tests and stages that name it
  5 a frontend module runs its sibling `*.test.*` and the frontend tests that import it by relative path
  6 docs (`*.md` outside `data/`, and the retro event logs under `docs/retro/events/`) run nothing, unless rule 3's
    search finds a test naming them; any other file under `docs/` (a .json, .tsv or .jsonl code may read) is rule 3
  7 anything else, and any rule 2-5 file no test names, FAILS CLOSED: listed under "no rule" and widened to the
    default tests of its package or workspace. The list is never empty for a file the picker cannot place.
The slow tier (scripts/slow-tier.tsv) and the `verify.sh` sweep stages are never run per batch; the picked ones are
listed apart, left to the PR check.

How wide the proof is (AGENTS.md rule 7). The picker is a search by name. It does not see:
  - a test that reaches the changed code through another function or module (a test of `print` that calls a
    helper of `layout`); this is the largest class of misses in the back-test,
  - a `use a::{b, c}` group import or a `pub use` re-export, where the module's path is never written out,
  - a data file whose path a test builds from parts (`root.join("data").join(name)`) or reads through a loader,
  - a frontend module imported only through another module (it follows one import, not the chain),
  - a `#[path = ...]` include, a macro that names a module, or a doc test.
The slow tests it lists are only those of the tests it picked, so a slow test it misses is not listed either.
Measured recall (`python3 scripts/affected_tests.py backtest --commits 300`, origin/develop at e1d10f1f51, on the
tree that added this script): of the 1,675 test files that 300 commits changed alongside their source, the picker
named 1,451 (86.6 %); with the 14.7 % of commits that were FULL counted as run, 95.8 %. Mean 96.8 test files picked
per commit; 24.0 % of commits had a file under "no rule". Without the parent-module token of rule 2 it was 970
(57.9 %). The figure is a proxy over co-changed tests, which rule 1 runs anyway; a test that reads the changed code
through another module and was not changed with it is not measured. The back-test runs on the current tree, not the parent's (see `backtest`), so a test written later that
names the module counts as found.
"""
import argparse, bisect, json, os, re, subprocess, sys, tomllib
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_inventory import ARCHIVE, FRONTEND, PYTHON, SHELL, TESTS_DIR  # noqa: E402

REPO = Path(__file__).resolve().parents[1]
DESKTOP = "apps/desktop/src-tauri"
FRONTEND_APP = "apps/desktop"
HONESTY = ("note: a search by name; a test that reads the changed code only through another function or module "
           "is not picked, and its slow tests are not listed; the PR check is the gate (back-test: "
           "python3 scripts/affected_tests.py backtest --commits 300)")

# Files most tests read. A change to one is FULL: the batch runs the full set once (AGENTS.md rule 10).
BROAD = {
    "Cargo.toml": "root workspace manifest and the `codex` package: every root crate and test target builds under it",
    "Cargo.lock": "root lock file: every root crate builds against it",
    "crates/codex-ingest/Cargo.toml": "manifest of a member crate the desktop app also builds",
    "crates/codex-pack/Cargo.toml": "manifest of a member crate the desktop app also builds",
    "crates/formula-sheet/Cargo.toml": "manifest of a member crate the desktop app also builds",
    "apps/desktop/src-tauri/Cargo.toml": "desktop workspace manifest: every desktop test target builds under it",
    "apps/desktop/src-tauri/Cargo.lock": "desktop lock file: every desktop crate builds against it",
    ".cargo/config.toml": "build and test profile both cargo workspaces read",
    "apps/desktop/src-tauri/build.rs": "build script of the desktop crate: runs before every desktop test build",
    "apps/desktop/src-tauri/build_git_head.rs": "module the desktop build script includes",
    "crates/codex-pack/build.rs": "build script of a crate the desktop app builds",
    "scripts/verify.sh": "runs every verify stage",
    "apps/desktop/package.json": "frontend dependencies and its `npm test` script",
    "apps/desktop/package-lock.json": "frontend lock file: every frontend test runs against it",
    "apps/desktop/scripts/run-tests.mjs": "the frontend test runner itself",
    "tests/common/mod.rs": "shared helpers most root test programs include by `mod common`",
    "tests/support/paths.rs": "shared path helpers of the root integration tests",
    "crates/codex-ingest/tests/common/mod.rs": "shared helpers of the codex-ingest integration tests",
    "crates/codex-ingest/tests/common/operator_samples.rs": "shared helpers of the codex-ingest integration tests",
    "src/support/paths.rs": "data-root path resolution every loader uses",
    "src/rules_core/corpus_loader.rs": "the book corpus loader",
    "src/rules_core/rules_data_package.rs": "the rules-table data package loader",
    "src/rules_core/rules_catalog/mod.rs": "the package-backed catalog every rules-table reader goes through",
    "src/rules_core/sheet_rule_package.rs": "the process-wide sheet-rule package handle",
}
# A manifest, lock file or build script not yet in the table is FULL too.
BROAD_NAMES = {"Cargo.toml", "Cargo.lock", "build.rs"}
# verify.sh stages that sweep a whole workspace or run the slow tier: never per batch (rule 10), left to the PR check.
SWEEP_STAGES = {"root-lib", "root-full", "ingest-full", "packs-full", "desktop", "slow", "clippy"}
FULL_SET = ["cargo test --workspace", f"cargo test --manifest-path {DESKTOP}/Cargo.toml",
            f"(cd {FRONTEND_APP} && npm test)", "python3 -m unittest scripts/tests/test_*.py"]
CODE_EXT = (".rs", ".py", ".sh", ".ts", ".tsx", ".mjs", ".js")
GROUPS = ("rust_unit", "rust_integration", "python", "shell", "frontend", "verify_stages", "widened")
RUST_TEST = re.compile(r"#\[(tokio::)?test\]")
IMPORT = re.compile(r"""(?:from|import)\s*\(?\s*['"](\.{1,2}/[^'"]+)['"]""")


def git(repo, *args, check=True):
    done = subprocess.run(["git", *args], cwd=repo, capture_output=True, text=True)
    if check and done.returncode:
        raise ValueError(done.stderr.strip() or f"git {' '.join(args)} failed")
    return done.stdout


def strip_ext(path):
    return re.sub(r"\.(ts|tsx|js|mjs)$", "", path)


class Index:
    """The tree the picker searches: its files, its test units with their text, cargo packages, verify stages and
    the slow-tier list. Built once from the working tree (tracked plus untracked files)."""

    def __init__(self, repo=REPO):
        self.repo = Path(repo)
        listed = git(repo, "ls-files", "-z") + git(repo, "ls-files", "-z", "--others", "--exclude-standard")
        self.files = {p for p in listed.split("\0") if p and not p.startswith(ARCHIVE)}
        rust_tests = set(git(repo, "grep", "-l", "--untracked", "-E", RUST_TEST.pattern, "--", "*.rs",
                             check=False).split("\n"))
        self.tests, texts = {}, {}
        for p in sorted(self.files):
            name = p.rsplit("/", 1)[-1]
            if p.endswith(".rs"):
                k = p in rust_tests and ("rust-tests-dir" if TESTS_DIR.search(p) else "rust-src")
            else:
                k = (FRONTEND.search(p) and "frontend") or (PYTHON.search(name) and "python") or \
                    (SHELL.search(name) and "shell")
            if not k:
                continue
            try:
                text = (self.repo / p).read_text(errors="replace")
            except OSError:
                continue
            if k == "python" and "def test" not in text:
                continue  # a script named test_*.py (test_inventory.py), not a test
            self.tests[p], texts[p] = k, text
        self.order = sorted(texts)
        self.starts, chunks, pos = [], [], 0
        for p in self.order:
            self.starts.append(pos)
            chunks.append(texts[p])
            pos += len(texts[p]) + 1
        self.blob, self.text, self.cache = "\0".join(chunks), texts, {}
        self.packages = self._packages()
        self.stages = self._stages()
        slow = self.repo / "scripts/slow-tier.tsv"
        lines = slow.read_text().splitlines() if slow.exists() else []
        self.slow = [dict(zip(lines[0].split("\t"), l.split("\t"))) for l in lines[1:] if l.strip()]
        self.leaves = Counter((self.package_of(p), mod_parts(p)[-1]) for p in self.files
                              if p.endswith(".rs") and "/src/" in "/" + p and mod_parts(p))
        self._imports = None

    def _packages(self):
        pkgs = {}
        for p in self.files:
            if p.rsplit("/", 1)[-1] != "Cargo.toml" or not (self.repo / p).exists():
                continue
            try:
                toml = tomllib.loads((self.repo / p).read_text())
            except (tomllib.TOMLDecodeError, UnicodeDecodeError):
                continue
            if "package" not in toml:
                continue
            d = p[:-len("Cargo.toml")].rstrip("/")
            pre = d + "/" if d else ""
            name = toml["package"]["name"]
            bins = {b["path"]: b["name"] for b in toml.get("bin", []) if "path" in b}
            tests = {t["path"]: t["name"] for t in toml.get("test", []) if "path" in t}
            deps = set()
            for table in ("dependencies", "dev-dependencies", "build-dependencies"):
                for v in toml.get(table, {}).values():
                    if isinstance(v, dict) and "path" in v:
                        n = os.path.normpath(os.path.join(d or ".", v["path"]))
                        deps.add("" if n == "." else n)
            pkgs[d] = {"dir": d, "name": name, "ident": name.replace("-", "_"), "bins": bins, "tests": tests,
                       "lib": f"{pre}src/lib.rs" in self.files, "main": bins.get("src/main.rs", name),
                       "workspace": "desktop" if (d + "/").startswith(DESKTOP + "/") else "root", "deps": deps}
        return pkgs

    def _stages(self):
        sh = self.repo / "scripts/verify.sh"
        if not sh.exists():
            return {}
        text = sh.read_text()
        bodies = dict(re.findall(r"(?ms)^(run_\w+)\(\)\s*\{\n(.*?)^\}", text))
        return {stage: bodies.get(fn, "") for stage, fn in re.findall(r"(?m)^\s+([a-z0-9-]+)\)\s+(run_\w+)\s*;;", text)}

    def package_of(self, path):
        d = path
        while d:
            d = d.rsplit("/", 1)[0] if "/" in d else ""
            if d in self.packages:
                return d
        return None

    def dependents(self, d):
        """Packages that depend on package `d`, directly or through another, and `d` itself."""
        out, todo = {d}, [d]
        while todo:
            cur = todo.pop()
            for k, p in self.packages.items():
                if cur in p["deps"] and k not in out:
                    out.add(k)
                    todo.append(k)
        return out

    def hits(self, lit, pat=None):
        """Test files whose text holds `lit` and, when given, matches the regex `pat` (a bounded form of `lit`): one
        fast pass over every test's text for the literal, the regex only on the files that hold it."""
        key = (lit, pat)
        if key not in self.cache:
            found, pos = set(), 0
            while (at := self.blob.find(lit, pos)) >= 0:
                i = bisect.bisect_right(self.starts, at) - 1
                if pat is None or re.search(pat, self.text[self.order[i]]):
                    found.add(self.order[i])
                pos = self.starts[i + 1] if i + 1 < len(self.starts) else len(self.blob)
            self.cache[key] = found
        return self.cache[key]

    def importers(self, path):
        """Frontend tests that import `path` by a relative specifier (one hop)."""
        if self._imports is None:
            self._imports = {}
            for t, k in self.tests.items():
                if k == "frontend":
                    for spec in IMPORT.findall(self.text[t]):
                        target = strip_ext(os.path.normpath(os.path.join(os.path.dirname(t), spec)))
                        self._imports.setdefault(target, set()).add(t)
                        self._imports.setdefault(target + "/index", set()).add(t)
        return self._imports.get(strip_ext(path), set())


def mod_parts(path):
    """Module path segments of a Rust file under a `src/` (empty for a crate root or a bin root)."""
    parts = path.split("/")
    if "src" not in parts:
        return []
    sub = parts[len(parts) - parts[::-1].index("src"):]
    if sub and sub[0] == "bin":
        sub = sub[2:] if len(sub) > 2 else []
    elif sub in (["lib.rs"], ["main.rs"]):
        return []
    sub = [s[:-3] if s.endswith(".rs") else s for s in sub]
    return sub[:-1] if sub and sub[-1] in ("mod", "main") else sub


def rust_place(index, path):
    """Where a Rust file's tests run: workspace, package, target kind (lib/bin/test), target name, module path."""
    d = index.package_of(path)
    if d is None:
        return None
    pkg = index.packages[d]
    rel = path[len(d) + 1:] if d else path
    parts = rel.split("/")
    place = {"workspace": pkg["workspace"], "package": pkg["name"], "ident": pkg["ident"], "dir": d}
    if parts[0] == "src" and len(parts) > 1:
        if parts[1] == "bin" and len(parts) > 2:
            target = pkg["bins"].get(rel, parts[2][:-3] if len(parts) == 3 else parts[2])
            return {**place, "kind": "bin", "target": target, "module": "::".join(mod_parts(path))}
        if rel == "src/main.rs" or not pkg["lib"]:
            return {**place, "kind": "bin", "target": pkg["main"], "module": "::".join(mod_parts(path))}
        return {**place, "kind": "lib", "target": pkg["name"], "module": "::".join(mod_parts(path))}
    if parts[0] == "tests" and len(parts) > 1:
        if len(parts) == 2:
            return {**place, "kind": "test", "target": pkg["tests"].get(rel, parts[1][:-3]), "module": ""}
        pre = f"{d}/" if d else ""
        if f"{pre}tests/{parts[1]}/main.rs" in index.files:
            sub = [s[:-3] if s.endswith(".rs") else s for s in parts[2:]]
            sub = sub[:-1] if sub[-1] in ("main", "mod") else sub
            return {**place, "kind": "test", "target": parts[1], "module": "::".join(sub)}
    return None


def cargo_prefix(place_or_pkg):
    p = place_or_pkg
    where = f"--manifest-path {DESKTOP}/Cargo.toml " if p["workspace"] == "desktop" else ""
    return f"cargo test {where}-p {p['package'] if 'package' in p else p['name']}"


def broad_reason(path):
    if path in BROAD:
        return BROAD[path]
    if path.rsplit("/", 1)[-1] in BROAD_NAMES:
        return "a cargo manifest, lock file or build script"
    return None


# Under docs/, only prose and the append-only retro event logs (retro.py's tests use their own temp dir) are docs:
# any other file there may be a contract code reads (docs/retro/schema.json), so it takes rule 3 and fails closed.
DOCS_LOGS = "docs/retro/events/"


def is_docs(path):
    return (path.endswith(".md") and not path.startswith("data/")) or path.startswith(DOCS_LOGS)


def bounded(name):
    return r"(?<![\w])" + re.escape(name) + r"\b"


def name_tokens(index, path, dirs=False, base=False):
    """(literal, regex or None) pairs a test or stage that reads `path` would hold: its repo path, its path inside
    its package, optionally its file name and (as a whole quoted string) each directory above it."""
    toks = {(path, None)}
    d = index.package_of(path)
    if d:
        toks.add((path[len(d) + 1:], None))
    name = path.rsplit("/", 1)[-1]
    if base and "." in name:
        toks.add((name, r"(?<![\w.-])" + re.escape(name)))
    if dirs:
        parts = path.split("/")[:-1]
        toks.update(("/".join(parts[:i]), re.escape("/".join(parts[:i])) + r"/?[\'\"`)\s]")
                    for i in range(2, len(parts) + 1))
    return toks


def rust_tokens(index, place, parent=True):
    """(same-package tokens, tokens for packages that depend on it) naming a Rust module."""
    segs, ident = place["module"].split("::"), place["ident"]
    mod, leaf = place["module"], segs[-1]
    same, other = set(), {(f"{ident}::{mod}", bounded(f"{ident}::{mod}"))}
    if len(segs) > 1:
        same.add((mod, bounded(mod)))
        if len(segs) > 2:
            same.add(("::".join(segs[-2:]), bounded("::".join(segs[-2:]))))
            if parent:  # a test of the parent module's facade reaches the child through it
                same.add(("::".join(segs[:-1]), bounded("::".join(segs[:-1]))))
        other |= same
    else:
        same.add((f"::{leaf}", rf"(?<![\w])(?:crate|super|self|{ident})::{leaf}\b"))
    if index.leaves[(place["dir"], leaf)] == 1:  # a leaf no other module of the package has
        same.add((f"{leaf}::", rf"(?<![\w]){leaf}::"))
    return same, other


def stages_naming(index, tokens):
    return {s for s, body in index.stages.items()
            if any(lit in body and (pat is None or re.search(pat, body)) for lit, pat in tokens)}


def widen(index, path):
    if path.startswith(FRONTEND_APP + "/") and not path.startswith(DESKTOP + "/"):
        return f"(cd {FRONTEND_APP} && npm test)"
    if path.endswith((".py", ".sh")):
        return "python3 -m unittest scripts/tests/test_*.py"
    d = index.package_of(path)
    if d is not None:
        rel = path[len(d) + 1:] if d else path
        if rel.startswith(("src/", "tests/")):
            return cargo_prefix(index.packages[d])
        if index.packages[d]["workspace"] == "desktop":
            return f"cargo test --manifest-path {DESKTOP}/Cargo.toml"
    return "cargo test --workspace"


def match(index, path):
    """(rule, detail, test files, verify stages, widened command or None) for one changed file."""
    kind = index.tests.get(path)
    if kind and kind != "rust-src":
        return "1 test file", f"a {kind} test", {path}, stages_naming(index, {(path, None)}), None
    if path.endswith(".rs"):
        place = rust_place(index, path)
        if place is None:
            return "7 no rule", "a Rust file outside any test target", set(), set(), widen(index, path)
        mod, own = place["module"], place["dir"]
        if place["kind"] == "lib" and not mod:
            # a library crate root holds code every module and test of the package reaches; dependents reach it by
            # the crate's name
            ident = place["ident"]
            tests = {path} | {t for t in index.tests if index.tests[t].startswith("rust") and
                                 index.package_of(t) == own and rust_place(index, t)}
            tests |= {t for t in index.hits(f"{ident}::", rf"(?<![\w]){ident}::")
                      if index.package_of(t) in index.dependents(own) - {own}}
            detail = f"crate root of {place['package']}: every test of the package and of dependents naming it"
            if not any(t in index.tests for t in tests):
                return "7 no rule", detail + "; none found", set(), set(), widen(index, path)
            return "2 rust source", detail, tests, stages_naming(index, {(path, None)}), None
        tests = {path}  # its own target: the module's unit tests, or a crate, bin or test root's whole target
        if mod:
            prefix = path[:-3].removesuffix("/mod") + "/"
            tests |= {t for t, k in index.tests.items() if k == "rust-src" and t.startswith(prefix)}
            same, other = rust_tokens(index, place)
            deps = index.dependents(own) - {own}
            for lit, pat in same:
                tests |= {t for t in index.hits(lit, pat) if index.package_of(t) == own}
            for lit, pat in other:
                tests |= {t for t in index.hits(lit, pat) if index.package_of(t) in deps}
            # a package's src/lib.rs or src/main.rs declares and names every module: its own tests run only when it
            # changes itself (a whole-target run); a src/bin/ root is an ordinary picked target
            tests = {t for t in tests if t == path or (index.tests[t].startswith("rust") and
                                                       not re.search(r"(^|/)src/(lib|main)\.rs$", t))}
        detail = f"{place['kind']} {place['target']} of {place['package']}" + (f", module {mod}" if mod else "")
        if not any(t in index.tests for t in tests) and not (place["kind"] == "test" or not mod):
            return "7 no rule", detail + "; no test names it", set(), set(), widen(index, path)
        return "2 rust source", detail, tests, stages_naming(index, {(path, None)}), None
    base = path.rsplit("/", 1)[-1]
    stem = base.rsplit(".", 1)[0]
    if path.endswith((".py", ".sh")):
        toks = name_tokens(index, path, base=True)
        named = set().union(*(index.hits(*t) for t in toks))
        sib = {t for t in index.tests if t.startswith(os.path.dirname(path)) and t.rsplit("/", 1)[-1] in
               (f"test_{stem}.py", f"test_{stem}.sh", f"{stem}_test.py", f"test-{stem}.test.sh")}
        imp = {t for t in index.hits(stem, rf"\b(?:import|from)\s+{re.escape(stem)}\b")
               if index.tests[t] == "python"}
        tests, rule = sib | imp | {t for t in named if index.tests[t] in ("python", "shell")}, "4 script"
    elif path.endswith((".ts", ".tsx", ".mjs", ".js")):
        toks = name_tokens(index, path)
        sib = {t for t in index.tests if index.tests[t] == "frontend" and strip_ext(t).removesuffix(".test")
               == strip_ext(path)}
        tests, rule = sib | index.importers(path) | set().union(*(index.hits(*t) for t in toks)), "5 frontend source"
    elif is_docs(path):
        toks = name_tokens(index, path, base=not path.endswith(".md"))
        named, stages = set().union(*(index.hits(*t) for t in toks)), stages_naming(index, toks)
        return "6 docs", "docs" + ("; named by a test or stage" if named or stages else ""), named, stages, None
    else:
        toks = name_tokens(index, path, dirs=True, base=True)
        tests, rule = set().union(*(index.hits(*t) for t in toks)), "3 data"
    stages = stages_naming(index, toks)
    if not tests and not stages:
        return "7 no rule", f"{rule[2:]}; nothing names it", set(), set(), widen(index, path)
    return rule, f"named by {len(tests)} tests, {len(stages)} stages", tests, stages, None


def commands(index, tests):
    out = {g: [] for g in GROUPS}
    units, whole = {}, {}
    for t in sorted(tests):
        k = index.tests.get(t)
        if t.endswith(".rs"):
            p = rust_place(index, t)
            filt = p["module"] + "::" if p["module"] else None
            if p["kind"] == "test" and filt is None:
                whole.setdefault((p["workspace"], p["package"]), []).append(p["target"])
            else:
                units.setdefault((p["workspace"], p["package"], p["kind"], p["target"]), set()).add(filt)
        elif k == "python":
            out["python"].append(t)
        elif k == "shell":
            out["shell"].append(f"bash {t}")
        elif k == "frontend":
            out["frontend"].append(t)
    slow = []
    for (ws, pkg, kind, target), filts in sorted(units.items()):
        sel = {"lib": "--lib", "bin": f"--bin {target}", "test": f"--test {target}"}[kind]
        f = [] if None in filts else sorted(filts)
        cmd = f"{cargo_prefix({'workspace': ws, 'package': pkg})} {sel}" + (" -- " + " ".join(f) if f else "")
        out["rust_integration" if kind == "test" else "rust_unit"].append(cmd)
        slow += slow_rows(index, ws, pkg, kind, target, f)
    for (ws, pkg), targets in sorted(whole.items()):
        out["rust_integration"].append(cargo_prefix({"workspace": ws, "package": pkg}) + "".join(
            f" --test {t}" for t in sorted(targets)))
        for t in targets:
            slow += slow_rows(index, ws, pkg, "test", t, [])
    py = out["python"]
    uni = [t for t in py if "unittest" in index.text[t]]
    out["python"] = (["python3 -m unittest " + " ".join(uni)] if uni else []) + \
                    (["python3 -m pytest " + " ".join(t for t in py if t not in uni)] if len(uni) < len(py) else [])
    fe = out["frontend"]
    app = [t[len(FRONTEND_APP) + 1:] for t in fe if t.startswith(FRONTEND_APP + "/")]
    out["frontend"] = ([f"(cd {FRONTEND_APP} && npm test -- {' '.join(app)})"] if app else []) + \
                      [f"node {t}" for t in fe if not t.startswith(FRONTEND_APP + "/")]
    return out, sorted(set(slow))


def slow_rows(index, ws, pkg, kind, target, filters):
    """The slow-tier rows a cargo command with these filters would select (cargo skips them; the PR check runs them)."""
    ident = (pkg if kind == "lib" else target).replace("-", "_")
    out = []
    for r in index.slow:
        s = r["suite"]
        if kind == "test":
            ok = s.startswith("tests/")
        else:
            ok = s.startswith("unittests") and (kind == "lib") == s.startswith("unittests src/lib.rs")
        if ok and r["workspace"] == ws and s.endswith(f"[{ident}]") and (not filters or any(f in r["test"] for f in filters)):
            out.append(f"{ws} {s} {r['test']}")
    return out


def pick(index, files):
    result = {"files": sorted(files), "verdict": "list", "full": [], "commands": {}, "slow_left_to_pr_check": [],
              "matches": [], "no_rule": [], "tests": [], "note": HONESTY}
    tests, stages, widened = set(), set(), set()
    for f in sorted(files):
        why = broad_reason(f)
        if why:
            result["full"].append({"file": f, "why": why})
            result["matches"].append({"file": f, "rule": "FULL", "detail": why, "tests": [], "stages": []})
            continue
        rule, detail, t, s, w = match(index, f)
        tests |= t
        stages |= s
        if w:
            result["no_rule"].append(f)
            widened.add(w)
        result["matches"].append({"file": f, "rule": rule, "detail": detail, "tests": sorted(t),
                                  "stages": sorted(s)})
    cmds, slow = commands(index, tests)
    run = sorted(stages - SWEEP_STAGES)
    cmds["verify_stages"] = ["bash scripts/verify.sh --local " + " ".join(f"--only {s}" for s in run)] if run else []
    cmds["widened"] = sorted(widened)
    result["commands"] = cmds
    result["slow_left_to_pr_check"] = slow + [f"verify.sh stage {s}" for s in sorted(stages & SWEEP_STAGES)]
    result["tests"] = sorted(t for t in tests if t in index.tests)
    if result["full"]:
        result["verdict"] = "full"
    return result


def render(r):
    names = {"rust_unit": "rust unit tests", "rust_integration": "rust integration test targets",
             "python": "python script tests", "shell": "shell script tests", "frontend": "frontend tests",
             "verify_stages": "verify.sh stages", "widened": "widened, no rule matched (fail closed)"}
    out = [f"{len(r['files'])} changed files; {len(r['tests'])} test files picked", HONESTY, ""]
    if r["verdict"] == "full":
        out += ["FULL: a changed file most tests read; run the full set once for this batch:"]
        out += [f"  {f['file']}: {f['why']}" for f in r["full"]]
        out += [f"    {c}" for c in FULL_SET] + [""]
    out.append("run now:")
    for g in GROUPS:
        if r["commands"][g]:
            out.append(f"  {names[g]}:")
            out += [f"    {c}" for c in r["commands"][g]]
    if not any(r["commands"].values()):
        out.append("  nothing (no test or stage names a changed file)")
    if r["slow_left_to_pr_check"]:
        out += ["", f"left to the PR check (slow tier, never per batch; {len(r['slow_left_to_pr_check'])}; names in "
                    "--json):"]
        per = Counter(s.rsplit(" ", 1)[0] if not s.startswith("verify.sh") else s for s in r["slow_left_to_pr_check"])
        out += [f"  {s}: {n} tests" if not s.startswith("verify.sh") else f"  {s}" for s, n in sorted(per.items())]
    out += ["", "why (rule per changed file):"]
    out += [f"  {m['file']}: rule {m['rule']}: {m['detail']}" for m in r["matches"]]
    if r["no_rule"]:
        out += ["", "no rule (widened to their package or workspace):"] + [f"  {f}" for f in r["no_rule"]]
    return "\n".join(out)


def changed_files(repo, base):
    git(repo, "rev-parse", "--verify", "--quiet", base + "^{commit}")
    # --no-renames: a rename lists its old path too, the one the tests and stages that just broke still name
    listed = git(repo, "diff", "--name-only", "--no-renames", f"{base}...HEAD") + \
        git(repo, "diff", "--name-only", "--no-renames", "HEAD") + \
        git(repo, "ls-files", "--others", "--exclude-standard")
    return sorted(set(filter(None, listed.splitlines())))


def test_side(index, path):
    """A test-only file (a test unit that is not a Rust source module, or any file of a Rust `tests/` dir)."""
    k = index.tests.get(path)
    if k:
        return k != "rust-src"
    name = path.rsplit("/", 1)[-1]
    return bool(FRONTEND.search(path) or PYTHON.search(name) or SHELL.search(name)
                or (path.endswith(".rs") and TESTS_DIR.search(path) and "/src/" not in "/" + path))


def miss_reason(index, test, inputs):
    text = index.text.get(test, "")
    rust = [i for i in inputs if i.endswith(".rs")]
    if index.tests[test].startswith("rust") and rust:
        leaves = {mod_parts(i)[-1] for i in rust if mod_parts(i)}
        if any(re.search(rf"\b{re.escape(l)}\b", text) for l in leaves):
            return "names the module's leaf only (a grouped `use {..}` or a re-export), not its path"
        return "reads the changed Rust module only through another module or function"
    if index.tests[test] == "frontend" and any(i.endswith((".ts", ".tsx")) for i in inputs):
        return "imports the changed frontend module only through another module"
    if all(not i.endswith(CODE_EXT) or i.startswith("data/") for i in inputs if not is_docs(i)):
        return "names neither the changed data file nor a directory above it (path built from parts or a loader)"
    return "the change is in another language or layer than the test (a script, a stage, a build input)"


def backtest(index, commits=300, ref="origin/develop"):
    """Replay the last `commits` non-merge commits on `ref` that change a non-test source file and a test file:
    the picker gets the commit's non-test files and is asked whether it picks the test files the commit changed.
    It runs on the CURRENT tree (`index`), not the parent's: a test file a commit adds does not exist in its parent,
    so the parent could never pick it; the current tree holds it, as the working tree does when an agent runs the
    picker. A commit's test files gone from the current tree are dropped and counted."""
    log = git(index.repo, "log", ref, "--no-merges", "--no-renames", "--format=@%H %P", "--name-only", "-n", str(commits * 20))
    rows, dropped_files, skipped = [], 0, 0
    for block in log.split("\n@")[0:]:
        lines = [l for l in block.lstrip("@").splitlines() if l.strip()]
        if not lines or len(lines[0].split()) < 2:
            continue  # a root commit has no parent to compare with
        files = lines[1:]
        tests = [f for f in files if test_side(index, f)]
        inputs = [f for f in files if not test_side(index, f)]
        if not tests or not any(f.endswith(CODE_EXT) for f in inputs):
            continue
        expected = [f for f in tests if f in index.tests]
        dropped_files += len(tests) - len(expected)
        if not expected:
            skipped += 1
            continue
        r = pick(index, inputs)
        got = set(r["tests"]) & set(expected)
        rows.append({"commit": lines[0].split()[0][:10], "expected": expected, "picked": sorted(got),
                     "full": r["verdict"] == "full", "widened": bool(r["no_rule"]), "n_picked": len(r["tests"]),
                     "missed": [(t, miss_reason(index, t, inputs)) for t in expected if t not in got]})
        if len(rows) == commits:
            break
    exp = sum(len(r["expected"]) for r in rows)
    hit = sum(len(r["picked"]) for r in rows)
    covered = sum(len(r["expected"]) if r["full"] else len(r["picked"]) for r in rows)
    misses = Counter(t for r in rows if not r["full"] for t, _ in r["missed"])
    reason = {t: why for r in rows for t, why in r["missed"]}
    n = len(rows) or 1
    return {"ref": ref, "commits": len(rows), "expected": exp, "picked": hit, "recall": hit / exp if exp else 0.0,
            "recall_full_counted": covered / exp if exp else 0.0, "full_rate": sum(r["full"] for r in rows) / n,
            "widened_rate": sum(r["widened"] for r in rows) / n,
            "mean_picked": sum(r["n_picked"] for r in rows) / n, "dropped_test_files": dropped_files,
            "skipped_commits": skipped,
            "reasons": Counter(why for r in rows if not r["full"] for _, why in r["missed"]).most_common(),
            "top_misses": [(t, c, reason[t]) for t, c in misses.most_common(15)]}


def render_backtest(b):
    out = [f"back-test on {b['ref']}: {b['commits']} commits that change a non-test source file and a test file "
           f"(current tree; {b['skipped_commits']} commits skipped whose test files are all gone, "
           f"{b['dropped_test_files']} gone test files dropped)",
           f"recall (picked by name / changed test files): {b['picked']} / {b['expected']} = {b['recall']:.1%}",
           f"recall with FULL commits counted as run: {b['recall_full_counted']:.1%}",
           f"FULL rate: {b['full_rate']:.1%}; widened (no rule) rate: {b['widened_rate']:.1%}; "
           f"mean picked test files per commit: {b['mean_picked']:.1f}", "", "misses by shape (non-FULL commits):"]
    out += [f"  {c:5d}  {why}" for why, c in b["reasons"]]
    out += ["", "15 most frequent missed test files:"] + [f"  {c:3d}  {t}: {why}" for t, c, why in b["top_misses"]]
    return "\n".join(out)


def main(argv, repo=REPO):
    if argv[:1] == ["backtest"]:
        ap = argparse.ArgumentParser(prog="affected_tests.py backtest")
        ap.add_argument("--commits", type=int, default=300)
        ap.add_argument("--ref", default="origin/develop")
        ap.add_argument("--json", action="store_true")
    else:
        ap = argparse.ArgumentParser(prog="affected_tests.py", description=__doc__.split("\n")[0])
        ap.add_argument("--base", default="origin/develop")
        ap.add_argument("--json", action="store_true")
        ap.add_argument("files", nargs="*")
    try:
        args = ap.parse_args(argv[1:] if argv[:1] == ["backtest"] else argv)
    except SystemExit as stop:
        return 2 if stop.code else 0
    try:
        index = Index(repo)
        if argv[:1] == ["backtest"]:
            b = backtest(index, args.commits, args.ref)
            print(json.dumps(b, indent=1) if args.json else render_backtest(b))
            return 0
        files = [os.path.relpath(Path(repo, f).resolve(), Path(repo).resolve()) if os.path.isabs(f) else
                 os.path.normpath(f) for f in args.files] or changed_files(repo, args.base)
    except ValueError as err:
        print(f"affected_tests.py: {err}", file=sys.stderr)
        return 2
    if any(f.startswith("..") for f in files):
        print("affected_tests.py: a file outside the repo", file=sys.stderr)
        return 2
    r = pick(index, files)
    print(json.dumps(r, indent=1) if args.json else render(r))
    return 3 if r["verdict"] == "full" else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
