import { featTargetPickerTitle, powerTargetOptions } from './featTargetOptions';
import type { SpellCatalogEntryDto } from '../boundary/loadSpellCatalog';
import { assertEqual } from '../testSupport/asserts';

const entry = (key: string, book: string, school: string | null): SpellCatalogEntryDto =>
  ({ key, book, school, level: 1, description: '', duration: null, range: null }) as SpellCatalogEntryDto;

// A power target (Expanded Knowledge) offers the catalog's powers, never its spells.
const options = powerTargetOptions([
  entry('Adapt Body', 'UP', 'Psychometabolism'),
  entry('Magic Missile', 'CRB', 'Evocation'),
  entry('Astral Traveler', 'UP', null),
]);
assertEqual(options.map((o) => o.key).join(','), 'Adapt Body,Astral Traveler', 'only the powers are offered');
assertEqual(options[0].detail, 'Psychometabolism', 'a power shows its discipline');
assertEqual(options[1].detail, 'Power', 'a power with no discipline line says it is a power');
assertEqual(featTargetPickerTitle('Expanded Knowledge', 'Power'), 'Expanded Knowledge — choose a power', 'the picker names what it asks for');
