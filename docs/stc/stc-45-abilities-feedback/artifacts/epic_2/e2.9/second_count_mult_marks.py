# Second implementation of the repeatable-mark figure (prototype written before scripts/repeatable_mark_census.py): run from the repo root after eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)".
import json, os, sys, glob, re
root = os.environ['PCGEN_CORPUS_ROOT']
cache = {}
def line(path, n):
    if path not in cache:
        cache[path] = open(os.path.join(root, path), encoding='utf-8', errors='replace').read().split('\n')
    return cache[path][n-1]
def tok(l, name):
    v = None
    for t in l.split('\t'):
        t = t.strip()
        if t.startswith(name + ':'): v = t[len(name)+1:]
    return v
n=0; mult=0; stackyes=0; mism=0; stack_rep=0; ex=[]
for f in glob.glob('data/sheet_rules/*/*/*.json'):
    for r in json.load(open(f)):
        n+=1
        rows = r.get('provenance',{}).get('closure_rows',[])
        m = s = None
        for row in rows:
            p, _, ln = row.rpartition(':')
            try: l = line(p, int(ln))
            except Exception: continue
            mm = tok(l,'MULT'); ss = tok(l,'STACK')
            if mm is not None: m = mm.upper()=='YES'
            if ss is not None: s = ss.upper()=='YES'
        if m: mult+=1
        if s: stackyes+=1
        if m and s: stack_rep+=1
        if m and not r['repeatable']:
            mism+=1; ex.append(r['id'])
print('records',n,'mult',mult,'stack_yes',stackyes,'mult_and_stack',stack_rep,'mult_not_repeatable',mism)
print(ex[:10])
