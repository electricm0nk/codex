import json,os,sys
g=0;fs=set()
def walk(x,f):
    global g
    if isinstance(x,dict):
        a=x.get('AtLeast')
        if isinstance(a,dict) and a['n']>=2 and len(a['of'])>=a['n'] and any(isinstance(t,dict) and 'RuleTag' in t.get('Holds',{}).get('what',{}) for t in a['of']):
            g+=1;fs.add(f)
        for v in x.values(): walk(v,f)
    elif isinstance(x,list):
        for v in x: walk(v,f)
for d,_,ff in os.walk(sys.argv[1]):
    for n in ff:
        if n.endswith('.json'): p=os.path.join(d,n); walk(json.load(open(p)),p)
print(g,'gates',len(fs),'files')
