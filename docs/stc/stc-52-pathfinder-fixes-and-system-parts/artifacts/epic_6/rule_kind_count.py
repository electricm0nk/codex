"""Count what the pack language cannot say, and what the sheet-rule language cannot say.

The verdicts are in rule-kinds.tsv beside this file, written by hand. This script owns the counts in it.
  --check       every kind and shape has one row, every `yes` names a place that exists, every `change` and `no`
                names one of the list below, and every count equals a fresh walk. Exit 0 or 1.
  --selftest    --check's rules fail on a file with one row deleted, and on five other broken files.
  --write       put the fresh counts in the file (the verdicts stay as they are).
  --gaslight    the 30 records read by hand.
  --tables      the summary tables of language-count.md.
  --pick        the 10 `yes` rows of the seed; --examples DIR writes one small pack per `yes` row of a kind,
                with the character and the rows the engine must give, and the packs of TRIES (`try.<name>`).
Run from the root of the repo. The third sample is private: found by its two files, counted only. Where it is not
on the host, its counts are not compared and the script says so.
"""
import collections, csv, glob, json, os, random, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
TSV = os.path.join(HERE, 'rule-kinds.tsv')
SCHEMA = 'schemas/rules/sheet_rule.schema.json'
PACKS = 'docs/packs/schema'
ALL, SMALL, PARKED = 'data/sheet_rules', 'data/sheet_rules/qadira_gateway_to_the_east', 'data/pcgen-systems'
COLUMNS = ['enum', 'kind', 'uses_all_pathfinder', 'uses_small_book', 'parked_token_types', 'third_sample', 'verdict', 'how', 'prints']
SEED = 52

# What would have to be added. G = to the pack language, S = to the sheet-rule language, P = a whole part that is missing.
CHANGES = {
    'G1': 'conditions joined with and / or / not / at least N; "holds record X"; a condition in words that prints',
    'G2': 'a record gives or takes away other records and facts, and their effects count',
    'G3': 'levels: total and per class, points spent per level, growth and new picks after creation',
    'G4': 'bonus types with a stacking rule per type',
    'G5': 'an effect on the thing the player picked, or on a group of values',
    'G6': 'an effect or a condition on a field of one carried thing',
    'G8': 'a requirement on a record; picks with a filter; a pick count that is a formula; counts of held records; either-or pick sets',
    'G9': "a computed number on a record's own line or inside its words; the name of a pick in words",
    'G10': 'dice whose count is a formula, and steps of die size',
    'G11': 'a write-in box that belongs to one record',
    'G12': 'a number or a switch the player sets during play',
    'G13': 'a printed note on a number',
    'G14': 'names with any letter or sign inside a formula',
    'S1': 'abilities, saves and games named by data, not by a fixed list in Rust',
    'S2': 'a value with a current side and a maximum, or a switch, set during play',
    'S3': 'set, cap and minimum on a whole total',
    'S4': 'fields of a free record, and a formula that reads a field of a worn or picked record',
    'S5': 'a table as data',
    'S6': 'either-or pick sets, and picks made again in play',
}
PARTS = {
    'P-creature': ('pack', 'a second creature with its own values'),
    'P-steps': ('sheet rule', 'creation screens as data'),
    'P-layout': ('sheet rule', 'the printed sheet as data'),
    'P-form': ('sheet rule', "a filled PDF form as data"),
    'P-slots': ('sheet rule', 'containers with a number of slots'),
}

