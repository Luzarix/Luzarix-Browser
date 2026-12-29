# @luzarix/browser — TypeScript client of Luzarix Browser

Talks to the per-user service `lbd` over the API `lba/1` ([`docs/reference/api.md`](../../docs/reference/api.md)): in
Node over the local endpoint (Windows named pipe, macOS Unix socket) or the network, in a web page over the network.
Node 22.18 or newer (it runs the TypeScript sources as they are); no dependencies.

```ts
import { Client, isKind } from '@luzarix/browser';

const browser = await Client.connect({ events: ['profile.*', 'page.*'] });
await browser.api.profiles.create({ meta: { name: 'Shop' }, device: { generate: { os: 'windows' } } });
await browser.api.profiles.start({ profile: 'Shop' });
await browser.waitEvent('profile.state', (p) => p.status === 'running');
await browser.api.pages.open({ profile: 'Shop', url: 'https://example.com/' });
console.log((await browser.api.tracer.snapshot({ profile: 'Shop', format: 'text' })).text);
await browser.api.profiles.stop({ profile: 'Shop' });
await browser.close();
```

- **Groups are properties**: `browser.api.profiles.start({ profile })` calls `profiles.start`; the argument is the
  method's params. Names come from the generated table (`src/methods.ts`, from `docs/reference/api.schema.json`:
  `node tools/generate-methods.mjs`, `--check` in CI); a misspelt name throws at once. `browser.call('x.y', params)`
  reaches a method a newer service has.
- **Typed params and results**: `browser.api` is typed by `Api` (`src/types/`, generated from the schema, types only),
  and every params, result and event payload type is exported (`import type { ProfileInfo, EventParams } from
  '@luzarix/browser'`).
- **Errors**: an error answer rejects with an `ApiError` (`kind`, `code`, `retryable`, `detail`); `isKind(error,
  'not_found')`. A dead connection is `ConnectionClosed`; no service is `ServiceUnavailable`.
- **Events**: list them in `connect({ events })`, then `waitEvent(name, where, timeoutMs)` or `onEvent(listener)`; the
  listener also gets `session.closed` when the session ends.
- **The service starts on demand** (`lbd` from `LB_LBD`, the PATH or the installed program, 10 s);
  `startService: false` turns it off; `LB_API_ENDPOINT` names another endpoint. `LB_LBD` with the `lbd` of a
  [portable copy](../../docs/guides/portable.md) means the service of that copy.
- **Over the network** — once the user has allowed it
  ([remote access](../../docs/guides/remote-access.md)): `Client.connect({ url, token })`, the rest is the same.
  - In Node, `fingerprint` pins the service's own certificate; it is compared before anything is sent. The service is
    never started from here.
  - In a web page, bundlers take the `browser` entry (`src/browser.ts`, no Node modules); the page's origin must be in
    the service's settings.
  - `ws://` is accepted for this computer only. What needs a file or memory of the service's computer is refused with
    `not_supported` (`detail`: `local_only`).
- **Frames**: this library reads no shared memory. A viewer takes the H.264 stream of `stream.start`
  ([`docs/reference/frames.md`](../../docs/reference/frames.md), "Video stream"): `node examples/viewer.ts` starts a
  profile, opens a stream and serves `examples/viewer.html`, which decodes it with WebCodecs.

## Tests

```
cargo build --workspace      # in service/: lbd and the fake engine
npm test                     # in clients/typescript: node:test on a real lbd with its own data folder and endpoint
```

Tests that need `lbd` skip when it is not built.
