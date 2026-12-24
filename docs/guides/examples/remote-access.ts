// A program that reaches the service over the network. In your own project import from '@luzarix/browser'.
// Run: LUZARIX_URL=ws://127.0.0.1:9222 LUZARIX_TOKEN=... node remote-access.ts
import { Client } from '../../../clients/typescript/src/index.ts';

const browser = await Client.connect({
  url: process.env.LUZARIX_URL ?? 'ws://127.0.0.1:9222',
  fingerprint: process.env.LUZARIX_FINGERPRINT, // needed for wss://, from `lbctl service remote-access`
  token: process.env.LUZARIX_TOKEN,
  events: ['profile.*'],
});
try {
  await browser.api.profiles.create({ meta: { name: 'Remote' } });
  await browser.api.profiles.start({ profile: 'Remote' });
  await browser.waitEvent('profile.state', (state) => state.status === 'running', 120_000);
  console.log('running over the network');
  await browser.api.profiles.stop({ profile: 'Remote' });
  await browser.api.profiles.delete({ profile: 'Remote' });
} finally {
  await browser.close();
}
