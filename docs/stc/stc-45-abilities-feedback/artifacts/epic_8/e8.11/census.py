import json, glob, collections, sys
rows = collections.Counter(); cells = collections.Counter(); files=set()
for f in glob.glob('data/sheet_rules/**/*.json', recursive=True):
    try: d = json.load(open(f))
    except Exception: continue
    if not isinstance(d, list): continue
    for r in d:
        t = r.get('target') if isinstance(r, dict) else None
        if isinstance(t, dict) and 'SpellcastingLevels' in t:
            rows[(t['SpellcastingLevels'], f.split('/')[2], f.split('/')[3])] += 1; files.add(f)
        if isinstance(t, dict) and 'SpellCell' in t and not f.startswith('data/sheet_rules/starfinder'):
            cells[(t['SpellCell']['class'], f.split('/')[2], f.split('/')[3])] += 1
print('SpellcastingLevels rules', sum(rows.values()), 'in', len(files), 'files')
for k, v in sorted(rows.items()): print(' ', v, *k)
print('PF SpellCell rules (non-starfinder dirs)', sum(cells.values()))
for k, v in sorted(cells.items()): print(' ', v, *k)
