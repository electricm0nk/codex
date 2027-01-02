"""Count the rule kinds of the sheet-rule language: in the schema, and used in a set of rule files.
usage: kinds.py schema | use <dir>... """
import json,sys,os,collections
S='schemas/rules/sheet_rule.schema.json'
d=json.load(open(S)); defs=d.get('$defs') or d.get('definitions')
def names(s):
    v=[]
    for o in s.get('oneOf',s.get('anyOf',[])):
        v+= o.get('enum') or ([o['const']] if 'const' in o else o.get('required') or ['?'])
    return v+s.get('enum',[])
enums={n:names(s) for n,s in defs.items() if names(s)}
enums['$fields:SheetRule']=list(d['properties'])
if sys.argv[1]=='schema':
    t=0
    for n,v in sorted(enums.items()): t+=len(v); print(n,len(v),' '.join(v))
    print('enums',len(enums)-1,'variants',t-len(d['properties']),'fields',len(d['properties']))
    sys.exit()
# typed walk: follow the schema so that equal variant names in two enums stay apart
use=collections.Counter(); nf=nr=0
def deref(s):
    while True:
        r=s.get('$ref') or (s.get('allOf') or [{}])[0].get('$ref')
        if not r: return s,None
        n=r.split('/')[-1]
        return defs[n],n
def walk(s,v,name=None):
    if v is None: return
    n=None
    if '$ref' in s or 'allOf' in s: s,n=deref(s)
    if n in enums:
        k=v if isinstance(v,str) else (next(iter(v)) if isinstance(v,dict) and v else None)
        use[(n,k)]+=1
        if isinstance(v,dict):
            for o in s.get('oneOf',s.get('anyOf',[])):
                if k in o.get('properties',{}): walk(o['properties'][k],v[k])
        return
    if 'anyOf' in s or 'oneOf' in s:
        for o in s.get('anyOf',s.get('oneOf',[])):
            if o.get('type')=='null':
                if v is None: return
                continue
            return walk(o,v)
    if isinstance(v,list):
        it=s.get('items') or s.get('prefixItems')
        pf=s.get('prefixItems')
        if isinstance(it,list): pf=it
        for i,x in enumerate(v):
            sub=pf[i] if pf and i<len(pf) else (s.get('items') if isinstance(s.get('items'),dict) else None)
            if sub: walk(sub,x)
    elif isinstance(v,dict):
        for k,x in v.items():
            if k in s.get('properties',{}): walk(s['properties'][k],x)
top=d
for a in sys.argv[2:]:
    for r,ds,fs in os.walk(a):
        ds[:]=[x for x in ds if not x.startswith('_')]
        for f in fs:
            if f.endswith('.json') and not f.startswith('_'):
                nf+=1
                for rule in json.load(open(os.path.join(r,f))):
                    nr+=1
                    for k in rule: use[('$fields:SheetRule',k)]+=1
                    walk(top,rule)
print('files',nf,'rules',nr)
tot=sum(len(v) for n,v in enums.items() if n[0]!='$')
print('variants used',sum(1 for n,k in use if n[0]!='$'),'of',tot)
for n,v in sorted(enums.items()):
    print(n,' '.join(f'{k}={use.get((n,k),0)}' for k in v))
bad=[x for x in use if x[1] not in enums[x[0]]]
print('unknown',bad)
