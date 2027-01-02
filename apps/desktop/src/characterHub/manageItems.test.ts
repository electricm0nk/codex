import { assert, assertEqual } from '../testSupport/asserts';
import type { CharacterTraitOptionDto } from '../boundary/loadCharacterTraits';
import type { AlternateTraitRow } from './alternateTraitSelection';
import type { RacialTraitRow } from './racialTraitsModel';
import type { FeatCatalogEntryDto } from '../boundary/listFeats';
import { FEAT_VARIANT_LABELS } from '../bookLabels';
import {
  CHARACTER_TRAIT_LIMIT,
  TRAIT_GROUP_LABELS,
  alternateTraitItems,
  characterTraitItems,
  featItems,
  traitBonusSummary,
  traitCountProblem,
  traitGroupLimits,
} from './manageItems';

const altRow = (over: Record<string, unknown> = {}): AlternateTraitRow =>
  ({
    alternate: { key: 'Dwarf ~ Saltbeard', name: 'Saltbeard', book: 'ARG', sourcePage: 'p.50', replaces: [{ name: 'Stability' }], setsFlags: [] },
    selected: false,
    disabledReason: null,
    description: 'You have a +2 bonus on Survival.',
    droppedArgs: [],
    ...over,
  }) as unknown as AlternateTraitRow;

const innateRow = (over: Record<string, unknown> = {}): RacialTraitRow =>
  ({ key: 'Dwarf ~ Hardy', name: 'Hardy', book: 'CRB', role: 'default', roleLabel: 'Standard', text: '+2 against poison.', droppedArgs: [], ...over }) as unknown as RacialTraitRow;

const trait = (over: Partial<CharacterTraitOptionDto> = {}): CharacterTraitOptionDto => ({
  id: 'trait:trait_acrobat',
  name: 'Acrobat',
  description: 'You have always been nimble.',
  skills: ['Acrobatics'],
  bonus: 1,
  skillOptions: [],
  choiceSetId: null,
  save: null,
  otherPillars: [],
  abilitySubstitution: null,
  isDrawback: false,
  ...over,
});

const feat = (over: Partial<FeatCatalogEntryDto> = {}): FeatCatalogEntryDto => ({
  key: 'feat:power_attack',
  category: 'Combat',
  name: 'Power Attack',
  description: 'You can make powerful attacks.',
  source: 'Crb',
  chooserTargetKind: null,
  eligibility: { eligible: true, unavailableReason: null, met: ['Str 13'], unmet: [], unverified: [], prerequisiteCount: 1 },
  ...over,
} as FeatCatalogEntryDto);

function verifiesFeatItemsCarryTheDraftsVerdicts() {
  const [ok, no, chooser, plain, weapon, weaponUnmet] = featItems([
    feat(),
    feat({ key: 'feat:improved_crit', name: 'Improved Critical', eligibility: { eligible: false, unavailableReason: 'BAB +8 required', met: [], unmet: ['BAB +8'], unverified: [], prerequisiteCount: 1 } }),
    feat({ key: 'feat:skill_focus', name: 'Skill Focus', chooserTargetKind: 'Skill' }),
    feat({ key: 'feat:dodge', name: 'Dodge', eligibility: undefined }),
    feat({ key: 'feat:weapon_focus', name: 'Weapon Focus', chooserTargetKind: 'Weapon' }),
    feat({ key: 'feat:exotic_weapon_proficiency', name: 'Exotic Weapon Proficiency', chooserTargetKind: 'Weapon', eligibility: { eligible: false, unavailableReason: 'BAB +1 required', met: [], unmet: ['BAB +1'], unverified: [], prerequisiteCount: 1 } }),
  ]);
  // The create form asks each feat's target under Feats, so a qualified chooser feat can be selected here.
  assertEqual(weapon.qualified, true, 'a weapon feat the character qualifies for is selectable');
  assertEqual(weaponUnmet.qualified, false, 'a weapon feat the character does not qualify for is not');
  assertEqual(weaponUnmet.unqualifiedReason, 'BAB +1 required', 'with the engine\'s reason');
  assertEqual(ok.qualified, true, 'an eligible feat is qualified');
  assert(ok.label.includes('Power Attack') && ok.label.includes('Core Rulebook') && !ok.label.includes('Crb'), 'label names the feat and its book by title');
  assert((ok.description ?? '').includes('powerful attacks'), 'the description is carried');
  assert((ok.description ?? '').includes('Str 13'), 'with the prerequisites it meets');
  assertEqual(no.qualified, false, 'an ineligible feat is not qualified');
  assertEqual(no.unqualifiedReason, 'BAB +8 required', 'with the engine\'s reason');
  assertEqual(chooser.qualified, true, 'a skill feat is selectable: the create form asks its skill under Feats');
  assertEqual(chooser.unqualifiedReason, undefined, 'and is not sent to the sheet for its target');
  assertEqual(plain.qualified, true, 'no verdict means no restriction');
  assertEqual(featItems([feat(), feat()]).length, 1, 'a key listed twice is offered once');
}

