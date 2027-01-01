# Identities two or more books print, and those whose weight or price moves when the newest dated
# printing (BOOK_SOURCE_DATES in src/rules_core/sheet_rule.rs) answers instead of the first book id.
# Run from the repo root: python3 -I <this file> > moved.tsv
import glob, json, re, sys
src = open('src/rules_core/sheet_rule.rs').read()
table = src[src.index('const BOOK_SOURCE_DATES'):]
table = table[:table.index('];')]
dates = dict(re.findall(r'\("([a-z0-9_]+)", "(\d{4}-\d{2})"\)', table))
by = {}
for f in sorted(glob.glob('data/corpus/*/_settled/equipment.json')):
    book = f.split('/')[2]
    recs = json.load(open(f))['records']
    for key, e in recs.items():
        r = e['record']
        by.setdefault(r['identity'], []).append((book, r.get('weight_lbs'), r.get('cost_gp')))
shared = {i: v for i, v in by.items() if len({b for b, _, _ in v}) > 1}
moved = []
for i, v in sorted(shared.items()):
    old = v[0]  # first book id (books load in book-id order; one book's records keep bundle order)
    new = old
    for p in v[1:]:
        if (dates.get(p[0]) or '') > (dates.get(new[0]) or ''):
            new = p
    if (old[1], old[2]) != (new[1], new[2]):
        moved.append((i, old, new))
print(f'shared identities {len(shared)}; moved {len(moved)}', file=sys.stderr)
print('identity\told book\told lb\told gp\tnew book\tnew lb\tnew gp')
for i, o, n in moved:
    print('\t'.join(map(str, (i, *o, *n))))
