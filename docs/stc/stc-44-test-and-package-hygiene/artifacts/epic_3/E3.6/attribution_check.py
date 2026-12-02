# second implementation: is each timed test's fn defined in the file build_inventory attributes it to,
# and, when not, is it defined in some other file (= a misattribution)?
import gzip, re, importlib.util, subprocess
from collections import defaultdict
spec=importlib.util.spec_from_file_location('b','docs/stc/stc-44-test-and-package-hygiene/artifacts/epic_3/E3.6/build_inventory.py'); b=importlib.util.module_from_spec(spec); spec.loader.exec_module(b)
base='e301d33e69'
v={r['path'] for r in b.tsv(b.A3/'verdicts.tsv')}
defs=defaultdict(set)
for l in subprocess.run(['git','grep','-h','-n','-E',r'fn\s+[a-z0-9_]+',base,'--','*.rs'],capture_output=True,text=True).stdout.splitlines(): pass
out=subprocess.run(['git','grep','-E',r'fn\s+[A-Za-z0-9_]+',base,'--','*.rs'],capture_output=True,text=True).stdout
for l in out.splitlines():
  _,f,rest=l.split(':',2)
  for n in re.findall(r'fn\s+([A-Za-z0-9_]+)',rest): defs[n].add(f)
ok=mis=unk=0; ex=[]
for ws,dirs in (('root',['','crates/codex-ingest/']),('desktop',['apps/desktop/src-tauri/'])):
  for line in gzip.open(b.A0/f'local-{ws}-cold.tsv.gz','rt'):
    s,t,st,sec=(line.rstrip('\n').split('\t')+['']*3)[:4]
    if not sec: continue
    f=b.resolve(s,t,dirs,v); n=t.split('::')[-1].split(' - ')[0]
    if f in defs.get(n,()): ok+=1
    elif defs.get(n): mis+=1; ex.append((f,t,sorted(defs[n])[:2]))
    else: unk+=1
print('timed tests',ok+mis+unk,'fn defined in attributed file',ok,'defined only elsewhere',mis,'defined nowhere by name (macro-made)',unk)
for e in ex: print('MIS',e)
