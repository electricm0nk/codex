import subprocess,sys,tomllib
from collections import Counter
import os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))  # run from the repo root
import owner_map as M
import subprocess;R=subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True).stdout.strip()
log=subprocess.run(["git","-c","diff.renameLimit=0","-C",R,"log","--since=2026-12-01T00:00:00Z","--until=2027-01-02T00:00:00Z","--no-merges","--no-renames","--format=\x01%h","--name-only"],capture_output=True,text=True).stdout
COLL={"docs/testing/test-inventory.md","docs/testing/test-inventory.tsv","docs/testing/ui-smoke-inventory.md","apps/desktop/scripts/ui-smoke/spec.json"}
MERGE={'converter':'data-line','pf1e-join':'data-line','pf1e-book':'data-line'}
kind={p["name"].split(":")[0]:p["kind"] for p in M.MAP}
a=Counter();b=Counter();sh=Counter();pair=Counter();n=0;shf=Counter();code=0;hub=0
cache={}
def own(f):
    if f not in cache: cache[f]=M.owner(f)[0]
    return cache[f]

def g(f):
    k=own(f).split(":")[0]; return MERGE.get(k,k)
c=Counter();one=Counter();N=0
for blk in log.split("\x01")[1:]:
    fs=[x for x in blk.split("\n")[1:] if x]
    if not {own(f) for f in fs}-{"records"}: continue
    N+=1
    o={g(f) for f in fs if f not in COLL}-{"records"}
    c[len(o)]+=1
    for x in o: one[x]+=1
print("data-line merged:",N,sorted(c.items())); print("commits touching",one.most_common())
