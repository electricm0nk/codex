import type { CharacterHubListRowSurface } from '../../characterHub/buildCharacterHubListSurface';
import { errorLines, type StoredPack } from '../packStore';
import type { SavedPackCharacter, StepAnswer } from './buildSteps';

/** One saved rule-pack character on the Load screen: its pack (the Open target) and the pack's name. */
export interface PackCharacterRow {
  pack: StoredPack;
  packName: string;
  character: SavedPackCharacter;
}

/** One stored pack's answer to `pack_list_characters`: its characters, or the error lines it gave. */
export type PackCharacterListing = { pack: StoredPack; characters: SavedPackCharacter[] } | { pack: StoredPack; error: string[] };

/**
 * The Load screen's rule-pack rows: every pack's saved characters, packs in their stored order, newest
 * first inside a pack. A pack whose list failed gives its error lines, named by the pack, and hides
 * none of the other packs' characters.
 */
export function packCharacterList(listings: PackCharacterListing[]): { rows: PackCharacterRow[]; errors: string[] } {
  const rows: PackCharacterRow[] = [];
  const errors: string[] = [];
  for (const listing of listings) {
    const packName = listing.pack.name ?? listing.pack.packId;
    if ('error' in listing) {
      errors.push(...listing.error.map((line) => `${packName}: ${line}`));
      continue;
    }
    const newestFirst = [...listing.characters].sort((a, b) => b.saved_at_ms - a.saved_at_ms);
    rows.push(...newestFirst.map((character) => ({ pack: listing.pack, packName, character })));
  }
  return { rows, errors };
}

/** One row of the Load screen's one list: a core character or a rule-pack character, keyed by kind and id. */
export type LoadListRow = { key: string; savedAtMs: number; savedAtLabel: string; label: string } & (
  | { kind: 'core'; core: CharacterHubListRowSurface }
  | { kind: 'pack'; pack: PackCharacterRow }
);

/** The one date format of the Load list (the core list's: a date, no time). */
export function savedAtLabel(ms: number): string {
  return new Date(ms).toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' });
}

/** Core rows and rule-pack rows in one list, newest first; a core row whose save time does not read sorts last. */
export function loadListRows(core: CharacterHubListRowSurface[], pack: PackCharacterRow[]): LoadListRow[] {
  const rows: LoadListRow[] = [
    ...core.map((row): LoadListRow => {
      const ms = Date.parse(row.savedAt ?? '');
      return Number.isNaN(ms)
        ? { kind: 'core', key: `core:${row.characterId}`, savedAtMs: 0, savedAtLabel: row.savedAtLabel, label: row.displayLabel, core: row }
        : { kind: 'core', key: `core:${row.characterId}`, savedAtMs: ms, savedAtLabel: savedAtLabel(ms), label: row.displayLabel, core: row };
    }),
    ...pack.map((row): LoadListRow => ({
      kind: 'pack',
      key: `pack:${row.character.character_id}`,
      savedAtMs: row.character.saved_at_ms,
      savedAtLabel: savedAtLabel(row.character.saved_at_ms),
      label: row.character.label,
      pack: row,
    })),
  ];
  return rows.sort((a, b) => b.savedAtMs - a.savedAtMs);
}

/** Asks `pack_list_characters` of every stored pack; one pack's failure does not stop the others. */
export async function loadPackCharacterList(deps: {
  listPacks: () => Promise<StoredPack[]>;
  packListCharacters: (packId: string) => Promise<SavedPackCharacter[]>;
}): Promise<{ rows: PackCharacterRow[]; errors: string[] }> {
  const packs = await deps.listPacks();
  const listings = await Promise.all(
    packs.map((pack) =>
      deps.packListCharacters(pack.packId).then(
        (characters): PackCharacterListing => ({ pack, characters }),
        (cause: unknown): PackCharacterListing => ({ pack, error: errorLines(cause) }),
      ),
    ),
  );
  return packCharacterList(listings);
}

function isAnswered(answer: StepAnswer): boolean {
  return (
    Boolean(answer.method) ||
    Object.keys(answer.values).length > 0 ||
    Object.values(answer.picks).some((picks) => picks.length > 0) ||
    Object.values(answer.texts).some((text) => text.trim() !== '')
  );
}

/** Close on the build screen asks first only while some step has an answer and the character is not saved. */
export function mustAskBeforeClose(answers: Record<string, StepAnswer>, saved: boolean): boolean {
  return !saved && Object.values(answers).some(isAnswered);
}

/** Leaving the build screen (Close, or the ☰ menu's Main menu): true to leave; asks first only when `mustAsk`. */
export function closeAfterAsking(mustAsk: boolean, confirm: (question: string) => boolean): boolean {
  return !mustAsk || confirm('Close and lose this character?');
}
