"""The system trial (`scripts/system_lane_trial.py`): every open book of a system, run into a scratch folder outside
the repo tree, with each book's state and counts and the totals printed.

    python3 -m pytest scripts/tests/test_system_lane_trial.py -q

The test builds a small scratch system (its own rows, in a temp folder); it never reads the real data.
"""
import io, os, shutil, sys, tempfile, unittest
from contextlib import redirect_stdout
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts"))
import book_inventory_producer as INV  # noqa: E402
import system_lane as S  # noqa: E402
import system_lane_trial as T  # noqa: E402


def pinned():
    """The pinned oracle commit, when the PCGen checkout is here (the check compares book.json against it)."""
    try:
        return INV.pinned_sha(str(REPO), os.environ.get("PCGEN_REPO_DIR"))
    except Exception:  # noqa: BLE001 -- no checkout: the test skips
        return None


def scratch(tmp: Path) -> Path:
    corpus = tmp / "corpus"
    files = {
        "35e/pub/core/core.pcc": "CAMPAIGN:Core\nKEY:Core\nGAMEMODE:35e\nISOGL:YES\n"
                                 "COPYRIGHT:Open Game License v 1.0a\nSPELL:core_spells.lst\n",
        "35e/pub/core/core_spells.lst": "Light\tSCHOOL:Evocation\tDESC:light\nDark\tSCHOOL:Evocation\n",
        "35e/pub/other/other.pcc": "CAMPAIGN:Other\nGAMEMODE:Pathfinder\nISOGL:YES\nSPELL:other_spells.lst\n",
        "35e/pub/other/other_spells.lst": "Glow\tSCHOOL:Evocation\n",
        "35e/pub/closed/closed.pcc": "CAMPAIGN:Closed\nISOGL:NO\nSPELL:closed_spells.lst\n",
        "35e/pub/closed/closed_spells.lst": "Shut\tSCHOOL:Evocation\n",
    }
    for rel, text in files.items():
        (corpus / rel).parent.mkdir(parents=True, exist_ok=True)
        (corpus / rel).write_text(text)
    return corpus


class Trial(unittest.TestCase):
    @unittest.skipUnless(os.environ.get("PCGEN_REPO_DIR") and pinned(), "no pinned PCGen checkout (the check reads its commit)")
    def test_every_open_book_runs_into_the_scratch_folder(self):
        tmp = Path(tempfile.mkdtemp(prefix="system_trial_"))
        old = {k: os.environ.get(k) for k in ("PCGEN_CORPUS_ROOT", "BOOK_LANE_DATA")}
        sha = pinned()
        try:
            corpus = scratch(tmp)
            S._OWNERS.clear()
            os.environ["PCGEN_CORPUS_ROOT"], os.environ["BOOK_LANE_DATA"] = str(corpus), "/bin/true"
            out = io.StringIO()
            with redirect_stdout(out):
                rows = T.trial(str(corpus), "35e", str(tmp / "scratch"), sha=sha)
            text = out.getvalue()
            self.assertEqual([r["id"] for r in rows], ["35e_core"])  # closed and other game mode are left out
            self.assertEqual((rows[0]["pcgen"], rows[0]["held"], rows[0]["not_written"]), (2, 2, 0))
            self.assertIn(rows[0]["state"], ("green", "yellow"))
            self.assertIn("35e_core\t", text)
            self.assertIn("totals: books 1;", text)
            # combine lane C3: the system folder, nothing under data/corpus
            self.assertTrue((tmp / "scratch/data/pcgen-systems/35e/corpus/35e_core/book.json").is_file())
            self.assertFalse((tmp / "scratch/data/corpus").exists())
        finally:
            for k, v in old.items():
                if v is None:
                    os.environ.pop(k, None)
                else:
                    os.environ[k] = v
            shutil.rmtree(tmp, ignore_errors=True)

    def test_a_scratch_folder_inside_the_repo_is_refused(self):
        with self.assertRaises(SystemExit):
            T.scratch_root(str(REPO / "data" / "trial"))


if __name__ == "__main__":
    unittest.main()
