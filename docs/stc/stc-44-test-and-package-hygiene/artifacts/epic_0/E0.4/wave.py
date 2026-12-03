# Trial of one scripted rename wave: map -> git mv -> rewrite references. Names are mechanical placeholders.
import subprocess,sys,os,re
paths=[l.strip() for l in open(sys.argv[1]) if l.strip()]
taken=set(subprocess.run(['git','ls-files'],capture_output=True,text=True).stdout.split('\n'))
mp={}
for p in paths:
    d,b=os.path.split(p); stem,ext=os.path.splitext(b)
    new=re.sub(r'(^|[_-])sd[0-9]+(?=[_-]|$)','',stem,flags=re.I).strip('_-') or 'unnamed'
    cand=new; i=2
    while os.path.join(d,cand+ext) in taken or cand in mp.values(): cand=f'{new}_{i}'; i+=1
    mp[stem]=cand; taken.add(os.path.join(d,cand+ext))
    subprocess.run(['git','mv',p,os.path.join(d,cand+ext)],check=True)
with open('map.tsv','w') as f:
    for a,b in mp.items(): f.write(f'{a}\t{b}\n')
pat=re.compile(r'\b('+'|'.join(map(re.escape,sorted(mp,key=len,reverse=True)))+r')\b')
files=[f for f in subprocess.run(['git','ls-files'],capture_output=True,text=True).stdout.split('\n') if f and not f.startswith('docs/') and not f.endswith('.md')]
n=0
for f in files:
    try: t=open(f,encoding='utf-8').read()
    except Exception: continue
    u=pat.sub(lambda m: mp[m.group(1)],t)
    if u!=t: open(f,'w',encoding='utf-8').write(u); n+=1
print('renamed',len(mp),'files_rewritten',n)
