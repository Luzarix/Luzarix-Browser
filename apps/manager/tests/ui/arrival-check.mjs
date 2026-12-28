// The first engine on its way to a service that has none, driven in a running trial with a slow test channel: the
// indicator of the title bar and its details, a cancelled download, a start that fails because the channel cannot be
// reached and says so once with "Try again", profiles that wait in their rows and open by themselves, one that is
// stopped while it waits.
//
//   npm run app:try -- --arriving
//   node tests/ui/arrival-check.mjs [--shots <folder>]
//
// One run for one start of the trial: afterwards the service has its engine.

import { mkdirSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { click, connect, evaluate, hover, screenshot, until } from "./cdp.mjs";

const DATA = process.env.LB_DATA_DIR ?? join(process.env.LOCALAPPDATA ?? "", "Luzarix Browser (try, arriving)");
const CHANNEL = `${DATA}-channel`;
const LIST = join(CHANNEL, "updates.json");
// While this file is there, the archive beside it does not come any further.
const HELD = join(CHANNEL, `${readdirSync(CHANNEL).find((name) => name.endsWith(".zip"))}.stalled`);
const NAMES = ["Shop Berlin", "Shop Munich", "Support Madrid"];

const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const one = (id) => `document.querySelector('[data-testid=${id}]')`;
const standing = (...kinds) => `${JSON.stringify(kinds)}.includes(${one("downloads")}?.dataset.standing)`;
const status = (id) => `document.querySelector('[role=row][data-id="${id}"]')?.dataset.status`;
const startStop = (id) => `document.querySelector('[role=row][data-id="${id}"] > :last-child button')`;
const waits = (id) => `!!document.querySelector('[role=row][data-id="${id}"] [data-testid=waiting-note]')`;
const DETAILS = one("downloads-details");
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

const checks = {};
const passed = (name, value = true) => (checks[name] = value);

async function profiles(cdp) {
  const old = await evaluate(cdp, `${invoke("profiles_all")}.then((all) => all.filter((p) => ${JSON.stringify(NAMES)}.includes(p.name)).map((p) => p.id))`);
  if (old.length > 0) await evaluate(cdp, invoke("profiles_delete", { ids: old, force: true }));
  for (const name of NAMES) await evaluate(cdp, invoke("profiles_create", { draft: { names: [name] } }));
  return evaluate(cdp, `${invoke("profiles_all")}.then((all) => ${JSON.stringify(NAMES)}.map((name) => all.find((p) => p.name === name).id))`);
}

/** The pointer goes away from everything, so that no details are open because of it. */
const away = async (cdp) => {
  await cdp.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 400, y: 5 });
  await until(cdp, `!${DETAILS}`, 5000);
};

async function cancelling(cdp, shot) {
  await until(cdp, standing("engine"), 60000);
  passed("the service fetches its first engine by itself");
  await shot("downloading");
  rmSync(HELD);
  await hover(cdp, one("downloads"));
  await until(cdp, `!!${one("downloads-amount")}`, 5000);
  await sleep(2500);
  await shot("details");
  await click(cdp, one("downloads-cancel"));
  await until(cdp, standing("missing"), 10000);
  passed("a download is cancelled");
  await sleep(300);
  await shot("cancelled");
  await away(cdp);
  passed("the details leave with the pointer, although the button under it is gone");
}

async function failing(cdp, shot, id) {
  renameSync(LIST, `${LIST}.away`);
  try {
    await click(cdp, startStop(id));
    await until(cdp, standing("failed"), 20000);
    await until(cdp, `!!${one("downloads-install")}`, 5000);
    await until(cdp, `${status(id)} === "stopped"`, 5000);
    await sleep(400);
    await shot("failed");
    passed("a download that failed says so once, with its reason", await evaluate(cdp, `document.querySelectorAll('[data-testid=messages] > *').length === 0 && !!${DETAILS}.querySelector('[data-testid=copy]')`));
  } finally {
    renameSync(`${LIST}.away`, LIST);
  }
  await click(cdp, one("downloads-install"));
  await until(cdp, standing("engine"), 20000);
  passed("trying again fetches it");
  await cdp.send("Input.dispatchKeyEvent", { type: "rawKeyDown", key: "Escape", code: "Escape", windowsVirtualKeyCode: 27 });
  await away(cdp);
}

async function waiting(cdp, shot, ids) {
  for (const id of ids) await click(cdp, startStop(id));
  for (const id of ids) await until(cdp, waits(id), 10000);
  passed("profiles started meanwhile wait in their rows", await evaluate(cdp, "document.querySelectorAll('[data-testid=messages] [data-tone=error]').length === 0"));
  await sleep(1500);
  await shot("waiting");
  await click(cdp, startStop(ids[2]));
  await until(cdp, `${status(ids[2])} === "stopped"`, 10000);
  passed("one of them is stopped, the others wait on", await evaluate(cdp, `${waits(ids[0])} && ${waits(ids[1])}`));
  if (await until(cdp, standing("unpacking"), 60000).then(() => true, () => false)) await shot("unpacking");
  await until(cdp, `${status(ids[0])} === "running" && ${status(ids[1])} === "running"`, 60000);
  passed("the waiting profiles open by themselves", await evaluate(cdp, `${status(ids[2])} === "stopped"`));
  await until(cdp, standing("arrived", "rest"), 10000);
  await shot("arrived");
  await until(cdp, standing("rest"), 15000);
  await click(cdp, one("downloads"));
  await until(cdp, `!!${DETAILS}`, 5000);
  await sleep(300);
  await shot("installed");
  passed("then the indicator names the installed engine", await evaluate(cdp, `/\\d+\\.\\d+/.test(${DETAILS}.textContent)`));
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  // However long the window takes to load: the download is on its way when the check comes to it.
  writeFileSync(HELD, "");
  const cdp = await connect();
  const shot = async (name) => shots && writeFileSync(join(shots, `engine-${name}.png`), await screenshot(cdp));
  let ids = [];
  try {
    ids = await profiles(cdp);
    await until(cdp, `!!${startStop(ids[2])}`);
    await cancelling(cdp, shot);
    await failing(cdp, shot, ids[0]);
    await waiting(cdp, shot, ids);
  } catch (error) {
    await shot("stuck");
    throw error;
  } finally {
    rmSync(HELD, { force: true });
    for (const [name, value] of Object.entries(checks)) console.log(`${value ? "ok  " : "FAIL"} ${name}`);
    if (ids.length > 0) await evaluate(cdp, invoke("profiles_delete", { ids, force: true }));
    cdp.close();
  }
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

await main();