function verifiesEveryFeatSourceTheCorpusServesNamesItsBookByTitle() {
  for (const [variant, title] of Object.entries(FEAT_VARIANT_LABELS)) {
    assert(title !== variant && title.length > 0, `variant ${variant} has a title that is not the variant name`);
    const [item] = featItems([feat({ key: `feat:${variant}`, source: variant } as Partial<FeatCatalogEntryDto>)]);
    assert(item.label.endsWith(`(${title})`), `${variant} reads as ${title}`);
  }
}

function verifiesAlternateTraitsBecomeSelectableItemsAndStandardOnesBecomeInnate() {
  const items = alternateTraitItems([altRow()], [innateRow()]);
  assertEqual(items.length, 2, 'one alternate and one innate');
  const alt = items[0];
  assertEqual(alt.id, 'Dwarf ~ Saltbeard', 'the corpus key is the id');
  assert(alt.label.includes('Saltbeard') && alt.label.includes('Advanced Race Guide') && !alt.label.includes('ARG'), 'label names the trait and its book by title');
  assert((alt.description ?? '').includes('+2 bonus on Survival'), 'the engine-rendered prose is the description');
  assert((alt.description ?? '').includes('Replaces Stability'), 'and says what it replaces');
  assertEqual(alt.qualified, true, 'an available alternate is qualified');
  const innate = items[1];
  assertEqual(innate.innate, true, 'a standard racial trait is innate');
  assert(innate.id !== 'Dwarf ~ Hardy', 'its id cannot collide with a selectable key');
  assertEqual(innate.description, '+2 against poison.', 'with the engine prose');
}

function verifiesALockedOutAlternateIsUnqualifiedWithTheBackendsReason() {
  const [locked] = alternateTraitItems([altRow({ disabledReason: 'Excluded by Dwarf ~ Other' })], []);
  assertEqual(locked.qualified, false, 'a locked-out alternate cannot be taken');
  assertEqual(locked.unqualifiedReason, 'Excluded by Dwarf ~ Other', 'the reason is the backend\'s own');
}

function verifiesAnIncompleteDescriptionIsFlagged() {
  const [alt] = alternateTraitItems([altRow({ droppedArgs: ['DC'] })], []);
  assert((alt.description ?? '').includes('could not resolve DC'), 'a description the engine could not complete says so');
}

function verifiesTraitBonusSummaries() {
  assertEqual(traitBonusSummary(trait()), '+1 Acrobatics', 'a flat skill bonus');
  assertEqual(traitBonusSummary(trait({ skills: [], save: 'Will', bonus: 1 })), '+1 Will save', 'a save bonus');
  assertEqual(
    traitBonusSummary(trait({ skills: [], skillOptions: [{ skillId: 'skill:climb', name: 'Climb' }, { skillId: 'skill:swim', name: 'Swim' }], bonus: 1 })),
    '+1 choice of Climb, Swim',
    'a fixed choice of skills'
  );
  assertEqual(
    traitBonusSummary(trait({ skills: [], otherPillars: [{ label: 'Initiative checks', bonus: 2 }] })),
    '+2 Initiative checks',
    'a non-skill pillar'
  );
}

