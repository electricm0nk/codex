#!/usr/bin/env python3
"""Wait on a pid, a growing file, or a gh run id; refuse a missing target; always stop at a limit.

Exit codes: 0 finished, 2 refused (target does not exist / bad arguments), 3 time limit reached.
  --pid N      finished when the process is gone
  --file PATH  finished when the size has not changed for --quiet seconds
  --run ID     finished when `gh run view ID` reports status completed
"""

import argparse
import json
import os
import subprocess
import sys
import time


def refuse(msg):
    print(f"wait_for: {msg}", file=sys.stderr)
    sys.exit(2)


def pid_alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    # a zombie answers kill(0); treat it as gone
    try:
        with open(f"/proc/{pid}/stat") as f:
            return f.read().rsplit(")", 1)[1].split()[0] != "Z"
    except OSError:
        return True


def gh_run(run_id):
    p = subprocess.run(["gh", "run", "view", run_id, "--json", "status,conclusion"],
                       capture_output=True, text=True)
    if p.returncode != 0:
        return None, p.stderr.strip()
    return json.loads(p.stdout), ""


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--pid", type=int)
    g.add_argument("--file")
    g.add_argument("--run")
    ap.add_argument("--limit", type=float, required=True, help="seconds; must be > 0")
    ap.add_argument("--interval", type=float, default=5.0)
    ap.add_argument("--quiet", type=float, default=30.0, help="--file: seconds without growth that means done")
    a = ap.parse_args()
    if a.limit <= 0:
        refuse("--limit must be greater than 0: a wait always has a time limit")

    if a.pid is not None:
        if not pid_alive(a.pid):
            refuse(f"pid {a.pid} does not exist")
        state = lambda: f"pid {a.pid} alive"
    elif a.file is not None:
        if not os.path.exists(a.file):
            refuse(f"file {a.file} does not exist")
        last = [os.path.getsize(a.file), time.monotonic()]
        state = lambda: f"file {a.file} {last[0]} bytes, unchanged {time.monotonic() - last[1]:.0f}s"
    else:
        info, err = gh_run(a.run)
        if info is None:
            refuse(f"run {a.run} does not exist ({err})")
        cur = [info]
        state = lambda: f"run {a.run} status {cur[0]['status']}"

    end = time.monotonic() + a.limit
    while True:
        if a.pid is not None:
            if not pid_alive(a.pid):
                print(f"pid {a.pid} exited")
                return 0
        elif a.file is not None:
            try:
                size = os.path.getsize(a.file)
            except OSError:
                refuse(f"file {a.file} does not exist")
            if size != last[0]:
                last[0], last[1] = size, time.monotonic()
            elif time.monotonic() - last[1] >= a.quiet:
                print(f"file {a.file} stopped growing at {size} bytes")
                return 0
        else:
            info, err = gh_run(a.run)
            if info is not None:
                cur[0] = info
                if info["status"] == "completed":
                    print(f"run {a.run} completed: {info.get('conclusion')}")
                    return 0
        if time.monotonic() >= end:
            print(f"limit {a.limit:g}s reached: {state()}")
            return 3
        time.sleep(min(a.interval, max(0.0, end - time.monotonic())))


if __name__ == "__main__":
    sys.exit(main())
