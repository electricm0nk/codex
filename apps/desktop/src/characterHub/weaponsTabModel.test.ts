import { ABSENT, AMMUNITION_BOXES, buildWeaponsTabSurface } from './weaponsTabModel';
import { assert, assertEqual } from '../testSupport/asserts';
import type { ExplanationDto, WeaponDamageDto } from '../boundary/loadSavedCharacterDetail';
import type { CorpusDerivedDto } from '../boundary/loadCreateCharacter';

/** The engine's real output for the bundled `Longsword (Base)` fixture. */
function longsword(overrides: Partial<WeaponDamageDto> = {}): WeaponDamageDto {
  return {
    weaponItemId: 'item:longsword',
    weaponRecordKey: 'Longsword (Base)',
    baseDice: { count: 1, dieSize: 8 },
    strDamageModifier: 4,
    wieldCategory: 'OneHanded',
    enhancementAttackBonus: null,
    enhancementDamageBonus: null,
    criticalThreatRange: [19, 20],
    criticalMultiplier: 2,
    featEffects: [],
    inHand: true,
    unarmed: false,
    nonlethal: false,
    usesAmmunition: false,
    ammunitionCarried: 0,
    ...overrides,
  };
}

const CORPUS_DERIVED = {
  equippedItems: [
    {
      itemId: 'item:longsword',
      equipmentRecordName: 'Longsword',
      equipmentRecordKey: 'Longsword (Base)',
      grounded: true,
      appliedModifiers: [],
    },
  ],
} as unknown as CorpusDerivedDto;

function verifiesAnEquippedLongswordProducesAPopulatedRow() {
  const surface = buildWeaponsTabSurface([longsword()], CORPUS_DERIVED);

  assertEqual(surface.isEmpty, false, 'an equipped weapon is not an empty state');
  assertEqual(surface.rows.length, 1, 'exactly one weapon row');
  const row = surface.rows[0];
  assertEqual(row.itemId, 'item:longsword', 'keyed by the real selection id');
  assertEqual(row.name, 'Longsword', 'named from the resolved corpus record');
  assertEqual(row.baseDice, '1d8', 'the corpus DAMAGE: token');
  assertEqual(row.strDamage, '+4', 'the STR contribution alone');
  assertEqual(row.critical, '19-20/x2', 'CRITRANGE:2 plus CRITMULT:x2');
  assertEqual(row.wield, 'One Handed', 'the corpus WIELD: token, spaced');
  assertEqual(row.enhancementDamage, ABSENT, 'no enhancement on a plain longsword');
}

function verifiesTheFacetsAreNeverSummedIntoADamageTotal() {
  const row = buildWeaponsTabSurface(
    [
      longsword({
        enhancementDamageBonus: 1,
        featEffects: [{ featKey: 'Weapon Specialization', damageBonus: 2 }],
      }),
    ],
    CORPUS_DERIVED
  ).rows[0];

  // 1d8 + 4 + 1 + 2 is NOT computed anywhere: the wield multiplier that
  // would make such a total honest is unknown to the engine, and
  // `contract.rs`'s "no fabricated damage total" boundary note stands.
  const rendered = [row.baseDice, row.strDamage, row.enhancementDamage, ...row.featEffects].join(' ');
  assert(!rendered.includes('1d8+7'), 'no summed total is produced');
  assertEqual(row.baseDice, '1d8', 'base dice stay their own column');
  assertEqual(row.strDamage, '+4', 'STR stays its own column');
  assertEqual(row.enhancementDamage, '+1', 'enhancement stays its own column');
  assertEqual(
    row.featEffects.join(' | '),
    'Weapon Specialization +2',
    'feat effects stay their own column, named'
  );
}

function verifiesAnUngroundedFacetRendersAsAbsentNotZero() {
  const row = buildWeaponsTabSurface(
    [longsword({ strDamageModifier: null, criticalMultiplier: null })],
    CORPUS_DERIVED
  ).rows[0];

  assertEqual(row.strDamage, ABSENT, 'a null STR modifier is absent, not +0');
  assertEqual(
    row.critical,
    '19-20',
    'a grounded threat range with no multiplier omits the multiplier rather than defaulting it to x2'
  );
}

function verifiesAGenuinelyComputedZeroStillRendersAsZero() {
  const row = buildWeaponsTabSurface([longsword({ strDamageModifier: 0 })], CORPUS_DERIVED).rows[0];

  assertEqual(row.strDamage, '+0', 'a real zero is a real value, distinct from absence');
}

