import json,os,sys,collections
out=[]
def walk(x,f,rec,path):
    if isinstance(x,dict):
        a=x.get("AtLeast")
        if isinstance(a,dict) and a.get("n",0)>=1 and len(a.get("of",[]))<a["n"]:
            out.append((f,rec,path,a))
        for k,v in x.items(): walk(v,f,rec,path+[k])
    elif isinstance(x,list):
        for i,v in enumerate(x): walk(v,f,rec if len(path) else (v.get('id') if isinstance(v,dict) else rec),path+[str(i)])
for d,_,fs in os.walk(sys.argv[1]):
    for n in fs:
        if n.endswith(".json"): walk(json.load(open(os.path.join(d,n))),os.path.join(d,n),None,[])
out.sort(key=lambda t:(t[0],t[2]))
print(len(out),"gates",len({o[0] for o in out}),"paths",len({os.path.basename(o[0]) for o in out}),"basenames", sum(o[3]['n']>=2 for o in out),"n>=2")
c=collections.Counter((a["n"],len(a["of"]),tuple(next(iter(t)) if isinstance(t,dict) else t for t in a["of"])) for _,_,_,a in out)
for k,v in c.most_common(): print(v,k)
for f,r,p,a in out: print(f[len(sys.argv[1])+1:],'|',r,'|','/'.join(p),'|',json.dumps(a))
