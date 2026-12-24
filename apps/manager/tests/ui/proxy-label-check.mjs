// The name and tags of a proxy edited on the Proxies screen of a running debug build, driven over DevTools.
//
//   node tests/ui/proxy-label-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service whose engine is the fake one.

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const HOST = "label-check.invalid";
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const PROXY = `${invoke("proxies_all")}.then((list) => list.find((p) => p.host === ${JSON.stringify(HOST)}))`;
const ROW = `[...document.querySelectorAll('[data-testid=proxy-table] [role=row]')].find((row) => row.textContent.includes(${JSON.stringify(HOST)}))`;

const type = (testid, text) => `(() => {
  const box = document.querySelector('[data-testid=${testid}]');
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(box, ${JSON.stringify(text)});
  box.dispatchEvent(new Event('input', {bubbles: true}));
  return true;
})()`;

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  const shot = async (name) => shots && writeFileSync(join(shots, `${name}.png`), await screenshot(cdp));
  if (!(await evaluate(cdp, PROXY))) await evaluate(cdp, invoke("proxies_add", { params: { url: `http://${HOST}:8080` } }));
  await evaluate(cdp, `([...document.querySelectorAll('nav button')][1].click(), true)`);
  await until(cdp, `!!${ROW}`);
  await evaluate(cdp, `(${ROW}.querySelector('button[aria-label="Name and tags"], button[aria-label="Имя и метки"]').click(), true)`);
  await until(cdp, `!!document.querySelector('[data-testid=proxy-name]')`);
  await evaluate(cdp, type("proxy-name", "Office line"));
  await evaluate(cdp, type("proxy-tags", "eu, mobile"));
  await shot("proxy-label");
  await evaluate(cdp, `(document.querySelector('[data-testid=proxy-label-save]').click(), true)`);
  await until(cdp, `!document.querySelector('[data-testid=proxy-name]')`);
  await until(cdp, `${ROW}.textContent.includes("Office line")`);
  await shot("proxies");
  const saved = await evaluate(cdp, PROXY);
  const checks = {
    "the service keeps the name and tags": saved.name === "Office line" && saved.tags.join() === "eu,mobile",
    "every action of the row is inside the window": await evaluate(cdp, `[...${ROW}.querySelectorAll("button")].every((button) => button.getBoundingClientRect().right <= innerWidth)`),
    "the row shows the tags": await evaluate(cdp, `["eu", "mobile"].every((tag) => ${ROW}.textContent.includes(tag))`),
  };
  await evaluate(cdp, invoke("proxies_delete", { ids: [saved.id], detach: true }));
  await evaluate(cdp, `([...document.querySelectorAll('nav button')][0].click(), true)`);
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
