import { readGrantedFeats, readSenses, visionCell } from './grantedLinesModel';
import { assertEqual } from '../testSupport/asserts';

// A worn item's feat is a granted line that names the item, beside the chosen feats, never one of them.
assertEqual(
  JSON.stringify(readGrantedFeats([
    { id: 'feat.granted.improved_critical', value: 1, detail: "Improved Critical: granted by the worn Bracers of Falcon's Aim; not a chosen feat" },
    { id: 'feat.granted.armor_proficiency_light', value: 1, detail: 'Armor Proficiency (Light): granted by the fighter class; not a chosen feat' },
    { id: 'feats.budget.general.granted', value: 2, detail: 'not a granted feat line' },
  ])),
  JSON.stringify([
    { id: 'feat.granted.improved_critical', name: 'Improved Critical', source: "granted by the worn Bracers of Falcon's Aim" },
    { id: 'feat.granted.armor_proficiency_light', name: 'Armor Proficiency (Light)', source: 'granted by the fighter class' },
  ]),
  'each feat.granted row is a line: its name, and the words that name its source'
);
assertEqual(readGrantedFeats([]).length, 0, 'no granted row, no line');

// The senses rows, in the engine's order: a range in feet, or 1 for a sense with no range.
assertEqual(
  readSenses([
    { id: 'senses.darkvision', value: 60, detail: 'darkvision: 60 from Goggles of Night (Darkvision 60 ft.)' },
    { id: 'senses.low_light_vision', value: 1, detail: 'low_light_vision: 1 from Elf (Low-Light Vision)' },
    { id: 'senses.see_in_darkness', value: 1, detail: '' },
  ]),
  'Darkvision 60 ft., Low-Light Vision, See in Darkness',
  'every sense the engine states, printed'
);
assertEqual(readSenses([{ id: 'speed.land', value: 30, detail: '' }]), null, 'no senses row: nothing read');

// The Vision cell: the Minesight row first, then the senses rows, then the race roster's words.
assertEqual(visionCell(90, 'Darkvision 60 ft.', 'Darkvision 60 ft.'), 'Darkvision 90 ft.', 'Minesight wins');
assertEqual(visionCell(null, 'Darkvision 60 ft.', 'Normal'), 'Darkvision 60 ft.', 'the senses rows win over the roster');
assertEqual(visionCell(null, null, 'Normal'), 'Normal', 'the roster when the engine states no sense');
