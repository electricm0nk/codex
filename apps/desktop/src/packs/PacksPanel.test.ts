import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert, assertEqual } from '../testSupport/asserts';
import { SETTINGS_TABS, SettingsModal } from '../settings/SettingsModal';
import { PacksPanel } from './PacksPanel';
import { keyToForget, licenceText, type StoredPack } from './packStore';

/**
 * The pack screen (technical-design §7.5): Settings has a Packs tab the modal draws itself; it lists
 * each stored pack's name, version, maker, licence, source, last pull and status, every checker
 * error of a pack that fails, and the last failed GitHub check; it offers add from a file, add from
 * GitHub with a key field that is never filled from a stored key, and remove.
 */

const good: StoredPack = {
  packId: 'lantern-road',
  name: 'Lantern Road',
  version: '0.1.0',
  maker: 'Example Maker',
  license: { spdx: 'CC0-1.0', text: 'No rights reserved.' },
  source: { kind: 'file', pulledAt: 1765000000, version: '0.1.0' },
  errors: [],
  offered: true,
};
const bad: StoredPack = {
  packId: 'second-pack',
  name: 'Second Pack',
  version: '0.2.0',
  maker: 'Another Maker',
  license: 'Plain licence text',
  source: { kind: 'github', repo: 'owner/second', pulledAt: 1765000000, version: '0.2.0', lastError: 'the key does not open this repo' },
  errors: ['MANIFEST.json::maker: empty. Fix: name the maker.', 'item.json::0: bad. Fix: mend it.'],
  offered: false,
};

assertEqual(licenceText(good.license), 'CC0-1.0: No rights reserved.', 'an SPDX licence shows its id and text');
assertEqual(licenceText('Plain licence text'), 'Plain licence text', 'a text licence shows as written');
assertEqual(licenceText(null), 'No licence', 'a pack with no licence says so');

assertEqual(keyToForget(bad, [good, bad]), 'owner/second', 'removing the only pack from a repo forgets its key');
assertEqual(keyToForget(bad, [good, bad, { ...bad, packId: 'third' }]), null, 'a repo another pack still uses keeps its key');
assertEqual(keyToForget(good, [good, bad]), null, 'a file pack has no key');

assert(SETTINGS_TABS.some((tab) => tab.id === 'packs' && tab.label === 'Packs'), 'Settings lists a Packs tab');

const html = renderToStaticMarkup(createElement(PacksPanel, { initialPacks: [good, bad] }));
for (const text of ['Lantern Road', '0.1.0', 'Example Maker', 'CC0-1.0: No rights reserved.', 'From a file', 'Ready',
  'Second Pack', 'Another Maker', 'Plain licence text', 'From GitHub owner/second', 'Not offered: 2 errors',
  'MANIFEST.json::maker: empty. Fix: name the maker.', 'item.json::0: bad. Fix: mend it.',
  'Last check failed: the key does not open this repo', 'Add from a file', 'Add from GitHub']) {
  assert(html.includes(text), `the pack screen shows "${text}"`);
}
assertEqual((html.match(/>Remove</g) ?? []).length, 2, 'each pack has a Remove button');
const keyField = html.match(/<input[^>]*aria-label="Key"[^>]*>/)?.[0] ?? '';
assert(keyField.includes('type="password"'), 'the key field hides what is typed');
assert(keyField.includes('value=""'), 'the key field starts empty: a stored key is never shown back');

const empty = renderToStaticMarkup(createElement(PacksPanel, { initialPacks: [] }));
assert(empty.includes('No packs yet'), 'an empty store says so');

const modal = renderToStaticMarkup(
  createElement(SettingsModal, {
    open: true,
    activeTab: 'packs',
    onTabChange: () => undefined,
    onClose: () => undefined,
    panels: { appearance: null, friends: null, update: null, bug: null, enhancement: null, developer: null },
  }),
);
assert(modal.includes('Add from GitHub'), 'the modal draws the pack screen on the Packs tab');

console.log('PacksPanel.test.ts: all assertions passed');
