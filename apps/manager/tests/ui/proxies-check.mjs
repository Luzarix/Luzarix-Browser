// The Proxies screen in a running debug build (WU-B6-04), driven over DevTools: 1000 proxies pasted at once with a few
// lines that are not proxies (every rejected line is reported with its number), then a check of the ten proxies a
// search leaves, with its progress shown in place, one proxy pasted whole into the form for a single one and checked
// before it is added, and the test proxies deleted again.
//
//   node tests/ui/proxies-check.mjs [--shots <folder>]
//
// Needs the manager's debug build and a service of its own (the proxies of the test are TEST-NET addresses).

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
const DIALOG = `document.querySelector('[role=dialog]')`;
const TESTID = (id) => `document.querySelector('[data-testid=${id}]')`;
const BAD = [7, 250, 999];

/** 1000 proxies of 198.51.100.0/24 and 203.0.113.0/24 (TEST-NET, never reachable), three lines broken on purpose. */
function lines() {
  return Array.from({ length: 1003 }, (_, index) => {
    if (BAD.includes(index + 1)) return `not a proxy ${index}`;
    const net = index < 500 ? "198.51.100" : "203.0.113";
    return `socks5://check:pw@${net}.${(index % 250) + 1}:${1080 + Math.floor(index / 250)}`;
  }).join("\n");
}

/** Sets a text control's value as typing would (React reads `input` events). */
const FILL = (selector, text) => `(() => {
  const element = ${selector};
  const proto = element instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
  Object.getOwnPropertyDescriptor(proto, 'value').set.call(element, ${JSON.stringify(text)});
  element.dispatchEvent(new Event('input', {bubbles: true}));
  return true;
})()`;

/** Pastes a whole proxy into the address of the form for one, and checks it there; nothing is added. */
async function oneByHand(cdp, shot) {
  await until(cdp, `!!${TESTID("proxy-host")}`);
  await evaluate(cdp, `(() => {
    const data = new DataTransfer();
    data.setData('text', 'http://ann%40home:p%3Aw@203.0.113.77:8000');
    ${TESTID("proxy-host")}.dispatchEvent(new ClipboardEvent('paste', {clipboardData: data, bubbles: true, cancelable: true}));
    return true;
  })()`);
  await until(cdp, `${TESTID("proxy-host")}.value === '203.0.113.77'`);
  const fields = await evaluate(cdp, `['port', 'user', 'password'].map((name) => document.querySelector('[data-testid=proxy-' + name + ']').value)`);
  await evaluate(cdp, `(${TESTID("proxy-check-now")}.click(), true)`);
  await until(cdp, `${TESTID("proxy-check")}.dataset.state === 'done'`, 30000);
  await shot("by-hand");
  return { fields: fields.join(" "), added: (await evaluate(cdp, invoke("proxies_all"))).some((proxy) => proxy.host === "203.0.113.77") };
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  const shot = async (name) => shots && writeFileSync(join(shots, `${name}.png`), await screenshot(cdp));
  const before = (await evaluate(cdp, invoke("proxies_all"))).length;

  await evaluate(cdp, `([...document.querySelectorAll('nav button')].find((b) => ['Proxies', 'Прокси'].includes(b.getAttribute('aria-label'))).click(), true)`);
  await until(cdp, `!!${TESTID("proxies-add")}`);
  await evaluate(cdp, `(${TESTID("proxies-add")}.click(), true)`);
  const single = await oneByHand(cdp, shot);
  await evaluate(cdp, `(${TESTID("proxy-mode")}.querySelectorAll('[role=radio]')[1].click(), true)`);
  await until(cdp, `!!${DIALOG}?.querySelector('textarea')`);
  // The thousand dead proxies are not checked: the check of two of them is measured below.
  await evaluate(cdp, `(${TESTID("check-after")}.click(), true)`);
  await evaluate(cdp, FILL(`${DIALOG}.querySelector('textarea')`, lines()));
  const started = Date.now();
  await evaluate(cdp, `(${TESTID("proxies-import")}.click(), true)`);
  await until(cdp, `!!${TESTID("import-report")}`, 60000);
  const importMs = Date.now() - started;
  const report = await evaluate(cdp, `${TESTID("import-report")}.textContent`);
  await shot("import");
  const after = (await evaluate(cdp, invoke("proxies_all"))).length;
  await evaluate(cdp, `(document.dispatchEvent(new KeyboardEvent('keydown', {key: 'Escape', bubbles: true})), ${DIALOG}?.querySelector('button')?.click(), true)`);
  await until(cdp, `!${DIALOG}`);

  await evaluate(cdp, FILL(TESTID("proxies-search"), "203.0.113.10:"));
  await until(cdp, `document.querySelectorAll('[data-testid=proxy-table] [role=row]').length === 2`);
  const checkStarted = Date.now();
  await evaluate(cdp, `(${TESTID("proxies-check-all")}.click(), true)`);
  await until(cdp, `!!${TESTID("check-progress")}`, 5000);
  await shot("checking");
  await until(cdp, `!${TESTID("check-progress")}`, 120000);
  const checkMs = Date.now() - checkStarted;
  const all = await evaluate(cdp, invoke("proxies_all"));
  const checked = all.filter((p) => p.host === "203.0.113.10" && p.last_check);
  await shot("checked");

  const ours = all.filter((p) => p.host.startsWith("198.51.100.") || p.host.startsWith("203.0.113.")).map((p) => p.id);
  await evaluate(cdp, invoke("proxies_delete", { ids: ours, detach: true }));
  const checks = {
    "a pasted proxy fills the fields": single.fields === "8000 ann@home p:w",
    "a check by hand adds nothing": !single.added,
    "1000 proxies added": after - before === 1000,
    "the three broken lines named": BAD.every((line) => report.includes(String(line))),
    "import within 30 s": importMs < 30000,
    "both searched proxies checked (failed, as TEST-NET)": checked.length === 2 && checked.every((p) => p.last_check.ok === false),
    "the reason: they do not answer": checked.every((p) => p.last_check.reason === "unreachable"),
    "dead proxies known within 15 s": checkMs < 15000,
  };
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  console.log(`import of 1003 lines: ${importMs} ms, check of two dead proxies: ${checkMs} ms`);
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
