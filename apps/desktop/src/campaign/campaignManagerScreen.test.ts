import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert } from '../testSupport/asserts';
import type { OpenedCampaign } from '../boundary/campaignFolder/types';
import { CAMPAIGN_MANAGER_ART } from '../characterHub/LandingScreen';
import { CampaignActionBar, CampaignManagerDisplay } from './CampaignManagerScreen';

const opened: OpenedCampaign = {
  campaignDir: '/tmp/campaigns/Rise',
  campaign: {
    schemaVersion: 2,
    name: 'Rise of the Runelords',
    ruleSetId: 'pathfinder-1e',
    ruleSetLabel: 'Pathfinder 1e',
    description: '',
    members: [],
    createdAt: '2026-11-18T00:00:00Z',
    updatedAt: '2026-11-18T00:00:00Z',
  },
  nonce: 1,
};

const display = () => renderToStaticMarkup(createElement(CampaignManagerDisplay));
const bar = (value: OpenedCampaign | null) =>
  renderToStaticMarkup(
    createElement(CampaignActionBar, {
      opened: value,
      onCreate: () => {},
      onOpen: () => {},
      onOpenFolder: () => {},
      onEdit: () => {},
      onCancel: () => {},
    })
  );

const cases: Array<[string, () => void]> = [
  [
    'display text is fixed and is not a button',
    () => {
      const html = display();
      assert(html.includes('Campaign Manager'), 'reads Campaign Manager');
      assert(!html.includes('<button'), 'not a button');
      assert(!html.includes('cursor:pointer') && !html.includes('cursor:not-allowed'), 'no pointer and no disabled look');
      assert(!html.includes('title='), 'no hint');
    },
  ],
  [
    "display keeps the old art, gradient and height",
    () => {
      const html = display();
      assert(!html.includes('landing-banner'), 'no hover class');
      assert(html.includes(`background-image:${CAMPAIGN_MANAGER_ART}`), 'the Campaign Manager art');
      assert(html.includes('min-height:100px'), 'min-height 100 px');
      assert(html.includes('width:100%'), 'full width');
      assert(html.includes('linear-gradient(90deg'), 'the scrim gradient');
    },
  ],
  [
    'bottom bar order is New campaign, Open campaign, Open folder, Edit, Help, Cancel',
    () => {
      const labels = [...bar(opened).matchAll(/<button[^>]*>([^<]*)<\/button>/g)].map((m) => m[1]);
      assert(
        JSON.stringify(labels) === JSON.stringify(['New campaign…', 'Open campaign', 'Open folder…', 'Edit', 'Help', 'Cancel']),
        `bar order was ${JSON.stringify(labels)}`
      );
    },
  ],
  [
    'Open campaign is disabled with no selection and enabled with one',
    () => {
      const openButton = (html: string) => /<button[^>]*>Open campaign<\/button>/.exec(html)?.[0] ?? '';
      assert(openButton(bar(null)).includes('disabled=""'), 'disabled with no selection');
      assert(!openButton(bar(opened)).includes('disabled=""'), 'enabled with a selection');
    },
  ],
];

for (const [name, run] of cases) {
  run();
  console.log(`ok - ${name}`);
}
console.log(`campaignManagerScreen.test.ts: ${cases.length} cases passed`);
