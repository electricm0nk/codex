import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  CLASS_OPTIONS_FALLBACK,
  MAX_CLASS_LEVEL,
  UNKNOWN_RACE_TRAIT,
  canTakeAnotherLevelIn,
  clampLevelForClass,
  deriveRaceTraits,
  describeClassSupportLevel,
  getLevelOptionsForClass,
  type RaceOption,
} from './characterHubModel';
import { assert, assertEqual } from '../testSupport/asserts';
import { installClassRoster } from './classRoster';
import { getClassCatalog } from './classCatalog';
import { classRosterWire } from '../testSupport/classRosterWire';

/**
 * A stand-in for the roster the backend serves, so this file can test
 * `deriveRaceTraits`' contract without a Tauri runtime. The real roster's
 * agreement with the corpus is proved where the corpus is: in
 * `raceCreationCoverage.test.ts` and in `character_hub::tests`.
 */
const ROSTER: RaceOption[] = [
  { id: 'race:human', label: 'Human', book: 'CRB', abilityAdjustments: {}, floatingBonusPoints: 2, size: 'Medium', vision: 'Normal', baseSpeedFt: 30, body: null },
  { id: 'race:gnome', label: 'Gnome', book: 'CRB', abilityAdjustments: { constitution: 2, charisma: 2, strength: -2 }, floatingBonusPoints: 0, size: 'Small', vision: 'Low-light vision', baseSpeedFt: 20, body: null },
  { id: 'race:goblin', label: 'Goblin', book: 'B1', abilityAdjustments: { dexterity: 4, strength: -2, charisma: -2 }, floatingBonusPoints: 0, size: 'Small', vision: 'Darkvision 60 ft.', baseSpeedFt: 30, body: null },
];

/**
 * `levelOptions` is the app's honest claim about which levels of a class a
 * player can actually build. Its ground truth is
 * `cargo run --bin v06_class_state_dump`, which sweeps every class over
 * levels 1-20 through the real `build_pilot_headless_receipt` pipeline under
 * the exact posture `compose_character_input` produces. The run of
 * 2026-07-31 reports **all 31 classes `Computed` at every level 1-20**
 * (`class_count: 31`, `computed_count: 31`, `blocked_count: 0`, every row
 * `levels_blocked: []`). That run was diffed against the same dump taken in
 * a clean worktree at the pre-change HEAD: the 27 classes that were already
 * there are byte-identical, and the 4 Pathfinder Unchained classes are the
 * only additions.
 *
 * These tests pin exactly that. A class either offers the full 1-20 range
 * because the engine computes it there, or it offers only level 1 (the "let
 * the player see the real blocking diagnostics" posture) because the engine
 * computes it nowhere. Today no offered class is in the second group, but
 * the split is still asserted both ways so re-introducing a blocked class
 * cannot silently widen it.
 */

/**
 * SD-36 F4c: the classes the census reports Computed at every level and offers at creation
 * (`in_desktop_roster`), read off the census artifact the backend roster test compares against
 * (`census-f4a.json`, 59 of its 137 ids). The picker offers exactly these, read off the served
 * roster — no longer the hardcoded 31 (now `CLASS_OPTIONS_FALLBACK`, used only when the command
 * fails).
 */
const CENSUS_PATH = join(
  resolve(dirname(fileURLToPath(import.meta.url)), '../../../..'),
  'docs/release/SD-36-consolidation/artifacts/epic-f/census-f4a.json'
);
const FULLY_COMPUTED_CLASS_IDS: string[] = (() => {
  const census = JSON.parse(readFileSync(CENSUS_PATH, 'utf8')) as {
    classes: { class_id: string; in_desktop_roster: boolean }[];
    prestige: { class_id: string; in_desktop_roster: boolean }[];
  };
  return [...census.classes, ...census.prestige].filter((row) => row.in_desktop_roster).map((row) => row.class_id);
})();

/**
 * Each FALLBACK class's PF1 hit die (`CLASS_OPTIONS_FALLBACK`, the table the picker shows only
 * when the roster command fails), from the `HD:` token on its own real `CLASS:`
 * record — `core_rulebook/cr_classes.lst`, `advanced_players_guide/
 * apg_classes.lst`, `advanced_class_guide/acg_classes.lst`. Cross-checked
 * against the engine's own per-class constants (`crb::class_tables`'s
 * `CLASS_META.hit_die` for the CRB eleven, and the `HIT_DIE` constant in
 * each `rules_tables/{apg,acg}/class_*.rs` for the rest), which now agree
 * everywhere. Monk was the lone exception until 2026-07-29 — see below.
 */
