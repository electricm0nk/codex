"""Checks the pack rule docs against the checker: docs/packs/{README,ai-start-here,versions,safety}.md.

It checks: the four pages exist; every row of the `## The rules` table in safety.md and versions.md names, in
its last cell, the checker error (`<Enum>::<Variant>` of crates/codex-pack/src/lib.rs) that holds it; every
checker error is named by one of those rows (R-18 read both ways); the limits safety.md states are the
manifest schema's x-limits; the README links every page of docs/packs and the AI page; and no link under
docs/packs is broken (scripts/check_doc_links.py, tracked files only).
"""
import json, re, sys, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from check_doc_links import broken_links

PACKS = ROOT / "docs" / "packs"
CHECKER = ROOT / "crates" / "codex-pack" / "src" / "lib.rs"
RULE_DOCS = ("safety.md", "versions.md")
CHECK = re.compile(r"`([A-Z]\w*Error::[A-Z]\w*)`")


def checker_checks():
    """Every variant of every `pub enum <X>Error` in the checker, as `<X>Error::<Variant>`."""
    found, enum = set(), None
    for line in CHECKER.read_text().splitlines():
        m = re.match(r"pub enum (\w+Error) \{", line)
        if m:
            enum = m.group(1)
        elif enum and line.startswith("}"):
            enum = None
        elif enum:
            v = re.match(r"    ([A-Z]\w*)\b", line)
            if v:
                found.add(f"{enum}::{v.group(1)}")
    return found


def rule_rows(name):
    """(rule text, checks named in the last cell) for each body row of the page's `## The rules` table."""
    rows, inside = [], False
    for line in (PACKS / name).read_text().splitlines():
        if line.startswith("## "):
            inside = line.strip() == "## The rules"
            continue
        if inside and line.startswith("|") and not re.match(r"\|\s*-", line):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            rows.append((cells[0], CHECK.findall(cells[-1])))
    return rows[1:]  # the header row


class PackRuleDocs(unittest.TestCase):
    def test_the_four_pages_exist(self):
        for name in ("README.md", "ai-start-here.md") + RULE_DOCS:
            self.assertTrue((PACKS / name).is_file(), f"docs/packs/{name} is missing")

    def test_every_rule_names_a_check_the_checker_has(self):
        checks = checker_checks()
        self.assertGreater(len(checks), 0, "no checker error enum found")
        for name in RULE_DOCS:
            rows = rule_rows(name)
            self.assertGreater(len(rows), 0, f"{name} has no rules table")
            for rule, named in rows:
                self.assertTrue(named, f"{name}: the rule '{rule}' names no checker check")
                for check in named:
                    self.assertIn(check, checks, f"{name}: the rule '{rule}' names {check}, which the checker lacks")

    def test_every_checker_check_is_in_the_docs(self):
        named = {c for name in RULE_DOCS for _, cs in rule_rows(name) for c in cs}
        self.assertEqual(sorted(checker_checks() - named), [], "checker errors no rule in safety.md or versions.md names")

    def test_limits_are_the_schema_limits(self):
        limits = json.loads((PACKS / "schema" / "manifest.schema.json").read_text())["x-limits"]
        text = (PACKS / "safety.md").read_text()
        for stated in (f"| {limits['pack_bytes'] // 2**20} MB |", f"| {limits['image_bytes'] // 2**20} MB |",
                       f"| {limits['form_bytes'] // 2**20} MB |", f"{limits['records']:,} records"):
            self.assertIn(stated, text)

    def test_every_page_heading_states_the_checker_rules_version(self):
        m = re.search(r"pub const RULES_VERSION: \(u64, u64\) = \((\d+), (\d+)\);", CHECKER.read_text())
        self.assertIsNotNone(m, "RULES_VERSION not found in the checker")
        version = f"{m.group(1)}.{m.group(2)}"
        headed = {}
        for page in sorted(PACKS.glob("*.md")):
            h = re.search(r"^# .*\(rules (\d+\.\d+)\)", page.read_text(), re.M)
            if h:
                headed[page.name] = h.group(1)
        self.assertIn("versions.md", headed)
        self.assertEqual({p: v for p, v in headed.items() if v != version}, {})

    def test_readme_links_every_page(self):
        text = (PACKS / "README.md").read_text()
        for page in sorted(p.name for p in PACKS.glob("*.md") if p.name != "README.md"):
            self.assertIn(f"]({page})", text, f"README.md does not link {page}")

    def test_no_broken_link_under_docs_packs(self):
        broken = [b for b in broken_links(ROOT) if b[0].startswith("docs/packs/")]
        self.assertEqual(broken, [])

    def test_repo_readme_has_a_rule_packs_section_linking_the_two_entry_pages(self):
        text = (ROOT / "README.md").read_text()
        self.assertRegex(text, r"(?mi)^#+ .*rule packs")
        for target in ("docs/packs/README.md", "docs/packs/ai-start-here.md"):
            self.assertIn(f"]({target})", text, f"repo README does not link {target}")
            self.assertTrue((ROOT / target).is_file(), target)


if __name__ == "__main__":
    unittest.main()
