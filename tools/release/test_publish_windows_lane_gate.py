#!/usr/bin/env python3
"""
Checks the publish workflow's Windows gate: a push to develop (alpha) builds Linux and macOS only,
test and main build Windows too, and a manual "Run workflow" on develop with include_windows ticked
builds Windows as well. finalize must still publish when the Windows job is skipped, and must not
publish when test, stamp, linux or macOS failed or the run was cancelled.

The `if` expressions are read as text and evaluated here by a small GitHub-expression subset
evaluator; this proves the logic, not GitHub's own evaluation (no real run is made).

Run: python3 -m pytest tools/release/test_publish_windows_lane_gate.py -q
"""

from __future__ import annotations

import re
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
PUBLISH = REPO / ".github/workflows/publish-tester-release.yml"
TEXT = PUBLISH.read_text()
INPUT = "include_windows"
WINDOWS = "publish-tester-release-windows"
STATUS_FUNCS = ("success()", "failure()", "cancelled()", "always()")


def _block(text: str, indent: int, key: str) -> str:
    pad = " " * indent
    match = re.search(rf"^{pad}{re.escape(key)}:[^\n]*\n(.*?)(?=^ {{0,{indent}}}[A-Za-z0-9_-]+:|\Z)", text, re.M | re.S)
    assert match, f"{key} not found at indent {indent}"
    return match.group(1)


def _job_if(job: str) -> str | None:
    match = re.search(r"^    if:\s*(.+?)\s*$", _block(TEXT, 2, job), re.M)
    return match.group(1) if match else None


def _eval(expr: str, ctx: dict, status: dict) -> bool:
    """Evaluate a GitHub `if` expression (the subset this workflow uses) against ctx."""
    expr = expr.strip()
    if expr.startswith("${{"):
        expr = expr[3:-2]
    py = re.sub(r"\b([a-z_]+(?:\.[A-Za-z0-9_-]+)+)", lambda m: f"ctx[{m.group(1)!r}]", expr)
    for func, value in status.items():
        py = py.replace(func, repr(value))
    py = py.replace("&&", " and ").replace("||", " or ")
    py = re.sub(r"!(?!=)", " not ", py)
    py = re.sub(r"\btrue\b", "True", re.sub(r"\bfalse\b", "False", py))
    return bool(eval(py, {"__builtins__": {}}, {"ctx": ctx}))


def _job_runs(job: str, needs: dict, ctx: dict, cancelled: bool = False) -> bool:
    """GitHub's job rule: an `if` without a status function gets an implicit `success()`."""
    all_ok = all(r == "success" for r in needs.values())
    status = {"success()": all_ok and not cancelled, "failure()": not all_ok, "cancelled()": cancelled, "always()": True}
    expr = _job_if(job) or "success()"
    if not any(f in expr for f in STATUS_FUNCS):
        expr = f"success() && ({expr})"
    full = {**ctx, **{f"needs.{k}.result": v for k, v in needs.items()}}
    return _eval(expr, full, status)


def _ctx(ref: str, event: str = "push", include: bool | None = None) -> dict:
    return {"github.ref_name": ref, "github.event_name": event, f"inputs.{INPUT}": include}


# (a) the manual trigger
def test_workflow_dispatch_has_a_boolean_input_defaulting_false():
    on = _block(TEXT, 0, "on")
    assert re.search(r"^  workflow_dispatch:", on, re.M), "no workflow_dispatch trigger"
    inp = _block(on, 6, INPUT)
    assert re.search(r"^\s+type:\s*boolean\s*$", inp, re.M), inp
    assert re.search(r"^\s+default:\s*false\s*$", inp, re.M), inp


# (b) which runs build Windows
WIN_NEEDS = {"test": "success", "stamp": "success"}


def test_windows_builds_on_test_and_main():
    assert _job_runs(WINDOWS, WIN_NEEDS, _ctx("test"))
    assert _job_runs(WINDOWS, WIN_NEEDS, _ctx("main"))


def test_windows_skips_a_plain_develop_push():
    assert not _job_runs(WINDOWS, WIN_NEEDS, _ctx("develop"))


def test_windows_builds_on_a_manual_develop_run_with_the_box_ticked():
    assert _job_runs(WINDOWS, WIN_NEEDS, _ctx("develop", "workflow_dispatch", True))
    assert not _job_runs(WINDOWS, WIN_NEEDS, _ctx("develop", "workflow_dispatch", False))


def test_windows_still_needs_test_and_stamp():
    assert not _job_runs(WINDOWS, {"test": "failure", "stamp": "success"}, _ctx("main"))


# (c) finalize survives a skipped Windows job and nothing looser
def _fin(**over: str) -> dict:
    needs = {"test": "success", "stamp": "success", "publish-tester-release": "success",
             "publish-tester-release-macos": "success", WINDOWS: "success"}
    needs.update({k.replace("_", "-"): v for k, v in over.items()})
    return needs


def test_finalize_runs_when_windows_succeeded_or_was_skipped():
    assert _job_runs("finalize", _fin(), _ctx("main"))
    assert _job_runs("finalize", _fin(**{WINDOWS: "skipped"}), _ctx("develop"))


def test_finalize_does_not_run_after_a_failure_or_a_cancel():
    for job in ("test", "stamp", "publish-tester-release", "publish-tester-release-macos", WINDOWS):
        needs = _fin(**{WINDOWS: "skipped"}) if job != WINDOWS else _fin()
        needs[job] = "failure"
        assert not _job_runs("finalize", needs, _ctx("develop")), job
    assert not _job_runs("finalize", _fin(**{WINDOWS: "skipped"}), _ctx("develop"), cancelled=True)


# a manual run must publish a normal release AND move the channel index
def test_channel_index_steps_accept_a_manual_run():
    step_ifs = re.findall(r"^        if:\s*(.+?)\s*$", _block(TEXT, 2, "finalize"), re.M)
    gated = [s for s in step_ifs if "github.event_name" in s]
    assert len(gated) == 3, gated
    ctx = {**_ctx("develop", "workflow_dispatch", True), "steps.channel_manifest.outputs.path": "x"}
    status = {"success()": True, "failure()": False, "cancelled()": False, "always()": True}
    for expr in gated:
        assert _eval(expr, ctx, status), expr


def test_missing_nsis_is_a_notice_on_develop_and_a_warning_elsewhere():
    fin = _block(TEXT, 2, "finalize")
    assert "::notice::no Windows NSIS installer staged" in fin
    assert "::warning::no Windows NSIS installer staged" in fin
