import { $createParagraphNode, $createTextNode, $getRoot, createEditor, type TextNode } from 'lexical';
import { $completeWikilink, wikilinkAt, wikilinkQuery } from './wikilinks';
import { assert, assertEqual } from '../testSupport/asserts';

const cases: Array<[string, () => Promise<void>]> = [
  // The wikilink rules on plain text, as MdxMarkdownEditor reads them from a Lexical text node.
  ['query and target in plain text', async () => {
    assertEqual(wikilinkQuery('See [['), '', 'opens on [[');
    assertEqual(wikilinkQuery('See [[Old T'), 'Old T', 'the typed query');
    assertEqual(wikilinkQuery('See ['), null, 'not on a single [');
    assertEqual(wikilinkQuery('See [[Old Tam]] and more'), null, 'not after a closed link');
    assertEqual(wikilinkQuery('[[Old Tam|'), null, 'not inside an alias');
    const text = 'A [[Old Tam]], [[Old Tam|him]], [[Ferry#History|the ferry]] and [[ ]]';
    const at = (needle: string) => wikilinkAt(text, text.indexOf(needle) + 2);
    assertEqual(at('[[Old Tam]]'), 'Old Tam', 'plain link');
    assertEqual(at('[[Old Tam|him]]'), 'Old Tam', 'alias stripped');
    assertEqual(at('[[Ferry#History|'), 'Ferry', 'heading and alias stripped');
    assertEqual(wikilinkAt(text, text.indexOf(']]') + 2), 'Old Tam', 'the closing ]] still counts');
    assertEqual(at('[[ ]]'), null, 'an empty target is no link');
    assertEqual(wikilinkAt(text, 0), null, 'plain text is no link');
  }],
  ['completion in MDXEditor text closes the link once', async () => {
    const run = (query: string, after: string) => {
      const editor = createEditor({ onError: (err) => { throw err; } });
      let out = '';
      editor.update(
        () => {
          // The typeahead hands over the node holding exactly `[[query`, split from the text around it.
          const node: TextNode = $createTextNode(query);
          $getRoot().append($createParagraphNode().append($createTextNode('Met '), node, $createTextNode(after)));
          $completeWikilink(node, 'Old Tam');
        },
        { discrete: true },
      );
      editor.getEditorState().read(() => (out = $getRoot().getTextContent()));
      return out;
    };
    assertEqual(run('[[Ol', ' today'), 'Met [[Old Tam]] today', 'closes ]]');
    assertEqual(run('[[Ol', ']] today'), 'Met [[Old Tam]] today', 'an existing ]] is not doubled');
  }],
];

async function main() {
  let passed = 0;
  for (const [name, run] of cases) {
    await run();
    passed += 1;
    console.log(`  ok ${name}`);
  }
  console.log(`wikilinks: ${passed} cases passed`);
}

main().catch((err: unknown) => {
  console.error(err);
  process.exit(1);
});