function verifiesANegativeStrengthPenaltyKeepsItsSign() {
  const row = buildWeaponsTabSurface([longsword({ strDamageModifier: -1 })], CORPUS_DERIVED).rows[0];

  assertEqual(row.strDamage, '-1', 'a penalty is not shown as a bonus');
}

function verifiesASingleNumberThreatRangeCollapses() {
  const row = buildWeaponsTabSurface(
    [longsword({ criticalThreatRange: [20, 20] })],
    CORPUS_DERIVED
  ).rows[0];

  assertEqual(row.critical, '20/x2', 'a width-1 threat range reads as 20, not 20-20');
}

function verifiesTheDisplayNameFallsBackRatherThanBeingInvented() {
  const noCorpus = buildWeaponsTabSurface([longsword()], null).rows[0];
  assertEqual(noCorpus.name, 'Longsword (Base)', 'falls back to the engine record key');

  const unresolved = buildWeaponsTabSurface([longsword({ weaponRecordKey: null })], null).rows[0];
  assertEqual(unresolved.name, 'item:longsword', 'falls back to the raw id, never a guessed name');
}

/** SD-42 E4.21 (`decisions.md §6`): a copy's own name, or an alias's base name, as the engine names the row. */
function verifiesAWeaponPrintsUnderTheNameTheEngineGivesIt() {
  const flail = longsword({ weaponItemId: 'Flail (Heavy)', weaponRecordKey: 'Heavy Flail (Base)', name: 'Flail +1 (Heavy)' });
  const corpus = {
    equippedItems: [{ itemId: 'Flail (Heavy)', equipmentRecordName: 'Heavy Flail (Base)', equipmentRecordKey: 'Flail (Heavy)', grounded: true, appliedModifiers: [] }],
  } as unknown as CorpusDerivedDto;
  assertEqual(buildWeaponsTabSurface([flail], corpus).rows[0].name, 'Flail +1 (Heavy)', "the row's name wins over the record's");
  assertEqual(buildWeaponsTabSurface([longsword()], CORPUS_DERIVED).rows[0].name, 'Longsword', 'no name: the record name, as before');
}

function verifiesAnHonestEmptyStateWhenNothingEquippedIsAWeapon() {
  const surface = buildWeaponsTabSurface([], CORPUS_DERIVED);

  assertEqual(surface.isEmpty, true, 'no weapons equipped is a real, distinct state');
  assertEqual(surface.rows.length, 0, 'and produces no placeholder rows');
}

/** SD-41 E2.4 (`decisions.md §9, §22`): in hand, then carried, then Unarmed, whatever order the wire holds. */
function verifiesInHandThenCarriedThenUnarmedLast() {
  const unarmed = longsword({ weaponItemId: 'item:unarmed_strike', weaponRecordKey: 'Unarmed Strike', unarmed: true, nonlethal: true });
  const dagger = longsword({ weaponItemId: 'item:dagger', weaponRecordKey: 'Dagger (Base)', inHand: false });
  const rows = buildWeaponsTabSurface([unarmed, dagger, longsword()], null).rows;
  assertEqual(rows.map((row) => row.group).join(','), 'inHand,carried,unarmed', 'in hand, carried, Unarmed last');
  assertEqual(rows.map((row) => row.mark ?? '').join(','), ',(carried),(nonlethal)', 'carried and nonlethal are marked');
  assertEqual(rows[2].name, 'Unarmed Strike', 'the Unarmed row keeps the engine name');
}

/** `decisions.md §23`: 20 boxes under a weapon that fires ammunition, the engine's count beside; none under a sword. */
function verifiesAmmunitionBoxesOnlyUnderAmmunitionWeapons() {
  const bow = (carried: number) =>
    longsword({ weaponItemId: 'item:longbow', weaponRecordKey: 'Longbow (Base)', usesAmmunition: true, ammunitionCarried: carried, ammunitionFamily: 'Arrow' });
  const [withArrows, sword] = buildWeaponsTabSurface([bow(20), longsword()], null).rows;
  assertEqual(withArrows.ammunition?.boxes, AMMUNITION_BOXES, 'twenty tick boxes');
  assertEqual(AMMUNITION_BOXES, 20, 'the operator\'s twenty');
  assertEqual(withArrows.ammunition?.carried, 'Arrow: 20 carried', 'the engine count, the record family word');
  assertEqual(sword.ammunition, null, 'a sword has no ammunition');
  const empty = buildWeaponsTabSurface([bow(0)], null).rows[0];
  assertEqual(empty.ammunition?.carried, null, 'no count line when the engine counts none');
  assertEqual(empty.ammunition?.boxes, AMMUNITION_BOXES, 'the boxes stay');
}

