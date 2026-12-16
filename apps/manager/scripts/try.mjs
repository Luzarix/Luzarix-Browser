// Starts the manager against a development service: `lbd` of the service workspace running the fake engine
// (`lb-fake-engine`: no browser window, it answers like an engine), in a data folder and on an API endpoint of its own,
// so an installed Luzarix Browser is never touched. For trying the interface before an engine is installed.
//
//   npm run app:try
//
// The manager is built with its interface inside (as a release is), so no local web server is needed; it is a debug
// build all the same (DevTools on port 9344). The service binaries are built first when needed.

import { spawn, spawnSync } from "node:child_process";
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

console.log("Building lbd, lbctl and the fake engine…");
run("cargo", ["build", "-p", "lbd", "-p", "lbctl", "-p", "lb-fake-engine"], service);
console.log("Building the manager…");
run("npm", ["run", "build"], manager);
run("cargo", ["build", "--features", "tauri/custom-protocol"], crate);

const serviceBin = (name) => join(targetDir(service), "debug", exe(name));
const data = join(process.env.LOCALAPPDATA ?? join(homedir(), "Library", "Application Support"), "Luzarix Browser (try)");
const env = {
  ...process.env,
  LB_DATA_DIR: data,
  LB_API_ENDPOINT: windows ? "\\\\.\\pipe\\luzarix-browser-try" : join(data, "api.sock"),
  LB_LBD: serviceBin("lbd"),
  LB_ENGINE_EXECUTABLE: serviceBin("lb-fake-engine"),
  // No lookups on the internet for the fake profiles.
  LB_GEO_OFFLINE: "1",
};

console.log(`Service data: ${data}`);
console.log(`lbctl against the same service: set LB_API_ENDPOINT=${env.LB_API_ENDPOINT} and LB_DATA_DIR as above.`);
const app = spawn(join(targetDir(crate), "debug", exe("luzarix-browser-manager")), [], { env, stdio: "inherit" });
app.on("exit", (code) => process.exit(code ?? 0));
