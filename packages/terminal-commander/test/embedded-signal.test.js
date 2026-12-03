"use strict";

const assert = require("node:assert/strict");
const { spawn } = require("node:child_process");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { test } = require("node:test");

const PKG_ROOT = path.resolve(__dirname, "..");
const platformPackage = process.platform === "linux"
  ? ({ x64: "linux-x64", arm64: "linux-arm64" })[process.arch]
  : undefined;
const skipSignalTests = platformPackage == null;

async function runCancellation(signal, expectedCode, processGroup) {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "tc-embedded-signal-"));
  const wrapperDir = path.join(tmpDir, "wrapper");
  const packageDir = path.join(wrapperDir, "node_modules", "@terminal-commander", platformPackage);
  const fixtureDir = path.join(packageDir, "bin");
  const fixturePath = path.join(fixtureDir, "terminal-commander");
  const readyPath = path.join(tmpDir, "ready");
  const receivedPath = path.join(tmpDir, "received");
  fs.mkdirSync(fixtureDir, { recursive: true });
  fs.cpSync(path.join(PKG_ROOT, "bin"), path.join(wrapperDir, "bin"), { recursive: true });
  fs.cpSync(path.join(PKG_ROOT, "lib"), path.join(wrapperDir, "lib"), { recursive: true });
  fs.copyFileSync(path.join(PKG_ROOT, "package.json"), path.join(wrapperDir, "package.json"));
  fs.writeFileSync(path.join(packageDir, "package.json"),
    JSON.stringify({ name: `@terminal-commander/${platformPackage}`, version: "0.0.0" }));
  fs.writeFileSync(fixturePath, `#!/usr/bin/env node
const fs = require("node:fs");
fs.writeFileSync(process.env.READY_PATH, String(process.pid));
let handled = false;
for (const signal of ["SIGTERM", "SIGINT"]) {
  process.on(signal, () => {
    if (handled) return;
    handled = true;
    fs.writeFileSync(process.env.RECEIVED_PATH, signal);
    setTimeout(() => process.exit(signal === "SIGTERM" ? 143 : 130), 150);
  });
}
setInterval(() => {}, 1000);
`, "utf8");
  fs.chmodSync(fixturePath, 0o755);

  let launcher;
  let childPid;
  try {
    launcher = spawn(process.execPath, [
      path.join(wrapperDir, "bin", "terminal-commander.js"),
      "code", "run", "--embedded", "-",
    ], {
      cwd: tmpDir,
      detached: processGroup,
      stdio: "ignore",
      env: { ...process.env, READY_PATH: readyPath, RECEIVED_PATH: receivedPath },
    });

    const readyDeadline = Date.now() + 5000;
    while (!fs.existsSync(readyPath) && Date.now() < readyDeadline) {
      await new Promise((resolve) => setTimeout(resolve, 10));
    }
    assert.ok(fs.existsSync(readyPath), "fixture child did not start");
    childPid = Number(fs.readFileSync(readyPath, "utf8"));
    const signalStartedAt = Date.now();
    process.kill(processGroup ? -launcher.pid : launcher.pid, signal);
    const [code, exitSignal] = await new Promise((resolve, reject) => {
      const timeout = setTimeout(() => reject(new Error("launcher did not exit after cancellation")), 5000);
      launcher.once("close", (exitCode, childSignal) => {
        clearTimeout(timeout);
        resolve([exitCode, childSignal]);
      });
    });

    assert.equal(exitSignal, null);
    assert.equal(code, expectedCode);
    assert.equal(fs.readFileSync(receivedPath, "utf8"), signal);
    assert.ok(Date.now() - signalStartedAt >= 100, "launcher exited before the fixture completed cancellation");
    assert.throws(() => process.kill(childPid, 0), { code: "ESRCH" });
  } finally {
    if (launcher && launcher.exitCode === null) {
      try {
        process.kill(processGroup ? -launcher.pid : launcher.pid, "SIGKILL");
      } catch {}
    }
    if (childPid) {
      try {
        process.kill(childPid, "SIGKILL");
      } catch {}
    }
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

test("embedded npm launcher forwards PID-only SIGTERM and waits for child cancellation", { skip: skipSignalTests }, async () => {
  await runCancellation("SIGTERM", 143, false);
});

test("embedded npm launcher forwards process-group SIGINT and waits for child cancellation", { skip: skipSignalTests }, async () => {
  await runCancellation("SIGINT", 130, true);
});
