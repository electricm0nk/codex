"""No protected name in the system lane's tool code or tests (system lane modern A3).

A name that the PCGen data of the systems the lane reads (all 11 of `system_lane.SYSTEMS`, fix lane 5 F7) marks
`NAMEISPI:YES` (its identity
column, `KEY:` and `OUTPUTNAME:`, as `system_records.pi_row_names` reads them) must not stand in a file of the lane's
tools or their tests: the repo is public, and fixtures use invented names of the same shape.

    python3 -m pytest scripts/tests/test_system_lane_no_protected_names.py -q

The rule (`protected_names`, `hits`):
- a rules word of a system (`system_records.rules_words`), a word of the SRD rows (`system_records.srd_words`) and a
  name of the Python language (a builtin or keyword, such as `enumerate`, which one row marks) is no protected name;
- the words of a name are matched with any run of marks that are no letter or digit between them (`_`, `-`, `.`, a
  space), as the gate does (`book_lane._norm`);
- a name whose every word is written in lower case somewhere in the rows of the systems is an ordinary word
  (the lane's own word `oracle` is one) and is matched only as written in its row (case kept); any other name is
  matched with case ignored (`zandrel_feats.lst` holds the name `Zandrel`).

It reads the pinned PCGen checkout (`PCGEN_CORPUS_ROOT`) and skips without it.
"""
import builtins, keyword, os, re, sys, tempfile, unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts"))
import book_lane as L  # noqa: E402
import system_lane  # noqa: E402
import system_records as SR  # noqa: E402

CORPUS = os.environ.get("PCGEN_CORPUS_ROOT", "")
SYSTEMS = tuple(system_lane.SYSTEMS)  # fix lane 5 F7: the flags of every system the lane reads
HAVE_DATA = bool(CORPUS) and all((Path(CORPUS) / s).is_dir() for s in SYSTEMS)

# The system lane's tool files and their tests (the files `system/3e` carries under `scripts/`, and this file).
TOOL_FILES = (
    "scripts/book_inventory_producer.py", "scripts/book_lane.py",
    "scripts/system_lane.py", "scripts/system_lane_status.py", "scripts/system_lane_trial.py",
    "scripts/system_records.py", "scripts/tests/test_book_inventory_producer.py", "scripts/tests/test_book_lane.py",
    "scripts/tests/test_system_lane.py", "scripts/tests/test_system_lane_trial.py",
    "scripts/tests/test_system_records.py", "scripts/tests/test_system_lane_no_protected_names.py",
)
_LOWER = re.compile(r"(?<![A-Za-z'])[a-z][a-z']*")
_CASED = re.compile(r"[^\W_]+")


def protected_names(corpus: str):
    """(ordinary, other): the marked names of the systems that are no rules word and no SRD word, split by whether
    every word of the name is written in lower case in some row of the systems."""
    skip, marked, lower = {w.lower() for w in dir(builtins)} | set(keyword.kwlist), set(), set()
    for s in SYSTEMS:
        skip |= SR.rules_words(corpus, s) | SR.srd_words(corpus, s)
        for dp, _d, fs in os.walk(os.path.join(corpus, s)):
            for f in fs:
                if not f.endswith(".lst"):
                    continue
                p = os.path.join(dp, f)
                marked |= set(SR.file_pi_marks(p, f))
                with open(p, encoding="utf-8", errors="replace") as fh:
                    lower.update(_LOWER.findall(fh.read()))
    keep = {n for n in marked if n.lower() not in skip and L._norm(n).strip() not in skip}
    ordinary = {n for n in keep if all(w in lower for w in L._norm(n).split())}
    return ordinary, keep - ordinary


def _cased_norm(text: str) -> str:
    return " " + " ".join(_CASED.findall(str(text))) + " "


def _pattern(names, cased: bool):
    norm = _cased_norm if cased else L._norm
    alts = sorted({norm(n).strip() for n in names if norm(n).strip()}, key=lambda n: (-len(n), n))
    return re.compile("(?<= )(?:" + "|".join(re.escape(a) for a in alts) + ")(?= )") if alts else None


def hits(paths, ordinary, other):
    """`path:line` of every line of the files that holds a protected name (the name is not returned)."""
    cased, loose = _pattern(ordinary, True), _pattern(other, False)
    out = []
    for p in paths:
        with open(p, encoding="utf-8", errors="replace") as fh:
            for n, line in enumerate(fh.read().split("\n"), 1):
                if (cased and cased.search(_cased_norm(line))) or (loose and loose.search(L._norm(line))):
                    out.append(f"{os.path.relpath(p, REPO)}:{n}")
    return out


@unittest.skipUnless(HAVE_DATA, "no pinned PCGen checkout with the folders of every system (PCGEN_CORPUS_ROOT)")
class NoProtectedNameInToolFiles(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.ordinary, cls.other = protected_names(CORPUS)

    def test_the_data_marks_names(self):
        self.assertTrue(self.other, "no marked name read from the data: the guard would pass on anything")

    def test_no_tool_file_holds_a_protected_name(self):
        paths = [REPO / f for f in TOOL_FILES if (REPO / f).is_file()]
        self.assertEqual(len(paths), len(TOOL_FILES), "a tool file of the list is gone: update TOOL_FILES")
        self.assertEqual(hits(paths, self.ordinary, self.other), [])

    def test_a_planted_name_is_found_in_any_case_and_with_underscores(self):
        name = sorted(n for n in self.other if " " in n.strip() and "(" not in n)[0]
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "planted.py"
            p.write_text("x = 1\n" + f"FILE = '{'_'.join(name.lower().split())}.json'\n")
            self.assertEqual(len(hits([p], self.ordinary, self.other)), 1)
            p.write_text(f"# {name}\n")
            self.assertEqual(len(hits([p], self.ordinary, self.other)), 1)
            p.write_text("nothing here\n")
            self.assertEqual(hits([p], self.ordinary, self.other), [])


if __name__ == "__main__":
    unittest.main()
