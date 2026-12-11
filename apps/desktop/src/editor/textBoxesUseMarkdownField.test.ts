// The free-text boxes edit their Markdown in MDXEditor (decisions.md §8 field list), not a plain <textarea>;
// the bug report form in App.tsx keeps its plain boxes (D-8). The stored value stays the same Markdown string.
import { readFileSync } from 'node:fs';
import { assert, assertEqual } from '../testSupport/asserts';
import { labelledTranslation } from './MarkdownField';

const read = (path: string) => readFileSync(new URL(path, import.meta.url), 'utf8');

// Each file and how many of its boxes are Markdown fields.
const fields: Array<[string, number]> = [
  ['../characterHub/CharacterSheet.tsx', 1], // FreeTextTab: Biography and Notes
  ['../campaign/CreateCampaignScreen.tsx', 1], // campaign description
  ['../campaign/EditCampaignScreen.tsx', 1], // campaign description
  ['../characterHub/CustomDialog.tsx', 2], // rest text; custom record description
  ['../characterHub/CreateItemDialog.tsx', 1], // item description
  ['../dmToolkit/DmToolkitScreen.tsx', 2], // a kind's long fields; notes
];
for (const [path, count] of fields) {
  const source = read(path);
  assert(!source.includes('<textarea'), `${path} has no plain text box`);
  assertEqual(source.split('<MarkdownField').length - 1, count, `${path} mounts ${count} Markdown field(s)`);
}
assert(read('../App.tsx').includes('<textarea'), 'the bug report form keeps its plain text boxes');

// The editable area carries the field's own name, so a screen reader (and the smoke probe) can tell the boxes apart.
const t = labelledTranslation('Notes');
assertEqual(t('contentArea.editableMarkdown', 'editable markdown'), 'Notes', 'the editable area is named by the field');
assertEqual(t('toolbar.bold', 'Bold'), 'Bold', 'other strings keep their default');
assertEqual(t('x', 'Heading {{level}}', { level: 2 }), 'Heading 2', 'defaults keep their interpolations');
console.log('ok - the text boxes use the Markdown field');
