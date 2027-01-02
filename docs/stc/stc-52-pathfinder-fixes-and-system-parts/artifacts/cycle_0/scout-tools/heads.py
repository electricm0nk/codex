"""Token types per parked system against the converter's mapping table. usage: heads.py <system or corpus dir>... """
import json,os,sys,collections
D=json.load(open('data/token_mapping/mapping-table.v1.json'));cov={}
for r in D['rows']:
    cov[r['token_type']]=r
    for h in r.get('covers_token_heads') or []: cov.setdefault(h,r)
def head(k,v):
    k=k.strip()
    if k.startswith('!PRE'): return '!PRE*'
    if k=='BONUS':
        return 'BONUS:'+v.split('|')[0].split('=')[0].strip()
    return k
def mapped(h):
    if h=='!PRE*': return True
    if h.startswith('BONUS:WEAPONPROF'): return True
    if h in('BONUS:SPELLCASTMULT',): return True
    return h in cov or any(h in [p.strip().split(' ')[0].rstrip(':') for p in t.split('/')] for t in cov)
per=[]
for d in sys.argv[1:]:
    c=collections.Counter();n=0
    for r,_,fs in os.walk(d):
        for f in fs:
            if f in('book.json','LICENSE.json') or not f.endswith('.json'): continue
            try:x=json.load(open(os.path.join(r,f)))
            except Exception:continue
            if not isinstance(x,dict) or 'data' not in x: continue
            n+=1
            for t in x['data'].get('raw_tokens') or []: c[head(t['key'],str(t.get('value') or ''))]+=1
    per.append(set(c))
    un=[(h,c[h]) for h in c if not mapped(h)]; un.sort(key=lambda a:-a[1])
    print(d,'records',n,'token types',len(c),'tokens',sum(c.values()),'no row',len(un),sum(x[1] for x in un),un[:12])
u=set().union(*per)
print('union',len(u),'in all',len(set.intersection(*per)),'in one only',sum(sum(h in p for p in per)==1 for h in u))
