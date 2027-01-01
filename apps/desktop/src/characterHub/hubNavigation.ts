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