const HIT_DIE_BY_CLASS_ID: Record<string, number> = {
  'class:barbarian': 12,
  'class:bard': 8,
  'class:cleric': 8,
  'class:druid': 8,
  'class:fighter': 10,
  // NOTE: this 8 knowingly departs from the CORPUS (and only the corpus).
  // `cr_classes.lst`'s `CLASS:Monk` line carries `HD:10`, but PF1's
  // published Core Rulebook p.56 — the page that record's own SOURCEPAGE
  // cites — gives the Monk a d8. The operator ruled d8 on 2026-07-29
  // (risks item 91), and `CLASS_META` was corrected from 10 to 8 to match,
  // so this table and the engine now agree; only the corpus dissents, and
  // it is deliberately left unedited because it is the parity oracle.
  // Do not "fix" this back to 10.
  'class:monk': 8,
  'class:paladin': 10,
  'class:ranger': 10,
  'class:rogue': 8,
  'class:sorcerer': 6,
  'class:wizard': 6,
  'class:alchemist': 8,
  'class:cavalier': 10,
  'class:inquisitor': 8,
  'class:oracle': 8,
  'class:summoner': 8,
  'class:witch': 6,
  'class:arcanist': 6,
  'class:bloodrager': 10,
  'class:brawler': 10,
  'class:hunter': 8,
  'class:investigator': 8,
  'class:shaman': 8,
  'class:skald': 8,
  'class:slayer': 10,
  'class:swashbuckler': 10,
  'class:warpriest': 8,
  // Pathfinder Unchained. Three of the four deliberately equal the class
  // they replace — their corpus record overrides no chassis field. The
  // Unchained Monk does NOT: `pu_templates.lst:5`'s
  // `Monk ~ Unchained HD  HITDIE:10|CLASS=Monk` gives it a d10, against the
  // operator-ruled d8 above. That divergence is the single loudest reason
  // these are separate classes and not aliases, and the assertion that the
  // pair differs lives in `class_chassis_and_hit_points_pin.rs`.
  'class:unchained_barbarian': 12,
  'class:unchained_monk': 10,
  'class:unchained_rogue': 8,
  'class:unchained_summoner': 8,
};

/**
 * The Character Sheet prints Vision and Size under the fixed caption
 * "Vision and Size are calculated from race and aren't editable". It used to
 * read them as `race?.size ?? 'Medium'` / `race?.vision ?? 'Normal'` against
 * a hardcoded seven-entry table of the Core Rulebook races. Any saved
 * character whose `raceId` was outside that list — a clone, a sheet written
 * by a later build, or any of the eleven Bestiary 1 races — therefore had
 * "Medium" and "Normal" asserted for it as a calculated result. For a kobold
 * or a svirfneblin (both Small, both with darkvision) that is a wrong rules
 * value presented as a derived one.
 *
 * `deriveRaceTraits` must instead say it does not know.
 */
function verifiesKnownRacesStillReportTheirRealSizeAndVision() {
  for (const option of ROSTER) {
    const traits = deriveRaceTraits(option.id, ROSTER);
    assertEqual(traits.size, option.size, `${option.label} keeps its real size`);
    assertEqual(traits.vision, option.vision, `${option.label} keeps its real vision`);
  }
}

function verifiesAnUnprofiledRaceIsNotGivenAFabricatedSizeOrVision() {
  // Bestiary 1 races SD-27 brings into the race catalog. Neither is Medium
  // and neither has normal vision, so the old defaults were not merely
  // vague — they were wrong.
  for (const raceId of ['race:kobold', 'race:svirfneblin', 'race:tengu']) {
    const traits = deriveRaceTraits(raceId, ROSTER);
    assertEqual(traits.size, UNKNOWN_RACE_TRAIT, `${raceId} reports an unknown size rather than "Medium"`);
    assertEqual(traits.vision, UNKNOWN_RACE_TRAIT, `${raceId} reports unknown vision rather than "Normal"`);
  }
}

function verifiesAMissingRaceIdIsAlsoUnknownRatherThanDefaulted() {
  for (const raceId of [null, undefined, '']) {
    const traits = deriveRaceTraits(raceId, ROSTER);
    assertEqual(traits.size, UNKNOWN_RACE_TRAIT, 'a missing raceId claims no size');
    assertEqual(traits.vision, UNKNOWN_RACE_TRAIT, 'a missing raceId claims no vision');
  }
}

function verifiesTheUnknownMarkerIsNotItselfARulesValue() {
  const sizes = new Set(ROSTER.map((option) => option.size));
  const visions = new Set(ROSTER.map((option) => option.vision));
  assert(!sizes.has(UNKNOWN_RACE_TRAIT as never), 'the unknown marker is not a real PF1 size');
  assert(!visions.has(UNKNOWN_RACE_TRAIT), 'the unknown marker is not a real PF1 vision string');
}

