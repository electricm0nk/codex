import {
  buildSpellPickerOffering,
  castableSpellLevels,
  castingClassIds,
  copiedSpellKeys,
  describeSpellAcquisition,
  describeSpellSchoolAndLevel,
  itemSpellLines,
  resolveSelectedSpellEntries,
  powerLines,
  spellLevelSections,
  spellSourceClassIds,
  spellbookClass,
  spellsTabOpening,
  wholeListClassIds,
  withWholeClassLists,
} from './spellsTabModel';
import type { ProgressionLedgerDto } from '../boundary/listProgressionLedger';
import type { ExplanationDto } from '../boundary/loadSavedCharacterDetail';
import type { SpellCatalogEntryDto } from '../boundary/loadSpellCatalog';
import type { ClassSpellLevelsDto } from '../boundary/loadClassSpellLevels';
import type { SpellSelectionDto } from '../boundary/loadSavedCharacterDetail';
import { assert, assertEqual } from '../testSupport/asserts';
import { installClassRoster } from './classRoster';
import { classRosterWire } from '../testSupport/classRosterWire';

/**
 * The Spells tab previously rendered ONLY `corpusDerived.schoolCoverage`,
 * which `load_saved_character` resolves against the desktop crate's
 * two-record bundled fixture bundle (`corpus_fixtures.rs`'s
 * `SPELL_FIXTURES` — `spell_abjuration.txt`, `spell_illusion.txt`). Every
 * other real, persisted spell a character held fell through to
 * `unresolvedSpellIds` and reached the player as a bare internal id string
 * — the exact shape of the feats defect, with all 652 records present and
 * correct in `SPELL_LIST` and already served by the working `list_spells`
 * command the Add Spell picker uses.
 *
 * These tests pin the resolution the tab now performs against that real
 * catalog: name, school, level and effect text, with a raw-id fallback that
 * never hides a selection.
 */

const CATALOG: SpellCatalogEntryDto[] = [
  {
    key: 'Shield',
    book: 'CRB',
    school: 'Abjuration',
    level: 1,
    description: 'Invisible disc gives +4 to AC, blocks magic missiles.',
    duration: null,
    range: null,
  },
  {
    key: 'Magic Missile',
    book: 'CRB',
    school: 'Evocation',
    level: 1,
    description: '1d4+1 damage; +1 missile per two levels above 1st (max 5).',
    duration: null,
    range: null,
  },
  {
    key: "Mage's Disjunction",
    book: 'CRB',
    school: 'Abjuration',
    level: 9,
    description: 'Dispels magic, disenchants magic items.',
    duration: null,
    range: null,
  },
  // Shape of a real `apg_spells.lst` gap: a record that exists and
  // resolves, but whose corpus row states no school, class list or description.
  {
    key: 'Corpus Gap Spell',
    book: 'APG',
    school: null,
    level: null,
    description: null,
    duration: null,
    range: null,
  },
];

/**
 * The canonical example of the per-class level defect. Its real corpus tag
 * is `CLASSES:Bard=1|Sorcerer,Wizard=2`, so the catalog record's own
 * `level` is 1 — the Bard level — and a Wizard's sheet showed "Level 1"
 * for a spell a Wizard learns at 2.
 */
const HIDEOUS_LAUGHTER: SpellCatalogEntryDto = {
  key: 'Hideous Laughter',
  book: 'CRB',
  school: 'Enchantment',
  level: 1,
  description: 'The subject perceives everything as hilariously funny.',
  duration: null,
  range: null,
};

const CATALOG_WITH_HIDEOUS_LAUGHTER: SpellCatalogEntryDto[] = [...CATALOG, HIDEOUS_LAUGHTER];

/** Shaped exactly like the `list_class_spell_levels` response's rows. */
const CLASS_LEVELS: ClassSpellLevelsDto[] = [
  {
    classId: 'class:wizard',
    known: true,
    spellcasting: 'listIngested',
    spellType: 'Arcane',
    knowsWholeList: false,
    entries: [
      { key: 'Hideous Laughter', level: 2 },
      { key: 'Magic Missile', level: 1 },
      { key: "Mage's Disjunction", level: 9 },
      { key: 'Shield', level: 1 },
    ],
  },
  {
    classId: 'class:bard',
    known: true,
    spellcasting: 'listIngested',
    spellType: 'Arcane',
    knowsWholeList: false,
    entries: [{ key: 'Hideous Laughter', level: 1 }],
  },
  // A real class the engine has ingested no spell list for. It names
  // itself in genuine corpus `CLASSES:` tags, so its levels are knowable —
  // they just are not known here, and must not be guessed.
  { classId: 'class:magus', known: false, entries: [], spellcasting: 'casterListNotIngested', spellType: 'Arcane', knowsWholeList: false },
];

function selection(
  spellId: string,
  acquisitionMode: SpellSelectionDto['acquisitionMode'] = 'Known',
  sourceClassId = 'class:wizard'
): SpellSelectionDto {
  return { spellId, sourceClassId, acquisitionMode };
}

function verifiesASelectedSpellResolvesToItsRealNameSchoolLevelAndEffectText() {
  const [row] = resolveSelectedSpellEntries([selection('Magic Missile')], CATALOG);
  assertEqual(row.name, 'Magic Missile', 'a resolved spell renders its real name, not the raw id');
  assertEqual(row.school, 'Evocation', 'a resolved spell carries its real school');
  assertEqual(row.level, 1, 'a resolved spell carries its real level');
  assertEqual(
    row.effectText,
    '1d4+1 damage; +1 missile per two levels above 1st (max 5).',
    'the effect text from SPELL_LIST reaches the row verbatim'
  );
  assert(row.resolved, 'a spell present in the catalog is marked resolved');
}

function verifiesAnUnresolvableSpellFallsBackToTheRawIdRatherThanBeingHidden() {
  const rows = resolveSelectedSpellEntries([selection('Not A Real Spell')], CATALOG);
  assertEqual(rows.length, 1, 'an unresolvable selection still produces a row — never silently dropped');
  assertEqual(rows[0].name, 'Not A Real Spell', 'an unresolvable selection falls back to its raw id as the name');
  assertEqual(rows[0].school, null, 'an unresolvable selection fabricates no school');
  assertEqual(rows[0].level, null, 'an unresolvable selection fabricates no level');
  assertEqual(rows[0].effectText, null, 'an unresolvable selection fabricates no effect text');
  assert(!rows[0].resolved, 'an unresolvable selection is marked unresolved');
}

