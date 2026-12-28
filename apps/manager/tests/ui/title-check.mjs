// The title bar in a running debug build: the window follows a drag by its name and by the bare bar, and stays where it
// is when the drag begins on a button.
//
//   node tests/ui/title-check.mjs
//
// It takes the computer's own mouse, so it runs only on a GitHub runner (`CI` is set there).

import { execFileSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { connect, evaluate, middle } from "./cdp.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const BY = { right: 120, down: 60 };
const NAME = `[...document.querySelectorAll('header[data-tauri-drag-region] span')].find((part) => part.textContent.trim() === 'Luzarix Browser')`;
const NAVIGATION = `document.querySelector('nav button')`;
const place = (cdp) => evaluate(cdp, "({ x: screenX, y: screenY, scale: devicePixelRatio })");

/** How far the window went when the mouse was dragged from `point` of its page. */
async function moved(cdp, point) {
  const before = await place(cdp);
  const pixels = (value) => String(Math.round(value * before.scale));
  execFileSync("powershell", ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", join(HERE, "drag-mouse.ps1"),
    "-X", pixels(before.x + point.x), "-Y", pixels(before.y + point.y), "-Right", pixels(BY.right), "-Down", pixels(BY.down)], { stdio: "inherit" });
  const after = await place(cdp);
  return { right: after.x - before.x, down: after.y - before.y };
}

const near = (way, wanted) => Math.abs(way.right - wanted.right) <= 12 && Math.abs(way.down - wanted.down) <= 12;

async function main() {
  if (!process.env.CI) {
    console.log("skipped: it would take the mouse of this computer");
    return;
  }
  const cdp = await connect();
  const name = await middle(cdp, NAME);
  const width = await evaluate(cdp, "innerWidth");
  const ways = {
    "by its name": [await moved(cdp, name), BY],
    "by the bare bar": [await moved(cdp, { x: width / 2, y: name.y }), BY],
    "not by a button": [await moved(cdp, await middle(cdp, NAVIGATION)), { right: 0, down: 0 }],
  };
  const passed = Object.entries(ways).map(([way, [seen, wanted]]) => {
    console.log(`${near(seen, wanted) ? "ok  " : "FAIL"} the window is dragged ${way} (${seen.right}, ${seen.down})`);
    return near(seen, wanted);
  });
  cdp.close();
  process.exit(passed.every(Boolean) ? 0 : 1);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
