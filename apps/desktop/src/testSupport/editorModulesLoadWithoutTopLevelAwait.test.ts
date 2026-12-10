// The test runner must load the editor dependency through entry files that hold no top-level await.
// Its `node` entry files are `const mod = await import(...)`; under the runner's loader a pending one
// can end the process with exit code 13 ("Detected unsettled top-level await") before any assertion runs.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { assert } from './asserts';

const srcRoot = fileURLToPath(new URL('..', import.meta.url));
const sources = (dir: string): string[] =>
  readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? sources(join(dir, e.name)) : /\.tsx?$/.test(e.name) ? [join(dir, e.name)] : [],
  );

const specifiers = new Set<string>();
for (const file of sources(srcRoot)) {
  for (const m of readFileSync(file, 'utf8').matchAll(/from '((?:@lexical\/[\w/-]+)|lexical)'/g)) specifiers.add(m[1]);
}
assert(specifiers.size > 0, 'the scan finds the editor dependency imports under src/');

for (const spec of specifiers) {
  const entry = fileURLToPath(import.meta.resolve(spec));
  assert(
    !/^(?:const \w+ = )?await\b/m.test(readFileSync(entry, 'utf8')),
    `${spec} resolves to ${entry.split('/').pop()}, which holds a top-level await: run tests through scripts/run-tests.mjs`,
  );
}
console.log(`editorModulesLoadWithoutTopLevelAwait.test.ts: ${specifiers.size} entry files, none with a top-level await`);