function verifiesEverySelectionProducesExactlyOneRowInInputOrder() {
  const rows = resolveSelectedSpellEntries(
    [selection('Magic Missile'), selection('Nonsense'), selection('Shield')],
    CATALOG
  );
  assertEqual(rows.length, 3, 'one row per selection, never fewer');
  assertEqual(rows[0].name, 'Magic Missile', 'input order is preserved');
  assertEqual(rows[1].name, 'Nonsense', 'input order is preserved across an unresolved row');
  assertEqual(rows[2].name, 'Shield', 'input order is preserved');
}

function verifiesResolutionToleratesCaseAndPunctuationDriftInTheStoredId() {
  const [row] = resolveSelectedSpellEntries([selection('mages disjunction')], CATALOG);
  assertEqual(
    row.name,
    "Mage's Disjunction",
    'a stored id differing only by case/punctuation still resolves to the real catalog record'
  );
  assertEqual(row.level, 9, 'the fold-matched record carries its real level');
}

function verifiesASpellTheOverrideLetInReadsAsThat() {
  const entry = { acquisitionMode: 'Known', sourceClassId: 'override:spells_outside_class_list' } as Parameters<typeof describeSpellAcquisition>[0];
  assertEqual(describeSpellAcquisition(entry), 'Known · Allowed by override', 'the row says how the spell got here');
}

function verifiesTheRawStoredIdIsAlwaysPreservedForProvenance() {
  const [row] = resolveSelectedSpellEntries([selection('mages disjunction')], CATALOG);
  assertEqual(row.raw, 'mages disjunction', 'the raw persisted id is preserved verbatim on every row');
}

function verifiesAcquisitionAndSourceClassReachTheRow() {
  const [row] = resolveSelectedSpellEntries([selection('Shield', 'Prepared')], CATALOG);
  assertEqual(row.acquisitionMode, 'Prepared', 'the persisted acquisition mode reaches the row');
  assertEqual(row.sourceClassId, 'class:wizard', 'the persisted source class reaches the row');
}

function verifiesAcquisitionDescriptionReadsForAPlayer() {
  assertEqual(
    describeSpellAcquisition(resolveSelectedSpellEntries([selection('Shield', 'Prepared')], CATALOG)[0]),
    'Prepared · Wizard',
    'the acquisition line names the mode and the human-readable source class'
  );
}

/**
 * SD-36 F4c: the source-class label is the served roster's, for any class a character can hold —
 * a newly offered base class and a prestige class taken at level-up alike — not a title-cased id.
 */
function verifiesTheSourceClassLabelIsTheServedRosterLabel() {
  installClassRoster(classRosterWire());
  const psychicWarrior = resolveSelectedSpellEntries([selection('Shield', 'Known', 'class:psychic_warrior')], CATALOG)[0];
  assertEqual(describeSpellAcquisition(psychicWarrior), 'Known · Psychic Warrior', 'a newly offered base class');
  const theurge = resolveSelectedSpellEntries([selection('Shield', 'Prepared', 'class:mystic_theurge')], CATALOG)[0];
  assertEqual(describeSpellAcquisition(theurge), 'Prepared · Mystic Theurge', 'a prestige class, off its withheld row');
}

function verifiesAnEmptyCatalogStillRendersEverySelectionAsRawIds() {
  const rows = resolveSelectedSpellEntries([selection('Shield'), selection('Magic Missile')], []);
  assertEqual(rows.length, 2, 'a failed catalog load hides nothing');
  assertEqual(rows[0].name, 'Shield', 'a failed catalog load falls back to raw ids, which are still honest data');
  assert(!rows[0].resolved, 'a failed catalog load marks rows unresolved rather than claiming detail it lacks');
}

function verifiesTheSchoolAndLevelLineNamesTheBook() {
  // With the per-class response present, the level is stated as that
  // class's level. The bare "Level 1" this once read was the record's
  // minimum across classes wearing a label it had not earned.
  assertEqual(
    describeSpellSchoolAndLevel(
      resolveSelectedSpellEntries([selection('Magic Missile')], CATALOG, CLASS_LEVELS)[0]
    ),
    'Core Rulebook · Evocation · Wizard level 1',
    'a fully populated row names its book, school and the level for its own class'
  );
}

function verifiesARecordWithRealCorpusGapsClaimsNoSchoolOrLevel() {
  const [row] = resolveSelectedSpellEntries([selection('Corpus Gap Spell')], CATALOG);
  assert(row.resolved, 'a record that exists but has corpus gaps still counts as resolved');
  assertEqual(row.school, null, 'a corpus gap is reported as absent, not filled in');
  assertEqual(row.level, null, 'a corpus gap is reported as absent, not filled in');
  assertEqual(row.effectText, null, 'a corpus gap is reported as absent, not filled in');
  assertEqual(
    describeSpellSchoolAndLevel(row),
    "Advanced Player's Guide",
    'a row with a known book but no school/level names only the book, claiming neither'
  );
}

function verifiesAnUnresolvedRowMakesNoSchoolLevelOrBookClaim() {
  const [row] = resolveSelectedSpellEntries([selection('Not A Real Spell')], CATALOG);
  assertEqual(row.book, null, 'an unresolvable selection fabricates no book');
  assertEqual(describeSpellSchoolAndLevel(row), null, 'an unresolvable selection renders no detail line');
}

/**
 * The bug, at the surface a player reads. Before this, both rows below
 * rendered "Level 1" — the catalog record's minimum-across-classes level.
 */