async function main() {
  installClassRoster(classRosterWire());
  verifiesKnownRacesStillReportTheirRealSizeAndVision();
  verifiesAnUnprofiledRaceIsNotGivenAFabricatedSizeOrVision();
  verifiesAMissingRaceIdIsAlsoUnknownRatherThanDefaulted();
  verifiesTheUnknownMarkerIsNotItselfARulesValue();
  verifiesEveryEngineComputedClassOffersAllTwentyLevels();
  verifiesEveryEngineComputedClassIsActuallyOffered();
  verifiesEveryOfferedClassCarriesItsCorpusHitDie();
  verifiesEngineBlockedClassesStayAtLevelOneOnly();
  verifiesUnknownClassFallsBackToLevelOneOnly();
  verifiesClampLevelForClassKeepsLevelsInsideTheClassRange();
  verifiesCanTakeAnotherLevelInStopsAtTheVerifiedCeiling();
  verifiesSupportLevelCopyPerLevel();
}

function verifiesEveryEngineComputedClassOffersAllTwentyLevels() {
  assertEqual(MAX_CLASS_LEVEL, 20, 'PF1 class ceiling');
  for (const classId of FULLY_COMPUTED_CLASS_IDS) {
    const levels = getLevelOptionsForClass(classId);
    assertEqual(levels.length, 20, `${classId} level option count`);
    assertEqual(levels[0], 1, `${classId} lowest level option`);
    assertEqual(levels[19], 20, `${classId} highest level option`);
    for (let index = 0; index < 20; index += 1) {
      assertEqual(levels[index], index + 1, `${classId} level option ${index}`);
    }
  }
}

/**
 * The gap this whole entry exists to close: a class the engine computes at
 * every level but the picker never names is unreachable by any player. That
 * was true of Arcanist once, and of fifteen APG/ACG classes after it, each
 * of which the dump reported `Computed` 1-20 while no player could select
 * it. So "the engine computes it" and "the app offers it" are asserted as
 * the same set, not merely as overlapping ones.
 */
function verifiesEveryEngineComputedClassIsActuallyOffered() {
  assertEqual(getClassCatalog().source, 'roster', 'the picker reads the served roster');
  const offeredIds = getClassCatalog().options.map((option) => option.id);
  assertEqual(FULLY_COMPUTED_CLASS_IDS.length, 59, 'census in_desktop_roster');
  for (const classId of FULLY_COMPUTED_CLASS_IDS) {
    assert(
      offeredIds.includes(classId),
      `${classId} computes at every level but is not offered in the class picker`
    );
  }
  assertEqual(
    offeredIds.length,
    FULLY_COMPUTED_CLASS_IDS.length,
    'the picker must offer exactly the classes the engine dump computes'
  );
  // Ids must be unique -- a duplicated entry would render twice in the
  // dropdown and make `findClassOption` ambiguous.
  assertEqual(new Set(offeredIds).size, offeredIds.length, 'class option ids must be unique');
  for (const option of getClassCatalog().options) {
    assertEqual(option.supportLevel, 'full', `${option.id} support level`);
    assert(option.label.length > 0, `${option.id} must carry a label`);
  }
}

/**
 * `hitDie` drives the player-facing HP preview and the character sheet's own
 * max-HP figure, so a wrong value is a wrong character, not a cosmetic slip.
 * Pinned against the corpus `HD:` tokens transcribed in `HIT_DIE_BY_CLASS_ID`.
 */
function verifiesEveryOfferedClassCarriesItsCorpusHitDie() {
  assertEqual(CLASS_OPTIONS_FALLBACK.length, 31, 'the fallback is the old hardcoded 31');
  for (const option of CLASS_OPTIONS_FALLBACK) {
    const expected = HIT_DIE_BY_CLASS_ID[option.id];
    assert(expected !== undefined, `${option.id} has no recorded corpus hit die`);
    assertEqual(option.hitDie, expected, `${option.id} hit die`);
  }
}

function verifiesEngineBlockedClassesStayAtLevelOneOnly() {
  for (const option of getClassCatalog().options) {
    if (FULLY_COMPUTED_CLASS_IDS.includes(option.id)) {
      continue;
    }
    const levels = getLevelOptionsForClass(option.id);
    assertEqual(levels.length, 1, `${option.id} level option count`);
    assertEqual(levels[0], 1, `${option.id} level option 0`);
  }
}