/** `decisions.md §27`: Drop moves the row's own copy to Not Carried (never a sale); the Unarmed row has none. */
function verifiesDropNamesTheRowsOwnCopyAndMovesItToNotCarried() {
  const carriedPlusOne = longsword({ weaponItemId: 'item:dagger', inHand: false, enhancementAttackBonus: 1, enhancementDamageBonus: 1 });
  const masterwork = longsword({ enhancementAttackBonus: 1, enhancementDamageBonus: null });
  const unarmed = longsword({ weaponItemId: 'item:unarmed_strike', unarmed: true, nonlethal: true });
  const [inHand, carried, last] = buildWeaponsTabSurface([unarmed, carriedPlusOne, masterwork], null).rows;
  assertEqual(JSON.stringify(inHand.drop), JSON.stringify({ itemId: 'item:longsword', bonus: 0, fromState: 'EquippedActive', activeState: 'Absent' }), 'in hand: a masterwork attack bonus is not a +N');
  assertEqual(JSON.stringify(carried.drop), JSON.stringify({ itemId: 'item:dagger', bonus: 1, fromState: 'SelectedInactive', activeState: 'Absent' }), 'carried: the +1 copy that is carried');
  assertEqual(last.drop, null, 'nothing to drop on the Unarmed row');
}

/** A class feature's attack (an alchemist's Bomb, `granted`) has no copy behind it: no Drop. */
function verifiesAGrantedAttackHasNothingToDrop() {
  const bomb = longsword({ weaponItemId: 'item:bomb', weaponRecordKey: 'Bomb', granted: true });
  assertEqual(buildWeaponsTabSurface([bomb], null).rows[0].drop, null, 'nothing to drop on a granted attack');
}

/** SD-42 E4.2: a copy's own die is the engine's `baseDice` (shown as is); one that is not plain dice shows as written; its properties ride under the row. */
function verifiesACopysOwnDieAndPropertiesShowAsWritten() {
  const own = buildWeaponsTabSurface([longsword({ baseDice: { count: 2, dieSize: 4 }, damageOverride: '2d4', properties: ['Keen edge', 'Glows faintly'] })], CORPUS_DERIVED).rows[0];
  assertEqual(own.baseDice, '2d4', 'the engine already rolled the copy\'s die');
  assertEqual(own.properties.join(' | '), 'Keen edge | Glows faintly', 'the properties, as written');
  const words = buildWeaponsTabSurface([longsword({ baseDice: null, damageOverride: '1d6 fire' })], CORPUS_DERIVED).rows[0];
  assertEqual(words.baseDice, '1d6 fire', 'a die the engine cannot read shows as written, never the record\'s');
  assertEqual(buildWeaponsTabSurface([longsword()], CORPUS_DERIVED).rows[0].properties.length, 0, 'none when the copy has none');
}

/** The engine's rows for a Rifle (Pepperbox) at base attack +11, as `weapon_range_and_firearm_rows` writes them. */
function rifleRows(slug = 'riflepepperbox'): ExplanationDto[] {
  const band = (n: number, value: number, attacks: string, reach: string, touch: boolean): ExplanationDto => ({
    id: `combat.weapon_range_band.${slug}.${n}`,
    value,
    detail: `${attacks}: range band ${n} of 5 (${reach}) with the Rifle (Pepperbox): each attack of the full attack -${2 * (n - 1)}, -2 per full range increment (80 ft.) past the first; a firearm reaches 5 range increments and resolves against touch AC within the first.${touch ? ' Against touch AC.' : ''}`,
  });
  return [
    { id: `combat.weapon_attack_bonus.${slug}`, value: 18, detail: 'attack' },
    { id: `combat.weapon_iterative_attack.${slug}.1`, value: 18, detail: 'attack 1' },
    { id: `combat.weapon_iterative_attack.${slug}.2`, value: 13, detail: 'attack 2' },
    { id: `combat.weapon_iterative_attack.${slug}.3`, value: 8, detail: 'attack 3' },
    { id: `combat.weapon_range_increment.${slug}`, value: 80, detail: '80 ft.: range increment of the Rifle (Pepperbox), its record\'s Range line.' },
    band(1, 18, '+18/+13/+8', 'up to 80 ft.', true),
    band(2, 16, '+16/+11/+6', '81-160 ft.', false),
    band(3, 14, '+14/+9/+4', '161-240 ft.', false),
    band(4, 12, '+12/+7/+2', '241-320 ft.', false),
    band(5, 10, '+10/+5/+0', '321-400 ft.', false),
    { id: `combat.weapon_misfire.${slug}`, value: 2, detail: '1-2: misfire value of the Rifle (Pepperbox): an attack roll whose natural result is 1-2 misfires (the weapon gains the broken condition).' },
    { id: `combat.weapon_capacity.${slug}`, value: 4, detail: '4: capacity of the Rifle (Pepperbox): the shots it holds before it must be reloaded.' },
  ];
}

