"""DRAFT: share of rules whose every kind the pack language says today, by the draft verdicts. usage: cover.py <dir>..."""
import json,sys,os,collections
YES={
'Expr':'Const AbilityMod AbilityScore Size BaseSize SizeMod HitDice ChallengeRating BaseAttack BaseSave SkillRanks SkillTotal Speed Var Sum Mul Div Min Max Floor Ceil KeyAbilityMod',
'Applies':'Always Never Compare',
'BonusTarget':'Ac Attack Hp Initiative Cmb Cmd Dr Ability Skill Save BaseSave BaseAttack Eac Kac Stamina Resolve Speed Vision SpellCell SpellsKnown Pool Other',
'Effect':'','SheetValue':'Number Dice Text','StackMode':'Stack','Granter':'Choice',
'OptionSet':'Schools Deities Domains Equipment Skills Weapons Spells Languages Templates Classes Races'}
exec(open(os.path.join(os.path.dirname(__file__),'kinds.py')).read().split("# typed walk")[0].replace("if sys.argv[1]=='schema'","if False"))
E0={e:set(v.split()) for e,v in YES.items()}
for e in E0:
    assert E0[e]<=set(enums[e]),(e,E0[e]-set(enums[e]))
print('draft verdicts',{e:(len(E0[e]),len(enums[e])) for e in E0},sum(map(len,E0.values())),sum(len(enums[e]) for e in E0))
body=open(os.path.join(os.path.dirname(__file__),'kinds.py')).read().split("# typed walk")[1].split("top=d")[0]
use=collections.Counter();exec("#"+body)
n=full=textonly=0;why=collections.Counter();only=collections.Counter()
for a in sys.argv[1:]:
    for r,ds,fs in os.walk(a):
        ds[:]=[x for x in ds if x[0]!='_']
        for f in fs:
            if not f.endswith('.json') or f[0]=='_': continue
            for rule in json.load(open(os.path.join(r,f))):
                n+=1;use.clear();walk(d,rule)
                miss={f'{e}.{k}' for e,k in use if e in E0 and k not in E0[e]}
                if not miss: full+=1
                for m in miss: why[m]+=1
                if len(miss)==1: only[next(iter(miss))]+=1
print('rules',n,'all kinds yes',full,f'{100*full/n:.1f}%')
print('kinds that block, by rules',why.most_common(14));print('sole blocker',only.most_common(8))
