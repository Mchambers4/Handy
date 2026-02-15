import { spawn, spawnSync } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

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

if (process.platform === "win32") {
  const scriptDir = dirname(fileURLToPath(import.meta.url));
  const probeScriptPath = resolve(scriptDir, "probe-llama-locks.ps1");
  runWindowsPowershellScript(probeScriptPath);
}

const child = spawn("bunx", ["vitest", ...args], {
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
