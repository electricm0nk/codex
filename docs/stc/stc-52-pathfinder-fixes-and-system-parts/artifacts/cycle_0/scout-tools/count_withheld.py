import json,re,glob,os,collections,sys
R=sys.argv[1]
idx=json.load(open(f'{R}/data/rules_tables/monster_chassis/MONSTER_BOOKS.json'))['rows']
best={}
rows=0
for b in idx:
    if not b['monsters']: print('no table:',b); continue
    db=b['monsters'].split('/')[0]
    p=f"{R}/data/rules_tables/{b['monsters']}.json"
    for m in json.load(open(p))['rows']:
        rows+=1
        k=m['key'].lower()
        if k not in best or best[k][0]>db: best[k]=(db,m,b['corpus_book'])
slug=lambda s:'_'.join(re.findall(r'[a-z0-9]+',re.sub(r'[^\x00-\x7f]',' ',s).lower()))
facts=set()
for kind in('monster','race'):
    for f in glob.glob(f'{R}/data/sheet_rules/*/{kind}/*.json'):
        if '"RacialHitDice"' in open(f).read(): facts.add(os.path.basename(f)[:-5])
c=collections.Counter(); books=collections.Counter(); ex=collections.defaultdict(list)
for k,(db,m,cb) in best.items():
    walk=any(s['mode'].lower()=='walk' for s in m.get('speeds',[]))
    r='no RacialHitDice fact' if slug(k) not in facts else 'no Walk speed' if not walk else 'offered or other'
    c[r]+=1; ex[r].append(m['key'])
    if r!='offered or other': books[cb]+=1
print('table rows',rows,'distinct keys',len(best),dict(c)); print({k:v[:12] for k,v in ex.items()}); print(len(books))
races=set()
for f in glob.glob(f'{R}/data/corpus/*/race/**/*.json',recursive=True):
    try: d=json.load(open(f))
    except Exception: continue
    k=d.get('key') or d.get('name') or (d.get('data') or {}).get('key'); 
    if k: races.add(k.lower())
n=[k for r in ex if r!='offered or other' for k in ex[r]]
print('race corpus keys',len(races),'of withheld candidates also a race key:',[k for k in n if k.lower() in races]); print('withheld after removing race keys', len([k for k in n if k.lower() not in races]))
