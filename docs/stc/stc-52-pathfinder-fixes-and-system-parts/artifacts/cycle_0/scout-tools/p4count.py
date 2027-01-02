import json,collections,sys,glob,math
def rows(t): return json.load(open(f'data/rules_tables/{t}.json'))['rows']
idx=rows('class_spell_levels/STATIC_CLASS_SPELL_LISTS'); arg=dict((a,b) for a,b in rows('advanced_race_guide/class_spell_levels/ARG_CLASS_SPELL_LEVELS'))
def cls(c):
    out={}
    for r in idx:
        if r['class_id']!=c: continue
        base=dict(map(tuple,rows(r['list'])))
        for k,v in list(base.items())+[(k,v) for k,v in arg.get(r['corpus_class_id'],[]) if k not in base]:
            out[k]=min(v,out.get(k,99))
    return out
desc={};book={}
for f in glob.glob('data/rules_tables/*/spell_list/SPELL_LIST.json'):
    for r in json.load(open(f))['rows']:
        if isinstance(r,dict):
            if not desc.get(r['key']): desc[r['key']]=r.get('description') or ''
            book.setdefault(r['key'],f.split('/')[2])
caps={'druid':6,'cleric':6,'warpriest':4,'shaman':6,'ranger':3,'paladin':3,'antipaladin':3}
for c,m in caps.items():
    l=cls('class:'+c); cnt=collections.Counter(l.values()); tot=sum(v for k,v in cnt.items() if k<=m)
    allm=max(l.values()) if l else 0
    print(c,'list',len(l),'by level',dict(sorted(cnt.items())),f'| levels 0-{m}:',tot)
l=cls('class:druid'); k=[x for x in l if l[x]<=6]
print('with text',sum(bool(desc.get(x)) for x in k),'chars',sum(len(desc.get(x,'')) for x in k),'longest name',max(k,key=len))
print('books of 0-6',collections.Counter(book.get(x,'?') for x in k).most_common(40))
