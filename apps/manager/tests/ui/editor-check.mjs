// The profile editor in a running debug build (WU-B6-03), driven over DevTools: open a profile's editor with a double
// click, rename it and give it tags, a colour and notes, change a field of the model (it becomes fixed), fix the
// geolocation by hand, regenerate (the fixed value stays, the noise seed and the rest are new), change the window
// mode, save, and read the profile back from the service (its name is set back at the end).
//
//   node tests/ui/editor-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service whose engine is the fake one (the profile must be stopped).

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const NAME = "Editor check";
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const FIELD = (path) => `${DIALOG}.querySelector('[data-field="${path}"]')`;
const TAB = (index) => `(${DIALOG}.querySelectorAll('[role=tab]')[${index}].dispatchEvent(new MouseEvent('mousedown', {bubbles: true, button: 0})), true)`;
const CLICK = (selector) => `(${DIALOG}.querySelector('${selector}').click(), true)`;
const SUMMARY = `${DIALOG}.querySelector('[data-testid=editor-summary]')?.textContent ?? ""`;

/** Types `text` into the field's text box and leaves it (the editor takes a value on blur). */
const ENTER = (path, text) => `(() => {
  const input = ${FIELD(path)}.querySelector('input');
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(input, ${JSON.stringify(text)});
  input.dispatchEvent(new Event('input', {bubbles: true}));
  input.dispatchEvent(new FocusEvent('focusout', {bubbles: true}));
  return true;
})()`;

/** Types `text` into the editor's text box `testid` (an input or a text area) and leaves it. */
const TYPE = (testid, text) => `(() => {
  const box = ${DIALOG}.querySelector('[data-testid=${testid}]');
  const proto = box instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
  Object.getOwnPropertyDescriptor(proto, 'value').set.call(box, ${JSON.stringify(text)});
  box.dispatchEvent(new Event('input', {bubbles: true}));
  box.dispatchEvent(new FocusEvent('focusout', {bubbles: true}));
  return true;
})()`;

async function profileId(cdp) {
  const find = `${invoke("profiles_all")}.then((list) => list.find((p) => p.name === ${JSON.stringify(NAME)})?.id ?? null)`;
  if (!(await evaluate(cdp, find))) await evaluate(cdp, invoke("profiles_create", { draft: { names: [NAME] } }));
  await until(cdp, `${find}.then((id) => id && !!document.querySelector('[role=row][data-id="' + id + '"]'))`);
  return evaluate(cdp, find);
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const shot = async (name) => shots && writeFileSync(join(shots, `${name}.png`), await screenshot(cdp));
  const cdp = await connect();
  const id = await profileId(cdp);
  const before = await evaluate(cdp, invoke("profile_get", { id }));
  const cores = before.profile.device.cpu.cores === 2 ? 4 : 2;

  await evaluate(cdp, `(document.querySelector('[role=row][data-id="${id}"]').dispatchEvent(new MouseEvent('dblclick', {bubbles: true})), true)`);
  await until(cdp, `!!${DIALOG}?.querySelector('[data-testid=editor-summary]')`);
  const firstSummary = await evaluate(cdp, SUMMARY);
  await evaluate(cdp, TYPE("editor-name", `${NAME} renamed`));
  await evaluate(cdp, TYPE("editor-tags", "check, ui, check"));
  await evaluate(cdp, TYPE("editor-notes", "from the check"));
  await evaluate(cdp, CLICK("[data-testid=editor-color-teal]"));
  await until(cdp, `${DIALOG}.querySelector('[data-testid=editor-color-teal]').getAttribute('aria-checked') === 'true'`);
  await shot("overview");

  await evaluate(cdp, TAB(1));
  await until(cdp, `!!${FIELD("device.cpu.cores")}`);
  await evaluate(cdp, ENTER("device.cpu.cores", String(cores)));
  await until(cdp, `${FIELD("device.cpu.cores")}.querySelector('button[aria-pressed]').getAttribute('aria-pressed') === 'true'`);
  await evaluate(cdp, `(() => {
    const select = ${FIELD("locale.geolocation")}.querySelector('select');
    Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(select, 'fixed');
    select.dispatchEvent(new Event('change', {bubbles: true}));
    return true;
  })()`);
  await until(cdp, `!!${FIELD("locale.geolocation")}.querySelector('input')`);
  await evaluate(cdp, ENTER("locale.geolocation", "55.75, 37.61, 30"));
  await shot("fingerprint");

  await evaluate(cdp, TAB(0));
  await until(cdp, `!!${DIALOG}.querySelector('[data-testid=editor-regenerate]')`);
  await evaluate(cdp, CLICK("[data-testid=editor-regenerate]"));
  await until(cdp, `(${SUMMARY}) !== ${JSON.stringify(firstSummary)}`, 20000);
  await evaluate(cdp, TAB(1));
  await until(cdp, `${FIELD("device.cpu.cores")}.querySelector('input').value === '${cores}'`);

  await evaluate(cdp, TAB(4));
  // The first choice of the Start tab is the window mode (offscreen, visible).
  const WINDOW_MODE = `${DIALOG}.querySelector('[role=radiogroup]')?.querySelectorAll('[role=radio]')`;
  await until(cdp, `${WINDOW_MODE}?.length === 2`);
  await evaluate(cdp, `(${WINDOW_MODE}[1].click(), true)`);
  await shot("start");
  await evaluate(cdp, CLICK("[data-testid=editor-save]"));
  await until(cdp, `!${DIALOG}`, 15000);

  const after = await evaluate(cdp, invoke("profile_get", { id }));
  const checks = {
    "the field set by hand is saved": after.profile.device.cpu.cores === cores,
    "and fixed": (after.profile.locks ?? []).includes("device.cpu.cores"),
    "regenerate gave a new noise seed": after.profile.noise.seed !== before.profile.noise.seed,
    "the window mode is saved": after.profile.start.window_mode === "visible",
    "one saved revision more": after.profile.revision === before.profile.revision + 1,
    "the new name is saved": after.profile.name === `${NAME} renamed`,
    "fixed coordinates are saved": JSON.stringify(after.profile.locale.geolocation) ===
      '{"latitude":55.75,"longitude":37.61,"accuracy_m":30}',
    "tags, colour and notes are saved": JSON.stringify(after.profile.tags) === '["check","ui"]' &&
      after.profile.color === "teal" && after.profile.notes === "from the check",
  };
  const { name: _renamed, ...rest } = after.profile;
  const meta = { tags: rest.tags ?? [], labels: rest.labels ?? {}, color: rest.color, notes: rest.notes ?? "", folder: rest.folder };
  await evaluate(cdp, invoke("profile_save", { params: { profile: id, meta: { ...meta, name: NAME } } }));
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