# Token type of the parked systems -> the kinds it becomes, read from data/token_mapping/mapping-table.v1.json.
HEADS = {k: v.split() for k, v in {
    '!PRE*': 'Applies.Not', 'PREMULT': 'Applies.All Applies.AtLeast',
    'PREABILITY': 'Applies.Holds Holdable.Rule Holdable.RuleTag', 'PRESUBCLASS': 'Applies.Holds Holdable.Rule',
    'PREDOMAIN': 'Applies.Holds Holdable.Rule', 'PRETEMPLATE': 'Applies.Holds Holdable.Template',
    'PRESPELL': 'Applies.Holds Holdable.Spell', 'PRERACE': 'Applies.Holds Holdable.Race Holdable.RaceType Holdable.RaceSubtype',
    'PREALIGN': 'Applies.Holds Holdable.Alignment', 'PREDEITY': 'Applies.Holds Holdable.Deity DeityRef.Any DeityRef.Named',
    'PRECSKILL': 'Applies.Holds Holdable.ClassSkill', 'PREWEAPONPROF': 'Applies.Holds Holdable.Proficiency ProfRef.Weapon ProfRef.WeaponTag',
    'PREPROFWITHARMOR': 'Applies.Holds Holdable.Proficiency ProfRef.ArmorGroup', 'PRELANG': 'Applies.Holds Holdable.Language',
    'PREMOVE': 'Applies.Holds Holdable.Movement', 'PREVISION': 'Applies.Holds Holdable.Vision',
    'PRESPELLCAST': 'Applies.Holds Holdable.ClassTag', 'PRESPELLBOOK': 'Applies.Holds Holdable.ClassTag',
    'PREGENDER': 'Applies.Holds Holdable.Gender', 'PREAGESET': 'Applies.Holds Holdable.AgeCategory', 'PRETYPE': 'Applies.ItemHas',
    'PRETEXT': 'Applies.Situational', 'PREDR': 'Applies.Situational', 'PREEQUIP': 'Applies.Situational',
    'PREHANDSGTEQ': 'Applies.Situational', 'PRESPELLSCHOOL': 'Applies.Situational', 'PRESPELLSCHOOLSUB': 'Applies.Situational',
    'PRELEGSGTEQ': 'Applies.Situational', 'TEMPBONUS': 'Applies.Situational ProseFamily.WhenActive', 'BONUS:SITUATION': 'BonusTarget.SkillSituation',
    'PRESTAT': 'Applies.Compare Expr.AbilityScore Cmp.Gte', 'PRETOTALAB': 'Applies.Compare Expr.BaseAttack Cmp.Gte',
    'PRECHECKBASE': 'Applies.Compare Expr.BaseSave Cmp.Gte', 'PRESKILL': 'Applies.Compare Expr.SkillRanks Cmp.Gte',
    'PRELEVEL': 'Applies.Compare Expr.Level Cmp.Gte Cmp.Lte', 'PREPCLEVEL': 'Applies.Compare Expr.Level Cmp.Gte Cmp.Lte',
    'PRECLASS': 'Applies.Compare Expr.ClassLevel Cmp.Gte', 'MAXLEVEL': 'Applies.Compare Expr.ClassLevel Cmp.Lte',
    'PRESPELLTYPE': 'Applies.Compare Expr.HighestSpellLevel SpellKind.Arcane SpellKind.Divine SpellKind.Psychic',
    'PRESIZEEQ': 'Applies.Compare Expr.Size Cmp.Eq', 'PRESIZEGTEQ': 'Applies.Compare Expr.Size Cmp.Gte',
    'PRESIZELT': 'Applies.Compare Expr.Size Cmp.Lt', 'PRESIZELTEQ': 'Applies.Compare Expr.Size Cmp.Lte',
    'PREVAREQ': 'Applies.Compare Expr.Var Cmp.Eq', 'PREVARGT': 'Applies.Compare Expr.Var Cmp.Gt', 'PREVARGTEQ': 'Applies.Compare Expr.Var Cmp.Gte',
    'PREVARLT': 'Applies.Compare Expr.Var Cmp.Lt', 'PREVARLTEQ': 'Applies.Compare Expr.Var Cmp.Lte', 'PREVARNEQ': 'Applies.Compare Expr.Var Cmp.Ne',
    'ABILITY': 'Granter.Rule', 'TEMPLATE': 'Granter.Rule', 'MONSTERCLASS': 'Granter.Race Expr.HitDice', 'CLASSES': 'Granter.ClassSpellList',
    'DOMAINS': 'Granter.Deity', 'ADD': 'Granter.Choice OptionSet.Rules', 'AUTO': 'Effect.FactGrant Effect.GatedFactGrant Fact.Proficiency Fact.Language Fact.Equipment ProfRef.Weapon ProfRef.WeaponGroup ProfRef.ArmorGroup ProfRef.ShieldGroup',
    'CSKILL': 'Effect.FactGrant Fact.ClassSkill Fact.ClassSkillGroup Fact.ClassSkillChosen', 'MONCSKILL': 'Effect.FactGrant Fact.ClassSkill Fact.ClassSkillGroup',
    'CCSKILL': 'Effect.FactGrant Fact.CrossClassSkill', 'SERVESAS': 'Effect.CountsAs CountsAs.Rule CountsAs.Class CountsAs.Race',
    'QUALIFY': 'Effect.Waives', 'CHOOSE': 'OptionSet.Rules OptionSet.Skills OptionSet.Weapons OptionSet.Number OptionSet.FreeText Expr.Choice ProsePiece.ChoiceName',
    'SELECT': 'OptionSet.Rules', 'LANGBONUS': 'OptionSet.Languages', 'COMPANIONLIST': 'OptionSet.Races', 'TEMPVALUE': 'OptionSet.Number',
    'FOLLOWERS': 'Effect.FactGrant Fact.CompanionSlots', 'NATURALATTACKS': 'SheetValue.Dice Fact.NaturalAttack',
    'BONUS:ABILITYPOOL': 'BonusTarget.Pool', 'BONUS:FEAT': 'BonusTarget.Pool', 'BONUS:DOMAIN': 'BonusTarget.Pool', 'BONUS:LANGUAGES': 'BonusTarget.Pool',
    'BONUS:CASTERLEVEL': 'BonusTarget.CasterLevel Scope.Class Scope.School Scope.Descriptor', 'BONUS:DC': 'BonusTarget.SpellDc Scope.School Scope.Descriptor Scope.Spell',
    'BONUS:COMBAT': 'BonusTarget.Ac BonusTarget.Attack BonusTarget.BaseAttack BonusTarget.Initiative BonusTarget.Damage StackMode.Plain StackMode.Stack',
    'BONUS:HP': 'BonusTarget.Hp', 'BONUS:SAVE': 'BonusTarget.Save BonusTarget.BaseSave Save.Fortitude Save.Reflex Save.Will StackMode.Plain',
    'BONUS:SKILL': 'BonusTarget.Skill BonusTarget.SkillGroup BonusTarget.Chosen StackMode.Plain', 'BONUS:SKILLRANK': 'BonusTarget.ChosenSkillRanks',
    'BONUS:STAT': 'BonusTarget.Ability Ability.Str Ability.Dex Ability.Con Ability.Int Ability.Wis Ability.Cha StackMode.Plain',
    'BONUS:VAR': 'Expr.Var StackMode.Plain StackMode.Stack StackMode.Replace', 'BONUS:DR': 'BonusTarget.Dr', 'BONUS:VISION': 'BonusTarget.Vision',
    'BONUS:MOVEADD': 'BonusTarget.Speed', 'BONUS:MOVEMULT': 'BonusTarget.Speed', 'BONUS:POSTMOVEADD': 'BonusTarget.Speed',
    'BONUS:SPELLCAST': 'BonusTarget.SpellCell', 'BONUS:SPELLCASTMULT': 'BonusTarget.SpellCell', 'BONUS:SPELLKNOWN': 'BonusTarget.SpellsKnown',
    'BONUS:PCLEVEL': 'BonusTarget.SpellcastingLevels', 'BONUS:WEAPON': 'BonusTarget.Damage BonusTarget.WeaponAttack WeaponRef.Named',
    'BONUS:WEAPONPROF': 'BonusTarget.Damage BonusTarget.DamageSize BonusTarget.WeaponAttack WeaponRef.Named WeaponRef.Group WeaponRef.Chosen', 'BONUS:UDAM': 'BonusTarget.DamageSize',
    'BONUS:SIZEMOD': 'BonusTarget.Other', 'BONUS:EQMARMOR': 'BonusTarget.Other', 'BONUS:MISC': 'BonusTarget.Other', 'BONUS:RANGEADD': 'BonusTarget.Other',
    'BONUS:SKILLPOINTS': 'BonusTarget.Other', 'BONUS:SKILLPOOL': 'BonusTarget.Other',
    'DAMAGE': 'SheetValue.Dice', 'ALTDAMAGE': 'SheetValue.Dice', 'UDAM': 'SheetValue.Dice SheetValue.DiceBySize', 'DR': 'BonusTarget.Dr SheetValue.Number',
    'HD': 'Expr.HitDice', 'VISION': 'BonusTarget.Vision', 'MOVE': 'BonusTarget.Speed', 'MOVECLONE': 'BonusTarget.Speed Expr.Speed',
    'SPELLS': 'ValueRole.Uses ValueRole.CasterLevel ValueRole.SaveDc', 'RANGE': 'SheetValue.Number Expr.CasterLevel ClassRef.Holder',
    **{h: 'SheetValue.Number Expr.Const' for h in 'ACCHECK SPELLFAILURE MAXDEX REACH REACHMULT HITDIE SR'.split()},
    **{h: 'SheetValue.Text ProseFamily.StatBlock' for h in 'CRITRANGE ALTCRITRANGE CRITMULT ALTCRITMULT UMULT CR CASTTIME COMPS DESCRIPTOR DURATION SAVEINFO SCHOOL SPELLRES SUBSCHOOL TARGETAREA QUALITY PROHIBITSPELL UNENCUMBEREDMOVE BONUS:RANGEMULT BONUS:WIELDCATEGORY'.split()},
    'DESC': 'SheetValue.Text ProseFamily.Desc ProsePiece.Text ProsePiece.Slot', 'BENEFIT': 'SheetValue.Text ProseFamily.Benefit ProsePiece.Text ProsePiece.Slot',
    'ASPECT': 'SheetValue.Text ProseFamily.Aspect ProsePiece.Text ProsePiece.Slot', 'SAB': 'SheetValue.Text ProseFamily.Special ProsePiece.Text ProsePiece.Slot',
    'SPROP': 'SheetValue.Text ProseFamily.Special ProsePiece.Text', 'TEMPDESC': 'SheetValue.Text ProseFamily.WhenActive', 'SITUATION': 'SheetValue.Text',
    'OUTPUTNAME': 'SheetValue.Text',
}.items()}