function verifiesAWizardSeesHideousLaughterAtLevelTwoAndABardAtLevelOne() {
  const [wizardRow, bardRow] = resolveSelectedSpellEntries(
    [
      selection('Hideous Laughter', 'Known', 'class:wizard'),
      selection('Hideous Laughter', 'Known', 'class:bard'),
    ],
    CATALOG_WITH_HIDEOUS_LAUGHTER,
    CLASS_LEVELS
  );

  assertEqual(wizardRow.level, 1, "the catalog record's own level is still reported verbatim");
  assertEqual(wizardRow.classLevel, 2, 'a Wizard learns Hideous Laughter at 2, not the record-wide 1');
  assertEqual(wizardRow.classLevelStatus, 'class-level', 'the Wizard level is genuinely known');
  assertEqual(
    describeSpellSchoolAndLevel(wizardRow),
    'Core Rulebook · Enchantment · Wizard level 2',
    'the level line names the class it applies to and shows that class’s real level'
  );

  assertEqual(bardRow.classLevel, 1, 'a Bard learns Hideous Laughter at 1');
  assertEqual(
    describeSpellSchoolAndLevel(bardRow),
    'Core Rulebook · Enchantment · Bard level 1',
    'the same spell reads differently for a different source class — no arbitration needed'
  );
}

/**
 * The multiclass rule: each row is resolved against its OWN persisted
 * `sourceClassId`, so a character holding two classes never needs a
 * "primary class" tiebreak. Both rows above are on one character here.
 */
function verifiesEachRowUsesItsOwnSourceClassOnAMulticlassCharacter() {
  const rows = resolveSelectedSpellEntries(
    [
      selection('Magic Missile', 'Known', 'class:wizard'),
      selection('Hideous Laughter', 'Known', 'class:bard'),
      selection('Hideous Laughter', 'Prepared', 'class:wizard'),
    ],
    CATALOG_WITH_HIDEOUS_LAUGHTER,
    CLASS_LEVELS
  );
  assertEqual(rows[0].classLevel, 1, 'Magic Missile is a 1st-level Wizard spell');
  assertEqual(rows[1].classLevel, 1, 'the Bard row takes the Bard level');
  assertEqual(rows[2].classLevel, 2, 'the Wizard row takes the Wizard level, on the same character');
}

/**
 * A class the engine has no ingested list for must not be handed the
 * catalog level as if it were that class's level. The record's own number
 * is still real data, so it is shown — explicitly labelled as what it is.
 */
function verifiesAnUningestedSourceClassLabelsTheRecordLevelRatherThanClaimingIt() {
  const [row] = resolveSelectedSpellEntries(
    [selection('Hideous Laughter', 'Known', 'class:magus')],
    CATALOG_WITH_HIDEOUS_LAUGHTER,
    CLASS_LEVELS
  );
  assertEqual(row.classLevel, null, 'no per-class level is invented for an uningested class');
  assertEqual(row.classLevelStatus, 'class-list-unknown', 'the gap is named as a gap');
  assertEqual(
    describeSpellSchoolAndLevel(row),
    'Core Rulebook · Enchantment · Lowest class level 1',
    'the record level is shown only under a label saying what it actually measures'
  );
}

/** A class id absent from the response entirely behaves like an unknown class. */
function verifiesASourceClassMissingFromTheResponseIsTreatedAsUnknown() {
  const [row] = resolveSelectedSpellEntries(
    [selection('Hideous Laughter', 'Known', 'class:fighter')],
    CATALOG_WITH_HIDEOUS_LAUGHTER,
    CLASS_LEVELS
  );
  assertEqual(row.classLevelStatus, 'class-list-unknown', 'an unrequested class claims no level');
  assertEqual(row.classLevel, null, 'an unrequested class fabricates no level');
}

/**
 * A known class whose list simply does not contain the spell is a
 * different fact from "we have no list for this class", and reads
 * differently: no Bard casts Mage's Disjunction at any level.
 */
function verifiesASpellOffTheClassListSaysSoRatherThanShowingALevel() {
  const [row] = resolveSelectedSpellEntries(
    [selection("Mage's Disjunction", 'Known', 'class:bard')],
    CATALOG_WITH_HIDEOUS_LAUGHTER,
    CLASS_LEVELS
  );
  assertEqual(row.classLevel, null, 'a spell off the class list has no level for that class');
  assertEqual(row.classLevelStatus, 'not-on-class-list', 'the two kinds of absence stay distinguishable');
  assertEqual(
    describeSpellSchoolAndLevel(row),
    'Core Rulebook · Abjuration · Not on the Bard spell list',
    'a spell no Bard can cast says so instead of showing the record level'
  );
}

/** Before the per-class response arrives, no row may claim a class level. */
function verifiesNoClassLevelIsClaimedBeforeTheResponseLoads() {
  const [row] = resolveSelectedSpellEntries(
    [selection('Hideous Laughter')],
    CATALOG_WITH_HIDEOUS_LAUGHTER,
    []
  );
  assertEqual(row.classLevel, null, 'nothing is claimed while the per-class data is still loading');
  assertEqual(row.classLevelStatus, 'class-list-unknown', 'the loading state reads as unknown, not as a level');
  assertEqual(
    describeSpellSchoolAndLevel(row),
    'Core Rulebook · Enchantment · Lowest class level 1',
    'the pre-load line still labels the record level honestly'
  );
}

/** An unresolved selection claims nothing at all, class level included. */
function verifiesAnUnresolvedRowClaimsNoClassLevelEither() {
  const [row] = resolveSelectedSpellEntries(
    [selection('Not A Real Spell')],
    CATALOG_WITH_HIDEOUS_LAUGHTER,
    CLASS_LEVELS
  );
  assertEqual(row.classLevel, null, 'an unresolvable selection fabricates no class level');
  assertEqual(row.classLevelStatus, 'class-list-unknown', 'an unresolvable selection makes no class claim');
  assertEqual(describeSpellSchoolAndLevel(row), null, 'an unresolvable selection still renders no detail line');
}

/** The class-level lookup tolerates the same id drift the catalog fold does. */
function verifiesClassLevelResolutionToleratesTheSameIdDriftAsTheCatalog() {
  const [row] = resolveSelectedSpellEntries(
    [selection('hideous laughter')],
    CATALOG_WITH_HIDEOUS_LAUGHTER,
    CLASS_LEVELS
  );
  assertEqual(row.classLevel, 2, 'a case-drifted stored id still reaches the real per-class level');
}

/**
 * What the tab must request from the backend: the distinct source classes
 * its own rows actually reference, so a character never pulls lists it has
 * no spells from.
 */
