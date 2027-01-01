# Second implementation: bare Internal rows (row AND every .MOD row of its key carry only identity tokens) that an
# ABILITY:Internal|AUTOMATIC| token names; count the unresolved references (pre-change list) that name one.
import os,sys,json,collections
root,unres_path=sys.argv[1],sys.argv[2]
IDENT={'CATEGORY','KEY','TYPE','VISIBLE','OUTPUTNAME','SORTKEY','NAMEISPI','DESCISPI'}
ident=lambda k: k in IDENT or k.startswith('SOURCE')
auto=set(); plain={}; modbad=set()
for dp,dn,fn in os.walk(os.path.join(root,'pathfinder')):
    if '_pfs' in dp.split(os.sep): continue
    for f in fn:
        if not f.endswith('.lst'): continue
        for l in open(os.path.join(dp,f),errors='replace'):
            l=l.rstrip('\r\n')
            if not l.strip() or l.lstrip().startswith('#'): continue
            parts=[x.strip() for x in l.split('\t') if x.strip()]
            for t in parts[1:]:
                if t.startswith('ABILITY:'):
                    fs=t[8:].split('|')
                    if len(fs)>=3 and fs[0].strip().lower()=='internal' and fs[1].strip().upper()=='AUTOMATIC':
                        auto.update(x.strip().upper() for x in fs[2:] if not x.startswith(('PRE','!PRE')))
            if 'abilit' not in f: continue
            head=parts[0].strip(); ks=[t.split(':',1)[0] for t in parts[1:]]
            if head.upper().startswith('CATEGORY=INTERNAL|') and head.endswith('.MOD'):
                if not all(ident(k) for k in ks): modbad.add(head[len('CATEGORY=Internal|'):-4].strip().upper())
                continue
            if 'CATEGORY:Internal' not in parts[1:] or '.COPY' in head or head.endswith('.MOD'): continue
            key=next((t[4:].strip().upper() for t in parts[1:] if t.startswith('KEY:')), head.upper())
            plain.setdefault(key,[]).append(all(ident(k) for k in ks)); plain.setdefault(head.upper(),[]).append(all(ident(k) for k in ks))
refs=[u for u in json.load(open(unres_path)) if ': Internal|' in u]
hit=[u for u in refs if (lambda x: x in plain and all(plain[x]) and x in auto and x not in modbad)(u.split(': Internal|',1)[1].strip().upper())]
n=len(hit)
print(f'{n} of {len(refs)} Internal unresolved references (of {len(json.load(open(unres_path)))} total) name a bare AUTOMATIC-named row with no non-identity .MOD')
if len(sys.argv)>3:
    after=set(json.load(open(sys.argv[3]))); gone=set(refs)-after
    print('converter resolved', len([g for g in gone]), 'python only', sorted(set(hit)-gone), 'converter only', sorted(gone-set(hit)))
