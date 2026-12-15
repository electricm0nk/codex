import type { AdventureLogEntry, DateOrRange } from '../boundary/campaignFolder/adventureLog';

/** The Adventure Log tab's pure display rules (SD-42 `decisions.md §15.2`); Rust reads and sorts. */

export function sessionLabel(session: DateOrRange | null): string {
  if (!session) return '—';
  return session.end ? `${session.start} – ${session.end}` : session.start;
}

/** The title "+" proposes: one past the number of entries. */
export function nextSessionTitle(entries: readonly AdventureLogEntry[]): string {
  return `Session ${entries.length + 1}`;
}

/** `YYYY-MM-DD` of `date` in the user's own time zone (the session is a real, local play date). */
export function localIsoDate(date: Date): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/** SD-o: an entry whose frontmatter Codex could not read is listed by filename with this mark. */
export function statusMark(entry: AdventureLogEntry): string | null {
  return entry.frontmatterOk ? null : 'frontmatter not read';
}

/** The pane's entry (decisions.md D-18): the selected one, else the latest recap (the first row); null in an empty log. */
export function shownEntry(entries: readonly AdventureLogEntry[], selected: string | null): AdventureLogEntry | null {
  return entries.find((entry) => entry.path === selected) ?? entries[0] ?? null;
}

export type AdventureLogColumn = 'Session' | 'In-game date' | 'Author' | 'Title';

/** The list's columns (D-19): the In-game date column only when the campaign's option is on. */
export function adventureLogColumns(showDate: boolean): AdventureLogColumn[] {
  return showDate ? ['Session', 'In-game date', 'Author', 'Title'] : ['Session', 'Author', 'Title'];
}

/** D-20: Edit opens the editor in the pane and then reads Done; Done goes back to the read-only view. */
export function editButtonLabel(editing: boolean): 'Edit' | 'Done' {
  return editing ? 'Done' : 'Edit';
}

/** D-21: the question Delete asks, word for word. */
export const ADVENTURE_LOG_DELETE_QUESTION = 'Are you sure? This will delete for all users.';

/** D-21: asks first; on yes removes the shown entry's file. Resolves true when it deleted. */
export async function deleteShownEntry(
  shown: AdventureLogEntry | null,
  ask: (question: string) => boolean,
  remove: (path: string) => Promise<void>,
): Promise<boolean> {
  if (!shown || !ask(ADVENTURE_LOG_DELETE_QUESTION)) return false;
  await remove(shown.path);
  return true;
}
