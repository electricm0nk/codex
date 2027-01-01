"""Walk of card-plan.json: two cards that are not Done and share an owned file need a wait between them.

Usage: python3 wait_check.py <Done card ids...>  (exit 1 when a pair has no wait). The landing-order files
(the test inventory, decisions.md, progress.md) are left out, as decisions.md D-20 says.
"""
import json,itertools,sys
d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))
cs={c['id']:c for e in d['epics'] for c in e['cards']}
done=set(sys.argv[1:])
opn=[c for c in cs if c not in done]
skip=('docs/testing/test-inventory','docs/stc/stc-51-ui-testing-fixes/decisions.md','docs/stc/stc-51-ui-testing-fixes/progress.md')
def files(c): return [f.split(' (')[0] for f in cs[c]['owned_files'] if not f.startswith(skip)]
def reach(a,b,seen=None):
    seen=seen or set()
    for x in cs[a]['depends_on']:
        if x==b or (x not in seen and not seen.add(x) and reach(x,b,seen)): return True
    return False
def share(a,b):
    return [f for f in files(a) for g in files(b) if f==g or (f.endswith('/') and g.startswith(f)) or (g.endswith('/') and f.startswith(g))]
bad=0;pairs=0
for a,b in itertools.combinations(opn,2):
    s=share(a,b)
    if s:
        pairs+=1
        if not(reach(a,b) or reach(b,a)): bad+=1; print('NO WAIT',a,b,s)
print(len(opn),'open cards;',pairs,'pairs share a file;',bad,'without a wait')
sys.exit(1 if bad else 0)
