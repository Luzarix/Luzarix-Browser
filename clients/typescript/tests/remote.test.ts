// The network endpoint of a real service, on loopback only: the browser entry over the WebSocket every runtime has, the
// Node entry over plain and TLS connections with the certificate pinned; what is refused; the token stays out of
// the service's files.

import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { get } from 'node:http';
import { join } from 'node:path';
import { after, before, describe, it } from 'node:test';

import { Client as PageClient } from '../src/browser.ts';
import { ApiError, Client, ServiceUnavailable, isKind } from '../src/index.ts';
import { TestService, binaries } from './harness.ts';

const built = binaries();
const skip = built ? false : 'lbd and lb-fake-engine are not built (cargo build --workspace in service/)';

interface Endpoint {
  url: string;
  port: number;
  token: string;
  fingerprint?: string;
}

/** Turns remote access on over the local endpoint, as the manager does. */
async function open(service: TestService): Promise<Endpoint> {
  const local = await service.connect();
  try {
    const settings = await local.api.service.settings.get();
    settings.remote_access = { enabled: true, origins: ['https://panel.example'] };
    await local.api.service.settings.set({ settings });
    const { listening, error } = await local.api.service.remote_access.status();
    assert.ok(listening, error?.message);
    const { token } = await local.api.service.remote_access.token();
    const { port, fingerprint } = listening;
    return { url: `${fingerprint ? 'wss' : 'ws'}://127.0.0.1:${port}`, port, token, fingerprint };
  } finally {
    await local.close();
  }
}

/** The HTTP status a WebSocket request with these headers gets. */
function statusOf(port: number, headers: Record<string, string>): Promise<number | undefined> {
  return new Promise((resolve, reject) => {
    const request = get({
      host: '127.0.0.1', port,
      headers: {
        Connection: 'Upgrade', Upgrade: 'websocket', 'Sec-WebSocket-Version': '13',
        'Sec-WebSocket-Key': 'dGhlIHNhbXBsZSBub25jZQ==', ...headers,
      },
    });
    request.on('response', (response) => resolve(response.resume().statusCode));
    request.on('upgrade', (response, socket) => {
      socket.destroy();
      resolve(response.statusCode);
    });
    request.on('error', reject);
  });
}

/** Whether the service wrote `text` anywhere in its data folder. */
function isWritten(folder: string, text: string): boolean {
  return readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .some((entry) => {
      try {
        return readFileSync(join(entry.parentPath, entry.name)).includes(text);
      } catch {
        return false; // held by the service (its lock)
      }
    });
}

async function scenario(client: Client, name: string): Promise<void> {
  const created = await client.api.profiles.create({ meta: { name } });
  await client.api.profiles.start({ profile: name });
  const running = await client.waitEvent('profile.state', (p) => p.status === 'running', 60_000);
  assert.equal(running.params.id, created.profile.id);
  const page = await client.api.pages.open({ profile: name, url: 'https://example.com/login' });
  assert.equal(page.url, 'https://example.com/login');
  const snapshot = await client.api.tracer.snapshot({ profile: name });
  assert.equal(snapshot.model.url, 'https://example.com/login');
  await client.api.profiles.stop({ profile: name });
}

