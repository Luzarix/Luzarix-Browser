// The first-run notice in a running debug build, driven over DevTools: with its mark cleared the window shows it,
// Understood closes it, and after a reload it stays closed.
//
//   node tests/ui/welcome-check.mjs
//
// Needs the manager's debug build with a service (the fake engine is enough).

import { connect, evaluate, until } from "./cdp.mjs";

const OPEN = `!!document.querySelector('[data-testid=welcome-ok]')`;
const RELOAD = `(location.reload(), true)`;

async function main() {
  const cdp = await connect();
  await evaluate(cdp, `(localStorage.removeItem('luzarix-browser-manager.welcome-seen'), true)`);
  await evaluate(cdp, RELOAD).catch(() => undefined);
  await until(cdp, OPEN, 15000);
  const shown = true;
  await evaluate(cdp, `(document.querySelector('[data-testid=welcome-ok]').click(), true)`);
  await until(cdp, `!${OPEN}`);
  await evaluate(cdp, RELOAD).catch(() => undefined);
  await until(cdp, `document.readyState === 'complete' && !!document.querySelector('nav')`, 15000);
  await new Promise((resolve) => setTimeout(resolve, 1500));
  const checks = { "a fresh window shows the notice": shown, "once read it stays closed": !(await evaluate(cdp, OPEN)) };
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
