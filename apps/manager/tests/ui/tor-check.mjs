// A profile that goes through Tor, in a running debug build driven over DevTools: chosen in the new-profile dialog with
// a country, shown in the table and in the editor, then sent through no Tor again. No profile is started, so nothing
// here connects to Tor.
//
//   node tests/ui/tor-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with its service.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const NAME = "Tor check";
const COUNTRY = "DE";
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const TESTID = (name) => `${DIALOG}?.querySelector('[data-testid=${name}]')`;
const RADIO = (group, index) => `${TESTID(group)}?.querySelectorAll('[role=radio]')[${index}]`;
const TAB = (index) => `(${DIALOG}.querySelectorAll('[role=tab]')[${index}].dispatchEvent(new MouseEvent('mousedown', {bubbles: true, button: 0})), true)`;
const ROW = (id) => `document.querySelector('[role=row][data-id="${id}"]')`;
const CLICK = (element) => `(${element}.click(), true)`;
const NAMED = `(() => {
  const box = ${TESTID("create-name")};
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(box, ${JSON.stringify(NAME)});
  box.dispatchEvent(new Event('input', {bubbles: true}));
  return true;
})()`;

const ours = async (cdp) => (await evaluate(cdp, invoke("profiles_all"))).filter(({ name }) => name === NAME);
const network = async (cdp, id) => (await evaluate(cdp, invoke("profile_get", { id }))).profile.network;

async function removeOld(cdp) {
  const ids = (await ours(cdp)).map(({ id }) => id);
  if (ids.length > 0) await evaluate(cdp, invoke("profiles_delete", { ids, force: true }));
}

/** Makes the profile in the dialog; its id. */
async function create(cdp, shot) {
  await evaluate(cdp, CLICK(`document.querySelector('header button[title="Ctrl+N"]')`));
  await until(cdp, `${TESTID("create-submit")}?.disabled === false`, 20000);
  await evaluate(cdp, NAMED);
  await evaluate(cdp, CLICK(RADIO("create-route", 3)));
  await until(cdp, `!!${TESTID("tor-notice")} && !!${TESTID("tor-country")}`);
  await evaluate(cdp, CLICK(TESTID("tor-country")));
  const option = `document.querySelector('[role=option][data-value=${COUNTRY}]')`;
  await until(cdp, `!!${option}`);
  await shot("countries");
  await evaluate(cdp, CLICK(option));
  await until(cdp, `${TESTID("tor-country")}.dataset.value === '${COUNTRY}' && ${TESTID("create-submit")}.disabled === false`, 20000);
  await shot("new-profile");
  await evaluate(cdp, CLICK(TESTID("create-submit")));
  await until(cdp, `!${DIALOG}`, 30000);
  return (await ours(cdp))[0].id;
}

/** Opens the editor at its network tab, and waits for the way. */
async function open(cdp, id) {
  await until(cdp, `!!${ROW(id)}`);
  await evaluate(cdp, `(${ROW(id)}.dispatchEvent(new MouseEvent('dblclick', {bubbles: true})), true)`);
  await until(cdp, `!!${TESTID("editor-summary")}`);
  await evaluate(cdp, TAB(2));
  await until(cdp, `!!${TESTID("route")}`);
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  const shot = async (name) => shots && writeFileSync(join(shots, `${name}.png`), await screenshot(cdp));
  await removeOld(cdp);
  const id = await create(cdp, shot);
  const made = await network(cdp, id);
  await until(cdp, `${ROW(id)}?.textContent.includes('Tor · ${COUNTRY}')`);
  await shot("table");

  await open(cdp, id);
  const shown = await evaluate(cdp, `[${RADIO("route", 2)}.getAttribute('aria-checked'), ${TESTID("tor-country")}.dataset.value].join()`);
  await shot("network-tab");
  await evaluate(cdp, CLICK(RADIO("route", 0)));
  await until(cdp, `!${TESTID("tor-notice")}`);
  await evaluate(cdp, CLICK(TESTID("editor-save")));
  await until(cdp, `!${DIALOG}`, 15000);
  const direct = await network(cdp, id);
  await removeOld(cdp);

  const checks = {
    "a new profile goes through Tor in the chosen country": made.tor?.country === COUNTRY && !made.proxy,
    "the editor shows it": shown === `true,${COUNTRY}`,
    "it goes directly after that is saved": !direct.tor && !direct.proxy,
  };
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
