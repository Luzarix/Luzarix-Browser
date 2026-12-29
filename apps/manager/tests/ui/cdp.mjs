// A small DevTools client for the manager's debug build (port 9344 by default): evaluates code in the window and sends
// keys through the browser's own input pipeline. Never the real mouse.

const PORT = Number(process.env.LUZARIX_BROWSER_MANAGER_DEBUG_PORT ?? 9344);

// For looking at the same screens in another language or size: `LB_UI_LANGUAGE=ru`, `LB_UI_SIZE=960x640`.
const { LB_UI_LANGUAGE: LANGUAGE, LB_UI_SIZE: SIZE } = process.env;

/** Connects to the main window, loaded anew so that nothing a script before left open is in the way, or to the window
 * whose address contains `urlPart` (a live view: `#/live/<id>`). */
export async function connect(urlPart) {
  const targets = await (await fetch(`http://127.0.0.1:${PORT}/json`)).json();
  const page = targets.find((target) => target.type === "page" && (urlPart ? target.url.includes(urlPart) : !target.url.includes("#/live/")));
  if (!page) throw new Error(`no page on the DevTools port ${PORT}: is the manager's debug build running?`);
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.onopen = resolve;
    socket.onerror = reject;
  });
  let next = 1;
  const waiting = new Map();
  socket.onmessage = (message) => {
    const data = JSON.parse(message.data);
    const entry = waiting.get(data.id);
    if (!entry) return;
    waiting.delete(data.id);
    if (data.error) entry.reject(new Error(data.error.message));
    else entry.resolve(data.result);
  };
  const send = (method, params = {}) =>
    new Promise((resolve, reject) => {
      const id = next++;
      waiting.set(id, { resolve, reject });
      socket.send(JSON.stringify({ id, method, params }));
    });
  const cdp = { send, close: () => socket.close() };
  if (!urlPart) {
    if (SIZE) {
      const [width, height] = SIZE.split("x").map(Number);
      await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
    }
    if (LANGUAGE) await evaluate(cdp, `(localStorage.setItem("luzarix-browser-manager.language", ${JSON.stringify(LANGUAGE)}), true)`);
    await evaluate(cdp, "(window.before = true, location.reload(), true)");
    // While the page goes, there is nothing to evaluate in.
    const loaded = () => evaluate(cdp, "!window.before && !!document.querySelector('nav button')").catch(() => false);
    for (let attempt = 0; !(await loaded()); attempt += 1) {
      if (attempt > 150) throw new Error("the main window did not load again");
      await new Promise((resolve) => setTimeout(resolve, 200));
    }
  }
  // The first-run notice of a fresh window would cover the screen the check drives.
  await evaluate(cdp, "(document.querySelector('[data-testid=welcome-ok]')?.click(), true)");
  return cdp;
}

/** Evaluates an expression (a promise is awaited) and returns its value. */
export async function evaluate(cdp, expression) {
  const { result, exceptionDetails } = await cdp.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
  if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
  return result.value;
}

const KEYS = {
  " ": ["Space", 32], Delete: ["Delete", 46], Escape: ["Escape", 27], Enter: ["Enter", 13], F2: ["F2", 113],
  ArrowDown: ["ArrowDown", 40], ArrowRight: ["ArrowRight", 39], a: ["KeyA", 65], n: ["KeyN", 78], f: ["KeyF", 70],
};

/** Presses a key (`" "`, `Delete`, `Escape`, an arrow, a letter), with Ctrl when asked. */
export async function press(cdp, key, { ctrl = false } = {}) {
  const [code, keyCode] = KEYS[key];
  const common = { key, code, windowsVirtualKeyCode: keyCode, modifiers: ctrl ? 2 : 0 };
  await cdp.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...common });
  await cdp.send("Input.dispatchKeyEvent", { type: "keyUp", ...common });
}

/** The middle of the element `expression` finds, once it is there, in the window and at rest: a menu slides in when it
 * opens, and a click at the place an item had on its way would meet another one. */
export async function middle(cdp, expression) {
  await until(cdp, `!!(${expression})`, 10000);
  return evaluate(cdp, `(async () => {
    const place = () => {
      const box = ${expression}?.getBoundingClientRect();
      return box && { x: Math.round(box.left + box.width / 2), y: Math.round(box.top + box.height / 2) };
    };
    ${expression}.scrollIntoView({ block: "nearest" });
    let at = place();
    for (let look = 0; look < 40; look += 1) {
      await new Promise((resolve) => setTimeout(resolve, 40));
      const now = place() ?? at;
      if (now.x === at.x && now.y === at.y) return now;
      at = now;
    }
    return at;
  })()`);
}

const mouse = (cdp, type, at, button = "none") =>
  cdp.send("Input.dispatchMouseEvent", { type, ...at, button, buttons: button === "left" ? 1 : button === "right" ? 2 : 0, clickCount: button === "none" ? 0 : 1 });

/** Moves the window's own pointer onto an element. */
export async function hover(cdp, expression) {
  await mouse(cdp, "mouseMoved", await middle(cdp, expression));
}

/** Clicks an element with the window's own pointer; `ctrl` adds to the selection. */
export async function click(cdp, expression, { button = "left", ctrl = false } = {}) {
  const at = { ...(await middle(cdp, expression)), modifiers: ctrl ? 2 : 0 };
  await mouse(cdp, "mouseMoved", at);
  await mouse(cdp, "mousePressed", at, button);
  await mouse(cdp, "mouseReleased", at, button);
}

/** Drags one element onto another; `held` runs while the button is still down above it. */
export async function drag(cdp, from, to, held) {
  const [start, end] = [await middle(cdp, from), await middle(cdp, to)];
  await mouse(cdp, "mouseMoved", start);
  await mouse(cdp, "mousePressed", start, "left");
  const STEPS = 8;
  for (let step = 1; step <= STEPS; step += 1) {
    const at = { x: start.x + ((end.x - start.x) * step) / STEPS, y: start.y + ((end.y - start.y) * step) / STEPS };
    await mouse(cdp, "mouseMoved", at, "left");
  }
  if (held) await held();
  await mouse(cdp, "mouseReleased", end, "left");
}

/** Types text into the focused control. */
export async function type(cdp, text) {
  await cdp.send("Input.insertText", { text });
}

/** Waits until `expression` is true (checked every 100 ms). */
export async function until(cdp, expression, timeoutMs = 30000) {
  const end = Date.now() + timeoutMs;
  while (Date.now() < end) {
    if (await evaluate(cdp, expression)) return;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error(`timed out waiting for: ${expression}`);
}

/** A PNG of the manager's window, as a data buffer. */
export async function screenshot(cdp) {
  const { data } = await cdp.send("Page.captureScreenshot", { format: "png" });
  return Buffer.from(data, "base64");
}
