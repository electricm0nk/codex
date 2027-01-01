import { imageUploadHandler, isImageFile } from './imageDrop';
import { assert, assertEqual } from '../testSupport/asserts';

const file = (name: string, type: string, text = 'bytes') => new File([text], name, { type });

const cases: Array<[string, () => Promise<void>]> = [
  ['only images', async () => {
    assert(isImageFile(file('a.png', 'image/png')), 'png by type');
    assert(isImageFile(file('a.JPG', '')), 'jpg by extension when the type is empty');
    assert(!isImageFile(file('notes.md', 'text/markdown')), 'a Markdown file is not an image');
  }],
  // MDXEditor's drop and paste call an upload handler per image and link the path it resolves to.
  ['upload handler saves and resolves the path', async () => {
    const saved: string[] = [];
    const upload = imageUploadHandler(async (name, bytes) => {
      saved.push(`${name}=${new TextDecoder().decode(bytes)}`);
      return `Attachments/${name}`;
    });
    assertEqual(await upload(file('map.png', 'image/png', 'PNG')), 'Attachments/map.png', 'the path the link uses');
    assertEqual(saved.join(), 'map.png=PNG', 'the dropped bytes are saved under their name');
    let refused = '';
    await upload(file('notes.md', 'text/markdown')).catch((err: unknown) => (refused = String(err)));
    assert(refused.includes('notes.md'), `a non-image is refused, never saved: ${refused}`);
    assertEqual(saved.length, 1, 'nothing more was saved');
  }],
];

async function main() {
  let passed = 0;
  for (const [name, run] of cases) {
    await run();
    passed += 1;
    console.log(`  ok ${name}`);
  }
  console.log(`imageDrop: ${passed} cases passed`);
}

main().catch((err: unknown) => {
  console.error(err);
  process.exit(1);
});
