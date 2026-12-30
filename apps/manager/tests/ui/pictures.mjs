// The pictures of the README: the manager with profiles a person could have, twice as sharp as the screen. Made by the
// workflow `manager-ui` (folder `pictures`) and copied to `docs/pictures/` by hand, `profiles` as the front window of
// `hero.png`; what it makes it removes again.
//
//   node tests/ui/pictures.mjs --shots <folder>
//
// Needs the manager's debug build with a service whose engine is the fake one.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const FOLDERS = { Ads: "orange", Research: "purple", Shops: "blue", Support: "teal" };
const PROFILES = [
  { name: "Shop Berlin", folder: "Shops", country: "DE", proxy: ["socks5://de-1.example.net:1080", "Berlin, home line"] },
  { name: "Shop Munich", folder: "Shops", country: "DE", proxy: ["socks5://de-2.example.net:1080", "Munich, home line"] },
  { name: "Shop Vienna", folder: "Shops", country: "AT", proxy: ["socks5://at-1.example.net:1080", "Vienna, home line"] },
  { name: "Ads Prague", folder: "Ads", country: "CZ", proxy: ["http://cz-1.example.net:8080", "Prague, mobile"] },
  { name: "Ads Warsaw", folder: "Ads", country: "PL", proxy: ["http://pl-1.example.net:8080", "Warsaw, mobile"] },
  { name: "Support Madrid", folder: "Support", country: "ES", proxy: ["socks5://es-1.example.net:1080", "Madrid, home line"] },
  { name: "Support Lisbon", folder: "Support", country: "PT", proxy: ["socks5://pt-1.example.net:1080", "Lisbon, home line"] },
  { name: "Research Paris", folder: "Research", country: "FR", tor: { country: "FR" } },
  { name: "Research Zurich", folder: "Research", country: "CH", tor: { country: "CH" } },
  { name: "Personal", country: "DE" },
  { name: "Local tests", country: "DE" },
];
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const TESTID = (name) => `${DIALOG}?.querySelector('[data-testid=${name}]')`;
const CLICK = (element) => `(${element}.click(), true)`;
const SCORE = `${DIALOG}?.querySelector('[data-testid=create-submit]')?.disabled === false && !/Checking/.test(${DIALOG}.textContent)`;
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** The profiles of the picture, in their folders; the ids of all of them. */
async function make(cdp, all) {
  const before = new Set((await all()).map(({ id }) => id));
  for (const { name, country, proxy, tor } of PROFILES) {
    const draft = { names: [name], proxies: proxy ? [proxy[0]] : [], network: tor ? { tor } : {}, fingerprint: { country } };
    await evaluate(cdp, invoke("profiles_create", { draft }));
  }
  const made = (await all()).filter(({ id }) => !before.has(id));
  for (const [name, color] of Object.entries(FOLDERS)) {
    await evaluate(cdp, invoke("folders_create", { name, color }));
    const ids = made.filter((one) => PROFILES.some((wanted) => wanted.name === one.name && wanted.folder === name)).map(({ id }) => id);
    await evaluate(cdp, invoke("profiles_move", { ids, folder: name, force: true }));
  }
  return made;
}

/** The dialog of a new profile that goes through Tor, then its fingerprint. */
async function newProfile(cdp, shot) {
  await evaluate(cdp, CLICK(`document.querySelector('header button[title="Ctrl+N"]')`));
  await until(cdp, `${TESTID("create-submit")}?.disabled === false`, 20000);
  await evaluate(cdp, `(() => {
    const box = ${TESTID("create-name")};
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(box, "Reader Berlin");
    return box.dispatchEvent(new Event('input', { bubbles: true }));
  })()`);
  await evaluate(cdp, CLICK(`${TESTID("create-route")}.querySelectorAll('[role=radio]')[3]`));
  await until(cdp, `!!${TESTID("tor-country")}`);
  await evaluate(cdp, CLICK(TESTID("tor-country")));
  const option = `document.querySelector('[role=option][data-value=DE]')`;
  await until(cdp, `!!${option}`);
  await evaluate(cdp, CLICK(option));
  await until(cdp, `${TESTID("tor-country")}.dataset.value === 'DE' && ${SCORE}`, 20000);
  await evaluate(cdp, `(document.activeElement?.blur(), true)`);
  await sleep(1000);
  await shot("new-profile");
  await evaluate(cdp, `(${DIALOG}.querySelectorAll('[role=tab]')[1].dispatchEvent(new MouseEvent('mousedown', {bubbles: true, button: 0})), true)`);
  await until(cdp, SCORE, 20000);
  await sleep(1000);
  await shot("fingerprint");
}

async function main() {
  const folder = process.argv[process.argv.indexOf("--shots") + 1];
  mkdirSync(folder, { recursive: true });
  const cdp = await connect();
  await cdp.send("Emulation.setDeviceMetricsOverride", { width: 1180, height: 740, deviceScaleFactor: 2, mobile: false });
  const shot = async (name) => writeFileSync(join(folder, `${name}.png`), await screenshot(cdp));
  const all = () => evaluate(cdp, invoke("profiles_all"));
  const proxies = () => evaluate(cdp, invoke("proxies_all")).then((list) => list.filter(({ host }) => host.endsWith(".example.net")));
  const made = await make(cdp, all);
  for (const { id, host } of await proxies()) {
    const [, label] = PROFILES.find(({ proxy }) => proxy?.[0].includes(host)).proxy;
    await evaluate(cdp, invoke("proxies_label", { id, name: label, tags: [] }));
  }
  // Only those that go out directly can start: the others' proxies do not exist, and no check needs the Tor network.
  const ids = made.filter(({ name }) => PROFILES.some((wanted) => wanted.name === name && !wanted.proxy && !wanted.tor)).map(({ id }) => id);
  await evaluate(cdp, invoke("profiles_start", { ids, confirm_errors: true, window_mode: "offscreen" }));
  await until(cdp, `${invoke("profiles_all")}.then((all) => all.filter((p) => p.status === "running").length >= ${ids.length})`);
  // The names came from outside the window: it follows the service, and the pointer lies on no row.
  await until(cdp, `document.body.textContent.includes("Berlin, home line")`);
  await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 1, y: 1 });
  await sleep(2000);
  await shot("profiles");
  await newProfile(cdp, shot);
  await cdp.send("Emulation.clearDeviceMetricsOverride");
  await evaluate(cdp, invoke("profiles_delete", { ids: made.map(({ id }) => id), force: true }));
  for (const name of Object.keys(FOLDERS)) await evaluate(cdp, invoke("folders_delete", { folder: name, force: true }));
  await evaluate(cdp, invoke("proxies_delete", { ids: (await proxies()).map(({ id }) => id), detach: true }));
  cdp.close();
  process.exit(made.length === PROFILES.length ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
