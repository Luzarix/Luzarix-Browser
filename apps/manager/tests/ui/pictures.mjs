// The pictures of the README: the manager with profiles a person could have, twice as sharp as the screen. Made by the
// workflow `manager-ui` (folder `pictures`) and copied to `docs/pictures/` by hand; what it makes it removes again.
//
//   node tests/ui/pictures.mjs --shots <folder>
//
// Needs the manager's debug build with a service whose engine is the fake one.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const PROFILES = [
  { name: "Shop Berlin", tag: "shop", country: "DE", proxy: ["socks5://de-1.example.net:1080", "Berlin, home line"] },
  { name: "Shop Munich", tag: "shop", country: "DE", proxy: ["socks5://de-2.example.net:1080", "Munich, home line"] },
  { name: "Ads Warsaw", tag: "ads", country: "PL", proxy: ["http://pl-1.example.net:8080", "Warsaw, mobile"] },
  { name: "Support Madrid", tag: "support", country: "ES", proxy: ["socks5://es-1.example.net:1080", "Madrid, home line"] },
  { name: "Support Lisbon", tag: "support", country: "PT", proxy: ["socks5://pt-1.example.net:1080", "Lisbon, home line"] },
  { name: "Research Paris", tag: "research", country: "FR", tor: { country: "FR" } },
  { name: "Personal", tag: "own", country: "DE" },
  { name: "Local tests", tag: "own", country: "DE" },
];
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const SCORE = `${DIALOG}?.querySelector('[data-testid=create-submit]')?.disabled === false && !/Checking/.test(${DIALOG}.textContent)`;
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function main() {
  const folder = process.argv[process.argv.indexOf("--shots") + 1];
  mkdirSync(folder, { recursive: true });
  const cdp = await connect();
  await cdp.send("Emulation.setDeviceMetricsOverride", { width: 1180, height: 740, deviceScaleFactor: 2, mobile: false });
  const shot = async (name) => writeFileSync(join(folder, `${name}.png`), await screenshot(cdp));
  const all = () => evaluate(cdp, invoke("profiles_all"));
  const before = new Set((await all()).map(({ id }) => id));
  const proxies = () => evaluate(cdp, invoke("proxies_all")).then((list) => list.filter(({ host }) => host.endsWith(".example.net")));
  for (const { name, tag, country, proxy, tor } of PROFILES) {
    const draft = { names: [name], tags: [tag], proxies: proxy ? [proxy[0]] : [], network: tor ? { tor } : {}, fingerprint: { country } };
    await evaluate(cdp, invoke("profiles_create", { draft }));
  }
  for (const { id, host } of await proxies()) {
    const [, label] = PROFILES.find(({ proxy }) => proxy?.[0].includes(host)).proxy;
    await evaluate(cdp, invoke("proxies_label", { id, name: label, tags: [] }));
  }
  const made = (await all()).filter(({ id }) => !before.has(id));
  // Only those that go out directly can start: the others' proxies do not exist, and no check needs the Tor network.
  const ids = made.filter(({ name }) => PROFILES.some((wanted) => wanted.name === name && !wanted.proxy && !wanted.tor)).map(({ id }) => id);
  await evaluate(cdp, invoke("profiles_start", { ids, confirm_errors: true, window_mode: "offscreen" }));
  await until(cdp, `${invoke("profiles_all")}.then((all) => all.filter((p) => p.status === "running").length >= ${ids.length})`);
  // The names came from outside the window: it follows the service, and the pointer lies on no row.
  await until(cdp, `document.body.textContent.includes("Berlin, home line")`);
  await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
  await sleep(2000);
  await shot("profiles");
  await evaluate(cdp, `(document.querySelector('header button[title="Ctrl+N"]').click(), true)`);
  await until(cdp, `${DIALOG}?.querySelector('[data-testid=create-submit]')?.disabled === false`, 20000);
  await evaluate(cdp, `(${DIALOG}.querySelectorAll('[role=tab]')[1].dispatchEvent(new MouseEvent('mousedown', {bubbles: true, button: 0})), true)`);
  await until(cdp, SCORE, 20000);
  await sleep(1000);
  await shot("fingerprint");
  await cdp.send("Emulation.clearDeviceMetricsOverride");
  await evaluate(cdp, invoke("profiles_delete", { ids: made.map(({ id }) => id), force: true }));
  await evaluate(cdp, invoke("proxies_delete", { ids: (await proxies()).map(({ id }) => id), detach: true }));
  cdp.close();
  process.exit(made.length === PROFILES.length ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