function verifiesTheDistinctSourceClassesAreDerivedFromTheSelectionsThemselves() {
  const ids = spellSourceClassIds([
    selection('Magic Missile', 'Known', 'class:wizard'),
    selection('Hideous Laughter', 'Known', 'class:bard'),
    selection('Shield', 'Prepared', 'class:wizard'),
  ]);
  assertEqual(ids.length, 2, 'each source class is requested once, not once per spell');
  assertEqual(ids[0], 'class:bard', 'the request list is sorted so it is stable across renders');
  assertEqual(ids[1], 'class:wizard', 'the request list is sorted so it is stable across renders');
  assertEqual(spellSourceClassIds([]).length, 0, 'a character with no spells requests nothing');
}

/** A spells-known engine row, in the id shape `spellDialogModel.ts`'s `KNOWN_ID` reads. */
function knownRow(classToken: string, spellLevel: number, value: number): ExplanationDto {
  return { id: `class_chassis.${classToken}.spontaneous.spells_known.spell_level_${spellLevel}`, value, detail: 'engine row' } as ExplanationDto;
}

function verifiesTheTabHasOneSectionPerSpellLevelInLevelOrder() {
  const rows = resolveSelectedSpellEntries(
    [selection("Mage's Disjunction"), selection('Shield'), selection('Hideous Laughter'), selection('Magic Missile')],
    CATALOG_WITH_HIDEOUS_LAUGHTER,
    CLASS_LEVELS
  );
  const sections = spellLevelSections(rows, []);
  assertEqual(sections.map((section) => section.heading).join('|'), 'Level 1|Level 2|Level 9', 'one section per spell level, lowest first');
  assertEqual(sections[0].rows.map((row) => row.name).join('|'), 'Shield|Magic Missile', 'a section holds the spells of its level in saved order');
  assertEqual(sections[1].rows[0].name, 'Hideous Laughter', 'a wizard reads Hideous Laughter under level 2, its wizard level');
  assertEqual(sections[0].known.length, 0, 'a caster with no spells-known row shows no known count');
}

function verifiesACasterWhoKnowsSpellsReadsKnownNOfMPerLevel() {
  const levels: ClassSpellLevelsDto[] = [
    { classId: 'class:sorcerer', known: true, spellcasting: 'listIngested', spellType: 'Arcane', knowsWholeList: false, entries: [{ key: 'Shield', level: 1 }, { key: 'Magic Missile', level: 1 }] },
  ];
  const rows = resolveSelectedSpellEntries(
    [selection('Shield', 'Known', 'class:sorcerer'), selection('Magic Missile', 'Known', 'class:sorcerer')],
    CATALOG,
    levels
  );
  const sections = spellLevelSections(rows, [knownRow('sorcerer', 0, 4), knownRow('sorcerer', 1, 2)]);
  assertEqual(sections.map((section) => section.heading).join('|'), 'Level 0|Level 1', 'a level the engine caps gets its section even with no spell in it yet');
  assertEqual(sections[0].known.join('|'), 'Sorcerer: known 0 of 4', 'an empty level still reads its cap');
  assertEqual(sections[1].known.join('|'), 'Sorcerer: known 2 of 2', 'the count is the known spells of that class at that level, the cap the engine row');
}

function verifiesARowWithNoClassLevelIsSectionedApartNotGuessed() {
  const rows = resolveSelectedSpellEntries([selection('Shield', 'Known', 'class:magus'), selection('Magic Missile')], CATALOG, CLASS_LEVELS);
  const sections = spellLevelSections(rows, []);
  assertEqual(sections.map((section) => section.heading).join('|'), 'Level 1|Level not known', 'a row with no class level is not filed under the record minimum');
  assertEqual(sections[1].rows[0].name, 'Shield', 'the magus row sits in the not-known section');
}

function verifiesEachSpellShowsItsComponentCodes() {
  const catalog: SpellCatalogEntryDto[] = [{ ...CATALOG[0], components: 'V, S' }, CATALOG[1]];
  const rows = resolveSelectedSpellEntries([selection('Shield'), selection('Magic Missile')], catalog);
  assertEqual(rows[0].components, 'V, S', 'the catalog record component codes reach the row verbatim');
  assertEqual(rows[1].components, null, 'a record without codes carries null, never a guessed code');
}

/** An engine row in the given id, as the saved detail serves it. */
function engineRow(id: string, value: number): ExplanationDto {
  return { id, value, detail: 'engine row' } as ExplanationDto;
}

/** A spellbook caster's catalog: two 1st-level spells, a 3rd and a 5th. */
const BOOK_CATALOG: SpellCatalogEntryDto[] = [
  CATALOG[0],
  CATALOG[1],
  { key: 'Fireball', book: 'CRB', school: 'Evocation', level: 3, description: '1d6 damage per level, 20-ft. radius.', duration: null, range: null },
  { key: 'Cone of Cold', book: 'CRB', school: 'Evocation', level: 5, description: '1d6/level cold damage.', duration: null, range: null },
];

/** A ledger whose only copied spell is `spellId` for `classId`; every other spell came in by "add". */
function ledgerCopying(classId: string, spellId: string): ProgressionLedgerDto {
  return {
    levels: [],
    withoutLevel: {
      feats: [],
      spells: [
        { id: 'Shield', classId, wayIn: 'add' },
        { id: spellId, classId, wayIn: 'copy' },
      ],
      ranks: [],
      abilityIncreases: [],
    },
  };
}

/**
 * A Wizard 3: the engine's per-day rows for levels 0-2 (the levels it casts) and its spellbook rows
 * (every cantrip; 7 of level 1 or higher; 2 of level 2 or higher). Two 1st-level spells were added,
 * a 5th-level one copied from a found book.
 */
