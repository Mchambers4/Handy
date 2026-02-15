import { existsSync, lstatSync, readFileSync } from "node:fs";
import { spawn, spawnSync } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const keyValue = process.env.TAURI_SIGNING_PRIVATE_KEY;

if (keyValue && existsSync(keyValue)) {
  try {
    if (lstatSync(keyValue).isFile()) {
      process.env.TAURI_SIGNING_PRIVATE_KEY = readFileSync(keyValue, "utf8");
    }
  } catch {
  }
}

const args = process.argv.slice(2);

function runWindowsPowershellScript(scriptPath, scriptArgs = []) {
  const result = spawnSync(
    "powershell",
    [
      "-NoProfile",
      "-ExecutionPolicy",
      "Bypass",
      "-File",
      scriptPath,
      ...scriptArgs,
    ],
    {
      stdio: "inherit",
      env: process.env,
      shell: true,
    },
  );

  if (typeof result.status === "number" && result.status !== 0) {
    process.exit(result.status);
  }
}

if (process.platform === "win32" && args[0] === "dev") {
  const scriptDir = dirname(fileURLToPath(import.meta.url));
  const probeScriptPath = resolve(scriptDir, "probe-llama-locks.ps1");
  const cleanupScriptPath = resolve(scriptDir, "kill-llama-lockers.ps1");

  runWindowsPowershellScript(probeScriptPath);
  runWindowsPowershellScript(cleanupScriptPath);
}

const child = spawn("bunx", ["tauri", ...args], {
  env: process.env,
  stdio: "inherit",
  shell: process.platform === "win32",
});

child.on("exit", (code, signal) => {
  if (signal) {
    process.kill(process.pid, signal);
    return;
  }
  process.exit(code ?? 1);
});
