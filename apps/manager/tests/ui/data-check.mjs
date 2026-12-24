// The editor's Data tab in a running debug build, driven over DevTools: a stopped profile says to start it; a running
// one imports pasted Netscape cookies (the count follows), exports them as JSON to the Downloads folder, and clears
// its cookies (count 0) after the confirmation.
//
//   node tests/ui/data-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service whose engine is the fake one.

import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const NAME = "Data check";
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const TAB = (index) => `(${DIALOG}.querySelectorAll('[role=tab]')[${index}].dispatchEvent(new MouseEvent('mousedown', {bubbles: true, button: 0})), true)`;
const CLICK = (selector) => `(document.querySelector('${selector}').click(), true)`;
const COUNT = `${DIALOG}?.querySelector('[data-testid=data-count]')?.textContent ?? ""`;
const NETSCAPE = "# Netscape HTTP Cookie File\n.shop.example\tTRUE\t/\tTRUE\t1900000000\tsid\tabc\n" +
  "#HttpOnly_shop.example\tFALSE\t/\tFALSE\t0\ttoken\tt1\n";

const PASTE = `(() => {
  const box = ${DIALOG}.querySelector('[data-testid=data-text]');
  Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set.call(box, ${JSON.stringify(NETSCAPE)});
  box.dispatchEvent(new Event('input', {bubbles: true}));
  return true;
})()`;

/** The last toast's text once it says something new. */
const TOAST = `[...document.querySelectorAll('[data-testid=messages] span')].map((span) => span.textContent).pop() ?? ""`;

async function profileId(cdp) {
  const find = `${invoke("profiles_all")}.then((list) => list.find((p) => p.name === ${JSON.stringify(NAME)})?.id ?? null)`;
  if (!(await evaluate(cdp, find))) await evaluate(cdp, invoke("profiles_create", { draft: { names: [NAME] } }));
  await until(cdp, `${find}.then((id) => id && !!document.querySelector('[role=row][data-id="' + id + '"]'))`);
  return evaluate(cdp, find);
}

async function openData(cdp, id) {
  await evaluate(cdp, `(document.querySelector('[role=row][data-id="${id}"]').dispatchEvent(new MouseEvent('dblclick', {bubbles: true})), true)`);
  await until(cdp, `!!${DIALOG}?.querySelector('[data-testid=editor-summary]')`);
  await evaluate(cdp, TAB(3));
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  const shot = async (name) => shots && writeFileSync(join(shots, `${name}.png`), await screenshot(cdp));
  const id = await profileId(cdp);
  const checks = {};

  await openData(cdp, id);
  await until(cdp, `${DIALOG}.textContent.includes(${JSON.stringify("Start the profile")}) || ${DIALOG}.textContent.includes("Запустите профиль")`);
  checks["a stopped profile says to start it"] = true;
  await shot("data-stopped");
  await evaluate(cdp, `(document.dispatchEvent(new KeyboardEvent('keydown', {key: 'Escape', bubbles: true})), true)`);
  await until(cdp, `!${DIALOG}`);

  await evaluate(cdp, invoke("profiles_start", { ids: [id], confirm_errors: false, window_mode: "offscreen" }));
  await until(cdp, `${invoke("profile_get", { id })}.then((info) => info.status === "running")`, 30000);
  await openData(cdp, id);
  await until(cdp, `!!${DIALOG}.querySelector('[data-testid=data-text]')`);
  await evaluate(cdp, PASTE);
  await evaluate(cdp, CLICK("[data-testid=data-import]"));
  await until(cdp, `/2/.test(${COUNT})`, 15000);
  checks["imported cookies are counted"] = true;
  await shot("data-imported");

  await evaluate(cdp, CLICK("[data-testid=data-export-json]"));
  await until(cdp, `(${TOAST}).includes(".json")`, 15000);
  const toast = await evaluate(cdp, TOAST);
  const path = toast.slice(toast.search(/[A-Za-z]:[\\/]/));
  checks["the export is in the Downloads folder"] = existsSync(path);
  if (existsSync(path)) rmSync(path);

  await evaluate(cdp, `(${DIALOG}.querySelector('[role=checkbox]').click(), true)`);
  await evaluate(cdp, CLICK("[data-testid=data-clear]"));
  await until(cdp, `document.querySelectorAll('[role=dialog]').length === 2`);
  await evaluate(cdp, `([...[...document.querySelectorAll('[role=dialog]')].pop().querySelectorAll('button')].pop().click(), true)`);
  await until(cdp, `/^0/.test(${COUNT})`, 15000);
  checks["clearing cookies leaves none"] = true;

  await evaluate(cdp, invoke("profiles_stop", { ids: [id], force: false }));
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
