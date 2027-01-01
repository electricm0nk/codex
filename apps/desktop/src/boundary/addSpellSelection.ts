import { invoke } from '@tauri-apps/api/core';
import { formatError, hasTauriRuntime } from './runtime';
import type { CreateCharacterOutcome } from './loadCreateCharacter';

/**
 * Write desktop boundary for adding a spell selection to a saved character.
 *
 * Invokes the `add_spell_selection` Tauri command, which loads the saved
 * character, appends the requested spell selection, recomputes via the
 * real rules-core engine, and either re-saves and returns the fresh
 * `Saved` envelope or leaves the on-disk character untouched and returns
 * `Blocked` with the real diagnostics — same invariant as
 * `levelUpCharacter`. Returns the same tagged `CreateCharacterOutcome`
 * union `level_up_character` / `create_character` return, so callers share
 * one outcome-mapping path via `toCharacterMutationRefresh`.
 */

/** Mirrors `AcquisitionModeDto` in `character_hub.rs` — a bare string on the wire, not an object. */
export type AcquisitionModeDto = 'Known' | 'Prepared' | 'Granted';

/**
 * Mirrors `SpellWayIn` in `character_ledger.rs`: how a spell goes into a spellbook. "add" is the
 * class's own new spells, capped per level and only at a level it casts now; "copy" is from a found
 * spellbook or scroll, uncapped and at any level on the class list. Left out, the backend reads "add".
 */
export type SpellWayInDto = 'add' | 'copy';

export interface AddSpellSelectionRequest {
  characterId: string;
  spellId: string;
  sourceClassId: string;
  acquisitionMode: AcquisitionModeDto;
  wayIn?: SpellWayInDto;
  savedAt: string;
}

export async function addSpellSelection(request: AddSpellSelectionRequest): Promise<CreateCharacterOutcome> {
  if (!hasTauriRuntime()) {
    throw new Error('Tauri runtime not available for adding a spell selection');
  }

  try {
    return await invoke<CreateCharacterOutcome>('add_spell_selection', { request });
  } catch (cause: unknown) {
    throw new Error(`Failed to add spell selection: ${formatError(cause)}`);
  }
}
