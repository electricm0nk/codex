import os,sys
d=sys.argv[1]; t={}
for r,_,fs in os.walk(d):
    for f in fs:
        e=os.path.splitext(f)[1]; t[e]=t.get(e,0)+os.path.getsize(os.path.join(r,f))
print(' '.join(f'{k}={v}' for k,v in sorted(t.items())), 'total=',sum(t.values()))