function verifiesUnknownClassFallsBackToLevelOneOnly() {
  const levels = getLevelOptionsForClass('class:does-not-exist');
  assertEqual(levels.length, 1, 'unknown class level option count');
  assertEqual(levels[0], 1, 'unknown class level option 0');
}

// Switching the class picker must never leave a level selected that the newly
// chosen class does not actually offer. Every offered class now spans 1-20, so
// switching between any two of them preserves the player's level rather than
// resetting it -- the clamp only bites for an unknown class or an
// out-of-range level. It is kept (and still tested) because it is the guard
// that makes re-introducing a narrower class safe.
function verifiesClampLevelForClassKeepsLevelsInsideTheClassRange() {
  assertEqual(clampLevelForClass('class:fighter', 20), 20, 'fighter keeps level 20');
  assertEqual(clampLevelForClass('class:monk', 20), 20, 'monk now spans the full range');
  assertEqual(clampLevelForClass('class:swashbuckler', 14), 14, 'swashbuckler keeps a mid level');
  assertEqual(clampLevelForClass('class:arcanist', 12), 12, 'arcanist keeps a mid level');
  assertEqual(clampLevelForClass('class:does-not-exist', 7), 1, 'unknown class clamps to 1');
  assertEqual(clampLevelForClass('class:wizard', 0), 1, 'a level below the range clamps up to 1');
}

// The level-up dialog must not offer a class level past what the engine dump
// verified. PF1 itself stops at 20, and the dump sweeps exactly 1-20, so a
// 21st level is not "supported but untested" -- it is unverified reach.
function verifiesCanTakeAnotherLevelInStopsAtTheVerifiedCeiling() {
  assert(canTakeAnotherLevelIn('class:fighter', 0), 'a brand-new Fighter level is available');
  assert(canTakeAnotherLevelIn('class:fighter', 19), 'Fighter 19 -> 20 is available');
  assert(!canTakeAnotherLevelIn('class:fighter', 20), 'Fighter 20 -> 21 must not be offered');
  assert(canTakeAnotherLevelIn('class:monk', 0), 'a first Monk level is available');
  assert(canTakeAnotherLevelIn('class:monk', 1), 'Monk 1 -> 2 is now available');
  assert(!canTakeAnotherLevelIn('class:monk', 20), 'Monk 20 -> 21 must not be offered');
  assert(canTakeAnotherLevelIn('class:arcanist', 5), 'Arcanist 5 -> 6 is available');
  // The ceiling is a property of every offered class, not just Fighter's.
  for (const option of getClassCatalog().options) {
    assert(canTakeAnotherLevelIn(option.id, 0), `a first ${option.id} level must be available`);
    assert(canTakeAnotherLevelIn(option.id, 19), `${option.id} 19 -> 20 must be available`);
    assert(!canTakeAnotherLevelIn(option.id, 20), `${option.id} 20 -> 21 must not be offered`);
  }
}

function verifiesSupportLevelCopyPerLevel() {
  assert(describeClassSupportLevel('full', 'Fighter').includes('Fighter'), 'full copy should name the class');
  assert(
    describeClassSupportLevel('partial-human-only', 'Wizard').toLowerCase().includes('human'),
    'partial-human-only copy should mention Human'
  );
  assert(
    describeClassSupportLevel('human-diagnostics-only', 'Monk').toLowerCase().includes('human'),
    'human-diagnostics-only copy should still mention Human (it gets named diagnostics)'
  );
  assert(
    describeClassSupportLevel('human-diagnostics-only', 'Monk').toLowerCase().includes('for any race yet, including human'),
    'human-diagnostics-only copy should be explicit that Human never computes either'
  );
  assert(
    describeClassSupportLevel('none', 'Rogue').toLowerCase().includes("isn't computed"),
    'none copy should say it is not computed'
  );
  assert(
    describeClassSupportLevel('full-except-human-level-1', 'Ranger').toLowerCase().includes('human'),
    'full-except-human-level-1 copy should mention Human'
  );
  assert(
    describeClassSupportLevel('full-except-human-level-1', 'Ranger').toLowerCase().includes('level 1'),
    'full-except-human-level-1 copy should be explicit that the exception is level 1 specifically'
  );
  assert(
    describeClassSupportLevel('headless-only', 'Sorcerer').toLowerCase().includes('sorcerer'),
    'headless-only copy should name the class'
  );
  assert(
    describeClassSupportLevel('headless-only', 'Sorcerer').toLowerCase().includes('picker'),
    'headless-only copy should name the real cause (a missing picker), not a vague "not computed"'
  );
}

main().catch((error: unknown) => {
  console.error(error);
  process.exit(1);
});
