// The thumbnail grid in a running debug build, driven over DevTools: the Screens view shows the running profiles with
// live pictures of their pages at about one a second, reads only the cards on screen, and releases everything when the
// view is left.
//
//   node tests/ui/screens-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service whose engine is the fake one.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const PREFIX = "Screens check";
const COUNT = 14;
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const CARDS = `[...document.querySelectorAll('[data-testid=screens-grid] article')]`;
const FRAMES = `${CARDS}.map((card) => ({ id: card.dataset.id, frame: Number(card.querySelector('canvas').dataset.frame ?? 0),
  shown: card.getBoundingClientRect().top < innerHeight && card.querySelector('canvas').getBoundingClientRect().bottom > document.querySelector('[data-testid=screens-grid]').getBoundingClientRect().top }))`;
/** The search box, the switches and the filter of the toolbar, none over another. */
const APART = `(() => {
  const parts = [...document.querySelectorAll("[data-testid=view-choice], [data-testid=status-filter]"), document.querySelector("[data-testid=profiles-search]")];
  const boxes = parts.map((part) => part.getBoundingClientRect());
  return boxes.every((a, at) => boxes.slice(at + 1).every((b) => a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top));
})()`;
/** How many of `ids` have an open delivery (a picture answers only then). */
const open = (ids) => `Promise.all(${JSON.stringify(ids)}.map((id) => ${invoke("thumb_picture", { id: "@", seen: 0 }).replace('"@"', "id")})).then((all) => all.filter((bytes) => bytes.byteLength > 0).length)`;
const view = (name) => `([...document.querySelectorAll('[role=radio]')].find((r) => ${name}.test(r.textContent)).click(), true)`;

async function runningProfiles(cdp) {
  const list = `${invoke("profiles_all")}.then((all) => all.filter((p) => p.name.startsWith(${JSON.stringify(PREFIX)})).map((p) => p.id))`;
  const have = await evaluate(cdp, list);
  const names = Array.from({ length: COUNT }, (_, at) => `${PREFIX} ${at + 1}`).slice(have.length);
  if (names.length > 0) await evaluate(cdp, invoke("profiles_create", { draft: { names } }));
  const ids = await evaluate(cdp, list);
  await evaluate(cdp, invoke("profiles_start", { ids, confirm_errors: true, window_mode: "offscreen" }));
  await until(cdp, `${invoke("profiles_all")}.then((all) => all.filter((p) => p.status === "running").length >= ${COUNT})`, 60000);
  return ids;
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  const ids = await runningProfiles(cdp);
  const checks = {};
  await evaluate(cdp, view("/^(Screens|Экраны)$/"));
  await until(cdp, `${CARDS}.length >= ${COUNT}`);
  await sleep(4000);
  const before = await evaluate(cdp, FRAMES);
  await sleep(4000);
  const after = await evaluate(cdp, FRAMES);
  const shown = after.filter((card) => card.shown);
  const hidden = after.filter((card) => !card.shown);
  const rates = shown.map((card) => card.frame - before.find((old) => old.id === card.id).frame);
  checks["every card on screen has a picture"] = shown.length > 0 && shown.every((card) => card.frame > 0);
  checks["pictures come about once a second"] = rates.every((rate) => rate >= 2 && rate <= 6);
  checks["cards below the fold are not read"] = hidden.length > 0 && hidden.every((card) => card.frame === 0);
  checks["only cards on screen hold a delivery"] = (await evaluate(cdp, open(hidden.map((card) => card.id)))) === 0;
  checks["an address under the picture"] = (await evaluate(cdp, `${CARDS}[0].querySelector('[data-testid=screen-address]').textContent.trim()`)) !== "";
  checks["the parts of the toolbar do not cover each other"] = await evaluate(cdp, APART);
  if (shots) writeFileSync(join(shots, "screens.png"), await screenshot(cdp));
  await evaluate(cdp, `(document.querySelector('[data-testid=screens-grid]').scrollTo(0, 1e6), true)`);
  await sleep(2500);
  const scrolled = await evaluate(cdp, FRAMES);
  // Cards between the first screen and the last one were passed too quickly to be read.
  const arrived = scrolled.filter((card) => card.shown && hidden.some((old) => old.id === card.id));
  checks["scrolled-to cards get pictures"] = arrived.length > 0 && arrived.every((card) => card.frame > 0);
  checks["scrolled-away cards are released"] = (await evaluate(cdp, open([after[0].id]))) === 0;
  await evaluate(cdp, view("/^(Table|Таблица)$/"));
  await sleep(1500);
  checks["leaving the view releases every delivery"] = (await evaluate(cdp, open(ids))) === 0;
  await evaluate(cdp, view("/^(Screens|Экраны)$/"));
  await sleep(2500);
  await evaluate(cdp, `([...document.querySelectorAll('nav button')][3].click(), true)`);
  await sleep(1500);
  checks["another screen releases every delivery"] = (await evaluate(cdp, open(ids))) === 0;
  await evaluate(cdp, `([...document.querySelectorAll('nav button')][0].click(), true)`);
  await evaluate(cdp, view("/^(Table|Таблица)$/"));
  await evaluate(cdp, invoke("profiles_stop", { ids, force: false }));
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  if (!Object.values(checks).every(Boolean)) console.log(JSON.stringify({ before, after, scrolled }));
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