function verifiesAWizardTabHoldsPerDayNumbersBookRoomAndMarksACopiedSpellItCannotCastYet() {
  const explanations = [
    engineRow('class_spell.wizard.total_spells_per_day.spell_level_0', 4),
    engineRow('class_spell.wizard.total_spells_per_day.spell_level_1', 3),
    engineRow('class_spell.wizard.total_spells_per_day.spell_level_2', 2),
    engineRow('class_spell.wizard.spellbook_size.spell_level_0', 21),
    engineRow('class_spell.wizard.spellbook_size.spell_level_1_and_higher', 7),
    engineRow('class_spell.wizard.spellbook_size.spell_level_2_and_higher', 2),
  ];
  const levels: ClassSpellLevelsDto[] = [
    {
      classId: 'class:wizard',
      known: true,
      spellcasting: 'listIngested',
      spellType: 'Arcane',
      knowsWholeList: false,
      entries: [{ key: 'Shield', level: 1 }, { key: 'Magic Missile', level: 1 }, { key: 'Fireball', level: 3 }, { key: 'Cone of Cold', level: 5 }],
    },
  ];
  const rows = resolveSelectedSpellEntries([selection('Shield'), selection('Magic Missile'), selection('Cone of Cold')], BOOK_CATALOG, levels);
  const sections = spellLevelSections(rows, explanations, copiedSpellKeys(ledgerCopying('class:wizard', 'Cone of Cold')));

  assertEqual(sections.map((section) => section.heading).join('|'), 'Level 0|Level 1|Level 2|Level 5', 'a section for every castable level, and one for the copied spell');
  for (const [index, count] of [4, 3, 2].entries()) {
    assertEqual(sections[index].perDay.join('|'), `Wizard: ${count} per day`, `level ${index} states the engine's per-day number`);
  }
  assertEqual(sections[3].perDay.length, 0, 'a level the wizard cannot cast has no per-day number');
  assertEqual(sections[0].spellbook.join('|'), 'Wizard: 21 of 21 left at this level', 'every cantrip still fits');
  assertEqual(sections[1].spellbook.join('|'), 'Wizard: 5 of 7 left at this level', 'two added 1st-level spells take two of the seven');
  assertEqual(sections[2].spellbook.join('|'), 'Wizard: 2 of 2 left at this level', 'the level-2 bound is its own row');
  assertEqual(sections[3].spellbook.length, 0, 'no room is stated at a level the class does not add to yet');

  const cone = sections[3].rows[0];
  assertEqual(cone.name, 'Cone of Cold', 'the copied level-5 spell is in the spellbook');
  assert(cone.notCastableYet, 'a level-5 spell on a wizard 3 is marked not castable yet');
  assertEqual(cone.wayIn, 'copy', 'the copied spell shows its way in');
  assertEqual(describeSpellAcquisition(cone), 'Known · Wizard · copied from a spellbook', 'the row reads its way in');
  const shield = sections[1].rows[0];
  assert(!shield.notCastableYet, 'a 1st-level spell is castable');
  assertEqual(describeSpellAcquisition(shield), 'Known · Wizard · added to the spellbook', 'an added spell reads so');
}

/** The tab's first sentence names only what the tab does not show: never slot totals above engine per-day lines. */
function verifiesTheOpeningSentenceDoesNotDenyThePerDayNumbersUnderIt() {
  const explanations = [engineRow('class_spell.wizard.total_spells_per_day.spell_level_1', 3)];
  const sections = spellLevelSections([], explanations);
  assertEqual(sections[0].perDay.join('|'), 'Wizard: 3 per day', 'the tab prints a per-day line');
  const opening = spellsTabOpening(sections, false);
  assert(!/slot totals/i.test(opening), `with a per-day line the opening does not deny it: "${opening}"`);
  assertEqual(opening, 'Spells this character knows, from the real spell catalog. Save DCs are not shown for this build yet.', 'only the missing save DC is named');
  assertEqual(
    spellsTabOpening([], false),
    'Spells this character knows, from the real spell catalog. Save DCs and spells per day are not shown for this build yet.',
    'with no per-day line, both missing numbers are named'
  );
  assertEqual(spellsTabOpening(sections, true), 'Spells this character knows, from the real spell catalog. Save DCs and slot totals below are real computed values.', 'a build with a save DC block keeps its line');
}

/** The same test for a Magus 4 (E8.1's spellbook kind), its ids namespaced by its book. */
function verifiesAMagusTabHoldsPerDayNumbersAndMarksACopiedSpellItCannotCastYet() {
  const explanations = [
    engineRow('class_spell.um.magus.total_spells_per_day.spell_level_0', 4),
    engineRow('class_spell.um.magus.total_spells_per_day.spell_level_1', 3),
    engineRow('class_spell.um.magus.spellbook_size.spell_level_0', 0),
    engineRow('class_spell.um.magus.spellbook_size.spell_level_1_and_higher', 8),
  ];
  const levels: ClassSpellLevelsDto[] = [
    { classId: 'class:magus', known: true, spellcasting: 'listIngested', spellType: 'Arcane', knowsWholeList: false, entries: [{ key: 'Shield', level: 1 }, { key: 'Fireball', level: 3 }] },
  ];
  const rows = resolveSelectedSpellEntries([selection('Shield', 'Known', 'class:magus'), selection('Fireball', 'Known', 'class:magus')], BOOK_CATALOG, levels);
  const sections = spellLevelSections(rows, explanations, copiedSpellKeys(ledgerCopying('class:magus', 'Fireball')));
  assertEqual(sections.map((section) => section.heading).join('|'), 'Level 0|Level 1|Level 3', 'every castable level, and the copied spell');
  assertEqual(sections[0].perDay.join('|'), 'Magus: 4 per day', 'level 0 per day');
  assertEqual(sections[1].perDay.join('|'), 'Magus: 3 per day', 'level 1 per day');
  assertEqual(sections[1].spellbook.join('|'), 'Magus: 7 of 8 left at this level', 'a copied spell takes no room');
  assert(sections[2].rows[0].notCastableYet, 'a level-3 spell on a magus 4 is marked not castable yet');
  assertEqual(sections[2].rows[0].wayIn, 'copy', 'the copied spell shows its way in');
  assert(spellbookClass(explanations, 'class:magus'), 'the magus keeps a spellbook');
  assertEqual(castableSpellLevels(explanations, 'class:magus').join('|'), '0|1', 'the levels the magus casts now');
}

