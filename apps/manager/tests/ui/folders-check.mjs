// The folders of the profile screen in a running debug build, driven with the window's own pointer and keys: the hint of
// an empty list, a folder made with "+", a name that is taken, renaming with F2, a colour from the menu, one profile and
// several dragged onto a folder, "Move to folder" with a new one, deleting a folder whose profiles stay. Then an error
// message: its text can be selected, it is copied with its detail, stays under the pointer and is closed.
//
//   node tests/ui/folders-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service (the fake engine is enough). The hint shows only when the service has
// no folder yet. What the check makes it removes again.

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { click, connect, drag, evaluate, hover, middle, press, screenshot, type, until } from "./cdp.mjs";

const I18N = join(dirname(fileURLToPath(import.meta.url)), "../../src/i18n");
const NAMES = ["Folder check one", "Folder check two", "Folder check three"];
const FOLDERS = ["Check shops", "Check ads", "Check archive", "Check stores"];
const GONE = "Folder check gone";

const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const one = (id) => `document.querySelector('[data-testid=${id}]')`;
const line = (folder) => `document.querySelector('[data-folder=${JSON.stringify(folder)}]')`;
const menuOf = (folder) => `${line(folder)}?.parentElement.querySelector('[data-testid=folder-menu]')`;
const row = (id) => `document.querySelector('[role=row][data-id="${id}"] > :nth-child(3)')`;
const item = (label) => `[...document.querySelectorAll('[role=menuitem], [role=menuitemradio]')].find((each) => each.textContent === ${JSON.stringify(label)})`;
const button = (label) => `[...document.querySelectorAll('[role=dialog] button, [role=alertdialog] button')].find((each) => each.textContent === ${JSON.stringify(label)})`;
const foldersOf = (ids) => `${invoke("profiles_all")}.then((all) => ${JSON.stringify(ids)}.map((id) => all.find((p) => p.id === id)?.folder ?? ""))`;
const isIn = (ids, folder) => `${foldersOf(ids)}.then((all) => all.every((each) => each === ${JSON.stringify(folder)}))`;
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

const checks = {};
const passed = (name, value = true) => (checks[name] = value);

/** Profiles and folders of a check that ended half way. */
async function clear(cdp) {
  const left = await evaluate(cdp, `${invoke("profiles_all")}.then((all) => all.filter((p) => ${JSON.stringify([...NAMES, GONE])}.some((name) => p.name.startsWith(name))).map((p) => p.id))`);
  if (left.length > 0) await evaluate(cdp, invoke("profiles_delete", { ids: left, force: true }));
  for (const name of FOLDERS) await evaluate(cdp, `${invoke("folders_delete", { folder: name, force: true })}.catch(() => null)`);
}

async function named(cdp, text) {
  await until(cdp, `document.activeElement === ${one("folder-name")}`);
  await evaluate(cdp, `(${one("folder-name")}.select(), true)`);
  await type(cdp, text);
}

async function making(cdp, shot) {
  if (await evaluate(cdp, `!!${one("folders-hint")}`)) {
    await shot("no-folder");
    await click(cdp, `${one("folders-hint")}.querySelector('button')`);
    passed("with no folder yet a hint offers the first one");
  } else await click(cdp, one("folder-new"));
  await named(cdp, FOLDERS[0]);
  await shot("naming");
  await press(cdp, "Enter");
  await until(cdp, `!!${line(FOLDERS[0])}`);
  await click(cdp, one("folder-new"));
  await named(cdp, ` ${FOLDERS[0].toUpperCase()} `);
  await until(cdp, `${one("folder-name")}.getAttribute('aria-invalid') === 'true'`);
  await press(cdp, "Enter");
  passed("a taken name says so and stays in the field", await evaluate(cdp, `!!${one("folder-name")}?.parentElement.querySelector('[role=alert]')`));
  await shot("taken");
  await named(cdp, FOLDERS[1]);
  await press(cdp, "Enter");
  await until(cdp, `!!${line(FOLDERS[1])}`);
  passed("folders are made in the panel");
  await click(cdp, one("folder-new"));
  await named(cdp, "Not wanted");
  await press(cdp, "Escape");
  await until(cdp, `!${one("folder-name")}`);
  passed("Esc makes none", !(await evaluate(cdp, `!!${line("Not wanted")}`)));
}