# ---- the sheet-rule language, from its schema ------------------------------------------------------------------------
SCHEMA_DOC = json.load(open(SCHEMA))
DEFS = SCHEMA_DOC.get('$defs') or SCHEMA_DOC.get('definitions')


def _names(s):
    out = []
    for o in s.get('oneOf', s.get('anyOf', [])):
        out += o.get('enum') or ([o['const']] if 'const' in o else o.get('required') or ['?'])
    return out + s.get('enum', [])


ENUMS = {n: _names(s) for n, s in DEFS.items() if _names(s)}


def walk(s, v, use):
    """Count every kind in `v`, following the schema so that equal names in two enums stay apart."""
    if v is None:
        return
    n = None
    ref = s.get('$ref') or (s.get('allOf') or [{}])[0].get('$ref')
    if ref:
        n = ref.split('/')[-1]
        s = DEFS[n]
    if n in ENUMS:
        k = v if isinstance(v, str) else next(iter(v))
        use[n, k] += 1
        if isinstance(v, dict):
            for o in s.get('oneOf', s.get('anyOf', [])):
                if k in o.get('properties', {}):
                    walk(o['properties'][k], v[k], use)
        return
    for o in s.get('anyOf', s.get('oneOf', [])):
        if o.get('type') != 'null':
            return walk(o, v, use)
    if isinstance(v, list):
        prefix = s.get('prefixItems') or (s['items'] if isinstance(s.get('items'), list) else None)
        for i, x in enumerate(v):
            sub = prefix[i] if prefix and i < len(prefix) else s.get('items')
            if isinstance(sub, dict):
                walk(sub, x, use)
    elif isinstance(v, dict):
        for k, x in v.items():
            if k in s.get('properties', {}):
                walk(s['properties'][k], x, use)


def rules(top):
    for r, ds, fs in os.walk(top):
        ds[:] = [d for d in ds if d[0] != '_']
        for f in fs:
            if f.endswith('.json') and f[0] != '_':
                yield from json.load(open(os.path.join(r, f)))


_walks = {}


def rule_sets(top):
    """(kinds in the rule, its shape marks) -> number of rules; and the uses of each kind."""
    if top not in _walks:
        sets, uses = collections.Counter(), collections.Counter()
        for rule in rules(top):
            u = collections.Counter()
            walk(SCHEMA_DOC, rule, u)
            uses.update(u)
            v, mark = rule['value'], []
            numeric = isinstance(v, dict)
            if not (rule['applies'] == 'Always' or 'Situational' in rule['applies'] or (numeric and rule.get('target'))):
                mark.append('gate')
            if numeric and rule['print'] and not rule.get('target'):
                mark.append('own number')
            sets[frozenset(f'{e}.{k}' for e, k in u), tuple(mark)] += 1
        _walks[top] = sets, uses
    return _walks[top]


# ---- the parked systems ----------------------------------------------------------------------------------------------
def head(t):
    k, v = t['key'].strip(), str(t.get('value') or '')
    if k.startswith('!PRE'):
        return '!PRE*'
    return 'BONUS:' + v.split('|')[0].split('=')[0].strip() if k == 'BONUS' else k


_parked = None


def parked():
    global _parked
    if _parked is None:
        _parked = {}
        for system in sorted(os.listdir(PARKED)):
            c = collections.Counter()
            for p in glob.glob(f'{PARKED}/{system}/**/*.json', recursive=True):
                d = json.load(open(p)) if os.path.basename(p) not in ('book.json', 'LICENSE.json') else None
                if isinstance(d, dict) and 'data' in d:
                    c.update(head(t) for t in d['data'].get('raw_tokens') or [])
            if c:
                _parked[system] = c
    return _parked


def ignored_heads():
    """Token types the converter's table calls metadata: they are on no sheet line."""
    out = set()
    for r in json.load(open('data/token_mapping/mapping-table.v1.json'))['rows']:
        names = {r['token_type'].split(' (')[0], *(r.get('covers_token_heads') or [])}
        for t in r['token_type'].split(' / '):
            names.add(t.strip().split(' ')[0].rstrip(':'))
        if r['maps_to'].startswith('Metadata'):
            out |= names
    return out - set(HEADS)


# ---- the pack language, from its schemas ------------------------------------------------------------------------------
def pack_shapes():
    load = lambda p: json.load(open(f'{PACKS}/{p}.schema.json'))
    lib = open('crates/formula-sheet/src/lib.rs').read()
    record, step, layout = load('record'), load('kinds/creation_step'), load('layout')
    nodes = re.search(r'enum Expr \{(.*?)\n\}', lib, re.S).group(1)
    assert re.findall(r'^    (\w+)[(,]', nodes, re.M) == ['Num', 'Value', 'Die', 'Neg', 'Bin', 'Call'], 'the formula nodes changed'
    out = [('pack:formula', s) for s in ['number', 'ability by name', 'derived value by name', 'track side', 'field of worn gear',
                                         'field of a pick', 'die', 'unary minus', '+', '-', '*', '/', 'comparison']]
    out += [('pack:formula', f) for f in re.findall(r'\("(\w+)", Func::', lib)]
    effect = record['$defs']['effect']['properties']
    out += [('pack:effect', f'op {o}') for o in effect['op']['enum']] + [('pack:effect', k) for k in effect if k != 'op']
    out += [('pack:stacking', s) for s in load('kinds/derived_value')['properties']['stacking']['enum']]
    out += [('pack:kind', os.path.basename(p)[:-12]) for p in sorted(glob.glob(f'{PACKS}/kinds/*.json'))] + [('pack:kind', 'any other kind')]
    out += [('pack:field', s) for s in ['text_only', 'choices', 'pointer', 'by_choice', 'item values', 'item slot']]
    out += [('pack:piece', p) for p in step['$defs']['piece']['properties']['piece']['enum']]
    out += [('pack:layout', p) for p in layout['$defs']['piece']['properties']['piece']['enum']] + [('pack:layout', 'place')]
    out += [('pack:form', p) for p in load('form')['properties']]
    return out + [('pack:manifest', 'a game named by its data')]


