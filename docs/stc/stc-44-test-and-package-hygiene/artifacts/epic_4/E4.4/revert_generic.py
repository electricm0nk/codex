import re, subprocess, sys
NEW = re.compile(r"docs/stc/stc-(?=NN|N\b|\*|<|\{)")
OLD = re.compile(r"docs/(?:release/SD|stc/stc)-(?=NN|N\b|\*|<|\{)")
out = subprocess.run(["git","diff","--cached","-M","--name-status","HEAD"],capture_output=True,text=True).stdout
out += subprocess.run(["git","diff","-M","--name-status","HEAD"],capture_output=True,text=True).stdout
pairs = {}
for l in out.splitlines():
    f = l.split("\t")
    if f[0].startswith("R"): pairs[f[2]] = f[1]
    elif f[0] == "M": pairs[f[1]] = f[1]
fixed = files = 0
for new, old in sorted(pairs.items()):
    try: head = subprocess.run(["git","show",f"HEAD:{old}"],capture_output=True,check=True).stdout.decode()
    except Exception: continue
    try: cur = open(new, encoding="utf-8").read()
    except Exception: continue
    hl, cl = head.split("\n"), cur.split("\n")
    if len(hl) != len(cl): print("LINECOUNT", new); continue
    changed = False
    for i,(h,c) in enumerate(zip(hl,cl)):
        if not NEW.search(c): continue
        ho = [m.group() for m in OLD.finditer(h)]
        cm = list(NEW.finditer(c))
        if len(ho) != len(cm): print("MISMATCH", new, i+1); continue
        for m, tok in reversed(list(zip(cm, ho))):
            if tok != m.group():
                c = c[:m.start()] + tok + c[m.end():]; fixed += 1; changed = True
        cl[i] = c
    if changed:
        open(new,"w",encoding="utf-8").write("\n".join(cl)); files += 1
print("generic forms restored:", fixed, "in files:", files)