async function changing(cdp, shot, t) {
  await click(cdp, line(FOLDERS[0]), { button: "right" });
  await until(cdp, `!!${item(t["folders.rename"])}`);
  await shot("menu");
  await hover(cdp, item(t["folders.color"]));
  await until(cdp, `!!${item(t["color.green"])}`);
  await sleep(200);
  await shot("colors");
  await click(cdp, item(t["color.green"]));
  await until(cdp, `${invoke("folders_list")}.then((all) => all.find((f) => f.name === ${JSON.stringify(FOLDERS[0])})?.color === "green")`);
  passed("a folder gets a colour from its menu");
  await until(cdp, "!document.querySelector('[role=menu]')");
}

async function dragging(cdp, shot, ids) {
  await drag(cdp, row(ids[0]), line(FOLDERS[0]), async () => {
    await until(cdp, `${one("drag-ghost")}?.textContent.includes(${JSON.stringify(FOLDERS[0])})`);
    await shot("drag-one");
  });
  await until(cdp, isIn([ids[0]], FOLDERS[0]));
  passed("a profile is dragged onto a folder", await evaluate(cdp, "document.querySelectorAll('[role=row][aria-selected=true]').length === 0"));
  await click(cdp, row(ids[1]));
  await click(cdp, row(ids[2]));
  await until(cdp, "document.querySelectorAll('[role=row][aria-selected=true]').length === 2");
  await drag(cdp, row(ids[2]), line(FOLDERS[1]), async () => {
    await until(cdp, `!!${one("drag-ghost")}`);
    await shot("drag-two");
  });
  await until(cdp, isIn(ids.slice(1), FOLDERS[1]));
  passed("the selected ones are dragged together");
}

async function renaming(cdp, ids) {
  await click(cdp, line(FOLDERS[1]));
  await press(cdp, "F2");
  await named(cdp, FOLDERS[3]);
  await press(cdp, "Enter");
  await until(cdp, isIn(ids.slice(1), FOLDERS[3]));
  await until(cdp, `${line(FOLDERS[3])}?.getAttribute('aria-current') === 'true' && !${line(FOLDERS[1])}`);
  passed("F2 renames a folder with its profiles, and it stays the shown one");
}

async function moving(cdp, shot, ids, t) {
  // While a folder is renamed its profiles are not in the list for a moment.
  for (const id of ids.slice(1)) {
    await middle(cdp, row(id));
    if (!(await evaluate(cdp, `${row(id)}.closest('[role=row]').getAttribute('aria-selected') === 'true'`))) await click(cdp, row(id));
  }
  await until(cdp, "document.querySelectorAll('[role=row][aria-selected=true]').length === 2");
  await click(cdp, one("bulk-move"));
  await until(cdp, `!!${item(t["folders.new"])}`);
  await sleep(200);
  await shot("move-menu");
  await click(cdp, item(t["folders.new"]));
  await until(cdp, `document.activeElement === ${one("new-folder-name")}`);
  await type(cdp, FOLDERS[2]);
  await sleep(300);
  await shot("new-folder");
  await click(cdp, one("new-folder-create"));
  await until(cdp, isIn(ids.slice(1), FOLDERS[2]));
  passed("profiles move to a folder made on the way");
  await until(cdp, `!document.querySelector('[role=dialog]')`);
  await until(cdp, `document.querySelectorAll('[role=row]').length === 0`, 5000).catch(() => null);
  await shot("empty-folder");
}

