import {
  ADVENTURE_LOG_DELETE_QUESTION,
  adventureLogColumns,
  deleteShownEntry,
  editButtonLabel,
  localIsoDate,
  nextSessionTitle,
  sessionLabel,
  shownEntry,
  statusMark,
} from './adventureLogModel';
import type { AdventureLogEntry } from '../boundary/campaignFolder/adventureLog';
import { assertEqual } from '../testSupport/asserts';

/**
 * SD-42 E2.7 (decisions.md §15.2): the Adventure Log list shows each entry's session (a day or a
 * range), its in-game date and an SD-o mark when the frontmatter was not read; "+" proposes the
 * next session title and stamps the local date.
 */

const entry = (over: Partial<AdventureLogEntry>): AdventureLogEntry => ({
  path: 'Adventure Log/x.md',
  title: 'x',
  author: null,
  posted: null,
  session: null,
  inGameDate: null,
  frontmatterOk: true,
  ...over,
});

function testSessionLabel() {
  assertEqual(sessionLabel({ start: '2026-11-17', end: null }), '2026-11-17', 'one day');
  assertEqual(sessionLabel({ start: '2026-11-14', end: '2026-11-16' }), '2026-11-14 – 2026-11-16', 'a range');
  assertEqual(sessionLabel(null), '—', 'no readable session');
}

function testNextSessionTitle() {
  assertEqual(nextSessionTitle([]), 'Session 1', 'empty log');
  assertEqual(nextSessionTitle([entry({}), entry({})]), 'Session 3', 'one past the count');
}

function testLocalIsoDate() {
  assertEqual(localIsoDate(new Date(2026, 0, 5, 23, 59)), '2026-01-05', 'local date, zero-padded, late evening stays that day');
}

function testStatusMark() {
  assertEqual(statusMark(entry({ frontmatterOk: false })), 'frontmatter not read', 'SD-o mark');
  assertEqual(statusMark(entry({})), null, 'no mark when read');
}

// decisions.md D-18: the pane shows the selected entry, else the latest recap (the first row); nothing in an empty log.
function testShownEntry() {
  const newest = entry({ path: 'Adventure Log/3.md' });
  const middle = entry({ path: 'Adventure Log/2.md' });
  const log = [newest, middle, entry({ path: 'Adventure Log/1.md' })];
  assertEqual(shownEntry(log, null)?.path, newest.path, 'no selection shows the first row');
  assertEqual(shownEntry(log, middle.path)?.path, middle.path, 'the selected entry shows');
  assertEqual(shownEntry(log, 'Adventure Log/gone.md')?.path, newest.path, 'a selection no longer listed falls back to the first row');
  assertEqual(shownEntry([], null), null, 'an empty log shows nothing, so Edit and Delete are disabled');
}

// D-19: the narrow In-game date column is listed only when the campaign's option is on.
function testColumns() {
  assertEqual(adventureLogColumns(false).join('|'), 'Session|Author|Title', 'option off: no date column');
  assertEqual(adventureLogColumns(true).join('|'), 'Session|In-game date|Author|Title', 'option on: date column second');
}

// D-20: Edit swaps the editor in and reads Done; Done goes back.
function testEditButtonLabel() {
  assertEqual(editButtonLabel(false), 'Edit', 'read-only view: Edit');
  assertEqual(editButtonLabel(true), 'Done', 'editor open: Done');
}

// D-21: Delete asks first, with this exact question; no deletes nothing; yes deletes the shown entry's file;
// then the pane shows the first entry left.
async function testDeleteShownEntry() {
  assertEqual(ADVENTURE_LOG_DELETE_QUESTION, 'Are you sure? This will delete for all users.', 'the exact question');
  const log = [entry({ path: 'Adventure Log/3.md' }), entry({ path: 'Adventure Log/2.md' }), entry({ path: 'Adventure Log/1.md' })];
  const shown = shownEntry(log, 'Adventure Log/2.md');
  const asked: string[] = [];
  const removed: string[] = [];
  const remove = async (path: string) => {
    removed.push(path);
  };

  const declined = await deleteShownEntry(shown, (question) => (asked.push(question), false), remove);
  assertEqual(declined, false, 'no: nothing deleted');
  assertEqual(removed.length, 0, 'no: delete is not called');
  assertEqual(asked.join('|'), ADVENTURE_LOG_DELETE_QUESTION, 'the user was asked the exact question');

  const accepted = await deleteShownEntry(shown, () => true, remove);
  assertEqual(accepted, true, 'yes: deleted');
  assertEqual(removed.join('|'), 'Adventure Log/2.md', "yes: delete is called with the shown entry's path");
  const left = log.filter((e) => !removed.includes(e.path));
  assertEqual(shownEntry(left, null)?.path, 'Adventure Log/3.md', 'after a delete the pane shows the first entry left');

  const none = await deleteShownEntry(null, () => true, remove);
  assertEqual(none, false, 'an empty log: nothing to delete');
  assertEqual(removed.length, 1, 'an empty log: delete is not called');
}

testSessionLabel();
testNextSessionTitle();
testLocalIsoDate();
testStatusMark();
testShownEntry();
testColumns();
testEditButtonLabel();
await testDeleteShownEntry();
console.log('adventureLogModel: 8 cases passed');
