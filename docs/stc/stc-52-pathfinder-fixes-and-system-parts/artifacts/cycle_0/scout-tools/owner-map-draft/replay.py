import subprocess,sys,tomllib
from collections import Counter
import os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))  # run from the repo root
import owner_map as M
import subprocess;R=subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True).stdout.strip()
log=subprocess.run(["git","-c","diff.renameLimit=0","-C",R,"log","--since=2026-12-01T00:00:00Z","--until=2027-01-02T00:00:00Z","--no-merges","--no-renames","--format=\x01%h","--name-only"],capture_output=True,text=True).stdout
COLL={"docs/testing/test-inventory.md","docs/testing/test-inventory.tsv","docs/testing/ui-smoke-inventory.md","apps/desktop/scripts/ui-smoke/spec.json"}
kind={p["name"].split(":")[0]:p["kind"] for p in M.MAP}
a=Counter();b=Counter();sh=Counter();pair=Counter();n=0;shf=Counter();code=0;hub=0
cache={}
def own(f):
    if f not in cache: cache[f]=M.owner(f)[0]
    return cache[f]
for blk in log.split("\x01")[1:]:
    fs=[x for x in blk.split("\n")[1:] if x]; 
    o={own(f) for f in fs}-{"records"}
    if not o: continue
    n+=1; a[min(len(o),5)]+=1
    o2={own(f) for f in fs if f not in COLL}-{"records"}
    parts={x for x in o2 if kind.get(x.split(":")[0])=="part"}
    b[min(len(o2),5)]+=1
    sh[(min(len(parts),4), any(kind.get(x.split(":")[0])=="shared" for x in o2))]+=1
    for x in {y.split(":")[0] for y in o2}:
        for y in {y.split(":")[0] for y in o2}:
            if x<y: pair[(x,y)]+=1
    for f in fs:
        if kind.get(own(f).split(":")[0])=="shared": shf[f]+=1
print("commits with a non-record file",n); print("parts per commit",sorted(a.items())); print("without 4 list files",sorted(b.items()))
print("(number of 'part' parts, touches shared)",sorted(sh.items())); print(pair.most_common(14)); 
for f,c in shf.most_common(28): print(c,f)
from collections import Counter
t=Counter()
for l in open(R+'/docs/testing/test-inventory.tsv').read().splitlines()[1:]: t[own(l.split('\t')[0]).split(':')[0]]+=1
print("test files per part",t.most_common())
CA={"apps/desktop/src/**","apps/desktop/src-tauri/src/**","src/rules_core/**","tests/**","scripts/**","*","docs/*"}
c=Counter()
for f in M.ls("-C",R,"ls-files","-z"):
    g=M.owner(f)[1]
    if g in CA: c[g]+=1
print("by catch-all",c,sum(c.values()))