# ---- the third sample: counts and function words only ------------------------------------------------------------------
def third_root():
    git = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], capture_output=True, text=True).stdout.strip()
    found = [os.path.dirname(p) for p in glob.glob(f'{git}/../../*/rules-1.0-map.json')]
    found = [d for d in found if os.path.exists(f'{d}/src/MANIFEST.json')]
    return found[0] if len(found) == 1 else None


def third_classes(root):
    """The gap classes of its own list: id -> nothing else."""
    p = subprocess.run(['find', root, '-name', 'not-in-rules-1.md', '-not', '-path', '*/node_modules/*'], capture_output=True, text=True).stdout.split()
    return re.findall(r'^\| (A-\d+) \|', open(p[0]).read(), re.M)


def third_uses(root):
    """How often that pack uses each shape of the pack language."""
    c, recs = collections.Counter(), []
    for p in glob.glob(f'{root}/src/*.json'):
        d = json.load(open(p))
        recs += d if isinstance(d, list) else []
    schema_kinds = {os.path.basename(p)[:-12] for p in glob.glob(f'{PACKS}/kinds/*.json')}
    name_of = lambda kind: {w.replace(' ', '_') for r in recs if r['kind'] == kind for w in (r['name'], r.get('abbreviation')) if w}
    abilities, derived, tracks, slots = (name_of(k) for k in ('ability', 'derived_value', 'track', 'slot_container'))

    def formula(t):
        t = str(t)
        for op in '+*/':
            c['pack:formula', op] += t.count(op)
        c['pack:formula', 'unary minus'] += len(re.findall(r'(?:^|[(,*/+<>=-])\s*-', t))
        c['pack:formula', '-'] += t.count('-') - len(re.findall(r'(?:^|[(,*/+<>=-])\s*-', t))
        c['pack:formula', 'comparison'] += len(re.findall(r'[<>=!]=|[<>](?!=)', t))
        for w in re.findall(r'(?<![\w.])\d+(?:\.\d+)?(?![\w.])|(?:\d*d\d+)\b|[A-Za-z_]\w*(?:\.\w+)*', t):
            h = w.split('.')[0]
            kind = ('number' if re.fullmatch(r'[\d.]+', w) else 'die' if re.fullmatch(r'\d*d\d+', w) else w if w in ('ceil', 'floor', 'round', 'min', 'max')
                    else 'ability by name' if w in abilities else 'derived value by name' if w in derived else 'track side' if h in tracks
                    else 'field of worn gear' if h in slots else 'field of a pick')
            c['pack:formula', kind] += 1

    def pointers(v):
        if isinstance(v, dict):
            if 'kind' in v and 'name' in v and set(v) <= {'kind', 'name', 'unresolved', 'note'}:
                c['pack:field', 'pointer'] += 1
            for x in v.values():
                pointers(x)
        elif isinstance(v, list):
            for x in v:
                pointers(x)

    for r in recs:
        c['pack:kind', r['kind'] if r['kind'] in schema_kinds else 'any other kind'] += 1
        for k in ('text_only', 'choices', 'by_choice'):
            c['pack:field', k] += bool(r.get(k))
        c['pack:field', 'item values'] += r['kind'] == 'item' and bool(r.get('values'))
        c['pack:field', 'item slot'] += r['kind'] == 'item' and 'slot' in r
        pointers([x for k, x in r.items() if k != 'kind'])
        for p in r.get('pieces') or []:
            c['pack:piece', p['piece']] += 1
        for e in r.get('effects') or []:
            c['pack:effect', f"op {e['op']}"] += 1
            for k in ('target', 'value', 'when', 'cap', 'minimum'):
                c['pack:effect', k] += k in e
                if k != 'target' and k in e:
                    formula(e[k])
        if r['kind'] == 'derived_value' and not r.get('text_only'):
            c['pack:stacking', r.get('stacking', 'sum')] += 1
            for t in [r['formula']] if 'formula' in r else r.get('by_choice', {}).get('formulas', {}).values():
                formula(t)
        for k in {'track': ['max'], 'slot_container': ['slots']}.get(r['kind'], []):
            formula(r[k])
    for p in glob.glob(f'{root}/src/layout/sheet.json'):
        for page in json.load(open(p))['pages']:
            for piece in page['pieces']:
                c['pack:layout', piece['piece']] += 1
                c['pack:layout', 'place'] += 1
    for p in glob.glob(f'{root}/src/form/*.json'):
        for k, v in json.load(open(p)).items():
            if k in ('fields', 'widgets', 'groups', 'marks'):
                c['pack:form', k] += len(v)
    c['pack:manifest', 'a game named by its data'] = 1
    return c


# ---- the file ----------------------------------------------------------------------------------------------------------
def read():
    with open(TSV, newline='') as f:
        return list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE, quotechar=None))


def write(rows):
    with open(TSV, 'w', newline='') as f:
        w = csv.DictWriter(f, COLUMNS, delimiter='\t', quoting=csv.QUOTE_NONE, quotechar=None, lineterminator='\n')
        w.writeheader()
        w.writerows(rows)


def expected_rows(root):
    want = [(e, k) for e in sorted(ENUMS) for k in ENUMS[e]] + pack_shapes()
    return want, (third_classes(root) if root else None)


def counts(rows, root):
    """The fresh count cells of every row."""
    everything, small = rule_sets(ALL)[1], rule_sets(SMALL)[1]
    tokens = sum(parked().values(), collections.Counter())
    third = third_uses(root) if root else None
    out = []
    for r in rows:
        key = r['enum'], r['kind']
        if r['enum'] in ENUMS:
            heads = [f'{h}={tokens[h]}' for h in sorted(HEADS) if f"{r['enum']}.{r['kind']}" in HEADS[h] and tokens[h]]
            out.append({'uses_all_pathfinder': str(everything[key]), 'uses_small_book': str(small[key]), 'parked_token_types': ' '.join(heads) or '-'})
        elif r['enum'].startswith('pack:'):
            out.append({'third_sample': str(third[key])} if third is not None else {})
        else:
            out.append({})
    return out


