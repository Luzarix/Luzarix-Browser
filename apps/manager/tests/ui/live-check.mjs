// The live view in a running debug build, driven over DevTools and window messages (never the real mouse): a running
// profile's live window opens, attaches its page's frames without an error, and a click and a key posted to its
// native screen window reach the fake engine as raw input calls; a new tab appears in its tabs.
//
//   node tests/ui/live-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service whose engine is the fake one, and python for the input echo.

import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const NAME = "Live check";
const HERE = dirname(fileURLToPath(import.meta.url));
const invoke = (command, args = {}) => `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;

async function runningProfile(cdp) {
  const find = `${invoke("profiles_all")}.then((list) => list.find((p) => p.name === ${JSON.stringify(NAME)})?.id ?? null)`;
  if (!(await evaluate(cdp, find))) await evaluate(cdp, invoke("profiles_create", { draft: { names: [NAME] } }));
  const id = await evaluate(cdp, find);
  await evaluate(cdp, invoke("profiles_start", { ids: [id], confirm_errors: true, window_mode: "offscreen" }));
  await until(cdp, `${invoke("profile_get", { id })}.then((info) => info.status === "running")`, 30000);
  return id;
}

async function liveWindow(id) {
  for (let attempt = 0; attempt < 40; attempt += 1) {
    try {
      return await connect(`#/live/${id}`);
    } catch {
      await new Promise((resolve) => setTimeout(resolve, 250));
    }
  }
  throw new Error("the live window did not open");
}

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const main = await connect();
  const id = await runningProfile(main);
  await evaluate(main, invoke("live_open", { id, name: NAME }));
  const live = await liveWindow(id);
  await until(live, `!!document.querySelector('[data-testid=live-slot]')`);
  await new Promise((resolve) => setTimeout(resolve, 2500));
  const failed = await evaluate(live, `document.querySelector('[data-testid=live-slot]').textContent`);
  const tabs = `document.querySelectorAll('[data-testid=live-tab]').length`;
  const before = await evaluate(live, tabs);
  await evaluate(main, invoke("live_page_open", { id }));
  const opened = await until(live, `${tabs} === ${before + 1}`, 5000).then(() => true, () => false);
  if (shots) writeFileSync(join(shots, "live.png"), await screenshot(live));
  execFileSync("powershell", ["-NoProfile", "-File", join(HERE, "post-input.ps1"), "-Title", NAME], { stdio: "pipe" });
  await new Promise((resolve) => setTimeout(resolve, 1500));
  const inputs = JSON.parse(execFileSync("python", [join(HERE, "fake_inputs.py"), id], { encoding: "utf-8" }));
  const methods = inputs.map((entry) => `${entry.method}${entry.params?.raw ? ":raw" : ""}`);
  const checks = {
    "the live window attaches the page without an error": failed.trim() === "",
    "a tab opened elsewhere appears in the window": before >= 1 && opened,
    "a click reaches the page as raw mouse input": methods.filter((method) => method === "input.mouse:raw").length >= 2,
    "a key reaches the page as its physical code": inputs.some((entry) => entry.method === "input.key" && entry.params?.event?.code === "KeyA"),
  };
  await evaluate(main, invoke("profiles_stop", { ids: [id], force: false }));
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  if (!Object.values(checks).every(Boolean)) console.log(JSON.stringify(methods));
  // An open live window would cover the main one, and a covered window draws nothing.
  await evaluate(live, `(window.__TAURI_INTERNALS__.invoke("plugin:window|close"), true)`);
  main.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
