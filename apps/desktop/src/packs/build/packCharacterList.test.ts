import { assert, assertEqual } from '../../testSupport/asserts';
import type { StoredPack } from '../packStore';
import type { SavedPackCharacter, StepAnswer } from './buildSteps';
import type { CharacterHubListRowSurface } from '../../characterHub/buildCharacterHubListSurface';
import { closeAfterAsking, loadListRows, loadPackCharacterList, mustAskBeforeClose, packCharacterList, savedAtLabel, type PackCharacterRow } from './packCharacterList';

/**
 * Rule-pack characters on the Load screen: one list built from every stored pack's saved characters,
 * each with its pack's name, newest first inside a pack; a pack whose list fails gives its error lines
 * and keeps the other packs' characters. The Load screen merges them with the core rows into one
 * newest-first list keyed by kind and id, with one date format. And the build screen's Close asks first only while an answer
 * stands and no save was made.
 */

const pack = (packId: string, name: string | null): StoredPack => ({ packId, name, version: '1.0.0', maker: null, license: null, source: null, errors: [], offered: false });
const character = (character_id: string, saved_at_ms: number): SavedPackCharacter => ({ character_id, label: `Hero ${character_id}`, pack_version: '1.0.0', saved_at_ms });

function theListGivesPackCharactersWithTheirPackNameNewestFirstInsideAPack() {
  const road = pack('lantern-road', 'Lantern Road');
  const moor = pack('grey-moor', null);
  const { rows, errors } = packCharacterList([
    { pack: road, characters: [character('old', 100), character('new', 300), character('mid', 200)] },
    { pack: moor, characters: [character('m1', 50)] },
  ]);
  assertEqual(errors.length, 0, 'no errors');
  assertEqual(rows.map((r) => r.character.character_id).join(','), 'new,mid,old,m1', 'newest first inside a pack, packs in their order');
  assertEqual(rows[0].packName, 'Lantern Road', 'the pack name');
  assertEqual(rows[3].packName, 'grey-moor', 'a pack with no name shows its id');
  assertEqual(rows[0].pack, road, 'the row carries its pack, the Open target');
}

function aPackWhoseListFailsKeepsTheGoodPacks() {
  const { rows, errors } = packCharacterList([
    { pack: pack('broken', 'Broken Pack'), error: ['pack-characters/x.json: not JSON'] },
    { pack: pack('good', 'Good Pack'), characters: [character('g1', 10)] },
  ]);
  assertEqual(rows.length, 1, 'the good pack keeps its character');
  assertEqual(rows[0].character.character_id, 'g1', 'the good character');
  assertEqual(errors.join('|'), 'Broken Pack: pack-characters/x.json: not JSON', 'the failing pack gives its error lines with its name');
}

async function theLoaderAsksEveryStoredPackAndSurvivesARejection() {
  const asked: string[] = [];
  const result = await loadPackCharacterList({
    listPacks: async () => [pack('a', 'A'), pack('b', 'B')],
    packListCharacters: async (packId) => {
      asked.push(packId);
      if (packId === 'a') throw new Error('disk says no');
      return [character('b1', 1)];
    },
  });
  assertEqual(asked.join(','), 'a,b', 'every stored pack is asked');
  assertEqual(result.rows.map((r) => r.character.character_id).join(','), 'b1', 'the good pack is kept');
  assert(result.errors.length === 1 && result.errors[0].startsWith('A: ') && result.errors[0].includes('disk says no'), `the error line: ${result.errors}`);
}

function closeAsksOnlyWithAnAnswerAndNoSave() {
  const empty: StepAnswer = { values: {}, picks: {}, texts: {} };
  const answered: StepAnswer = { values: {}, picks: { Class: ['Fighter'] }, texts: {} };
  assertEqual(mustAskBeforeClose({}, false), false, 'no answer: no question');
  assertEqual(mustAskBeforeClose({ Abilities: empty }, false), false, 'an emptied answer is no answer');
  assertEqual(mustAskBeforeClose({ Class: answered }, false), true, 'an answer and no save: ask');
  assertEqual(mustAskBeforeClose({ Class: answered }, true), false, 'after the save: no question');
  assertEqual(mustAskBeforeClose({ Name: { values: {}, picks: {}, texts: { Name: 'Wren' } } }, false), true, 'a text answer counts');
  assertEqual(mustAskBeforeClose({ Abilities: { values: { STR: 12 }, picks: {}, texts: {} } }, false), true, 'a value answer counts');
  assertEqual(mustAskBeforeClose({ Abilities: { method: 'Point buy', values: {}, picks: {}, texts: {} } }, false), true, 'a chosen method counts');
}

