import { spawn } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const scriptDir = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(scriptDir, "..");
const srcTauriDir = resolve(repoRoot, "src-tauri");

const child = spawn(
  "cargo",
  ["run", "--no-default-features", "--features", "internal-llm", "--color", "always", "--"],
  {
    cwd: srcTauriDir,
    stdio: "inherit",
    shell: process.platform === "win32",
    env: {
      ...process.env,
      HANDY_EXPORT_BINDINGS: "1",
      HANDY_EXPORT_BINDINGS_ONLY: "1",
    },
  },
);

child.on("exit", (code, signal) => {
  if (signal) {
    process.kill(process.pid, signal);
    return;
  }
  process.exit(code ?? 1);
});
