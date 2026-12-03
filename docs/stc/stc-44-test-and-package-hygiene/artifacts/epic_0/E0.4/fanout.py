import subprocess,sys,os,re,collections
stems=[os.path.splitext(os.path.basename(l.strip()))[0] for l in open(sys.argv[1]) if l.strip()]
files=subprocess.run(['git','ls-files'],capture_output=True,text=True).stdout.split('\n')
files=[f for f in files if f and not f.startswith('docs/') and not f.endswith('.md')]
pat=re.compile(r'\b('+'|'.join(map(re.escape,sorted(set(stems),key=len,reverse=True)))+r')\b')
refs=collections.Counter(); edits=set(); lines=0
for f in files:
    try: t=open(f,encoding='utf-8').read()
    except Exception: continue
    hit=False
    for m in pat.finditer(t):
        refs[m.group(1)]+=1; lines+=1; hit=True
    if hit: edits.add(f)
print('stems',len(set(stems)),'stems_referenced',len(refs),'reference_occurrences',lines,'files_to_edit',len(edits))
