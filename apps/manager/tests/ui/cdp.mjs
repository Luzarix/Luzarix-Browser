// A small DevTools client for the manager's debug build (port 9344 by default): evaluates code in the window and sends
// keys through the browser's own input pipeline. Never the real mouse.

const PORT = Number(process.env.LUZARIX_BROWSER_MANAGER_DEBUG_PORT ?? 9344);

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

const KEYS = { " ": ["Space", 32], Delete: ["Delete", 46], Escape: ["Escape", 27], a: ["KeyA", 65], n: ["KeyN", 78], f: ["KeyF", 70] };

/** Presses a key (`" "`, `Delete`, `Escape`, a letter), with Ctrl when asked. */
export async function press(cdp, key, { ctrl = false } = {}) {
  const [code, keyCode] = KEYS[key];
  const common = { key, code, windowsVirtualKeyCode: keyCode, modifiers: ctrl ? 2 : 0 };
  await cdp.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...common });
  await cdp.send("Input.dispatchKeyEvent", { type: "keyUp", ...common });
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