/** A caster with no spellbook shows no way in and no mark: knowing a spell is not copying one. */
function verifiesACasterWithoutASpellbookShowsNoWayInOrMark() {
  const levels: ClassSpellLevelsDto[] = [
    { classId: 'class:sorcerer', known: true, spellcasting: 'listIngested', spellType: 'Arcane', knowsWholeList: false, entries: [{ key: 'Shield', level: 1 }] },
  ];
  const rows = resolveSelectedSpellEntries([selection('Shield', 'Known', 'class:sorcerer')], CATALOG, levels);
  const sections = spellLevelSections(rows, [engineRow('class_chassis.sorcerer.spontaneous.total_spells_per_day.spell_level_1', 3)], copiedSpellKeys(ledgerCopying('class:sorcerer', 'Shield')));
  assertEqual(sections[0].rows[0].wayIn, null, 'no way in for a class with no book');
  assert(!sections[0].rows[0].notCastableYet, 'no mark for a class with no book');
  assertEqual(sections[0].spellbook.length, 0, 'no book room for a class with no book');
  assert(!spellbookClass([], 'class:sorcerer'), 'a sorcerer keeps no spellbook');
}

/** "Add to spellbook" offers only the levels the class casts now; "Copy from a spellbook" any level on its list. */
function verifiesTheAddWayOffersOnlyCastableLevelsAndTheCopyWayEveryLevel() {
  const levels: ClassSpellLevelsDto[] = [
    { classId: 'class:wizard', known: true, spellcasting: 'listIngested', spellType: 'Arcane', knowsWholeList: false, entries: [{ key: 'Shield', level: 1 }, { key: 'Cone of Cold', level: 5 }] },
  ];
  const added = buildSpellPickerOffering(BOOK_CATALOG, levels, 'class:wizard', [0, 1, 2]);
  assertEqual(added.map((entry) => entry.key).join('|'), 'Shield', 'the add way leaves out a level the wizard cannot cast yet');
  const copied = buildSpellPickerOffering(BOOK_CATALOG, levels, 'class:wizard');
  assertEqual(copied.map((entry) => entry.key).join('|'), 'Shield|Cone of Cold', 'the copy way offers every level on the list');
}

/** E8.5: the Items section reads each worn item's spell from its engine row, verbatim; no other row. */
function verifiesTheItemsSectionReadsEachItemSpellEngineRowVerbatim(): void {
  const explanations: ExplanationDto[] = [
    { id: 'item_spell.helmofteleportation.teleport', value: 3, detail: 'Helm of Teleportation: Teleport, 3/day, caster level 9' },
    { id: 'class_spell.wizard.spells_per_day.spell_level_1', value: 2, detail: 'Wizard 1: 2 level-1 spells a day' },
    { id: 'item_spell.daystarhalfplate.daylight', value: 0, detail: 'Daystar Half-Plate: Daylight, at will, caster level 15' },
  ];
  assertEqual(
    JSON.stringify(itemSpellLines(explanations)),
    JSON.stringify(['Helm of Teleportation: Teleport, 3/day, caster level 9', 'Daystar Half-Plate: Daylight, at will, caster level 15']),
    'each item spell row, in engine order, and no class row',
  );
  assertEqual(itemSpellLines(explanations.slice(1, 2)).length, 0, 'no item spell row: no line');
}

/**
 * A psionic class (Ultimate Psionics) on the Spells tab: its Powers line reads the engine's power
 * point total (not slots), "known N of M" against the engine's powers-known row, and its highest
 * power level; its power levels get sections headed "Power level N", each power under its level on
 * the class's power list.
 */
function verifiesAPsionReadsItsPowerPointsKnownNOfMAndPowerLevelSections() {
  const levels: ClassSpellLevelsDto[] = [
    { classId: 'class:psion', known: true, spellcasting: 'listIngested', spellType: 'Psionic', knowsWholeList: false, entries: [{ key: 'Control Sound', level: 2 }, { key: 'Astral Traveler', level: 1 }] },
  ];
  const catalog: SpellCatalogEntryDto[] = [
    { key: 'Astral Traveler', book: 'UP', school: 'Psychoportation', level: 1, description: 'Travel the Astral Plane.', duration: null, range: null },
  ];
  const rows = resolveSelectedSpellEntries([selection('Astral Traveler', 'Known', 'class:psion')], catalog, levels);
  const explanations = [
    engineRow('class_feature.untabled.psion.psion_manifesting.power_points', 3),
    engineRow('class_feature.untabled.psion.psion_manifesting.powers_known', 3),
    engineRow('class_feature.untabled.psion.psion_manifesting.max_power_level', 2),
  ];
  assertEqual(powerLines(rows, explanations).join('|'), 'Psion: 3 power points per day · known 1 of 3 powers · highest power level 2', 'the power point total, known N of M and the highest level are the engine rows');
  const sections = spellLevelSections(rows, explanations);
  assertEqual(sections.map((section) => section.heading).join('|'), 'Power level 1|Power level 2', 'one section per power level the class manifests, an empty one included');
  assertEqual(sections[0].rows.map((row) => row.name).join('|'), 'Astral Traveler', 'a power sits under its level on the class list');
  assertEqual(sections[0].perDay.length, 0, 'a power level has no per-day slots line');
  assertEqual(powerLines(rows, []).length, 0, 'a character with no psionic class has no Powers line');
}

/**
 * A Psion 1 with Intelligence 10 (highest power level 0) that knows the 1st-level power Astral
 * Traveler. The engine also emits the class record's per-level known table
 * (`class_chassis.psion.spells_known.spell_level_0` 4, `_1` 3: `KNOWN:4,3`); a manifester's cap is
 * its one powers-known row on the Powers line, so the tab prints no per-level "known" line and no
 * cantrip section for it, and the power's level is headed "Power level 1".
 */
