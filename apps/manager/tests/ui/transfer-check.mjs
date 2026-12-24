// Profile transfer through the manager's UI in a running debug build, driven over DevTools: Transfer… a stopped
// profile with a generated password as a copy (the file lands in the Downloads folder), then Import… the same file
// with that password, see its preview and add it as a copy: the service then has one profile more. On the way: the
// sizes and the sites before the export, a site left out, the own file recognised, and the continuity report after
// the first start of the imported copy.
//
//   node tests/ui/transfer-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service whose engine is the fake one, and LB_DATA_DIR of that service.

import { cpSync, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const NAME = "Transfer check";
const SITE = "web.example.com";
const FIXTURE = join(dirname(fileURLToPath(import.meta.url)), "../../../../service/tests/fixtures/profiles/shop/user-data");
const SIZES = `${"document.querySelector('[role=dialog]')"}?.querySelector('[data-testid=transfer-sizes]')`;
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const RADIO = (pattern) => `([...${DIALOG}.querySelectorAll('[role=radio]')].find((b) => ${pattern}.test(b.textContent)).click(), true)`;
const COUNT = `${invoke("profiles_all")}.then((list) => list.length)`;

const TYPE = (testid, text) => `(() => {
  const box = document.querySelector('[data-testid=${testid}]');
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(box, ${JSON.stringify(text)});
  box.dispatchEvent(new Event('input', {bubbles: true}));
  return true;
})()`;

async function profileId(cdp) {
  const find = `${invoke("profiles_all")}.then((list) => list.find((p) => p.name === ${JSON.stringify(NAME)})?.id ?? null)`;
  if (!(await evaluate(cdp, find))) await evaluate(cdp, invoke("profiles_create", { draft: { names: [NAME] } }));
  // Rows below the fold are not in the page: the table shows this check's profiles only.
  await evaluate(cdp, TYPE("profiles-search", NAME));
  await until(cdp, `${find}.then((id) => id && !!document.querySelector('[role=row][data-id="' + id + '"]'))`);
  const id = await evaluate(cdp, find);
  // Site data to measure and to leave out.
  cpSync(FIXTURE, join(process.env.LB_DATA_DIR, "profiles", id, "user-data"), { recursive: true });
  return id;
}

/** Waits for the measured sizes and switches the fixture's site off. */
async function leaveSiteOut(cdp) {
  await until(cdp, `!!${SIZES}?.querySelector('button[aria-expanded=false]')`, 15000);
  await evaluate(cdp, `(${SIZES}.querySelector('button[aria-expanded=false]').click(), true)`);
  await until(cdp, `!!${SIZES}.querySelector('[role=switch][aria-label="${SITE}"]')`);
  await evaluate(cdp, `(${SIZES}.querySelector('[role=switch][aria-label="${SITE}"]').click(), true)`);
  await until(cdp, `[...${SIZES}.querySelectorAll('.text-warning')].some((p) => p.textContent.includes("${SITE}"))`);
  await evaluate(cdp, `(${SIZES}.scrollIntoView({ block: "end" }), true)`);
}

async function exportProfile(cdp, id, shot) {
  await evaluate(cdp, `(document.querySelector('[role=row][data-id="${id}"] button[aria-label="More actions"], [role=row][data-id="${id}"] button[aria-label="Ещё действия"]').click(), true)`);
  await until(cdp, `[...document.querySelectorAll('[role=menuitem]')].some((item) => /Transfer…|Передать…/.test(item.textContent))`);
  await evaluate(cdp, `([...document.querySelectorAll('[role=menuitem]')].find((item) => /Transfer…|Передать…/.test(item.textContent)).click(), true)`);
  await until(cdp, `!!${DIALOG}?.querySelector('[data-testid=transfer-run]')`);
  await leaveSiteOut(cdp);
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
  const sender = await evaluate(cdp, `${DIALOG}.textContent`);
  await evaluate(cdp, RADIO("/Add as copies|Добавить копиями/"));
  await shot("import");
  await evaluate(cdp, `(${DIALOG}.querySelector('[data-testid=import-add]').click(), true)`);
  await until(cdp, `!${DIALOG}`, 30000);
  return { listed, sender };
}

/** Starts the imported copy and reads what the window says about its first start. */
async function continuityOf(cdp, known) {
  const added = await evaluate(cdp, `${invoke("profiles_all")}.then((list) => list.find((p) => !${JSON.stringify(known)}.includes(p.id))?.id ?? null)`);
  if (!added) return { toast: false, card: false };
  await evaluate(cdp, invoke("profiles_start", { ids: [added], confirm_errors: true, window_mode: "offscreen" }));
  const said = `/moved completely|difference|перенесён полностью|отличи/.test(document.querySelector('[data-testid=messages]').textContent)`;
  const toast = await until(cdp, said, 45000).then(() => true, () => false);
  await until(cdp, `!!document.querySelector('[role=row][data-id="${added}"]')`);
  await evaluate(cdp, `(document.querySelector('[role=row][data-id="${added}"]').dispatchEvent(new MouseEvent('dblclick', {bubbles: true})), true)`);
  const card = await until(cdp, `!!document.querySelector('[data-testid=editor-continuity]')`, 15000).then(() => true, () => false);
  return { toast, card };
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  const shot = async (name) => shots && writeFileSync(join(shots, `${name}.png`), await screenshot(cdp));
  const id = await profileId(cdp);
  const known = await evaluate(cdp, `${invoke("profiles_all")}.then((list) => list.map((p) => p.id))`);
  const before = known.length;
  const { password, path } = await exportProfile(cdp, id, shot);
  const written = existsSync(path);
  const { listed, sender } = await importFile(cdp, path, password, shot);
  await until(cdp, `${COUNT}.then((count) => count === ${before + 1})`, 15000).catch(() => undefined);
  const after = await evaluate(cdp, COUNT);
  const continuity = await continuityOf(cdp, known);
  await shot("continuity");
  const checks = {
    "the transfer file is in the Downloads folder": written && path.endsWith(".lbprofile"),
    "the preview lists the profile": listed.includes(NAME),
    "the import adds one profile": after === before + 1,
    "a file of this computer is not from an unknown sender": /This computer|Этот компьютер/.test(sender) && !/Unknown sender|Неизвестный отправитель/.test(sender),
    "the first start of the copy is reported": continuity.toast,
    "the overview shows the transfer check": continuity.card,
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
