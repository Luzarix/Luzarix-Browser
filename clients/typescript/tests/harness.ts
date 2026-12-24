// A real `lbd` on a data folder and endpoint of its own, with the fake engine as the engine (the binaries come from
// `cargo build --workspace` in service/). Tests that need it skip when the binaries are not built, and fail in CI.

import { type ChildProcess, spawn } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { Client } from '../src/index.ts';

const SERVICE = fileURLToPath(new URL('../../../service/', import.meta.url));

/** `lbd` and the fake engine of the workspace's debug build, or undefined when it is not built. */
export function binaries(): { lbd: string; engine: string } | undefined {
  let target = process.env.CARGO_TARGET_DIR;
  const config = join(SERVICE, '.cargo', 'config.toml');
  if (!target && existsSync(config)) {
    target = /^target-dir\s*=\s*"([^"]+)"/m.exec(readFileSync(config, 'utf8'))?.[1];
  }
  const suffix = process.platform === 'win32' ? '.exe' : '';
  const folder = join(target ?? join(SERVICE, 'target'), 'debug');
  const lbd = join(folder, `lbd${suffix}`);
  const engine = join(folder, `lb-fake-engine${suffix}`);
  if (existsSync(lbd) && existsSync(engine)) return { lbd, engine };
  // A skipped test looks like a passed one: in CI the programs must be there.
  if (process.env.CI) throw new Error(`lbd and lb-fake-engine are not built in ${folder}`);
  return undefined;
}

export class TestService {
  readonly data: string;
  readonly endpoint: string;
  readonly variables: Record<string, string>;
  process: ChildProcess | undefined;
  private readonly built: { lbd: string; engine: string };

  constructor(built: { lbd: string; engine: string }) {
    this.built = built;
    this.data = mkdtempSync(join(tmpdir(), 'lb-ts-'));
    const name = `lb-ts-${process.pid}-${Date.now()}`;
    this.endpoint = process.platform === 'win32' ? `\\\\.\\pipe\\${name}` : join(this.data, 'lbd.sock');
    this.variables = {
      LB_DATA_DIR: this.data, LB_API_ENDPOINT: this.endpoint, LB_LBD: built.lbd,
      LB_ENGINE_EXECUTABLE: built.engine, LB_GEO_OFFLINE: '1', LB_QUIET_SECONDS: '30',
    };
  }

  connect(events: string[] = []): Promise<Client> {
    return Client.connect({ client: 'ts-tests/1.0', events, startService: false, endpoint: this.endpoint });
  }

  /** Runs `lbd` and resolves once it answers. */
  async start(): Promise<void> {
    this.process = spawn(this.built.lbd, [], { env: { ...process.env, ...this.variables }, stdio: 'ignore' });
    for (let attempt = 0; attempt < 100; attempt++) {
      try {
        await (await this.connect()).close();
        return;
      } catch {
        await new Promise((done) => setTimeout(done, 100));
      }
    }
    throw new Error('lbd did not answer');
  }

  async stop(): Promise<void> {
    try {
      const client = await this.connect();
      await client.api.service.shutdown({ stop_profiles: true }).catch(() => {});
      await client.close().catch(() => {});
    } catch {
      // the service may be gone already
    }
    const ended = new Promise<void>((done) => this.process?.once('exit', () => done()));
    await Promise.race([ended, new Promise((done) => setTimeout(done, 15_000))]);
    this.process?.kill();
  }
}
