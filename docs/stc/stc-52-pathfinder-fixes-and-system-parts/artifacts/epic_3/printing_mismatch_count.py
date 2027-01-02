"""Feats a gate names by a printing the app does not hold. Run from the repo root.

Repeats the printing rule of `SheetRulePackage::find` over `data/sheet_rules/*/feat`.
"""
import collections
import glob
import json
import re

src = open('src/rules_core/sheet_rule.rs').read()
table = src[src.index('const BOOK_SOURCE_DATES'):src.index('END GENERATED book_registry book_source_dates')]
dates = dict(re.findall(r'\("([a-z0-9_]+)", "(\d{4}-\d+)"\)', table))
feats = collections.defaultdict(list)
for path in glob.glob('data/sheet_rules/*/feat/*.json'):
    book, _, name = path.split('/')[-3:]
    feats[name[:-5]].append(book)


def find(slug):
    books = sorted(feats[slug])
    if 'core_rulebook' in books:
        return 'core_rulebook'
    dated = [b for b in books if b in dates]
    newest = max((dates[b] for b in dated), default=None)
    return min((b for b in dated if dates[b] == newest), default=books[0])


bad = collections.defaultdict(set)


def walk(node, feat):
    if isinstance(node, dict):
        what = (node.get('Holds') or {}).get('what')
        rule = what.get('Rule', '') if isinstance(what, dict) else ''
        if ':feat:' in rule:
            book, _, slug = rule.split(':', 2)
            if slug in feats and find(slug) != book:
                bad[(slug, book, find(slug))].add(feat)
    for child in node.values() if isinstance(node, dict) else node if isinstance(node, list) else ():
        walk(child, feat)


for slug in list(feats):
    for record in json.load(open(f'data/sheet_rules/{find(slug)}/feat/{slug}.json')):
        walk(record.get('applies'), slug)
print(len(bad), 'feats named by another printing;', len(set().union(*bad.values())), 'feats whose own gate names one')
for key, users in sorted(bad.items()):
    print(*key, len(users), sorted(users)[:4])
