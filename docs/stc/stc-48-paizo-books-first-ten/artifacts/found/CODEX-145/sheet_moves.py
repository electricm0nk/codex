# Run from the repo root: python3 -I <this file>. Identities of the desktop sheet corpus
# (add_what_a_character_can_hold) whose record changes: first printing met (Core Rulebook, then by
# book name) -> newest dated printing; fixture names and "Shield (" names skipped, as the function does.
import glob, json, re
src = open('src/rules_core/sheet_rule.rs').read()
table = src[src.index('const BOOK_SOURCE_DATES'):]
dates = dict(re.findall(r'\("([a-z0-9_]+)", "(\d{4}-\d{2})"\)', table[:table.index('];')]))
fixture = json.load(open('apps/desktop/src-tauri/resources/corpus_fixtures/_settled/equipment.json'))['records'].values()
named = {r['record'][k] for r in fixture for k in ('identity', 'name')}
books = sorted(glob.glob('data/corpus/*/_settled/equipment.json'), key=lambda f: (f.split('/')[2] != 'core_rulebook', f))
first, newest = {}, {}
for f in books:
    book = f.split('/')[2]
    for e in json.load(open(f))['records'].values():
        r = e['record']
        if r['name'].startswith('Shield (') or r['identity'] in named:
            continue
        v = (book, r.get('weight_lbs'), r.get('cost_gp'))
        first.setdefault(r['identity'], v)
        held = newest.setdefault(r['identity'], v)
        if (dates.get(book) or '') > (dates.get(held[0]) or ''):
            newest[r['identity']] = v
moved = [i for i in first if first[i][1:] != newest[i][1:]]
print('identities', len(first), 'records change', sum(first[i] != newest[i] for i in first), 'weight or price moves', len(moved))
