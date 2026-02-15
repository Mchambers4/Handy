import { existsSync, lstatSync, readFileSync } from "node:fs";
import { spawn } from "node:child_process";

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
