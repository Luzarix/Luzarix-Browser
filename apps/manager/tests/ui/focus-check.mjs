// Where the keyboard is after a window over the screen has closed, in a running debug build: Esc in the new-profile
// dialog gives the focus back to the button that opened it, Esc in a question asked from a row's menu gives it to the
// button of that menu, which Space has pressed. In a long list the search says which line is highlighted, and Esc closes
// the list alone.
//
//   node tests/ui/focus-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service (the fake engine is enough). What the check makes it removes again.

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { click, connect, evaluate, press, screenshot, until } from "./cdp.mjs";

const I18N = join(dirname(fileURLToPath(import.meta.url)), "../../src/i18n");
const NAME = "Focus check";
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const item = (label) => `[...document.querySelectorAll('[role=menuitem]')].find((each) => each.textContent === ${JSON.stringify(label)})`;
const inFocus = (expression) => `!!(${expression}) && document.activeElement === ${expression}`;

const checks = {};
const passed = (name, value = true) => (checks[name] = value);

/** As with the keyboard: the focus on a control, then the space bar. */
async function pressOn(cdp, control) {
  await until(cdp, `!!(${control})`);
  await evaluate(cdp, `(${control}.focus(), true)`);
  await press(cdp, " ");
}

const comesBack = (cdp, control) => until(cdp, `!document.querySelector('[role=dialog]') && ${inFocus(control)}`, 5000).then(() => true, () => false);

async function clear(cdp) {
  const left = await evaluate(cdp, `${invoke("profiles_all")}.then((all) => all.filter((p) => p.name === ${JSON.stringify(NAME)}).map((p) => p.id))`);
  if (left.length > 0) await evaluate(cdp, invoke("profiles_delete", { ids: left, force: true }));
}

async function longList(cdp, shot) {
  const country = `document.querySelector('[data-testid=create-country]')`;
  const search = `document.querySelector('[data-radix-popper-content-wrapper] input')`;
  const told = `document.getElementById(document.activeElement.getAttribute('aria-activedescendant'))`;
  await pressOn(cdp, country);
  await until(cdp, inFocus(search));
  const first = await evaluate(cdp, `${told}?.id ?? ""`);
  await press(cdp, "ArrowDown");
  await until(cdp, `${told}?.dataset.active === 'true' && ${told}.id !== ${JSON.stringify(first)}`, 5000).catch(() => null);
  const next = await evaluate(cdp, `${told}?.id ?? ""`);
  await shot("long-list");
  passed("the search of a long list names the highlighted line", first !== "" && next !== "" && first !== next);
  await press(cdp, "Escape");
  await until(cdp, `!${search}`);
  passed("Esc closes the list and not the dialog, the focus is on the field", await until(cdp, inFocus(country), 5000).then(() => true, () => false));
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const folder = at > 0 ? process.argv[at + 1] : undefined;
  if (folder) mkdirSync(folder, { recursive: true });
  const cdp = await connect();
  const shot = async (name) => folder && writeFileSync(join(folder, `${name}.png`), await screenshot(cdp));
  try {
    const t = JSON.parse(readFileSync(join(I18N, `${await evaluate(cdp, "document.documentElement.lang || 'en'")}.json`), "utf8"));
    await clear(cdp);
    const add = `document.querySelector('header button[title="Ctrl+N"]')`;
    await pressOn(cdp, add);
    await until(cdp, inFocus(`document.querySelector('[data-testid=create-name]')`));
    await longList(cdp, shot);
    await press(cdp, "Escape");
    passed("a dialog gives the focus back to the button that opened it", await comesBack(cdp, add));
    await evaluate(cdp, invoke("profiles_create", { draft: { names: [NAME] } }));
    const id = await evaluate(cdp, `${invoke("profiles_all")}.then((all) => all.find((p) => p.name === ${JSON.stringify(NAME)}).id)`);
    const more = `[...document.querySelectorAll('[role=row][data-id="${id}"] button')].at(-1)`;
    await pressOn(cdp, more);
    passed("Space presses the button of a row that has the focus", await until(cdp, `!!${item(t["action.delete"])}`, 5000).then(() => true, () => false));
    await click(cdp, item(t["action.delete"]));
    await until(cdp, `!!${DIALOG}`);
    await shot("question");
    await press(cdp, "Escape");
    passed("a question asked from a menu gives it back to the menu's button", await comesBack(cdp, more));
  } catch (error) {
    await shot("failed");
    throw error;
  } finally {
    for (const [name, value] of Object.entries(checks)) console.log(`${value ? "ok  " : "FAIL"} ${name}`);
    await clear(cdp);
    cdp.close();
  }
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

await main();
