#!/usr/bin/env python3
"""E4.10: the licence counts of the Player Companion line row (license-matrix.md addendum).
Usage: python3 -I line-licence-evidence.py "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion"
"""
import os
import re
import sys

L = sys.argv[1]
dirs = sorted(d for d in os.listdir(L) if os.path.isdir(os.path.join(L, d)))


def files(d):
    return [os.path.join(r, f) for r, _, fs in os.walk(os.path.join(L, d)) for f in fs]


def pcc_text(d):
    return "\n".join(open(p, encoding="latin-1").read() for p in files(d) if p.lower().endswith(".pcc"))


with_pcc = [d for d in dirs if any(p.lower().endswith(".pcc") for p in files(d))]
ogl = [d for d in with_pcc if any(os.path.basename(p) == "OGL.txt" for p in files(d))]
isogl = [d for d in with_pcc if re.search(r"^ISOGL:YES", pcc_text(d), re.M)]
copyright_ = [d for d in with_pcc if re.search(r"^COPYRIGHT:", pcc_text(d), re.M)]
print("folders", len(dirs), "with_pcc", len(with_pcc), "ogl_txt", len(ogl), "isogl_yes", len(isogl),
      "copyright", len(copyright_))