def place_error(how):
    """A `yes` cell starts with `<file>#<words in it>`."""
    m = re.match(r'(\S+?)#(.+?); ', how + '; ')
    if not m:
        return 'names no place'
    path = {'engine': 'crates/formula-sheet/src/lib.rs', 'rows': 'crates/formula-sheet/src/rows.rs', 'sheet_rule': 'src/rules_core/sheet_rule.rs'}.get(m[1]) or f'{PACKS}/{m[1]}.schema.json'
    if not os.path.exists(path):
        return f'{path} does not exist'
    return None if m[2] in open(path).read() else f'{path} does not hold "{m[2]}"'


def problems(rows, want, classes, fresh):
    bad, seen = [], collections.Counter((r['enum'], r['kind']) for r in rows)
    gap = {side: [r['kind'].split(' ')[0] for r in rows if r['enum'] == side] for side in ('gap:pack', 'gap:sheet')}
    bad += [f'no row: {e}.{k}' for e, k in want if (e, k) not in seen]
    bad += [f'{n} rows: {e}.{k}' for (e, k), n in seen.items() if n > 1]
    bad += [f'a row for nothing: {e}.{k}' for e, k in seen if (e, k) not in want and not e.startswith('gap:')]
    if classes is not None:
        named = set(re.findall(r'A-\d+', ' '.join(r['third_sample'] for r in rows if r['enum'] in ENUMS)))
        bad += [f'third sample class {c} is on no kind and has no gap:pack row' for c in classes if c not in named and c not in gap['gap:pack']]
        bad += [f'third sample class {c} has no gap:sheet row' for c in classes if c not in gap['gap:sheet']]
        bad += [f'no such third sample class: {c}' for c in {*named, *gap['gap:pack'], *gap['gap:sheet']} - set(classes)]
    for r, f in zip(rows, fresh):
        at = f"{r['enum']}.{r['kind']}"
        sheet_side = r['enum'].startswith('pack:') or r['enum'] == 'gap:sheet'
        first = r['how'].split(' ')[0].rstrip(':;')
        if r['verdict'] == 'yes':
            why = place_error(r['how'])
            if why:
                bad.append(f'{at}: yes, but {why}')
        elif r['verdict'] == 'change':
            if first not in CHANGES or first.startswith('S') != sheet_side:
                bad.append(f'{at}: change, but {first!r} is no change of its list')
        elif r['verdict'] == 'no':
            if PARTS.get(first, [None])[0] != ('sheet rule' if sheet_side else 'pack'):
                bad.append(f'{at}: no, but {first!r} is no missing part of its list')
        else:
            bad.append(f"{at}: the verdict is {r['verdict']!r}")
        if r['prints'] not in ('-', 'prints', 'coded'):
            bad.append(f"{at}: prints is {r['prints']!r}")
        bad += [f'{at}: {c} says {r[c]!r}, a fresh walk {v!r}' for c, v in f.items() if r[c] != v]
    return bad


def unplaced():
    """Every token type of the parked systems is placed on a kind, is metadata, or has no converter row."""
    kinds = {f'{e}.{k}' for e, v in ENUMS.items() for k in v}
    return [f'HEADS {h}: no kind {k}' for h, ks in HEADS.items() for k in ks if k not in kinds]


# ---- the tables ----------------------------------------------------------------------------------------------------------
def tables(rows):
    kind_rows = [r for r in rows if r['enum'] in ENUMS]
    verdict = {f"{r['enum']}.{r['kind']}": r['verdict'] for r in kind_rows}
    change = {f"{r['enum']}.{r['kind']}": r['how'].split(' ')[0].rstrip(':;') for r in kind_rows if r['verdict'] != 'yes'}
    say = lambda c: f"{c['yes']} | {c['change']} | {c['no']} | {sum(c.values())}"
    tally = lambda rs: collections.Counter(r['verdict'] for r in rs)

    print('\n### T1 rows\n\n| Rows | yes | change | no | sum |\n|---|---|---|---|---|')
    print('| pack language: all 210 kinds |', say(tally(kind_rows)), '|')
    print('| pack language: kinds all Pathfinder data uses |', say(tally(r for r in kind_rows if r['uses_all_pathfinder'] != '0')), '|')
    print('| pack language: kinds the small book uses |', say(tally(r for r in kind_rows if r['uses_small_book'] != '0')), '|')
    print('| pack language: kinds the parked systems reach |', say(tally(r for r in kind_rows if r['parked_token_types'] != '-')), '|')
    classes = collections.defaultdict(set)
    for r in rows:
        if r['enum'] == 'gap:pack':
            classes[r['kind'].split(' ')[0]].add(r['verdict'])
        elif r['enum'] in ENUMS:
            for c in re.findall(r'A-\d+', r['third_sample']):
                classes[c].add(r['verdict'])
    worst = lambda vs: 'no' if 'no' in vs else 'change' if 'change' in vs else 'yes'
    print('| pack language: gap classes of the third sample |', say(collections.Counter(worst(v) for v in classes.values())), '|')
    pack_rows = [r for r in rows if r['enum'].startswith('pack:')]
    print('| sheet-rule language: shapes of the pack language |', say(tally(pack_rows)), '|')
    print('| sheet-rule language: shapes the third sample uses |', say(tally(r for r in pack_rows if r['third_sample'] != '0')), '|')
    print('| sheet-rule language: gap classes of the third sample |', say(tally(r for r in rows if r['enum'] == 'gap:sheet')), '|')

    print('\n### T2 per enum\n\n| Enum | yes | change | no | sum |\n|---|---|---|---|---|')
    for e in sorted(ENUMS) + sorted({r['enum'] for r in rows if r['enum'] not in ENUMS}):
        print(f'| {e} |', say(tally(r for r in rows if r['enum'] == e)), '|')

    def needs(key, strict):
        kinds, mark = key
        out = {change[k] for k in kinds if k in change}
        return out | ({'G8'} if strict and 'gate' in mark else set()) | ({'G9'} if strict and 'own number' in mark else set())

    print('\n### T3 rules\n\n| Rules | rules | every kind yes | and no gate or number of its own | hold a `no` kind |\n|---|---|---|---|---|')
    pct = lambda a, b: f'{a:,} ({100 * a / b:.1f} %)'
    for top in (SMALL, ALL):
        sets = rule_sets(top)[0]
        n = sum(sets.values())
        free = [sum(c for k, c in sets.items() if not needs(k, strict)) for strict in (False, True)]
        no = sum(c for (kinds, _), c in sets.items() if any(verdict[k] == 'no' for k in kinds))
        print(f'| `{top}` | {n:,} | {pct(free[0], n)} | {pct(free[1], n)} | {pct(no, n)} |')

    sets = rule_sets(ALL)[0]
    total = sum(sets.values())
    need = collections.Counter()
    for k, c in sets.items():
        need[frozenset(needs(k, True))] += c
    small_need = collections.Counter()
    for k, c in rule_sets(SMALL)[0].items():
        small_need[frozenset(needs(k, True))] += c
    print('\n### T4 changes (with the gate and the own number)\n\n| Change | kinds | rules that need it | rules it frees alone | small book: need it |\n|---|---|---|---|---|')
    for g in [g for g in CHANGES if g[0] == 'G'] + ['P-creature']:
        print(f'| {g} | {sum(v == g for v in change.values())} | {sum(c for s, c in need.items() if g in s):,} | {need[frozenset([g])]:,} | {sum(c for s, c in small_need.items() if g in s)} |')
    print('\n### T5 in the order that frees the most at each step\n\n| Step | rules sayable | share |\n|---|---|---|')
    have, left = set(), set().union(*need)
    done = lambda h: sum(c for s, c in need.items() if s <= h)
    print(f'| today | {done(have):,} | {100 * done(have) / total:.1f} % |')
    while left:
        # One step may free nothing until a second change is there too: rules that lack the fewest changes decide then.
        g = max(sorted(left), key=lambda g: (done(have | {g}), sum(c / len(s - have) for s, c in need.items() if g in s)))
        have.add(g)
        left.remove(g)
        print(f'| + {g} | {done(have):,} | {100 * done(have) / total:.1f} % |')

    print('\n### T6 parked systems, tokens\n\n| System | token types | tokens | on no sheet line | every kind yes | needs a change | no | no converter row |\n|---|---|---|---|---|---|---|---|')
    ignored, norow = ignored_heads(), collections.Counter()
    for system, c in parked().items():
        t = collections.Counter()
        for h, n in c.items():
            if h in HEADS:
                vs = {verdict[k] for k in HEADS[h]}
                # A head reaches several kinds (a skill, a skill group): `change` when any of them needs one.
                t[worst(vs)] += n
            elif h in ignored:
                t['ignored'] += n
            else:
                t['no row'] += n
                norow[h] += n
        print(f"| {system} | {len(c)} | {sum(c.values()):,} | {t['ignored']:,} | {t['yes']:,} | {t['change']:,} | {t['no']:,} | {t['no row']:,} |")
    print('no converter row:', ' '.join(f'{h}={n}' for h, n in norow.most_common()))
    coded = [r for r in kind_rows if r['prints'] == 'coded']
    print(f"\ncoded today: {len(coded)} of the `change` kinds; prints only: {sum(r['prints'] == 'prints' for r in kind_rows)}")


