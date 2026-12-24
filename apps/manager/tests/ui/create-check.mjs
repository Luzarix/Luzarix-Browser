// A new profile with everything set before it exists, and selecting several rows, in a running debug build driven over
// DevTools: clicks add rows to the selection and take them out, Shift adds a range; in the new-profile dialog a value of
// the fingerprint is set by hand and stays when another fingerprint is made, WebRTC is switched off, the window mode and
// an extension are chosen; the profile the service has then holds all of it.
//
//   node tests/ui/create-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service whose engine is the fake one.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const NAME = "Create check";
const ROWS = ["Pick 1", "Pick 2", "Pick 3"];
const SAMPLE = fileURLToPath(new URL("../../../../engine/tests/extensions/sample", import.meta.url));
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const SUBMIT = `${DIALOG}?.querySelector('[data-testid=create-submit]')`;
const TAB = (index) => `(${DIALOG}.querySelectorAll('[role=tab]')[${index}].dispatchEvent(new MouseEvent('mousedown', {bubbles: true, button: 0})), true)`;
const CORES = `${DIALOG}?.querySelector('[data-field="device.cpu.cores"] input')`;
const DROP = invoke("plugin:event|emit", { event: "tauri://drag-drop", payload: { paths: [SAMPLE], position: { x: 1, y: 1 } } });
const FILL = (box, text) => `(() => {
  const box = ${box};
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(box, ${JSON.stringify(text)});
  box.dispatchEvent(new Event('input', {bubbles: true}));
  box.dispatchEvent(new FocusEvent('focusout', {bubbles: true}));
  return true;
})()`;

const all = (cdp) => evaluate(cdp, invoke("profiles_all"));

async function removeOld(cdp) {
  const old = (await all(cdp)).filter(({ name }) => name.startsWith(NAME) || ROWS.includes(name)).map(({ id }) => id);
  if (old.length > 0) await evaluate(cdp, invoke("profiles_delete", { ids: old, force: true }));
}

/** Clicks rows one after the other; which of them are selected after each click. */
async function selecting(cdp, shot) {
  await evaluate(cdp, invoke("profiles_create", { draft: { names: ROWS } }));
  const ids = (await all(cdp)).filter(({ name }) => ROWS.includes(name)).sort((a, b) => a.name.localeCompare(b.name)).map(({ id }) => id);
  const row = (index) => `document.querySelector('[role=row][data-id="${ids[index]}"]')`;
  await until(cdp, `!!${row(0)} && !!${row(1)} && !!${row(2)}`);
  const click = async (index, shiftKey = false) => {
    await evaluate(cdp, `(${row(index)}.dispatchEvent(new MouseEvent('click', {bubbles: true, shiftKey: ${shiftKey}})), true)`);
    return evaluate(cdp, `new Promise((done) => requestAnimationFrame(() => done([0, 1, 2].filter((i) => [${ids.map((_, i) => row(i)).join(", ")}][i].getAttribute('aria-selected') === 'true').join())))`);
  };
  const steps = [await click(0), await click(2), await click(0), await click(2), await click(0), await click(2, true)];
  await shot("selection");
  await evaluate(cdp, `(document.querySelector('[role=toolbar] button:last-child').click(), true)`);
  return {
    "each click adds a profile to the selection": steps[0] === "0" && steps[1] === "0,2",
    "a second click takes it out": steps[2] === "2",
    "Shift adds the range": steps[4] === "0" && steps[5] === "0,1,2",
  };
}

async function creating(cdp, shot) {
  await evaluate(cdp, `(document.querySelector('header button[title="Ctrl+N"]').click(), true)`);
  await until(cdp, `${SUBMIT}?.disabled === false`, 20000);
  await evaluate(cdp, FILL(`${DIALOG}.querySelector('[data-testid=create-name]')`, NAME));
  await shot("main");
  await evaluate(cdp, TAB(1));
  await until(cdp, `!!${CORES}`);
  const cores = (await evaluate(cdp, `${CORES}.value`)) === "2" ? "4" : "2";
  await evaluate(cdp, FILL(CORES, cores));
  await evaluate(cdp, `(${DIALOG}.querySelector('[data-testid=preview-regenerate]').click(), true)`);
  await until(cdp, `${SUBMIT}?.disabled === false`, 20000);
  const kept = await evaluate(cdp, `${CORES}.value`);
  await shot("fingerprint");
  await evaluate(cdp, TAB(2));
  await until(cdp, `${DIALOG}.querySelectorAll('[role=tabpanel] button[role=combobox]').length === 2`);
  await evaluate(cdp, `(${DIALOG}.querySelector('[role=tabpanel] button[role=combobox]').click(), true)`);
  await until(cdp, `!!document.querySelector('[role=option][data-value=disabled]')`);
  await evaluate(cdp, `(document.querySelector('[role=option][data-value=disabled]').click(), true)`);
  await evaluate(cdp, TAB(3));
  await until(cdp, `${DIALOG}.querySelectorAll('[role=tabpanel] [role=radio]').length === 4`);
  await evaluate(cdp, `(${DIALOG}.querySelectorAll('[role=tabpanel] [role=radio]')[1].click(), true)`);
  await evaluate(cdp, TAB(4));
  await until(cdp, `!!${DIALOG}.querySelector('[data-testid=extensions-add]')`);
  // Dropped again until it is listed: the tab begins to listen a moment after it shows, and the same folder counts once.
  await until(cdp, `${DROP}.then(() => !!${DIALOG}.querySelector('[data-testid=chosen-extensions] li'))`);
  await shot("extensions");
  await evaluate(cdp, `(${SUBMIT}.click(), true)`);
  await until(cdp, `!${DIALOG}`, 30000);
  const id = (await all(cdp)).find(({ name }) => name === NAME)?.id;
  const { profile } = await evaluate(cdp, invoke("profile_get", { id }));
  const extensions = await evaluate(cdp, invoke("extensions_list", { id }));
  return {
    "a value set by hand stays in the next fingerprint": kept === cores,
    "the new profile has it, fixed": profile.device.cpu.cores === Number(cores) && (profile.locks ?? []).includes("device.cpu.cores"),
    "WebRTC and the window are as chosen": profile.network.webrtc === "disabled" && profile.start.window_mode === "visible",
    "the extension is installed and on": extensions.length === 1 && extensions[0].enabled,
  };
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  const shot = async (name) => shots && writeFileSync(join(shots, `${name}.png`), await screenshot(cdp));
  await removeOld(cdp);
  const checks = { ...(await selecting(cdp, shot)), ...(await creating(cdp, shot)) };
  await shot("created");
  await removeOld(cdp);
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
