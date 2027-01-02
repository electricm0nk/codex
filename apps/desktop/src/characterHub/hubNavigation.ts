/** Where Cancel on the Load screen goes: back to the open character if Load was entered from its sheet and it still exists. */
export function loadCancelTarget(input: {
  enteredFromSheet: boolean;
  sheetCharacterId: string | null;
  /** The Load list as it is now; null while it is not loaded (the sheet is kept). */
  rows: ReadonlyArray<{ characterId: string }> | null;
}): 'sheet' | 'landing' {
  const { enteredFromSheet, sheetCharacterId, rows } = input;
  if (!enteredFromSheet || sheetCharacterId === null) return 'landing';
  if (rows !== null && !rows.some((row) => row.characterId === sheetCharacterId)) return 'landing';
  return 'sheet';
}

/** What a create form hands the hub once the character and its follow-up data are saved. */
export interface CreatedCharacter {
  characterId: string;
  /** A follow-up save (bio, Custom) that failed; the sheet shows it. */
  warning: string | null;
  /** False once the player has left that form, even if a new one is open. */
  formIsOpen: () => boolean;
}

/** What happens after a create: the new character's sheet, the form with a message, or no jump because the player left. */
export function afterCreate<Detail>(
  formIsOpen: boolean,
  opened: { detail: Detail } | { error: string },
): { to: 'sheet'; detail: Detail } | { to: 'form'; message: string } | { to: 'nowhere' } {
  if (!formIsOpen) return { to: 'nowhere' };
  if ('detail' in opened) return { to: 'sheet', detail: opened.detail };
  return {
    to: 'form',
    message: `The character is saved, but it could not be opened. Open it from Load Character. Reason: ${opened.error}`,
  };
}
