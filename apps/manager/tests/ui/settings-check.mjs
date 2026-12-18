// The Settings screen's This computer and About sections in a running debug build, driven over DevTools: the
// recipient code and the data folder are shown, the language choice switches the window between English and Russian
// (and back), and About shows NOTICE with DB-IP's attribution.
//
//   node tests/ui/settings-check.mjs [--shots <folder>]
//
// Needs the manager's debug build with a service (the fake engine is enough).

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { connect, evaluate, screenshot, until } from "./cdp.mjs";

const CODE = `document.querySelector('[data-testid=recipient-code]')?.textContent ?? ""`;
/** Whether a page heading (hidden pages keep theirs) says `text`. */
const HEADING = (text) => `[...document.querySelectorAll('h1')].some((h) => h.textContent === ${JSON.stringify(text)})`;
const CHOOSE = (label) =>
  `([...document.querySelectorAll('[role=radio]')].find((b) => b.textContent === ${JSON.stringify(label)}).click(), true)`;

async function main() {
  const at = process.argv.indexOf("--shots");
  const shots = at > 0 ? process.argv[at + 1] : null;
  if (shots) mkdirSync(shots, { recursive: true });
  const cdp = await connect();
  await evaluate(cdp, `([...document.querySelectorAll('nav button')].find((b) => ['Settings', 'Настройки'].includes(b.getAttribute('aria-label'))).click(), true)`);
  await until(cdp, `/^lbr1/.test(${CODE})`, 15000);
  const before = await evaluate(cdp, `document.documentElement.lang`);
  const other = before === "ru" ? ["English", "Settings"] : ["Русский", "Настройки"];
  await evaluate(cdp, CHOOSE(other[0]));
  await until(cdp, HEADING(other[1]));
  if (shots) writeFileSync(join(shots, "settings.png"), await screenshot(cdp));
  await evaluate(cdp, CHOOSE(before === "ru" ? "Русский" : "English"));
  await until(cdp, `document.documentElement.lang === ${JSON.stringify(before)}`);
  const checks = {
    "the recipient code is shown": /^lbr1/.test(await evaluate(cdp, CODE)),
    "the data folder is shown": await evaluate(cdp, `[...document.querySelectorAll('code')].some((c) => /[\\\\/]/.test(c.textContent))`),
    "the language switches and back": true,
    "About shows NOTICE with DB-IP's attribution": await evaluate(cdp,
      `/DB-IP[\\s\\S]*Creative Commons Attribution 4\\.0/.test(document.querySelector('[data-testid=about-notice]')?.textContent ?? "")`),
  };
  for (const [name, passed] of Object.entries(checks)) console.log(`${passed ? "ok  " : "FAIL"} ${name}`);
  cdp.close();
  process.exit(Object.values(checks).every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
