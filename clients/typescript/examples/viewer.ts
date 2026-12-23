// Start a profile, open a page, stream it and serve a viewer page that decodes the stream with WebCodecs.
// Run with the service installed (`lbd` on the PATH) or `LB_LBD` naming it:
//
//   node examples/viewer.ts [url of the page]      then open the printed address in Chrome or Edge; Ctrl+C ends

import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';

import { Client, isKind } from '../src/index.ts';

const PROFILE = 'Viewer example';
const FILES: Record<string, [string, string]> = {
  '/viewer.html': ['viewer.html', 'text/html; charset=utf-8'],
  '/stream-unit.js': ['stream-unit.js', 'text/javascript; charset=utf-8'],
};

const browser = await Client.connect({ events: ['profile.*'] });
await browser.api.profiles.delete({ profile: PROFILE, force: true }).catch((problem) => {
  if (!isKind(problem, 'not_found')) throw problem;
});
await browser.api.profiles.create({ meta: { name: PROFILE }, device: { generate: { os: 'windows' } } });
await browser.api.profiles.start({ profile: PROFILE });
await browser.waitEvent('profile.state', (p) => p.status === 'running', 120_000);
await browser.api.pages.open({ profile: PROFILE, url: process.argv[2] ?? 'https://example.com/' });
const stream = await browser.api.stream.start({ profile: PROFILE, to: 'websocket', fps: 30 });

const server = createServer(async (request, response) => {
  const file = FILES[new URL(request.url ?? '/', 'http://127.0.0.1').pathname];
  if (!file) {
    response.writeHead(404).end();
    return;
  }
  response.writeHead(200, { 'content-type': file[1] }).end(await readFile(new URL(file[0], import.meta.url)));
});
server.listen(0, '127.0.0.1', () => {
  const { port } = server.address() as AddressInfo;
  console.log(`http://127.0.0.1:${port}/viewer.html?stream=${encodeURIComponent(stream.url ?? '')}`);
});

process.once('SIGINT', async () => {
  server.close();
  await browser.api.profiles.stop({ profile: PROFILE, force: true });
  await browser.api.profiles.delete({ profile: PROFILE, force: true });
  await browser.close();
  process.exit(0);
});