# ---- examples: one small pack per `yes` row of a kind -----------------------------------------------------------------------
def pack(derived=(), effects=(), abilities=(), records=(), picks=None, text='An invented rule.'):
    """An invented pack: its records, a character, and nothing else. The effects sit on one record the character picks."""
    ability = lambda n, v: {'kind': 'ability', 'name': n, 'abbreviation': n[:3].upper(), 'range_min': 0, 'range_max': 40}
    abilities = dict(abilities) or {'Grit': 3}
    keys = ('target', 'op', 'value', 'when', 'cap', 'minimum')
    recs = [ability(n, v) for n, v in abilities.items()]
    recs += [{'kind': 'derived_value', 'name': n, 'formula': f, **(x[0] if x else {})} for n, f, *x in derived]
    recs += [{'kind': 'knack', 'name': 'Tried Knack', 'text': text, 'effects': [dict(zip(keys, (e[0].replace(' ', '_'), *e[1:]))) for e in effects]}] + list(records)
    source = [{'piece': 'pick_list', 'name': 'Knack', 'from': {'kind': 'knack'}}]
    chosen = {'Knack': ['Tried Knack']}
    for name, kind, pick in picks or ():
        source.append({'piece': 'pick_list', 'name': name, 'from': kind if isinstance(kind, list) else {'kind': kind}})
        chosen[name] = [pick]
    recs.append({'kind': 'creation_step', 'name': 'Choose', 'order': 1, 'pieces': source})
    return recs, {'abilities': abilities, 'picks': chosen, 'track_current': {}}