// Close and the ☰ menu's Main menu leave the build screen through this one question.
function leavingAsksTheQuestionOnlyWhenItMust() {
  const asked: string[] = [];
  const answer = (reply: boolean) => (question: string) => (asked.push(question), reply);
  assertEqual(closeAfterAsking(false, answer(false)), true, 'nothing to lose: leave with no question');
  assertEqual(asked.length, 0, 'no question asked');
  assertEqual(closeAfterAsking(true, answer(false)), false, 'the player says no: stay');
  assertEqual(closeAfterAsking(true, answer(true)), true, 'the player says yes: leave');
  assertEqual(asked.join('|'), 'Close and lose this character?|Close and lose this character?', 'the question');
}

// The Load screen's one list: core rows and rule-pack rows merged newest first, each keyed by its kind and id.
function coreAndPackRowsMergeIntoOneNewestFirstListKeyedByKindAndId() {
  const core = (characterId: string, savedAt: string): CharacterHubListRowSurface => ({
    characterId,
    displayLabel: `Core ${characterId}`,
    gameSystemLabel: 'Pathfinder 1e',
    raceLabel: 'Human',
    classSummary: 'class:fighter:1',
    savedAtLabel: savedAt,
    savedAt,
  });
  const road = pack('lantern-road', 'Lantern Road');
  const packRow = (id: string, ms: number): PackCharacterRow => ({ pack: road, packName: 'Lantern Road', character: character(id, ms) });
  const rows = loadListRows(
    [core('c-new', '2026-12-27T10:00:00.000Z'), core('c-old', '2026-12-01T10:00:00.000Z')],
    [packRow('p-mid', Date.parse('2026-12-15T10:00:00.000Z')), packRow('p-newest', Date.parse('2026-12-28T10:00:00.000Z'))],
  );
  assertEqual(rows.map((r) => r.key).join(','), 'pack:p-newest,core:c-new,pack:p-mid,core:c-old', 'one list, newest first, keyed by kind and id');
  assertEqual(rows[0].kind, 'pack', 'a pack row keeps its kind');
  assertEqual(rows[1].kind === 'core' && rows[1].core.characterId, 'c-new', 'a core row carries its row');
  assertEqual(rows[0].kind === 'pack' && rows[0].pack.packName, 'Lantern Road', 'a pack row carries its pack');
  // A core id and a pack id that are the same string stay two rows.
  const twin = loadListRows([core('same', '2026-12-02T00:00:00.000Z')], [packRow('same', Date.parse('2026-12-01T00:00:00.000Z'))]);
  assertEqual(twin.map((r) => r.key).join(','), 'core:same,pack:same', 'the key tells the kinds apart');
  // Both kinds print one date format.
  assertEqual(rows[0].savedAtLabel, savedAtLabel(Date.parse('2026-12-28T10:00:00.000Z')), 'the pack row date in the one format');
  assertEqual(rows[1].savedAtLabel, savedAtLabel(Date.parse('2026-12-27T10:00:00.000Z')), 'the core row date in the one format');
}

coreAndPackRowsMergeIntoOneNewestFirstListKeyedByKindAndId();
theListGivesPackCharactersWithTheirPackNameNewestFirstInsideAPack();
leavingAsksTheQuestionOnlyWhenItMust();
aPackWhoseListFailsKeepsTheGoodPacks();
await theLoaderAsksEveryStoredPackAndSurvivesARejection();
closeAsksOnlyWithAnAnswerAndNoSave();
console.log('packCharacterList.test.ts: all assertions passed');
