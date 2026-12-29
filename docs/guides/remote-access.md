# Remote access

Programs on your computer talk to the service over an endpoint only your user can open. A web page or a program on
another computer needs the network: a WebSocket of the service, **off until you turn it on**. The protocol is the same
([`lba/1`](../reference/api.md#remote-access)).

> The token is as good as a seat at your browsers: whoever has it opens pages in your profiles, reads their cookies and
> clipboard, and changes them. It does not open your files. Give it only to programs you trust, and replace it when in doubt.

## Turn it on

In the manager: **Settings → API access**. Turn it on, save, copy the token. Or with the command line (`settings.json` holds every setting; change `remote_access` in it):

<!-- example: examples/remote-access.lbctl -->
```
lbctl service settings > settings.json
# In settings.json set "remote_access": {"enabled": true}
lbctl service settings --set settings.json
lbctl service remote-access
lbctl service token
```

In Windows PowerShell 5 write the first line as `cmd /c "lbctl service settings > settings.json"`: its own `>` makes a
UTF-16 file, which `lbctl` does not read.

| `remote_access` | |
|---|---|
| `{"enabled": true, "port": 9222}` | Programs and pages on this computer: `ws://127.0.0.1:9222` |
| `{"enabled": true, "port": 9222, "address": "192.0.2.7"}` | Also other computers that reach this address: `wss://192.0.2.7:9222` |
| `{"enabled": true, "port": 9222, "all_interfaces": true}` | Every IPv4 address of the computer, `wss://` |
| `"origins": ["https://panel.example"]` | Web pages that may connect; every other page is refused |

Without a `port` the service takes a free one at each start. It keeps running while it listens to the network.
Windows asks once whether `lbd` may accept connections from other computers.

Do not put the port on the internet. For access from outside use a VPN or an SSH tunnel to `127.0.0.1`:
`ssh -L 9222:127.0.0.1:9222 user@computer`.

## From a program

Beyond this computer the connection is encrypted with a certificate the service made for itself. No authority has signed
it; your program knows it by its **fingerprint**, which the settings and `lbctl service remote-access` show.

<!-- example: examples/remote-access.ts -->
```ts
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
```

In other languages: open the WebSocket, compare the SHA-256 of the certificate the service shows, and only then send
`session.hello` with `token`.

## From a web page

The [TypeScript library](../../clients/typescript/README.md) has a browser entry that your bundler takes; `Client.connect({ url, token })` then uses the browser's own WebSocket.

- Add the page's origin (`https://panel.example`, `http://localhost:5173`) to `origins`.
- A service on another computer: open `https://192.0.2.7:9222` in the browser once, compare the fingerprint of the
  certificate with the one in the settings, and accept it. The browser then shows an empty answer; the page can connect.
- The browser may ask the user whether the page may reach devices of the local network.
- Do not put the token into the page's code: let the user enter it.

## What does not work from afar

Calls that take a path or share memory are for programs on the service's computer. They fail with `not_supported` and the
detail `local_only`; [the list](../reference/api.md#remote-access) is short. Take a screenshot or cookies without `to`: they come in
the answer.

## When it does not connect

| You see | Reason |
|---|---|
| `unauthorized` | Another token. After 10 wrong ones the address is not heard for 10 minutes |
| HTTP 403 | The page's origin is not in `origins` |
| HTTP 421 | The name in the address is not one of the computer's: use its address |
| "another fingerprint" | Not the service you know, or its data folder was made anew: compare with the settings |
| Not listening, with a reason | `lbctl service remote-access`: the port is taken, or the computer does not have the address |
