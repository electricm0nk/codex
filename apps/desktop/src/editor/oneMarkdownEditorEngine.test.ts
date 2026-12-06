// The app edits Markdown with one engine, MDXEditor (decisions.md §8): no source file imports the old
// CodeMirror editor's libraries, and the app does not depend on them.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { assertEqual } from '../testSupport/asserts';

const src = fileURLToPath(new URL('..', import.meta.url));
const OLD_ENGINE = /from ['"](@codemirror|@lezer|marked)\b/;

const importers = (readdirSync(src, { recursive: true }) as string[])
  .filter((path) => /\.(ts|tsx)$/.test(path))
  .filter((path) => OLD_ENGINE.test(readFileSync(join(src, path), 'utf8')))
  .sort();
assertEqual(importers.join(','), '', 'no source file imports @codemirror, @lezer or marked');

const pkg = JSON.parse(readFileSync(new URL('../../package.json', import.meta.url), 'utf8'));
const deps = Object.keys({ ...pkg.dependencies, ...pkg.devDependencies })
  .filter((name) => /^(@codemirror\/|@lezer\/|marked$)/.test(name))
  .sort();
assertEqual(deps.join(','), '', 'package.json lists no @codemirror, @lezer or marked dependency');
console.log('ok - one Markdown editor engine');
