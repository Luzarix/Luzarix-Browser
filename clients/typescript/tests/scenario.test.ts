// The documented scenario against a real service: create, start, open a page, take a tracer snapshot, stop; typed
// errors, pipelined calls, the endpoint of the current user and starting the service on demand.

import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { after, before, describe, it } from 'node:test';

import { ApiError, Client, ConnectionClosed, ServiceUnavailable, apiEndpoint, isKind } from '../src/index.ts';
import { TestService, binaries } from './harness.ts';

const built = binaries();
const skip = built ? false : 'lbd and lb-fake-engine are not built (cargo build --workspace in service/)';

describe('against a real service', { skip }, () => {
  let service: TestService;
  before(async () => {
    service = new TestService(built!);
    await service.start();
  });
  after(() => service.stop());

  it('runs create, start, open, snapshot, stop', async () => {
    const client = await service.connect(['profile.*', 'page.*']);
    try {
      assert.equal(client.hello.version, '1.0');
      const created = await client.api.profiles.create({ meta: { name: 'Scenario' } });
      assert.equal(created.profile.name, 'Scenario');
      await client.api.profiles.start({ profile: 'Scenario' });
      const running = await client.waitEvent('profile.state', (p) => p.status === 'running', 60_000);
      assert.equal(running.params.id, created.profile.id);
      const page = await client.api.pages.open({ profile: 'Scenario', url: 'https://example.com/login' });
      assert.equal(page.url, 'https://example.com/login');
      const snapshot = await client.api.tracer.snapshot({ profile: 'Scenario' });
      assert.equal(snapshot.model?.url, 'https://example.com/login');
      await client.api.profiles.stop({ profile: 'Scenario' });
      await client.api.profiles.delete({ profile: 'Scenario' });
    } finally {
      await client.close();
    }
  });

  it('types errors by kind', async () => {
    const client = await service.connect();
    try {
      await assert.rejects(client.api.profiles.get({ profile: 'there-is-no-such-profile' }), (error: unknown) => {
        assert.ok(error instanceof ApiError && isKind(error, 'not_found') && !error.retryable);
        assert.equal(error.code, -32004);
        return true;
      });
      await client.api.profiles.create({ meta: { name: 'Twice' } });
      await assert.rejects(client.api.profiles.create({ meta: { name: 'Twice' } }),
        (error: unknown) => isKind(error, 'conflict'));
      await assert.rejects(client.call('profiles.create', { meta: { name: 'Wrong' }, no_such_member: 1 }),
        (error: unknown) => isKind(error, 'invalid_params'));
      await client.api.profiles.delete({ profile: 'Twice' });
    } finally {
      await client.close();
    }
  });

  it('answers pipelined calls by their ids', async () => {
    const client = await service.connect();
    try {
      const answers = await Promise.all(Array.from({ length: 40 }, () => client.api.service.info()));
      assert.ok(answers.every((info) => typeof info.version === 'string'));
    } finally {
      await client.close();
    }
  });

  it('fails unknown names before the service is asked, and calls after close', async () => {
    const client = await service.connect();
    assert.throws(() => (client.api.profiles as any).start_everything, /no method or group/);
    assert.equal(typeof client.api.service.settings.get, 'function');
    await client.close();
    await assert.rejects(client.call('service.info'), ConnectionClosed);
  });
});

describe('without a service', () => {
  it('is ServiceUnavailable when none answers and none is to be started', async () => {
    const nobody = process.platform === 'win32' ? '\\\\.\\pipe\\lb-ts-nobody-listens' : '/tmp/lb-ts-nobody.sock';
    await assert.rejects(Client.connect({ endpoint: nobody, startService: false }), ServiceUnavailable);
  });

  it('names the pipe of the current user, or the endpoint of the environment', () => {
    assert.equal(apiEndpoint({ LB_API_ENDPOINT: 'somewhere' }), 'somewhere');
    if (process.platform === 'win32') {
      assert.match(apiEndpoint({}), /^\\\\\.\\pipe\\luzarix-browser-S-1-5-/);
    }
  });
});

describe('starting the service on demand', { skip }, () => {
  it('starts lbd when none runs and the service ends after its shutdown', async () => {
    const service = new TestService(built!);
    Object.assign(process.env, service.variables);
    const client = await Client.connect({ client: 'ts-tests-start/1.0', endpoint: service.endpoint });
    assert.ok((await client.api.service.info()).version);
    await client.api.service.shutdown({ stop_profiles: true });
    await client.close();
    const pid = join(service.data, 'lbd.pid');
    for (let attempt = 0; attempt < 100 && existsSync(pid); attempt++) {
      await new Promise((done) => setTimeout(done, 100));
    }
    assert.ok(!existsSync(pid), 'the service ended after its shutdown');
  });
});
