import { readFileSync } from 'node:fs';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert } from '../testSupport/asserts';
import { LanguagesField } from './LanguagesField';

const known = ['Common', 'Elven', 'Draconic', 'Sylvan', 'Aklo', 'Abyssal', 'Celestial', 'Infernal', 'Undercommon', 'Giant'];
const html = renderToStaticMarkup(createElement(LanguagesField, { known, onCommit: () => {} }));
assert(html.includes('<textarea') && html.includes('aria-label="Languages"'), 'the field is a wrapping text area labelled Languages');
assert(html.includes(known.join(', ')), 'the text area holds the whole saved list');
assert(!html.includes('<input'), 'no one-line input');
assert(!html.includes('bonus language slot'), 'no bonus-slot text');

const sheet = readFileSync(new URL('./CharacterSheet.tsx', import.meta.url), 'utf8');
assert(!sheet.includes('bonus language slot'), 'the bonus-slot rule is gone from the sheet');
assert((sheet.match(/<LanguagesField/g) ?? []).length === 2, 'the sheet uses the field in two places');
const skills = sheet.slice(sheet.indexOf('function SkillsPanel'), sheet.indexOf('// ---------- right column'));
assert(skills.includes('<LanguagesField'), 'the Skills panel uses the field');
const branch = sheet.slice(sheet.indexOf("name === 'Biography'"), sheet.indexOf("name === 'Notes'"));
assert(branch.includes('<LanguagesField'), 'the Biography branch uses the field');
const commit = sheet.slice(sheet.indexOf('async function handleLanguagesCommit'), sheet.indexOf('Applies a gp-denominated'));
assert(commit.includes('refreshEngineRecords'), 'a commit refreshes the engine records so the other place shows the edit');
