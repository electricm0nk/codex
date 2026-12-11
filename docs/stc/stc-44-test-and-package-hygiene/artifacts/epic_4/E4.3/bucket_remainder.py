import sys,collections
rows=[l.rstrip('\n').split('\t') for l in open(sys.argv[1])]
def bucket(p,line,cls,m):
    try: txt=open(p).read().split('\n')[int(line)-1] if int(line)>0 else ''
    except Exception: txt=''
    if 'STC-CODEX-SD-16' in txt: return 'W1 update-contract tranche_id const STC-CODEX-SD-16'
    if p.startswith('schemas/rules/'): return 'W2 generated rule schemas: descriptions copied from Rust doc comments'
    if p.startswith('schemas/'): return 'W1b update/channel schema descriptions'
    if 'codex-tranche-2' in txt or 'tranche-2.5' in txt or 'tranche-2-5' in txt or 'sd-16-e8' in txt.lower(): return 'W3 tranche ids and GitHub labels in release/feedback data'
    if p.startswith('.github/'): return 'G .github rulesets and workflows naming real branches'
    if p.startswith('data/'): return 'D data/ corpus provenance notes (generated + post-hoc edited corpus)'
    if 'programs/codex/requirements' in txt: return 'P fixture provenance= paths to old requirement documents'
    if p.startswith('tests/fixtures/') or '/fixtures' in p: return 'F other fixture data'
    if p=='apps/desktop/scripts/ui-smoke/spec.json': return 'U ui-smoke spec expectations'
    if p.startswith(('scripts/tests/test_identifier','apps/desktop/src/feedback/docCommentHygiene')) or 'identifier-discipline' in p or 'package_name_guard' in p: return 'A detector tests whose inputs are package names'
    if cls in ('other_identifier','file_or_folder_name'): return 'M guard misclassification or name'
    return 'S prose in code strings (messages, labels, notes)'
c=collections.Counter(); out=open(sys.argv[2],'w')
for r in rows:
    b=bucket(*r); c[b]+=1; out.write('\t'.join(r+[b])+'\n')
for k,v in sorted(c.items()): print(v,k,sep='\t')
print(sum(c.values()),'total',sep='\t')
