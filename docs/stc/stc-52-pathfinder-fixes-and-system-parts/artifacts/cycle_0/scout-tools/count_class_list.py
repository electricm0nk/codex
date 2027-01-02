# usage: python3 count_list.py <class> <highest spell level>   (run from the repo root)
import json,sys,collections
R='data/rules_tables/'; rows=lambda p: json.load(open(R+p+'.json'))['rows']
c,top='class:'+sys.argv[1],int(sys.argv[2]); out={}
arg={r[0]:r[1] for r in rows('advanced_race_guide/class_spell_levels/ARG_CLASS_SPELL_LEVELS')}
for r in rows('class_spell_levels/STATIC_CLASS_SPELL_LISTS'):
    if r['class_id']!=c: continue
    own={}
    for k,v in rows(r['list'])+arg.get(r['corpus_class_id'],[]): own.setdefault(k,v)
    for k,v in own.items(): out[k]=min(v,out.get(k,99))
n=collections.Counter(out.values())
print(c,'total',len(out),'up to level',top,sum(v for k,v in n.items() if k<=top),dict(sorted(n.items())))
crb={r['key'] if isinstance(r,dict) else r[0] for r in rows('crb/spell_list/SPELL_LIST')}
print('of those up to',top,'in the Core Rulebook table:',sum(1 for k,v in out.items() if v<=top and k in crb))