function verifiesAManifesterIgnoresTheClassRecordsPerLevelKnownTable() {
  const levels: ClassSpellLevelsDto[] = [
    { classId: 'class:psion', known: true, spellcasting: 'listIngested', spellType: 'Psionic', knowsWholeList: false, entries: [{ key: 'Astral Traveler', level: 1 }] },
  ];
  const catalog: SpellCatalogEntryDto[] = [
    { key: 'Astral Traveler', book: 'UP', school: 'Psychoportation', level: 1, description: 'Travel the Astral Plane.', duration: null, range: null },
  ];
  const rows = resolveSelectedSpellEntries([selection('Astral Traveler', 'Known', 'class:psion')], catalog, levels);
  const explanations = [
    engineRow('class_feature.untabled.psion.psion_manifesting.power_points', 2),
    engineRow('class_feature.untabled.psion.psion_manifesting.powers_known', 3),
    engineRow('class_feature.untabled.psion.psion_manifesting.max_power_level', 0),
    engineRow('class_chassis.psion.spells_known.spell_level_0', 4),
    engineRow('class_chassis.psion.spells_known.spell_level_1', 3),
  ];
  assertEqual(powerLines(rows, explanations).join('|'), 'Psion: 2 power points per day · known 1 of 3 powers · highest power level 0', 'the Powers line reads the engine rows');
  const sections = spellLevelSections(rows, explanations);
  assertEqual(sections.map((section) => section.heading).join('|'), 'Power level 1', 'the known power\'s level is a power level; no section from the per-level known table');
  assertEqual(sections.flatMap((section) => section.known).length, 0, 'no per-level known line for a manifester');
  assertEqual(sections[0].rows.map((row) => row.name).join('|'), 'Astral Traveler', 'the power sits under its level');
}

/**
 * A casting class an archetype grants (the Investigator's Psychic Detective): the engine's
 * `class_spell.oa.psychic_detective.*` rows give the tab its per-day and known lines under the granted
 * class, and its spell sits at its level on that class's list. No extract row, no Investigator line.
 */
function verifiesAnArchetypesGrantedCastingClassReadsItsPerDayAndKnownRows() {
  const levels: ClassSpellLevelsDto[] = [
    { classId: 'class:psychic_detective', known: true, spellcasting: 'listIngested', spellType: 'Psychic', knowsWholeList: false, entries: [{ key: 'Shield', level: 1 }] },
  ];
  const rows = resolveSelectedSpellEntries([selection('Shield', 'Known', 'class:psychic_detective')], CATALOG, levels);
  const explanations = [
    engineRow('class_spell.oa.psychic_detective.base_spells_per_day.spell_level_1', 3),
    engineRow('class_spell.oa.psychic_detective.total_spells_per_day.spell_level_1', 4),
    engineRow('class_spell.oa.psychic_detective.spells_known.spell_level_0', 6),
    engineRow('class_spell.oa.psychic_detective.spells_known.spell_level_1', 4),
  ];
  const sections = spellLevelSections(rows, explanations);
  assertEqual(sections.map((section) => section.heading).join('|'), 'Level 0|Level 1', 'the granted class caps 0-level and 1st-level spells');
  assertEqual(sections[1].perDay.join('|'), 'Psychic Detective: 4 per day', 'the per day is the engine total row, under the granted class');
  assertEqual(sections[1].known.join('|'), 'Psychic Detective: known 1 of 4', 'the known cap is the engine row');
  assertEqual(sections[1].rows.map((row) => row.name).join('|'), 'Shield', 'the spell sits at its level on the granted class list');
  assert(!sections.some((section) => section.perDay.some((line) => line.startsWith('Investigator'))), 'no extract line');
}

/** A druid's list beside the wizard's: one spell at level 0, two at 1, one at 2 (not castable below), one with no text. */
const STAND_IN = 'Codex-Named Unit (spell_inner_sea_intrigue_isi_spells_lst_13)';
const DRUID_LEVELS: ClassSpellLevelsDto = {
  classId: 'class:druid',
  known: true,
  spellcasting: 'listIngested',
  spellType: 'Divine',
  knowsWholeList: true,
  entries: [
    { key: STAND_IN, level: 1 },
    { key: 'Entangle', level: 1 },
    { key: 'Light', level: 0 },
    { key: 'Shield', level: 2 },
    { key: 'No Catalog Row', level: 1 },
  ],
};
const DRUID_CATALOG: SpellCatalogEntryDto[] = [
  ...CATALOG,
  { key: 'Entangle', book: 'CRB', school: 'Transmutation', level: 1, description: 'Plants entangle everyone in the area.', duration: null, range: null, components: 'V, S, DF' },
  { key: 'Light', book: 'CRB', school: 'Evocation', level: 0, description: null, duration: null, range: null, components: 'V, M/DF' },
  { key: STAND_IN, book: 'ISI', school: 'Transmutation', level: 1, description: 'You swallow a dose of poison.', duration: null, range: null, components: 'V, S' },
];
const DRUID_ONE = [
  engineRow('class_spell.druid.total_spells_per_day.spell_level_0', 3),
  engineRow('class_spell.druid.total_spells_per_day.spell_level_1', 2),
  engineRow('class_spell.druid.total_spells_per_day.spell_level_2', 0),
];

function druidSections(held: SpellSelectionDto[], levels: ClassSpellLevelsDto[] = [...CLASS_LEVELS, DRUID_LEVELS], explanations = DRUID_ONE) {
  return spellLevelSections(resolveSelectedSpellEntries(withWholeClassLists(held, levels, explanations), DRUID_CATALOG, levels), explanations);
}

function verifiesAWholeListCasterReadsEverySpellOfItsListAtTheLevelsItCasts() {
  const sections = druidSections([]);
  assertEqual(
    sections.map((section) => `${section.heading}: ${section.rows.map((row) => row.raw).join(', ')}`).join('|'),
    `Level 0: Light|Level 1: ${STAND_IN}, Entangle, No Catalog Row|Level 2: `,
    'every spell of the list at a level with spells per day; none at a level with 0 per day'
  );
  const entangle = sections[1].rows[1];
  assertEqual(describeSpellSchoolAndLevel(entangle), 'Core Rulebook · Transmutation · Druid level 1', 'school and level');
  assertEqual(entangle.components, 'V, S, DF', 'components');
  assertEqual(entangle.effectText, 'Plants entangle everyone in the area.', 'description');
  assert(sections.every((section) => section.rows.every((row) => row.acquisitionMode === null)), 'a listed spell is not held: no Known or Prepared word, no Forget');
  assertEqual(sections[1].rows[2].classLevel, 1, 'a listed spell with no catalog row stays at its level');
}

