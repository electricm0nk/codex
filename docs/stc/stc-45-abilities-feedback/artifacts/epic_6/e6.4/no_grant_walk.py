#!/usr/bin/env python3
"""Second implementation of the Starfinder choice census's grant walk (sf_creation.rs `root_of`).

Reads site ids on stdin (one per line, `<id>` or `<id> pool <pool>`), walks each record's
`granted_by`, every offer that lists it, every single-record pool line and every pool member list
(`_pool_members.json`), and prints `<site>\t<result>`: `no record grants it` when every record the
walk reaches is an ability, pool option, template or companion mod and none is a class, race, theme
or archetype; else what the walk reached. Reads only data/starfinder-1e/sheet_rules.
"""
import collections, glob, json, sys

ROOT = 'data/starfinder-1e/sheet_rules'
rules = {}
for f in glob.glob(ROOT + '/*/*/*.json'):
    try:
        d = json.load(open(f))
    except Exception:
        continue
    if isinstance(d, list):
        for r in d:
            if isinstance(r, dict) and 'id' in r:
                rules[r['id']] = r
base = lambda i: i.split('#')[0]
kind = lambda i: i.split(':')[1] if i.count(':') >= 2 else ''
def selects(offer, r):
    fr = offer.get('from')
    if '#' in r['id'] or not (isinstance(fr, dict) and 'Rules' in fr):
        return False
    p, tags = fr['Rules']['pool'], fr['Rules'].get('tags') or []
    return r.get('pool') == p and (not tags or any(t.lower() == x.lower() for t in tags for x in (r.get('tags') or [])))
def find(k, name):
    hits = sorted(i for i in rules if kind(i) == k and i.split(':', 2)[2] == name)
    return hits[0] if hits else None
choosers = collections.defaultdict(set)
lines_of = collections.defaultdict(list)
for cid, c in rules.items():
    t = c.get('target')
    if isinstance(t, dict) and 'Pool' in t:
        lines_of[t['Pool']].append(cid)
        rec = find('ability', t['Pool']) or find('pool_option', t['Pool'])
        if rec:
            choosers[rec].add(cid)
    o = c.get('offers')
    if o and o.get('id') == cid:
        for m in rules.values():
            if selects(o, m):
                choosers[m['id']].add(cid)
for pool, lst in json.load(open(ROOT + '/_pool_members.json')).items():
    if not lines_of.get(pool):
        continue
    for m in rules.values():
        if '#' not in m['id'] and (m['id'] in lst['rules'] or (m.get('pool') == lst['member_pool'] and any(t.lower() == x.lower() for t in lst['any_tags'] for x in (m.get('tags') or [])))):
            choosers[m['id']].update(lines_of[pool])
def walk(start):
    queue, seen, other = collections.deque([base(start)]), set(), False
    while queue:
        i = base(queue.popleft())
        if i in seen:
            continue
        seen.add(i)
        r = rules.get(i)
        if r is None:
            continue
        k = kind(i)
        if k in ('class', 'race'):
            return f'{k} {i}'
        tags = r.get('tags') or []
        if k == 'ability' and r.get('pool') == 'theme' and 'Theme Selection' in tags:
            return f'theme {i}'
        if k == 'ability' and r.get('pool') == 'archetype' and 'Archetype' in tags:
            return f'archetype {i}'
        if k not in ('ability', 'pool_option', 'template', 'companion_mod'):
            other = True
        for g in r.get('granted_by') or []:
            by = g['by']
            if 'Class' in by:
                c = find('class', by['Class']['id'])
                if c: queue.append(c)
            elif 'Race' in by:
                queue.append(by['Race'])
            elif 'Rule' in by or 'Choice' in by:
                queue.append(by.get('Rule') or by.get('Choice'))
        queue.extend(choosers.get(i, ()))
    return 'reached another kind' if other else 'no record grants it'
for line in sys.stdin:
    site = line.strip()
    if site:
        print(f"{site}\t{walk(site.split(' ')[0])}")
