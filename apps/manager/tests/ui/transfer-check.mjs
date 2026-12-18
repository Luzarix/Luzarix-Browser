// Profile transfer through the manager's UI in a running debug build, driven over DevTools: Transfer… a stopped
// profile with a generated password as a copy (the file lands in the Downloads folder), then Import… the same file
// with that password, see its preview and add it as a copy: the service then has one profile more.
//
//   node tests/ui/transfer-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service whose engine is the fake one.

import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const NAME = "Transfer check";
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const RADIO = (pattern) => `([...${DIALOG}.querySelectorAll('[role=radio]')].find((b) => ${pattern}.test(b.textContent)).click(), true)`;
const COUNT = `${invoke("profiles_all")}.then((list) => list.length)`;

const TYPE = (testid, text) => `(() => {
  const box = ${DIALOG}.querySelector('[data-testid=${testid}]');
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(box, ${JSON.stringify(text)});
  box.dispatchEvent(new Event('input', {bubbles: true}));
  return true;
})()`;

async function profileId(cdp) {
  const find = `${invoke("profiles_all")}.then((list) => list.find((p) => p.name === ${JSON.stringify(NAME)})?.id ?? null)`;
  if (!(await evaluate(cdp, find))) await evaluate(cdp, invoke("profiles_create", { draft: { names: [NAME] } }));
  await until(cdp, `${find}.then((id) => id && !!document.querySelector('[role=row][data-id="' + id + '"]'))`);
  return evaluate(cdp, find);
}

async function exportProfile(cdp, id, shot) {
  await evaluate(cdp, `(document.querySelector('[role=row][data-id="${id}"] button[aria-label="More actions"], [role=row][data-id="${id}"] button[aria-label="Ещё действия"]').click(), true)`);
  await until(cdp, `[...document.querySelectorAll('[role=menuitem]')].some((item) => /Transfer…|Передать…/.test(item.textContent))`);
  await evaluate(cdp, `([...document.querySelectorAll('[role=menuitem]')].find((item) => /Transfer…|Передать…/.test(item.textContent)).click(), true)`);
  await until(cdp, `!!${DIALOG}?.querySelector('[data-testid=transfer-run]')`);
  await evaluate(cdp, RADIO("/With a password|С паролем/"));
  await until(cdp, `!!${DIALOG}.querySelector('[data-testid=transfer-password]')`);
  const password = await evaluate(cdp, `${DIALOG}.querySelector('[data-testid=transfer-password]').value`);
  await evaluate(cdp, RADIO("/Send a copy|Отправить копию/"));
  await shot("transfer");
  await evaluate(cdp, `(${DIALOG}.querySelector('[data-testid=transfer-run]').click(), true)`);
  await until(cdp, `!!${DIALOG}.querySelector('[data-testid=transfer-result]')`, 30000);
  const path = await evaluate(cdp, `${DIALOG}.querySelector('[data-testid=transfer-result] code').textContent`);
  await evaluate(cdp, `([...${DIALOG}.querySelectorAll('button')].pop().click(), true)`);
  await until(cdp, `!${DIALOG}`);
  return { password, path };
}

async function importFile(cdp, path, password, shot) {
  await evaluate(cdp, `(document.querySelector('[data-testid=profiles-import]').click(), true)`);
  await until(cdp, `!!${DIALOG}?.querySelector('[data-testid=import-path]')`);
  await evaluate(cdp, TYPE("import-path", path));
  await evaluate(cdp, TYPE("import-password", password));
  await evaluate(cdp, `(${DIALOG}.querySelector('[data-testid=import-open]').click(), true)`);
  await until(cdp, `!!${DIALOG}.querySelector('[data-testid=import-profiles]')`, 30000);
  const listed = await evaluate(cdp, `${DIALOG}.querySelector('[data-testid=import-profiles]').textContent`);
  await evaluate(cdp, RADIO("/Add as copies|Добавить копиями/"));
  await shot("import");
  await evaluate(cdp, `(${DIALOG}.querySelector('[data-testid=import-add]').click(), true)`);
  await until(cdp, `!${DIALOG}`, 30000);
  return listed;
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  const shot = async (name) => shots && writeFileSync(join(shots, `${name}.png`), await screenshot(cdp));
  const id = await profileId(cdp);
  const before = await evaluate(cdp, COUNT);
  const { password, path } = await exportProfile(cdp, id, shot);
  const written = existsSync(path);
  const listed = await importFile(cdp, path, password, shot);
  await until(cdp, `${COUNT}.then((count) => count === ${before + 1})`, 15000).catch(() => undefined);
  const checks = {
    "the transfer file is in the Downloads folder": written && path.endsWith(".lbprofile"),
    "the preview lists the profile": listed.includes(NAME),
    "the import adds one profile": (await evaluate(cdp, COUNT)) === before + 1,
  };
  if (existsSync(path)) rmSync(path);
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