function verifiesAHeldPickOnTheListShowsOnceAndOneOffItStays() {
  const held = [
    selection('light', 'Known', 'class:druid'),
    selection('Light', 'Prepared', 'class:druid'),
    selection('Magic Missile', 'Known', 'class:druid'),
    selection('Shield', 'Known', 'class:druid'),
    selection('Shield'),
  ];
  const before = JSON.stringify(held);
  const rows = druidSections(held).flatMap((section) => section.rows);
  assertEqual(rows.filter((row) => row.name === 'Light').map((row) => row.acquisitionMode).join('|'), '', 'on the list: one listed row');
  assertEqual(rows.filter((row) => row.name === 'Light').length, 1, 'on the list: shown once');
  assertEqual(rows.find((row) => row.name === 'Magic Missile')?.acquisitionMode, 'Known', 'off the list: still a held pick');
  assertEqual(
    rows.filter((row) => row.name === 'Shield').map((row) => `${row.sourceClassId} ${row.acquisitionMode}`).join('|'),
    'class:wizard Known|class:druid Known',
    'on the list at a level it does not cast, or held by another class: still a held pick'
  );
  assertEqual(JSON.stringify(held), before, 'the saved picks are not changed');
}

function verifiesEveryCastingClassIsAskedAndAFighterDruidReadsTheDruidList() {
  assertEqual(castingClassIds([...DRUID_ONE, engineRow('class_chassis.sorcerer.spontaneous.total_spells_per_day.spell_level_1', 4)]).join('|'), 'class:druid|class:sorcerer', 'each class with a per-day row, once');
  const fighter: ClassSpellLevelsDto = { classId: 'class:fighter', known: false, entries: [], spellcasting: 'nonCaster', spellType: null, knowsWholeList: false };
  assertEqual(druidSections([], [fighter, DRUID_LEVELS])[1].rows.length, 3, 'the druid list shows beside a fighter level');
}

function verifiesOnlyAWholeListClassGetsAList() {
  const wizard = [engineRow('class_spell.wizard.total_spells_per_day.spell_level_1', 2)];
  const held = [selection('Shield')];
  assertEqual(withWholeClassLists(held, CLASS_LEVELS, wizard), held, "a wizard's picks are all it reads");
  assertEqual(withWholeClassLists(held, [], DRUID_ONE), held, 'nothing is listed before the class list loads');
  assertEqual(wholeListClassIds([...CLASS_LEVELS, DRUID_LEVELS, { ...DRUID_LEVELS, classId: 'class:adept', known: false, entries: [] }]).join('|'), 'class:druid', 'a class whose list is not in the app lists nothing');
}

function verifiesNoNameIsAnInternalStandIn() {
  const names = [...druidSections([]).flatMap((section) => section.rows), ...resolveSelectedSpellEntries([selection(STAND_IN)], [])].map((row) => row.name);
  assert(names.includes('Unnamed transmutation spell') && names.includes('Unnamed spell'), `the record's school names it: ${names.join('|')}`);
  assert(!names.some((name) => name.startsWith('Codex-Named Unit')), `no stand-in name: ${names.join('|')}`);
}

async function main() {
  verifiesAWholeListCasterReadsEverySpellOfItsListAtTheLevelsItCasts();
  verifiesAHeldPickOnTheListShowsOnceAndOneOffItStays();
  verifiesEveryCastingClassIsAskedAndAFighterDruidReadsTheDruidList();
  verifiesOnlyAWholeListClassGetsAList();
  verifiesNoNameIsAnInternalStandIn();
  verifiesAnArchetypesGrantedCastingClassReadsItsPerDayAndKnownRows();
  verifiesAPsionReadsItsPowerPointsKnownNOfMAndPowerLevelSections();
  verifiesAManifesterIgnoresTheClassRecordsPerLevelKnownTable();
  verifiesAWizardTabHoldsPerDayNumbersBookRoomAndMarksACopiedSpellItCannotCastYet();
  verifiesAMagusTabHoldsPerDayNumbersAndMarksACopiedSpellItCannotCastYet();
  verifiesACasterWithoutASpellbookShowsNoWayInOrMark();
  verifiesTheAddWayOffersOnlyCastableLevelsAndTheCopyWayEveryLevel();
  verifiesTheTabHasOneSectionPerSpellLevelInLevelOrder();
  verifiesACasterWhoKnowsSpellsReadsKnownNOfMPerLevel();
  verifiesARowWithNoClassLevelIsSectionedApartNotGuessed();
  verifiesEachSpellShowsItsComponentCodes();
  verifiesAWizardSeesHideousLaughterAtLevelTwoAndABardAtLevelOne();
  verifiesEachRowUsesItsOwnSourceClassOnAMulticlassCharacter();
  verifiesAnUningestedSourceClassLabelsTheRecordLevelRatherThanClaimingIt();
  verifiesASourceClassMissingFromTheResponseIsTreatedAsUnknown();
  verifiesASpellOffTheClassListSaysSoRatherThanShowingALevel();
  verifiesNoClassLevelIsClaimedBeforeTheResponseLoads();
  verifiesAnUnresolvedRowClaimsNoClassLevelEither();
  verifiesClassLevelResolutionToleratesTheSameIdDriftAsTheCatalog();
  verifiesTheDistinctSourceClassesAreDerivedFromTheSelectionsThemselves();
  verifiesASelectedSpellResolvesToItsRealNameSchoolLevelAndEffectText();
  verifiesTheSchoolAndLevelLineNamesTheBook();
  verifiesARecordWithRealCorpusGapsClaimsNoSchoolOrLevel();
  verifiesAnUnresolvedRowMakesNoSchoolLevelOrBookClaim();
  verifiesAnUnresolvableSpellFallsBackToTheRawIdRatherThanBeingHidden();
  verifiesEverySelectionProducesExactlyOneRowInInputOrder();
  verifiesResolutionToleratesCaseAndPunctuationDriftInTheStoredId();
  verifiesTheRawStoredIdIsAlwaysPreservedForProvenance();
  verifiesASpellTheOverrideLetInReadsAsThat();
  verifiesAcquisitionAndSourceClassReachTheRow();
  verifiesAcquisitionDescriptionReadsForAPlayer();
  verifiesAnEmptyCatalogStillRendersEverySelectionAsRawIds();
  verifiesTheSourceClassLabelIsTheServedRosterLabel();
  verifiesTheItemsSectionReadsEachItemSpellEngineRowVerbatim();
  verifiesTheOpeningSentenceDoesNotDenyThePerDayNumbersUnderIt();
}

main().catch((error: unknown) => {
  console.error(error);
  process.exit(1);
});
