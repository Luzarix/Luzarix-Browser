// Starts the manager against a development service: `lbd` of the service workspace running the fake engine
// (`lb-fake-engine`: no browser window, it answers like an engine), in a data folder and on an API endpoint of its own,
// so an installed Luzarix Browser is never touched. For trying the interface before an engine is installed.
//
//   npm run app:try
//   npm run app:try -- --engine <folder of an unpacked engine package>/chrome.exe
//
//   npm run app:try -- --arriving
//
// With --engine the profiles run on that real engine (its version is read from the `<version>.manifest` beside it),
// in a data folder and on an endpoint of their own, apart from the fake engine's profiles.
// With --arriving the service begins without an engine, and one comes slowly from a test channel, every time anew
// (`service/tests/lb-fake-engine/tests/arriving_engine.rs`): for looking at the download and at profiles that wait.
//
// The manager is built with its interface inside (as a release is), so no local web server is needed; it is a debug
// build all the same (DevTools on port 9344). The service binaries are built first when needed.

import { spawn, spawnSync } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const manager = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const crate = join(manager, "src-tauri");
const service = resolve(manager, "../../service");
const windows = process.platform === "win32";
const exe = (name) => (windows ? `${name}.exe` : name);

function run(command, args, cwd) {
  const result = spawnSync(command, args, { cwd, stdio: "inherit", shell: windows });
  if (result.status !== 0) process.exit(result.status ?? 1);
}

function targetDir(cwd) {
  const result = spawnSync("cargo", ["metadata", "--format-version", "1", "--no-deps"], {
    cwd,
    encoding: "utf8",
    shell: windows,
    maxBuffer: 64 * 1024 * 1024,
  });
  if (result.status !== 0) throw new Error(`cargo metadata failed:\n${result.stderr}`);
  return JSON.parse(result.stdout).target_directory;
}

// --engine <chrome.exe>: a real engine instead of the fake one.
function realEngine() {
  const at = process.argv.indexOf("--engine");
  if (at < 0) return null;
  const executable = resolve(process.argv[at + 1] ?? "");
  if (!existsSync(executable)) {
    console.error(`No engine at ${executable}`);
    process.exit(1);
  }
  const manifest = readdirSync(dirname(executable)).find((name) => /^\d+\.\d+\.\d+\.\d+\.manifest$/.test(name));
  if (!manifest) {
    console.error(`No <version>.manifest beside ${executable}: is it an engine package?`);
    process.exit(1);
  }
  return { executable, version: manifest.replace(/\.manifest$/, "") };
}

const arriving = process.argv.includes("--arriving");
const ARRIVING_TEST = ["test", "-p", "lb-fake-engine", "--test", "arriving_engine"];

/** The service whose engine arrives; it is ready once it says so. */
async function startArriving(env) {
  const child = spawn("cargo", [...ARRIVING_TEST, "--", "--ignored", "--nocapture"], { cwd: service, env, stdio: ["ignore", "pipe", "inherit"], shell: windows });
  await new Promise((ready, gone) => {
    child.stdout.on("data", (text) => String(text).includes("ready") && ready());
    child.on("exit", (code) => gone(new Error(`the service ended (${code})`)));
  });
}

const engine = realEngine();
console.log(engine ? `Building lbd and lbctl (engine ${engine.version})…` : "Building lbd, lbctl and the fake engine…");
run("cargo", ["build", "-p", "lbd", "-p", "lbctl", ...(engine ? [] : ["-p", "lb-fake-engine"])], service);
if (arriving) run("cargo", [...ARRIVING_TEST, "--no-run"], service);
console.log("Building the manager…");
run("npm", ["run", "build"], manager);
run("cargo", ["build", "--features", "tauri/custom-protocol"], crate);

const serviceBin = (name) => join(targetDir(service), "debug", exe(name));
const folder = engine ? "Luzarix Browser (try, engine)" : arriving ? "Luzarix Browser (try, arriving)" : "Luzarix Browser (try)";
const data = join(process.env.LOCALAPPDATA ?? join(homedir(), "Library", "Application Support"), folder);
const pipe = engine ? "luzarix-browser-try-engine" : arriving ? "luzarix-browser-try-arriving" : "luzarix-browser-try";
const env = {
  ...process.env,
  LB_DATA_DIR: data,
  LB_API_ENDPOINT: windows ? `\\\\.\\pipe\\${pipe}` : join(data, "api.sock"),
  LB_LBD: serviceBin("lbd"),
  ...(engine
    ? { LB_ENGINE_EXECUTABLE: engine.executable, LB_ENGINE_VERSION: engine.version }
    : // No lookups on the internet for the fake profiles.
      { LB_GEO_OFFLINE: "1", ...(arriving ? {} : { LB_ENGINE_EXECUTABLE: serviceBin("lb-fake-engine") }) }),
};

console.log(`Service data: ${data}`);
console.log(`lbctl against the same service: set LB_API_ENDPOINT=${env.LB_API_ENDPOINT} and LB_DATA_DIR as above.`);
if (arriving) await startArriving(env);
const app = spawn(join(targetDir(crate), "debug", exe("luzarix-browser-manager")), [], { env, stdio: "inherit" });
app.on("exit", (code) => {
  if (arriving) spawnSync(serviceBin("lbctl"), ["--no-start", "service", "shutdown", "--stop-profiles"], { env, stdio: "inherit" });
  process.exit(code ?? 0);
});