async function removing(cdp, shot, ids, t) {
  await click(cdp, line(FOLDERS[2]));
  await hover(cdp, line(FOLDERS[2]));
  await click(cdp, menuOf(FOLDERS[2]));
  await click(cdp, item(t["folders.delete"]));
  await until(cdp, `!!${button(t["folders.delete"])}`);
  await sleep(300);
  await shot("delete");
  await click(cdp, button(t["folders.delete"]));
  await until(cdp, `!${line(FOLDERS[2])}`);
  passed("the profiles of a deleted folder stay, without one", await evaluate(cdp, isIn(ids.slice(1), "")));
  passed("all profiles are shown then", await evaluate(cdp, `document.querySelector('[data-testid=folders] button[aria-current=true]')?.title === ${JSON.stringify(t["folders.all"])}`));
}

/** An error of the service in a message: the copy of a profile that is deleted while its menu is open. */
async function messages(cdp, shot, t) {
  await evaluate(cdp, invoke("profiles_create", { draft: { names: [GONE] } }));
  const gone = await evaluate(cdp, `${invoke("profiles_all")}.then((all) => all.find((p) => p.name === ${JSON.stringify(GONE)}).id)`);
  await click(cdp, `[...document.querySelectorAll('[role=row][data-id="${gone}"] button')].at(-1)`);
  await middle(cdp, item(t["action.clone"]));
  await evaluate(cdp, invoke("profiles_delete", { ids: [gone], force: true }));
  await click(cdp, item(t["action.clone"]));
  const error = `document.querySelector('[data-testid=messages] [data-tone=error]')`;
  await until(cdp, `!!${error}`);
  await hover(cdp, error);
  await sleep(400);
  await shot("error");
  passed("a message stands above the bar of selected profiles", await evaluate(cdp, `(() => {
    const bar = ${one("bulk-move")}?.getBoundingClientRect();
    return !!bar && ${error}.getBoundingClientRect().bottom <= bar.top;
  })()`));
  passed("the text of a message can be selected", await evaluate(cdp, `getComputedStyle(${error}.querySelector('span:not([class])')).userSelect === 'text'`));
  await sleep(13_000);
  passed("a message stays under the pointer", await evaluate(cdp, `!!${error}`));
  // The clipboard of whoever uses this computer stays as it is.
  await evaluate(cdp, "(navigator.clipboard.writeText = async (text) => void (window.copiedText = text), true)");
  await click(cdp, `${error}.querySelector('[data-testid=copy]')`);
  await until(cdp, `${error}.querySelector('[data-testid=copy]').title === ${JSON.stringify(t["service.copied"])}`, 3000);
  passed("a message is copied with its detail", await evaluate(cdp, `[...${error}.querySelectorAll('span:not(:has(*))')].every((span) => window.copiedText.includes(span.textContent))`));
  await click(cdp, `${error}.querySelector('[data-testid=message-close]')`);
  await until(cdp, `!${error}`, 3000);
  passed("a message is closed");
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  const shot = async (name) => shots && writeFileSync(join(shots, `folders-${name}.png`), await screenshot(cdp));
  const t = JSON.parse(readFileSync(join(I18N, `${await evaluate(cdp, "document.documentElement.lang")}.json`), "utf8"));
  await clear(cdp);
  try {
    for (const name of NAMES) await evaluate(cdp, invoke("profiles_create", { draft: { names: [name] } }));
    const ids = await evaluate(cdp, `${invoke("profiles_all")}.then((all) => ${JSON.stringify(NAMES)}.map((name) => all.find((p) => p.name === name).id))`);
    await middle(cdp, row(ids[2]));
    await making(cdp, shot);
    await changing(cdp, shot, t);
    await dragging(cdp, shot, ids);
    await renaming(cdp, ids);
    await moving(cdp, shot, ids, t);
    await removing(cdp, shot, ids, t);
    await messages(cdp, shot, t);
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
