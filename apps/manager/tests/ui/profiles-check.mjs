// Checks of the profile screen in the running debug build (`npm run app:try`), driven over DevTools:
//
//   node tests/ui/profiles-check.mjs scroll [px/s]     frame rate while the table scrolls for 5 s at a steady speed
//                                                      (default 3000 px/s, a fast wheel; 0: the whole table in 5 s)
//   node tests/ui/profiles-check.mjs bulk <search>     the profiles a search finds: select all, Space → all running,
//                                                      Space → all stopped (WU-B6-02: 50 at once on the fake engine)
//   node tests/ui/profiles-check.mjs picture <file>    a PNG of the window

import { writeFileSync } from "node:fs";
import { connect, evaluate, press, screenshot, type, until } from "./cdp.mjs";

const TABLE = `document.querySelector('[data-testid="profile-table"]')`;

// Scrolls the table from top to bottom at a steady speed and measures the gaps between frames.
const SCROLL = (speed) => `(async () => {
  const table = ${TABLE};
  if (!table) throw new Error("no profile table on the screen");
  const rows = Number(table.getAttribute("aria-rowcount"));
  const duration = 5000;
  const distance = ${speed} > 0 ? Math.min(${speed} * 5, table.scrollHeight - table.clientHeight) : table.scrollHeight - table.clientHeight;
  const gaps = [];
  table.scrollTop = 0;
  await new Promise((done) => {
    const start = performance.now();
    let last = start;
    const step = (now) => {
      gaps.push(now - last);
      last = now;
      const share = Math.min(1, (now - start) / duration);
      table.scrollTop = distance * share;
      if (share < 1) requestAnimationFrame(step); else done();
    };
    requestAnimationFrame(step);
  });
  gaps.shift();
  gaps.sort((a, b) => a - b);
  const mean = gaps.reduce((sum, gap) => sum + gap, 0) / gaps.length;
  return { rows, px_per_s: Math.round(distance / 5), frames: gaps.length, fps: Math.round(1000 / mean), p95_ms: gaps[Math.floor(gaps.length * 0.95)].toFixed(1),
           max_ms: gaps[gaps.length - 1].toFixed(1), over_25ms: gaps.filter((gap) => gap > 25).length };
})()`;

// Profiles whose name holds `text` and that are in `status`, as the service reports them (through the manager's command).
const COUNT = (text, status) => `window.__TAURI_INTERNALS__.invoke("profiles_all")
  .then((list) => list.filter((p) => p.name.toLowerCase().includes(${JSON.stringify(text.toLowerCase())}) && p.status === "${status}").length)`;

// Rows of the table on the screen whose status is not `status` (rows are virtual: only the visible ones exist).
const OTHER_ROWS = (status) => `[...${TABLE}.querySelectorAll('[role=row][data-status]')]
  .filter((row) => row.dataset.status !== "${status}").length`;

// What a failed check leaves behind, in words: the profiles' statuses, an open dialog, the messages on the screen.
const STATE = `window.__TAURI_INTERNALS__.invoke("profiles_all").then((list) => JSON.stringify({
  statuses: Object.fromEntries([...new Set(list.map((p) => p.status))].map((s) => [s, list.filter((p) => p.status === s).length])),
  selected: document.querySelectorAll('[role=row][aria-selected=true]').length,
  dialog: document.querySelector("[role=dialog]")?.innerText ?? null,
  messages: [...document.querySelectorAll("[role=status], [role=alert]")].map((each) => each.innerText),
}))`;

async function search(cdp, text) {
  await press(cdp, "f", { ctrl: true });
  await evaluate(cdp, `(document.activeElement.select(), true)`);
  await type(cdp, text);
  await evaluate(cdp, `(document.activeElement.blur(), true)`);
}

// Clicks the status filter: 0 all, 1 running (and starting, stopping), 2 stopped.
const STATUS_FILTER = (index) => `(document.querySelectorAll('[data-testid=status-filter] [role=radio]')[${index}].click(), true)`;
const ROW_COUNT = `Number(${TABLE}?.getAttribute("aria-rowcount") ?? 0)`;

// The profiles were created by another program (`lbctl`): the manager asks before it stops them.
const GO_ON = `(() => {
  const button = [...document.querySelectorAll("[role=dialog] button")].find((each) => each.innerText === "Go on");
  button?.click();
  return button !== undefined;
})()`;

// Space on the selection moves every found profile to `status`. Done when the service reports all of them there and
// the window agrees for every row, not only the visible ones (checked through the status filter).
async function flip(cdp, text, shown, status) {
  await press(cdp, " ");
  if (status === "stopped") await until(cdp, GO_ON);
  const started = Date.now();
  await until(cdp, `${COUNT(text, status)}.then((count) => count === ${shown})`, 180000);
  const service = Date.now() - started;
  await evaluate(cdp, STATUS_FILTER(status === "running" ? 1 : 2));
  await until(cdp, `${ROW_COUNT} === ${shown} && ${OTHER_ROWS(status)} === 0`, 10000);
  await evaluate(cdp, STATUS_FILTER(0));
  console.log(`all ${shown} ${status}: service after ${service} ms, window after ${Date.now() - started} ms`);
}

async function bulk(cdp, text) {
  await search(cdp, text);
  const shown = await evaluate(cdp, `Number(${TABLE}?.getAttribute("aria-rowcount") ?? 0)`);
  console.log(`profiles found: ${shown}`);
  await press(cdp, "a", { ctrl: true });
  const running = await evaluate(cdp, COUNT(text, "running"));
  const order = running === 0 ? ["running", "stopped"] : ["stopped", "running", "stopped"];
  for (const status of order) await flip(cdp, text, shown, status);
  await press(cdp, "Escape");
}

const [command, argument] = process.argv.slice(2);
const cdp = await connect();
try {
  if (command === "scroll") console.log(await evaluate(cdp, SCROLL(Number(argument ?? 3000))));
  else if (command === "bulk") await bulk(cdp, argument ?? "");
  else if (command === "picture") writeFileSync(argument ?? "manager.png", await screenshot(cdp));
  else console.log("usage: profiles-check.mjs scroll | bulk <search> | picture <file>");
} catch (error) {
  console.log(await evaluate(cdp, STATE));
  throw error;
} finally {
  cdp.close();
}