/** E3.3/E3.6/E3.9: the to-hit, each attack, the increment, the band table and the firearm lines are the engine's rows, as written. */
function verifiesTheRifleReadsItsAttacksBandsAndFirearmLinesFromTheEngineRows() {
  const rifle = longsword({ weaponItemId: 'item:rifle', weaponRecordKey: 'Rifle (Pepperbox)' });
  const row = buildWeaponsTabSurface([rifle], null, rifleRows()).rows[0];
  assertEqual(row.attack, '+18', 'the total to-hit is combat.weapon_attack_bonus.<weapon>');
  assertEqual(row.attacks, '+18/+13/+8', 'each iterative attack, in order');
  assertEqual(row.range, '80 ft.', 'the range increment row');
  assertEqual(row.bands.length, 5, 'a firearm reaches five bands');
  assertEqual(JSON.stringify(row.bands[0]), JSON.stringify({ band: 1, distance: '80 ft.', value: '+18', touch: true }), 'band 1, against touch AC');
  assertEqual(JSON.stringify(row.firearm), JSON.stringify({ misfire: '1-2', capacity: '4' }), 'misfire and capacity');
}

/** The Attack cell holds every attack of the full attack (the named sword of the second sample reads +20/+15/+10). */
function verifiesTheAttackCellHoldsEveryAttackOfTheFullAttack() {
  const rows: ExplanationDto[] = [
    { id: 'combat.weapon_attack_bonus.longsword', value: 20, detail: '' },
    { id: 'combat.weapon_iterative_attack.longsword.1', value: 20, detail: '' },
    { id: 'combat.weapon_iterative_attack.longsword.2', value: 15, detail: '' },
    { id: 'combat.weapon_iterative_attack.longsword.3', value: 10, detail: '' },
  ];
  assertEqual(buildWeaponsTabSurface([longsword()], CORPUS_DERIVED, rows).rows[0].attackCell, '+20/+15/+10', 'every attack in the cell');
  const single = [{ id: 'combat.weapon_attack_bonus.longsword', value: 7, detail: '' }];
  assertEqual(buildWeaponsTabSurface([longsword()], CORPUS_DERIVED, single).rows[0].attackCell, '+7', 'no iterative rows: the attack row alone');
}

/** A weapon of a two-weapon pair shows the pair's attacks (`combat.two_weapon_attack.<line>.<n>`) beside its single attack. */
function verifiesAWeaponInATwoWeaponPairShowsThePairsAttacksBesideItsSingleAttack() {
  const rows: ExplanationDto[] = [
    { id: 'combat.weapon_attack_bonus.longsword', value: 11, detail: '' },
    { id: 'combat.weapon_iterative_attack.longsword.1', value: 11, detail: '' },
    { id: 'combat.weapon_iterative_attack.longsword.2', value: 6, detail: '' },
    { id: 'combat.two_weapon_attack.longsword.1', value: 7, detail: '' },
    { id: 'combat.two_weapon_attack.longsword.2', value: 2, detail: '' },
  ];
  const row = buildWeaponsTabSurface([longsword()], CORPUS_DERIVED, rows).rows[0];
  assertEqual(row.attackCell, '+11/+6 (two-weapon +7/+2)', 'the single attack, then the two-weapon attacks');
  const alone = rows.filter((held) => !held.id.startsWith('combat.two_weapon_attack.'));
  assertEqual(buildWeaponsTabSurface([longsword()], CORPUS_DERIVED, alone).rows[0].attackCell, '+11/+6', 'no pair: the single attack alone');
}