function verifiesCharacterTraitsAreAllQualifiedAndCarryTheirNumbers() {
  const items = characterTraitItems([trait(), trait({ id: 'trait:other', name: 'Other', skills: ['Climb'], bonus: 1 })]);
  assertEqual(items.length, 2, 'every trait is an option');
  assertEqual(items[0].id, 'trait:trait_acrobat', 'the wire id is the item id');
  assert((items[0].description ?? '').includes('+1 Acrobatics'), 'the numbers lead the description');
  assert((items[0].description ?? '').includes('always been nimble'), 'followed by the trait text');
  assert(items.every((item) => item.qualified), 'a character trait has no prerequisites here');
  assertEqual(CHARACTER_TRAIT_LIMIT, 2, 'PF1 gives two traits');
}

// Brief 1 F3 (PF1 Ultimate Campaign): two traits; taking one drawback gives a third; never two drawbacks.
function verifiesADrawbackBuysAThirdTrait() {
  const options = [
    trait(),
    trait({ id: 'trait:b', name: 'B' }),
    trait({ id: 'trait:c', name: 'C' }),
    trait({ id: 'drawback:vain', name: 'Vain', skills: [], bonus: 0, isDrawback: true, description: 'You are sensitive.' }),
    trait({ id: 'drawback:pride', name: 'Pride', skills: [], bonus: 0, isDrawback: true }),
  ];
  const items = characterTraitItems(options);
  assertEqual(items.map((item) => item.group).join(','), 'trait,trait,trait,drawback,drawback', 'traits and drawbacks count against their own limits');
  assert((items[3]!.description ?? '').startsWith('Drawback: taking one gives a third trait.'), 'a drawback says what it is for');
  assertEqual(JSON.stringify(traitGroupLimits(options, [])), JSON.stringify({ trait: 2, drawback: 1 }), 'two traits, room for one drawback');
  assertEqual(JSON.stringify(traitGroupLimits(options, ['drawback:vain'])), JSON.stringify({ trait: 3, drawback: 1 }), 'a drawback makes room for a third trait');
  assertEqual(TRAIT_GROUP_LABELS.drawback, 'Drawbacks', 'named for the remaining line');
  assertEqual(JSON.stringify(traitGroupLimits([trait()], [])), JSON.stringify({ trait: 2 }), 'no drawback offered, no drawback limit shown');
  assertEqual(traitCountProblem(options, ['trait:trait_acrobat', 'trait:b', 'trait:c', 'drawback:vain']), null, 'three traits and one drawback is legal');
  assertEqual(
    traitCountProblem(options, ['trait:trait_acrobat', 'trait:b', 'trait:c']),
    'Three traits need a drawback: take one drawback or remove a trait.',
    'removing the drawback leaves one trait too many, and that is said'
  );
  assertEqual(traitCountProblem(options, ['drawback:vain', 'drawback:pride']), 'Only one drawback may be taken.', 'two drawbacks are refused');
}

verifiesADrawbackBuysAThirdTrait();
verifiesAlternateTraitsBecomeSelectableItemsAndStandardOnesBecomeInnate();
verifiesALockedOutAlternateIsUnqualifiedWithTheBackendsReason();
verifiesAnIncompleteDescriptionIsFlagged();
verifiesTraitBonusSummaries();
verifiesCharacterTraitsAreAllQualifiedAndCarryTheirNumbers();
verifiesFeatItemsCarryTheDraftsVerdicts();
verifiesEveryFeatSourceTheCorpusServesNamesItsBookByTitle();
console.log('manageItems.test.ts: all assertions passed');