def example(enum, kind):
    """(records, character), and the engine rows that show the kind was computed: {row id: value}. {} = its words are the whole rule."""
    target = lambda name, base='10', **kw: (pack([(name, base)], [(name, 'add', 2)], **kw), {name: '12'})
    reads = lambda name, formula, abilities, want: (pack([(name, formula)], abilities=abilities), {name: want})
    words = lambda t: (pack(text=t), {})
    if enum == 'Ability':
        name = {'Str': 'Strength', 'Dex': 'Dexterity', 'Con': 'Constitution', 'Int': 'Intelligence', 'Wis': 'Wisdom', 'Cha': 'Charisma'}[kind]
        return pack([('Modifier', f'floor(({name} - 10) / 2)')], abilities={name: 15}), {name: '15', 'Modifier': '2'}
    if enum == 'Save':
        return target(kind, 'Base_Save + 1', abilities={'Base Save': 9})
    if enum == 'Cmp':
        op, hold = {'Eq': ('==', 3), 'Ne': ('!=', 4), 'Lt': ('<', 2), 'Lte': ('<=', 3), 'Gt': ('>', 4), 'Gte': ('>=', 3)}[kind]
        other = {'Eq': 4, 'Ne': 3, 'Lt': 3, 'Lte': 4, 'Gt': 3, 'Gte': 2}[kind]
        recs, who = pack([('Held', '0'), ('Not Held', '0')], [('Held', 'add', 1, f'Grit {op} 3'), ('Not_Held', 'add', 1, f'Other {op} 3')], {'Grit': hold, 'Other': other})
        return (recs, who), {'Held': '1', 'Not Held': '0'}
    if enum == 'SpellKind':
        if kind == 'Any':
            return reads('Highest Spell Level', 'max(Arcane, Divine, Psychic)', {'Arcane': 2, 'Divine': 4, 'Psychic': 0}, '4')
        return target(f'Highest {kind} Spell Level')
    if enum == 'Scope':
        return target('Spell DC' if kind == 'All' else 'Wizard Spell DC')
    if enum == 'WeaponRef':
        names = ['Melee Damage', 'Ranged Damage'] if kind == 'Any' else [f'{kind} Damage']
        return pack([(n, '10') for n in names], [(n, 'add', 2) for n in names]), {n: '12' for n in names}
    if enum == 'OptionSet':
        one = kind.lower()
        recs = [{'kind': one, 'name': n, 'text': 'An invented choice.'} for n in ('First', 'Second', 'Third')]
        source = [{'kind': one, 'name': n} for n in ('First', 'Second')] if kind == 'Spells' else one
        return pack(records=recs, picks=[(kind, source, 'Second')]), {}
    if enum in ('ProseFamily', 'ProsePiece'):
        return words(f'{kind}: the lamp burns until dawn.')
    if enum == 'BonusTarget':
        if kind == 'Ability':
            return pack(effects=[('Grit', 'add', 2)], abilities={'Grit': 10}), {'Grit': '12'}
        if kind in ('SpellCell', 'SpellsKnown'):
            return target(f"Wizard Level 1 {'Spells' if kind == 'SpellCell' else 'Spells Known'}")
        if kind == 'Dr':
            recs, who = pack([('Damage Reduction', '0', {'stacking': 'highest'})], [('Damage_Reduction', 'add', 5), ('Damage_Reduction', 'add', 3)])
            return (recs, who), {'Damage Reduction': '5'}
        return target({'Ac': 'Armor Class', 'Hp': 'Hit Points', 'Vision': 'Darkvision', 'Other': 'Armor Check'}.get(kind, re.sub(r'(?<!^)([A-Z])', r' \1', kind)))
    more = {
        'Applies.Always': lambda: target('Guard'),
        'Applies.Never': lambda: (pack([('Guard', '10')], [('Guard', 'add', 2, '0 == 1')]), {'Guard': '10'}),
        'Applies.Compare': lambda: (pack([('Guard', '10'), ('Reach', '10')], [('Guard', 'add', 2, 'Grit * 2 >= 13'), ('Reach', 'add', 2, 'Grit * 2 >= 15')], {'Grit': 7}), {'Guard': '12', 'Reach': '10'}),
        'StackMode.Stack': lambda: (pack([('Guard', '10')], [('Guard', 'add', 2), ('Guard', 'add', 3)]), {'Guard': '15'}),
        'Subject.Character': lambda: target('Guard'),
        'SheetValue.Number': lambda: reads('Guard', 'max(floor(Grit / 2), 0) + min(ceil(Grit / 2), 0)', {'Grit': 7}, '3'),
        'SheetValue.Dice': lambda: reads('Claw', '1d8 + Grit', {'Grit': 2}, '1d8 + 2'),
        'SheetValue.Text': lambda: words('You see in the dark.'),
        'Expr.Const': lambda: reads('Reach', '-5', {}, '-5'),
        'Expr.AbilityMod': lambda: reads('Modifier', 'floor((Strength - 10) / 2)', {'Strength': 7}, '-2'),
        'Expr.AbilityScore': lambda: reads('Score', 'Strength', {'Strength': 7}, '7'),
        'Expr.SizeMod': lambda: reads('Size Modifier', 'max(0, 4 - Size, 2 * (4 - Size) - 2, 4 * (4 - Size) - 8) - max(0, Size - 4, 2 * (Size - 4) - 2, 4 * (Size - 4) - 8)', {'Size': 7}, '-4'),
        'Expr.Var': lambda: (pack([('Rage Rounds', '0'), ('Rage Total', 'Rage_Rounds + 1')], [('Rage_Rounds', 'add', 'Grit + 4')]), {'Rage Rounds': '7', 'Rage Total': '8'}),
        'Expr.Sum': lambda: reads('Guard', 'Grit + Wits + 1', {'Grit': 3, 'Wits': 2}, '6'),
        'Expr.Mul': lambda: reads('Guard', 'Grit * Wits', {'Grit': 3, 'Wits': 2}, '6'),
        'Expr.Div': lambda: reads('Guard', 'Grit / 2 * 4', {'Grit': 3}, '6'),
        'Expr.Min': lambda: reads('Guard', 'min(Grit, 2)', {'Grit': 3}, '2'),
        'Expr.Max': lambda: reads('Guard', 'max(Grit, 5)', {'Grit': 3}, '5'),
        'Expr.Floor': lambda: reads('Guard', 'floor(Grit / 2)', {'Grit': 3}, '1'),
        'Expr.Ceil': lambda: reads('Guard', 'ceil(Grit / 2)', {'Grit': 3}, '2'),
    }
    if f'{enum}.{kind}' in more:
        return more[f'{enum}.{kind}']()
    if f'{enum}.{kind}' == 'Expr.KeyAbilityMod':
        calls = [{'kind': 'calling', 'name': n, 'text': 'An invented calling.'} for n in ('Guide', 'Smith')]
        value = {'kind': 'derived_value', 'name': 'Key Modifier', 'by_choice': {'step': 'Calling', 'formulas': {'Guide': 'floor((Wisdom - 10) / 2)', 'Smith': 'floor((Strength - 10) / 2)'}}}
        return pack(abilities={'Strength': 10, 'Wisdom': 16}, records=[*calls, value], picks=[('Calling', 'calling', 'Guide')]), {'Key Modifier': '3'}
    field = {'BaseSize': 'size', 'HitDice': 'hit_dice', 'ChallengeRating': 'rating'}.get(kind)
    if enum == 'Expr' and field:
        folk = [{'kind': 'folk', 'name': 'River Folk', 'text': 'An invented folk.', field: 4}]
        return pack([('Read', f'Folk.{field} + 1')], records=folk, picks=[('Folk', 'folk', 'River Folk')]), {'Read': '5'}
    if enum == 'Expr':
        name = re.sub(r'(?<!^)([A-Z])', r' \1', kind)
        return pack([(name, '4'), ('Read', f"{name.replace(' ', '_')} + 1")], [(name, 'add', 2)]), {name: '6', 'Read': '7'}
    raise SystemExit(f'no example for {enum}.{kind}')


