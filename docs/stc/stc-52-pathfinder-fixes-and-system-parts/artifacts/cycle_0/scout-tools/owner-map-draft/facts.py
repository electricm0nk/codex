import json,glob,sys,collections,os
import subprocess;R=subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True).stdout.strip()
sys.path[:0]=['.',R+'/scripts']
import owner_map as M, affected_tests as A
n=m=0;big=collections.Counter()
for f in glob.glob(R+'/data/sheet_rules/_vars/*.json'):
    d=json.load(open(f)); s={x.split(':')[0] for x in d['declared_by']}|{c['rule_id'].split(':')[0] for c in d['contributions']}
    n+=1; m+=len(s)>1; big[min(len(s),6)]+=1
print("vars",n,"from more than one book",m,sorted(big.items()))
for f in A.BROAD: print("BROAD",M.owner(f)[0],f)
fs=M.ls('-C',R,'ls-files','-z'); print("non-ascii",sum(not f.isascii() for f in fs), "odd", sum(('\n' in f or '"' in f) for f in fs))