describe('a service on the network', { skip }, () => {
  let service: TestService;
  let endpoint: Endpoint;
  before(async () => {
    service = new TestService(built!);
    await service.start();
    endpoint = await open(service);
  });
  after(() => service.stop());

  it('serves a web page and Node the same way', async () => {
    const { url, token } = endpoint;
    const options = { url, token, client: 'ts-remote/1.0', events: ['profile.*'] };
    const page = await PageClient.connect(options);
    assert.ok(page instanceof PageClient);
    await scenario(page, 'From a page');
    await page.close();
    const node = await Client.connect(options);
    assert.ok(node instanceof Client);
    await scenario(node, 'From Node');
    const answers = await Promise.all(Array.from({ length: 200 }, () => node.api.service.info()));
    assert.ok(answers.every((info) => typeof info.version === 'string'));
    await node.close();
    await assert.rejects(node.call('service.info'), /closed/);
  });

  it('wants the token and keeps it to itself', async () => {
    const wrong = 'a-wrong-token-7d1e';
    for (const connect of [PageClient.connect, Client.connect]) {
      const attempt = connect({ url: endpoint.url, token: wrong });
      await assert.rejects(attempt, (error: unknown) => isKind(error, 'unauthorized'));
    }
    assert.ok(!isWritten(service.data, endpoint.token), 'the token is in a file of the service');
    assert.ok(!isWritten(service.data, wrong), 'a refused token is in a file of the service');
  });

  it('refuses pages and names the user did not allow', async () => {
    const host = `127.0.0.1:${endpoint.port}`;
    assert.equal(await statusOf(endpoint.port, { Host: host }), 101);
    assert.equal(await statusOf(endpoint.port, { Host: host, Origin: 'https://panel.example' }), 101);
    assert.equal(await statusOf(endpoint.port, { Host: host, Origin: 'https://evil.example' }), 403);
    assert.equal(await statusOf(endpoint.port, { Host: `evil.example:${endpoint.port}` }), 421);
  });

  it('says what only programs on its computer can do', async () => {
    const client = await Client.connect(endpointOptions(endpoint));
    try {
      const calls = [
        () => client.api.profiles.export({ profiles: ['Shop'], to: 'C:\\out.lbprofile', protect: { password: 'x' } }),
        () => client.api.pages.open({ profile: 'Shop', url: 'file:///C:/' }),
        () => client.api.service.remote_access.token(),
      ];
      for (const call of calls) {
        await assert.rejects(call(), (error: unknown) => {
          assert.ok(error instanceof ApiError);
          assert.deepEqual([error.kind, error.detail], ['not_supported', 'local_only']);
          return true;
        });
      }
      assert.ok(!client.hello.methods.includes('service.remote_access.token'));
    } finally {
      await client.close();
    }
  });

  it('disconnects its clients when the user turns it off', async () => {
    const client = await Client.connect(endpointOptions(endpoint));
    const page = await PageClient.connect(endpointOptions(endpoint));
    const closed = [client, page].map((one) => new Promise<void>((done) => {
      one.onEvent((event) => event.name === 'session.closed' && done());
    }));
    const local = await service.connect();
    const settings = await local.api.service.settings.get();
    await local.api.service.settings.set({ settings: { ...settings, remote_access: { enabled: false } } });
    await Promise.all(closed);
    await assert.rejects(client.call('service.info'), /stops listening/);
    await assert.rejects(Client.connect(endpointOptions(endpoint)), ServiceUnavailable);
    await assert.rejects(PageClient.connect(endpointOptions(endpoint)), ServiceUnavailable);
    await local.close();
  });
});

function endpointOptions({ url, token, fingerprint }: Endpoint) {
  return { url, token, fingerprint };
}

describe('a service with its own certificate', { skip }, () => {
  let service: TestService;
  let endpoint: Endpoint;
  before(async () => {
    service = new TestService(built!);
    service.variables.LB_REMOTE_TLS_ALWAYS = '1';
    await service.start();
    endpoint = await open(service);
  });
  after(() => service.stop());

  it('is known by the fingerprint', async () => {
    const written = endpoint.fingerprint!.toLowerCase().replaceAll(':', '');
    for (const fingerprint of [endpoint.fingerprint!, written]) {
      const client = await Client.connect({ ...endpointOptions(endpoint), fingerprint });
      assert.ok((await client.api.service.info()).version);
      // Longer than a TLS record and than one read of the socket.
      const lines = Array.from({ length: 20_000 }, (_, i) => `not a proxy ${i}`).join('\n');
      const imported = await client.api.proxies.import({ text: lines });
      assert.equal(imported.skipped.length, 20_000);
      await client.close();
    }
  });

  it('is not trusted with another fingerprint or none', async () => {
    const other = `00${endpoint.fingerprint!.slice(2)}`;
    const connect = (fingerprint?: string) => Client.connect({ ...endpointOptions(endpoint), fingerprint });
    await assert.rejects(connect(other), /another fingerprint/);
    await assert.rejects(connect(undefined), /certificate/);
    await assert.rejects(connect('AB:CD'), /64 hexadecimal digits/);
  });
});

describe('the address of a service', () => {
  it('never lets the token travel in the clear', async () => {
    for (const connect of [PageClient.connect, Client.connect]) {
      await assert.rejects(connect({ url: 'ws://192.0.2.7:9222', token: 'x' }), /use wss/);
      await assert.rejects(connect({ url: 'http://127.0.0.1:9222', token: 'x' }), /ws:\/\/ or wss/);
      await assert.rejects(connect({ url: 'wss://192.0.2.7/?token=x', token: 'x' }), /option of its own/);
    }
    const pinned = Client.connect({ url: 'ws://127.0.0.1:9222', token: 'x', fingerprint: 'AB'.repeat(32) });
    await assert.rejects(pinned, /no certificate/);
  });
});