def tries():
    """What a pack maker would write for a `change`, to see what happens today; and two that are coded with a helper value."""
    other = {'kind': 'knack', 'name': 'Other Knack', 'text': 'An invented rule.', 'effects': [{'target': 'Guard', 'op': 'add', 'value': 2}]}
    sword = {'kind': 'item', 'name': 'Sword', 'values': {'damage': 1}}
    guard = [('Guard', '10')]
    add = ('Guard', 'add', 2)
    count = pack(guard, [add])
    count[0][-1]['pieces'][0]['count'] = 'Grit + 1'
    typed = pack(guard, [add])
    typed[0][2]['effects'][0]['type'] = 'armor'
    given = pack(guard, records=[other])
    given[0][2]['gives'] = [{'kind': 'knack', 'name': 'Other Knack'}]
    own = pack(guard, records=[other])
    own[0][2]['choices'] = [{'name': 'Extra', 'from': {'kind': 'knack'}}]
    own[1]['picks']['Extra'] = ['Other Knack']
    step = pack(guard)
    step[0][-1]['effects'] = [dict(zip(('target', 'op', 'value'), add))]
    held = [('Has Knack', '0'), ('Has Other', '0'), ('Guard', '10')]
    return {
        'G1 and': (pack(guard, [(*add, 'Grit >= 1 and Grit >= 2')]), {}),
        'G1 held, not picked': (pack(guard, [(*add, 'Gift.mark >= 1')], records=[{'kind': 'gift', 'name': 'Gift One', 'mark': 1}, {
            'kind': 'creation_step', 'name': 'Later', 'order': 2, 'pieces': [{'piece': 'pick_list', 'name': 'Gift', 'from': {'kind': 'gift'}, 'optional': True}]}]), {'Guard': '10'}),
        'G2 a record gives a record': (given, {'Guard': '12'}), "G2 a record's own choice": (own, {'Guard': '12'}),
        'G4 typed bonus': (typed, {}), 'G5 the thing picked': (pack(guard, [('Knack Pick', 'add', 2)]), {}),
        'G6 one weapon': (pack(guard, [('Sword.damage', 'add', 2)], records=[sword]), {}), 'G8 count': (count, {}),
        'G9 number in words': (pack(guard, text='You gain {Guard} points.'), {}), 'G10 dice count': (pack([('Blast', '(Grit)d6')]), {}),
        'step effects': (step, {'Guard': '12'}),
        'coded holds and not': (pack(held, [('Has Knack', 'set', 1), (*add, 'Has_Knack == 1'), ('Guard', 'add', 100, 'Has_Other == 1')]), {'Guard': '12'}),
        'coded all': (pack(guard, [(*add, 'min(Grit - 3, Wits - 2) >= 0'), ('Guard', 'add', 100, 'min(Grit - 3, Wits - 3) >= 0')], {'Grit': 3, 'Wits': 2}), {'Guard': '12'}),
    }


def yes_kinds(rows):
    return [(r['enum'], r['kind']) for r in rows if r['enum'] in ENUMS and r['verdict'] == 'yes']


def picked(rows):
    return sorted(random.Random(SEED).sample(yes_kinds(rows), 10))


def write_examples(rows, out):
    packs = {f'{e}.{k}': example(e, k) for e, k in yes_kinds(rows)}
    packs.update((f'try.{n}', t) for n, t in tries().items())
    for name, ((recs, who), want) in packs.items():
        d = f'{out}/{name}'
        os.makedirs(f'{d}/pack')
        by = collections.defaultdict(list)
        for r in recs:
            by[r['kind']].append(r)
        for kind, rs in by.items():
            json.dump(rs, open(f'{d}/pack/{kind}.json', 'w'), indent=1)
        json.dump({'pack_id': 'tried-kind', 'name': 'Tried Kind', 'version': '0.1.0', 'rules_version': '1.2', 'engine': 'formula-sheet',
                   'maker': 'Example Maker', 'license': 'CC0-1.0', 'kinds': {k: len(v) for k, v in by.items()}}, open(f'{d}/pack/MANIFEST.json', 'w'), indent=1)
        json.dump({'records': recs, 'character': who, 'want': want}, open(f'{d}/engine.json', 'w'), indent=1)


def selftest(rows, want, classes, fresh):
    def broken(change):
        rs = [dict(r) for r in rows]
        fs = list(fresh)
        change(rs, fs)
        return problems(rs, want, classes, fs)

    def first(rs, verdict):
        return next(r for r in rs if r['verdict'] == verdict)

    def delete(rs, fs):
        rs.pop(0), fs.pop(0)

    cases = {
        'one row deleted': delete,
        'one row twice': lambda rs, fs: (rs.append(dict(rs[0])), fs.append(fs[0])),
        'a yes that names no place': lambda rs, fs: first(rs, 'yes').update(how='the engine can'),
        'a yes at a place that is not there': lambda rs, fs: first(rs, 'yes').update(how='engine#fn no_such_function; x'),
        'a change that is on no list': lambda rs, fs: first(rs, 'change').update(how='G99: x'),
        'a count that is off by one': lambda rs, fs: rs[0].update(uses_all_pathfinder=str(int(rs[0]['uses_all_pathfinder']) + 1)),
    }
    ok = not problems(rows, want, classes, fresh)
    print('the file as it is:', 'passes' if ok else 'FAILS')
    for name, change in cases.items():
        bad = broken(change)
        ok &= bool(bad)
        print(f'{name}:', f'fails, as it must ({bad[0]})' if bad else 'PASSES: the check is blind to it')
    return 0 if ok else 1


def main(args):
    mode = args[0] if args else ''
    rows = read()
    if mode == '--pick':
        print('\n'.join(f'{e}.{k}' for e, k in picked(rows)))
        return 0
    if mode == '--examples' and len(args) == 2:
        write_examples(rows, args[1])
        return 0
    if mode == '--tables':
        return tables(rows) or 0
    if mode == '--gaslight':
        files = sorted(p for p in glob.glob(f'{PARKED}/gaslight/**/*.json', recursive=True) if os.path.basename(p) not in ('book.json', 'LICENSE.json'))
        for p in random.Random(SEED).sample(files, 30):
            d = json.load(open(p))
            print(d['source']['path'].split('/')[-1], d['source']['line'], d['data']['name'], sep='\t')
        return 0
    if mode not in ('--check', '--selftest', '--write'):
        print(__doc__)
        return 2
    root = third_root()
    want, classes = expected_rows(root)
    fresh = counts(rows, root)
    if mode == '--write':
        write([{**r, **f} for r, f in zip(rows, fresh)])
        return 0
    if mode == '--selftest':
        return selftest(rows, want, classes, fresh)
    bad = problems(rows, want, classes, fresh) + unplaced()
    print('\n'.join(bad))
    print(f"{len(rows)} rows, {sum(len(v) for v in ENUMS.values())} kinds in {len(ENUMS)} enums, {len(pack_shapes())} shapes of the pack language, "
          f"third sample {'read' if root else 'NOT on this host: its counts and classes were not compared'}: {len(bad)} problems")
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
