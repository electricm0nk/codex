// The byte round trip through MDXEditor: every fixture is loaded into the same Lexical editor, with the
// same plugin list, that `MdxMarkdownEditor` mounts, and exported again as MDXEditor's `getMarkdown()`
// would. A fixture is either byte-identical after `encode`, or its rewrite is pinned below by name.
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Realm } from '@mdxeditor/gurx';
import { $getRoot } from 'lexical';
import * as mdx from '@mdxeditor/editor';
import { exportVisitors$, jsxComponentDescriptors$, jsxIsAvailable$, rootEditor$, type NodeRef, type RealmPlugin, type ToMarkdownOptions } from '@mdxeditor/editor';
import { decode, encode } from './roundTrip';
import { markdownPlugins, MDX_TO_MARKDOWN_OPTIONS } from './mdxPlugins';
import { assertEqual } from '../testSupport/asserts';

// Exported by the package at runtime but left out of its type declarations (MDXEditor uses them itself).
const { corePlugin, exportMarkdownFromLexical, toMarkdownExtensions$, toMarkdownOptions$ } = mdx as unknown as {
  corePlugin: (params: { initialMarkdown: string; toMarkdownOptions: ToMarkdownOptions; onChange: () => void }) => RealmPlugin;
  exportMarkdownFromLexical: (options: Record<string, unknown>) => string;
  toMarkdownExtensions$: NodeRef<unknown>;
  toMarkdownOptions$: NodeRef<ToMarkdownOptions>;
};

const fixtureDir = join(dirname(fileURLToPath(import.meta.url)), 'fixtures');
const sha256 = (bytes: Uint8Array) => createHash('sha256').update(bytes).digest('hex');

/** What MDXEditor holds as its Markdown after opening `markdown` with no edit. */
function throughMdxEditor(markdown: string): string {
  const realm = new Realm();
  const plugins = [corePlugin({ initialMarkdown: markdown, toMarkdownOptions: MDX_TO_MARKDOWN_OPTIONS, onChange: () => {} }), ...markdownPlugins()];
  for (const plugin of plugins) plugin.init?.(realm);
  for (const plugin of plugins) plugin.postInit?.(realm);
  const editor = realm.getValue(rootEditor$);
  if (!editor) throw new Error('MDXEditor created no root editor');
  // The root editor imports `initialMarkdown` as its initial state (plugins/core `tryImportingMarkdown`);
  // with no DOM to mount on, the first update applies it.
  editor.update(() => {}, { discrete: true });
  let out = '';
  editor.getEditorState().read(() => {
    out = exportMarkdownFromLexical({
      root: $getRoot(),
      visitors: realm.getValue(exportVisitors$),
      jsxComponentDescriptors: realm.getValue(jsxComponentDescriptors$),
      toMarkdownExtensions: realm.getValue(toMarkdownExtensions$),
      toMarkdownOptions: realm.getValue(toMarkdownOptions$),
      jsxIsAvailable: realm.getValue(jsxIsAvailable$),
    });
  });
  // MDXEditor publishes the trimmed export (plugins/core `markdown$`).
  return out.trim();
}

// Each shape MDXEditor rewrites, by fixture, with what it writes back. An edit to such a file saves this shape.
// Unedited, none is written (MdxMarkdownEditor saves only after an edit).
const REWRITTEN: Record<string, string> = {
  // Shape 1: a wikilink's `[[` is escaped to `\\[\\[` (no wikilink node in the plugin list yet).
  'adventure-log.md': [
    '---',
    'campaign: The Sunken Crown',
    'author: Mira',
    'posted: 2026-11-16',
    'session: 2026-11-14/2026-11-16',
    'in_game_date: 3rd of Rova, 4712',
    'title: Session 1',
    '---',
    '# Session 1',
    '',
    'We met at the **Riverside Ferry** and spoke to \\[\\[Old Tam|the ferryman]].',
    '',
    '- [x] Found the map',
    '- [ ] Paid the toll',
    '',
    '![](Attachments/ferry.png)',
  ].join('\n'),
  'wiki-page.md': [
    '---',
    'title: Old Tam',
    'type: NPC',
    'tags: []',
    '---',
    '# Old Tam',
    '',
    '*Ferryman* of the river. See \\[\\[Riverside Ferry#History]].',
    '',
    '```text',
    'HP 12, AC 11',
    '```',
  ].join('\n'),
  // Shape 2: a block directly under a heading gets a blank line between them.
  'mixed-eol.md': '# Mixed\n\nline two\nline three',
  // Shape 3: a table's delimiter row `|---|` is written `| - |`, and every cell gets one space of padding.
  'party-resources.md': [
    '# Party Resources',
    '',
    'What the party holds in common. Edit this file freely; Codex never moves anything from it to a character.',
    '',
    '| Item | Qty | Value (gp) | Held by | Notes |',
    '| - | - | - | - | - |',
    '| Potion of cure light wounds | 2 | 100 | Party chest | example row; replace it |',
    '',
    '## Party gold',
    '',
    '| Date | Change | Balance | Note |',
    '| - | - | - | - |',
  ].join('\n'),
};

function main() {
  const names = readdirSync(fixtureDir).filter((name) => name.endsWith('.md')).sort();
  if (names.length < 6) throw new Error(`expected >= 6 fixtures, found ${names.length}`);
  let identical = 0;
  for (const name of names) {
    const bytes = new Uint8Array(readFileSync(join(fixtureDir, name)));
    const decoded = decode(bytes);
    const exported = throughMdxEditor(decoded.text);
    // An edited save takes the rebuild path (eol, BOM, trailing newline from the file).
    const saved = encode(exported, { ...decoded, sourceText: '\u0000not-the-source' });
    if (name in REWRITTEN) {
      assertEqual(exported, REWRITTEN[name], `${name}: the pinned MDXEditor rewrite`);
      console.log(`  rewritten ${name}`);
      continue;
    }
    assertEqual(sha256(saved), sha256(bytes), `${name}: opened in MDXEditor and saved`);
    identical += 1;
    console.log(`  ok ${name}`);
  }
  for (const name of Object.keys(REWRITTEN)) assertEqual(names.includes(name), true, `${name}: a pinned fixture exists`);
  console.log(`mdxRoundTrip: ${identical}/${names.length} fixtures unchanged through MDXEditor`);
}

main();
