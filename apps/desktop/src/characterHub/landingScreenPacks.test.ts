import { renderToStaticMarkup } from 'react-dom/server';
import { assert } from '../testSupport/asserts';
import type { StoredPack } from '../packs/packStore';
import { LandingScreen, RULE_SETS } from './LandingScreen';

const pack = (over: Partial<StoredPack>): StoredPack => ({
  packId: 'lantern-road',
  name: 'Lantern Road',
  version: '0.1.0',
  maker: 'Example Maker',
  license: null,
  source: null,
  errors: [],
  offered: true,
  ...over,
});

// The screen is a hook-free function; the click handlers a static render never calls are left out.
const landing = (packs: StoredPack[]) =>
  renderToStaticMarkup(
    LandingScreen({ selectedRuleSet: 'pathfinder-1e', createGate: { enabled: true }, packs } as unknown as Parameters<typeof LandingScreen>[0]),
  );

function listsALoadedPackByItsManifestName() {
  const html = landing([pack({})]);
  assert(html.includes('Lantern Road'), 'a loaded pack shows by its manifest name');
  assert(html.includes('0.1.0'), 'and its version');
  assert(html.includes('Pathfinder 1e'), 'today\'s systems stay listed beside it');
}

function listsOnlyOfferedPacks() {
  const html = landing([pack({}), pack({ packId: 'second-pack', name: 'Second Pack', offered: false })]);
  assert(!html.includes('Second Pack'), 'a pack that fails its checks is not offered on the landing screen');
}

function showsNoPackSectionWhenNoneLoaded() {
  assert(!landing([]).includes('Rule packs'), 'no pack loaded, no pack section');
}

function aPackTileIsAButtonThatMakesACharacter() {
  const html = landing([pack({})]);
  assert(html.includes('<button type="button" aria-label="Make a Lantern Road character"'), `a pack tile opens its build screens: ${html}`);
}

function keepsOnlyTheFiveBuiltInSystemsAsTiles() {
  assert(RULE_SETS.length === 5, 'no pack is a hard-coded tile: five built-in systems remain');
}

listsALoadedPackByItsManifestName();
listsOnlyOfferedPacks();
showsNoPackSectionWhenNoneLoaded();
aPackTileIsAButtonThatMakesACharacter();
keepsOnlyTheFiveBuiltInSystemsAsTiles();
console.log('landingScreenPacks.test.ts: all assertions passed');