/** Each band prints its far distance and its own first-attack value (the pistol: 20 ft. +18, 40 ft. +16, 60 ft. +14). */
function verifiesEachBandPrintsItsDistanceAndItsOwnValue() {
  const rifle = longsword({ weaponItemId: 'item:rifle', weaponRecordKey: 'Rifle (Pepperbox)' });
  const bands = buildWeaponsTabSurface([rifle], null, rifleRows()).rows[0].bands;
  assertEqual(bands.map((b) => `${b.distance} ${b.value}`).join(', '), '80 ft. +18, 160 ft. +16, 240 ft. +14, 320 ft. +12, 400 ft. +10', 'distance and value per band');
}

/** No engine row, no number: a melee weapon's 0 increment reads as no range, and nothing is computed from the attack row. */
function verifiesAWeaponWithoutRangeOrFirearmRowsShowsNone() {
  const rows: ExplanationDto[] = [
    { id: 'combat.weapon_attack_bonus.longsword', value: 15, detail: '' },
    { id: 'combat.weapon_range_increment.longsword', value: 0, detail: '0: the Longsword (Base) states no range increment: it is not thrown or fired.' },
  ];
  const row = buildWeaponsTabSurface([longsword()], CORPUS_DERIVED, rows).rows[0];
  assertEqual(row.attack, '+15', 'the attack row');
  assertEqual(row.attacks, ABSENT, 'no iterative rows: no attacks invented from the attack row');
  assertEqual(row.range, ABSENT, 'a 0 increment is no range');
  assertEqual(row.bands.length, 0, 'no band rows, no bands');
  assertEqual(row.firearm, null, 'no firearm lines');
  assertEqual(buildWeaponsTabSurface([longsword()], CORPUS_DERIVED).rows[0].attack, ABSENT, 'no rows at all: absent');
}

/** E3.14: a Dagger swung reads range 0; its range and bands are its thrown line's rows (`daggerthrown`), as the engine wrote them. */
function verifiesAThrownWeaponReadsItsRangeAndBandsFromItsThrownLine() {
  const dagger = longsword({ weaponItemId: 'item:dagger', weaponRecordKey: 'Dagger (Base)' });
  const rows: ExplanationDto[] = [
    { id: 'combat.weapon_attack_bonus.dagger', value: 12, detail: 'attack' },
    { id: 'combat.weapon_range_increment.dagger', value: 0, detail: '0: the Dagger swung; thrown, its range is its Dagger (Thrown) line\'s.' },
    { id: 'combat.weapon_attack_bonus.daggerthrown', value: 14, detail: 'thrown attack' },
    { id: 'combat.weapon_range_increment.daggerthrown', value: 10, detail: '10 ft.: range increment of the Dagger (Base), its record\'s Range line.' },
    { id: 'combat.weapon_iterative_attack.daggerthrown.1', value: 14, detail: '' },
    { id: 'combat.weapon_iterative_attack.daggerthrown.2', value: 9, detail: '' },
    { id: 'combat.weapon_iterative_attack.daggerthrown.3', value: 4, detail: '' },
    { id: 'combat.weapon_range_band.daggerthrown.1', value: 14, detail: '+14/+9/+4: range band 1 of 5 (up to 10 ft.) with the Dagger (Base): each attack of the full attack -0, -2 per full range increment (10 ft.) past the first; a thrown weapon reaches 5 range increments.' },
  ];
  const row = buildWeaponsTabSurface([dagger], null, rows).rows[0];
  assertEqual(row.attack, '+12', 'the melee line\'s attack');
  assertEqual(row.range, '10 ft.', 'the thrown line\'s range increment');
  assertEqual(row.bandAttacks, '+14/+9/+4', 'the thrown line\'s full attack, shown once beside the bands');
  assertEqual(JSON.stringify(row.bands), JSON.stringify([{ band: 1, distance: '10 ft.', value: '+14', touch: false }]), 'the thrown line\'s bands');
}

