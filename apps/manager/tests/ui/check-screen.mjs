// The Check screen of a profile in a running debug build, driven over DevTools: Check… in the row menu shows the
// verdict in plain words and the network line; the outside check pages wait for a running profile and then open a
// page in it.
//
//   node tests/ui/check-screen.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service whose engine is the fake one.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const NAME = "Check screen";
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const VERDICT = `${DIALOG}?.querySelector('[data-testid=check-verdict]')?.textContent ?? ""`;
const SITE_BUTTONS = `[...${DIALOG}.querySelectorAll('button')].filter((b) => /BrowserLeaks|CreepJS|Pixelscan|Whoer/.test(b.textContent))`;

async function profileId(cdp) {
  const find = `${invoke("profiles_all")}.then((list) => list.find((p) => p.name === ${JSON.stringify(NAME)})?.id ?? null)`;
  if (!(await evaluate(cdp, find))) await evaluate(cdp, invoke("profiles_create", { draft: { names: [NAME] } }));
  await until(cdp, `${find}.then((id) => id && !!document.querySelector('[role=row][data-id="' + id + '"]'))`);
  return evaluate(cdp, find);
}

async function openCheck(cdp, id) {
  await evaluate(cdp, `(document.querySelector('[role=row][data-id="${id}"] button[aria-label="More actions"], [role=row][data-id="${id}"] button[aria-label="Ещё действия"]').click(), true)`);
  await until(cdp, `[...document.querySelectorAll('[role=menuitem]')].some((item) => /Check…|Проверить…/.test(item.textContent))`);
  await evaluate(cdp, `([...document.querySelectorAll('[role=menuitem]')].find((item) => /Check…|Проверить…/.test(item.textContent)).click(), true)`);
  await until(cdp, `(${VERDICT}) !== ""`, 15000);
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  const id = await profileId(cdp);
  const checks = {};
  await openCheck(cdp, id);
  checks["a verdict in plain words"] = /Ready|Worth a look|Problems|Готов|Стоит взглянуть|Есть проблемы/.test(await evaluate(cdp, VERDICT));
  checks["the stopped profile's check pages wait"] = await evaluate(cdp, `${SITE_BUTTONS}.every((b) => b.disabled)`);
  if (shots) writeFileSync(join(shots, "check.png"), await screenshot(cdp));
  await evaluate(cdp, `(document.dispatchEvent(new KeyboardEvent('keydown', {key: 'Escape', bubbles: true})), true)`);
  await until(cdp, `!${DIALOG}`);

  await evaluate(cdp, invoke("profiles_start", { ids: [id], confirm_errors: true, window_mode: "offscreen" }));
  await until(cdp, `${invoke("profile_get", { id })}.then((info) => info.status === "running")`, 30000);
  await openCheck(cdp, id);
  await until(cdp, `${SITE_BUTTONS}.length === 4 && ${SITE_BUTTONS}.every((b) => !b.disabled)`);
  await evaluate(cdp, `(${DIALOG}.querySelector('[data-testid=check-leaks]').click(), true)`);
  await until(cdp, `${DIALOG}.querySelectorAll('[data-testid^=leak-]').length === 3`, 40000);
  checks["three leak checks without a leak"] = await evaluate(cdp, `[...${DIALOG}.querySelectorAll('[data-testid^=leak-]')].every((line) => line.dataset.verdict !== "leak")`);
  if (shots) writeFileSync(join(shots, "check-leaks.png"), await screenshot(cdp));
  await evaluate(cdp, `(${SITE_BUTTONS}[0].click(), true)`);
  await new Promise((resolve) => setTimeout(resolve, 1500));
  const pages = await evaluate(cdp, `window.__TAURI_INTERNALS__.invoke("profile_get", ${JSON.stringify({ id })}).then(() => ${DIALOG}.textContent)`);
  checks["a check page opens in the running profile"] = !/error|ошибк/i.test(pages);
  await evaluate(cdp, invoke("profiles_stop", { ids: [id], force: false }));
  await evaluate(cdp, `(document.dispatchEvent(new KeyboardEvent('keydown', {key: 'Escape', bubbles: true})), true)`);
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
