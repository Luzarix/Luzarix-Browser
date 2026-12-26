// Extensions of profiles in a running debug build, driven over DevTools: an unpacked extension dropped onto the
// editor's Extensions tab is added and switched on; it is pinned and switched off; a name typed before all that is
// still saved after it; the button of the selected profiles adds the same extension from the library to a second
// profile; removing asks first and leaves none.
//
//   node tests/ui/extensions-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service whose engine is the fake one (the profiles must be stopped).

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const NAMES = ["Extensions check", "Extensions check 2"];
const RENAMED = `${NAMES[0]} renamed`;
const SAMPLE = fileURLToPath(new URL("../../../../engine/tests/extensions/sample", import.meta.url));
const SAMPLE_NAME = "Check of extensions";
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const TAB = (index) => `(${DIALOG}.querySelectorAll('[role=tab]')[${index}].dispatchEvent(new MouseEvent('mousedown', {bubbles: true, button: 0})), true)`;
const ROW = `${DIALOG}?.querySelector('[data-extension]')`;
const PIN = `${ROW}.querySelector('button[aria-pressed]')`;
const SWITCH = `${ROW}.querySelector('[role=switch]')`;
const DROP = invoke("plugin:event|emit", { event: "tauri://drag-drop", payload: { paths: [SAMPLE], position: { x: 1, y: 1 } } });

const SET = (selector, text) => `(() => {
  const box = ${DIALOG}.querySelector('${selector}');
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(box, ${text});
  box.dispatchEvent(new Event('input', {bubbles: true}));
  return true;
})()`;

/** The ids of the check's two profiles, made when they are not there, without extensions. */
async function profiles(cdp) {
  const ids = [];
  for (const name of NAMES) {
    const find = `${invoke("profiles_all")}.then((list) => list.find((p) => p.name === ${JSON.stringify(name)})?.id ?? null)`;
    if (!(await evaluate(cdp, find))) await evaluate(cdp, invoke("profiles_create", { draft: { names: [name] } }));
    await until(cdp, `${find}.then((id) => id && !!document.querySelector('[role=row][data-id="' + id + '"]'))`);
    const id = await evaluate(cdp, find);
    for (const { id: extension } of await installed(cdp, id)) await evaluate(cdp, invoke("extensions_remove", { ids: [id], extension, force: false }));
    ids.push(id);
  }
  return ids;
}

const installed = (cdp, id) => evaluate(cdp, invoke("extensions_list", { id }));

// Whether a message lies on a button of a dialog or of the bar of selected profiles.
const COVERED = `[...document.querySelectorAll('[data-testid=messages] > *')].some((card) => {
  const a = card.getBoundingClientRect();
  return [...document.querySelectorAll('[role=dialog] button, [data-testid^=bulk]')].some((button) => {
    const b = button.getBoundingClientRect();
    return b.width > 0 && a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
  });
})`;

async function openEditor(cdp, id) {
  await evaluate(cdp, `(document.querySelector('[role=row][data-id="${id}"]').dispatchEvent(new MouseEvent('dblclick', {bubbles: true})), true)`);
  await until(cdp, `!!${DIALOG}?.querySelector('[data-testid=editor-summary]')`);
}

async function changeOne(cdp, id, shot) {
  const checks = {};
  await openEditor(cdp, id);
  await evaluate(cdp, SET("[data-testid=editor-name]", JSON.stringify(RENAMED)));
  await evaluate(cdp, TAB(5));
  await until(cdp, `!!${DIALOG}.querySelector('[data-testid=extensions-none]')`);
  await shot("extensions-none");
  await evaluate(cdp, DROP);
  await until(cdp, `!!${ROW}`, 15000);
  const [added] = await installed(cdp, id);
  await until(cdp, `[...document.querySelectorAll('[data-testid=messages] span')].some((span) => span.textContent.includes(${JSON.stringify(SAMPLE_NAME)}))`);
  checks["the message names the extension"] = true;
  checks["it lies on no button of the dialog"] = !(await evaluate(cdp, COVERED));
  checks["a dropped folder is added and on"] = added?.name === SAMPLE_NAME && added.enabled;
  await evaluate(cdp, `(${PIN}.click(), true)`);
  await until(cdp, `${PIN}?.getAttribute('aria-pressed') === 'true' && !${SWITCH}.disabled`);
  await shot("extensions-list");
  await evaluate(cdp, `(${SWITCH}.click(), true)`);
  await until(cdp, `${SWITCH}?.getAttribute('aria-checked') === 'false' && !${SWITCH}.disabled`);
  const [off] = await installed(cdp, id);
  checks["it is pinned and switched off"] = off.pinned && !off.enabled;
  await evaluate(cdp, `(${DIALOG}.querySelector('[data-testid=editor-save]').click(), true)`);
  await until(cdp, `!${DIALOG}`, 15000);
  const { profile } = await evaluate(cdp, invoke("profile_get", { id }));
  checks["the name typed before is saved"] = profile.name === RENAMED;
  return checks;
}

async function addToSelected(cdp, id, shot) {
  await evaluate(cdp, `(document.querySelector('[role=row][data-id="${id}"] [role=checkbox]').click(), true)`);
  await until(cdp, `!!document.querySelector('[data-testid=bulk-extension]')`);
  await evaluate(cdp, `(document.querySelector('[data-testid=bulk-extension]').click(), true)`);
  const LIBRARY = `${DIALOG}?.querySelector('[data-testid=extensions-library]')`;
  await until(cdp, `!!${LIBRARY}`);
  await shot("extensions-dialog");
  await evaluate(cdp, `(${LIBRARY}.click(), true)`);
  const PICK = `[...document.querySelectorAll('[role=option]')].find((option) => option.textContent.startsWith(${JSON.stringify(SAMPLE_NAME)}))`;
  await until(cdp, `!!${PICK}`);
  await evaluate(cdp, `(${PICK}.click(), true)`);
  await until(cdp, `!${DIALOG}`, 15000);
  await until(cdp, `!!document.querySelector('[data-testid=messages] > *') && !!document.querySelector('[data-testid=bulk-extension]')`);
  return {
    "the library gives it to a selected profile": (await installed(cdp, id))[0]?.enabled === true,
    "the message lies on no button of the bar": !(await evaluate(cdp, COVERED)),
  };
}

async function removeFrom(cdp, id) {
  await openEditor(cdp, id);
  await evaluate(cdp, TAB(5));
  await until(cdp, `!!${ROW}`);
  await evaluate(cdp, `(${ROW}.querySelector('[data-testid=extension-remove]').click(), true)`);
  await until(cdp, `document.querySelectorAll('[role=dialog]').length === 2`);
  await evaluate(cdp, `([...[...document.querySelectorAll('[role=dialog]')].pop().querySelectorAll('button')].pop().click(), true)`);
  await until(cdp, `!!${DIALOG}?.querySelector('[data-testid=extensions-none]')`, 15000);
  return { "removing leaves none": (await installed(cdp, id)).length === 0 };
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  const shot = async (name) => shots && writeFileSync(join(shots, `${name}.png`), await screenshot(cdp));
  const [first, second] = await profiles(cdp);
  const checks = { ...(await changeOne(cdp, first, shot)), ...(await addToSelected(cdp, second, shot)), ...(await removeFrom(cdp, first)) };
  for (const id of [first, second]) await evaluate(cdp, invoke("profiles_delete", { ids: [id], force: false }));
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