/** E3.9: a copy reads its own line's rows (`<copy_row>`), never another copy's. */
function verifiesACopyReadsItsOwnAttackRows() {
  const kind: ExplanationDto[] = [
    { id: 'combat.weapon_attack_bonus.longsword', value: 15, detail: '' },
    { id: 'combat.weapon_iterative_attack.longsword.1', value: 15, detail: '' },
    { id: 'combat.weapon_iterative_attack.longsword.2', value: 10, detail: '' },
    { id: 'combat.weapon_attack_bonus.longsword.1', value: 16, detail: '' },
    { id: 'combat.weapon_iterative_attack.longsword.1.1', value: 16, detail: '' },
    { id: 'combat.weapon_iterative_attack.longsword.1.2', value: 11, detail: '' },
  ];
  const [first, copy] = buildWeaponsTabSurface([longsword(), longsword({ copyRow: 'longsword.1' })], CORPUS_DERIVED, kind).rows;
  assertEqual(`${first.attack} ${first.attacks}`, '+15 +15/+10', 'the kind reads its own rows, never the copy\'s');
  assertEqual(`${copy.attack} ${copy.attacks}`, '+16 +16/+11', 'the copy reads its own rows');
}

/** every copy is a line; a second Dagger (`dagger.1`) reads its own thrown line (`daggerthrown.1`), never the first's. */
function verifiesASecondCopyReadsItsOwnThrownLineAndNothingOfTheFirsts() {
  const dagger = (copyRow: string) => longsword({ weaponItemId: 'item:dagger', weaponRecordKey: 'Dagger (Base)', copyRow });
  const rows: ExplanationDto[] = [
    { id: 'combat.weapon_attack_bonus.dagger', value: 12, detail: 'attack' },
    { id: 'combat.weapon_range_increment.daggerthrown', value: 10, detail: '10 ft.' },
    { id: 'combat.weapon_attack_bonus.dagger.1', value: 13, detail: 'attack' },
    { id: 'combat.weapon_range_increment.daggerthrown.1', value: 20, detail: '20 ft.' },
    { id: 'combat.weapon_range_band.daggerthrown.1.1', value: 15, detail: '+15: range band 1 of 5 (up to 20 ft.)' },
  ];
  const [first, second] = buildWeaponsTabSurface([dagger('dagger'), dagger('dagger.1')], null, rows).rows;
  assertEqual(`${first.attack} ${first.range} ${first.bands.length}`, '+12 10 ft. 0', "the first copy's own line");
  assertEqual(`${second.attack} ${second.range} ${second.bands.length}`, '+13 20 ft. 1', "the second copy's own line and thrown line");
  const lone = buildWeaponsTabSurface([dagger('dagger.2')], null, rows).rows[0];
  assertEqual(lone.attack, ABSENT, "a copy with no rows of its own reads none of the first copy's");
}

async function main() {
  verifiesASecondCopyReadsItsOwnThrownLineAndNothingOfTheFirsts();
  verifiesTheRifleReadsItsAttacksBandsAndFirearmLinesFromTheEngineRows();
  verifiesAWeaponWithoutRangeOrFirearmRowsShowsNone();
  verifiesAThrownWeaponReadsItsRangeAndBandsFromItsThrownLine();
  verifiesACopyReadsItsOwnAttackRows();
  verifiesTheAttackCellHoldsEveryAttackOfTheFullAttack();
  verifiesAWeaponInATwoWeaponPairShowsThePairsAttacksBesideItsSingleAttack();
  verifiesEachBandPrintsItsDistanceAndItsOwnValue();
  verifiesACopysOwnDieAndPropertiesShowAsWritten();
  verifiesDropNamesTheRowsOwnCopyAndMovesItToNotCarried();
  verifiesAGrantedAttackHasNothingToDrop();
  verifiesInHandThenCarriedThenUnarmedLast();
  verifiesAmmunitionBoxesOnlyUnderAmmunitionWeapons();
  verifiesAnEquippedLongswordProducesAPopulatedRow();
  verifiesTheFacetsAreNeverSummedIntoADamageTotal();
  verifiesAnUngroundedFacetRendersAsAbsentNotZero();
  verifiesAGenuinelyComputedZeroStillRendersAsZero();
  verifiesANegativeStrengthPenaltyKeepsItsSign();
  verifiesASingleNumberThreatRangeCollapses();
  verifiesTheDisplayNameFallsBackRatherThanBeingInvented();
  verifiesAnHonestEmptyStateWhenNothingEquippedIsAWeapon();
  verifiesAWeaponPrintsUnderTheNameTheEngineGivesIt();
}

main().catch((error: unknown) => {
  console.error(error);
  throw error;
});
