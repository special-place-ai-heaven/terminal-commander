// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright 2026 The Terminal Commander Authors
//
// fix/harness-windows-shell-false (FIX 1): `terminal-commander update` MUST
// re-register harnesses after a SUCCESSFUL npm upgrade, and MUST NOT do so when
// the npm upgrade fails.
//
// WHY: the npm update lands a NEW package version on disk; the running process is
// still the OLD launcher. Harness configs may still point at a stale / bare
// command (the bare `terminal-commander-mcp` is ENOENT-fatal on Windows under MCP
// shell:false). So after a clean upgrade `runUpdate` must spawn the FRESHLY
// INSTALLED launcher's `setup harness` (in a NEW process) to rewrite every
// harness config to the new absolute exe path. On npm failure it must NOT
// re-register (nothing new was installed) and must propagate the npm exit code.
//
// HOW: we run `bin/terminal-commander.js update` in a subprocess under a
// `--require` preload that (a) forces a non-win32 platform so the win32 preflight
// is skipped and the flow is deterministic, and (b) monkey-patches
// child_process.spawn to RECORD every spawn argv and synthesize a fake child
// whose exit code we control via env (no real npm, no real setup). The preload
// writes the recorded spawns to a JSON file we then assert on.

"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const path = require("node:path");
const fs = require("node:fs");
const os = require("node:os");

const PKG_ROOT = path.resolve(__dirname, "..");
const BIN_DIR = path.join(PKG_ROOT, "bin");
const UPDATE_SHIM = path.join(BIN_DIR, "terminal-commander.js");

// Build a --require preload that forces platform=linux, fakes child_process
// .spawn, and records each spawn's {command,args} to recordPath. The first
// spawn (npm) exits with NPM_EXIT_CODE; any later spawn (setup harness) exits 0.
function makeSpawnRecorder(tmpDir, recordPath) {
  const injector = path.join(tmpDir, "spawn-recorder.js");
  const body = `
"use strict";
Object.defineProperty(process, "platform", { value: "linux" });
if (process.env.__TEST_TTY__ === "1") {
  Object.defineProperty(process.stdin, "isTTY", { value: true });
  Object.defineProperty(process.stdout, "isTTY", { value: true });
}
const cp = require("child_process");
const fs = require("fs");
const recordPath = ${JSON.stringify(recordPath)};
const npmExit = Number(process.env.__TEST_NPM_EXIT__ || "0");
let spawnCount = 0;
const { EventEmitter } = require("events");

function record(command, args, stdio) {
  let list = [];
  try { list = JSON.parse(fs.readFileSync(recordPath, "utf8")); } catch (_e) { list = []; }
  list.push({ command: String(command), args: (args || []).map(String), stdio });
  fs.writeFileSync(recordPath, JSON.stringify(list), "utf8");
}

// The launcher asks npm for its global root (\`npm root -g\`); answer from
// __TEST_NPM_ROOT__, or fail like an npm that cannot answer.
cp.execFileSync = function patchedExecFileSync(_command, args) {
  const a = (args || []).map(String);
  if (a.includes("root") && a.includes("-g") && process.env.__TEST_NPM_ROOT__) {
    return process.env.__TEST_NPM_ROOT__ + "\\n";
  }
  throw new Error("npm root -g unavailable in this test");
};

const realSpawn = cp.spawn;
cp.spawn = function patchedSpawn(command, args, opts) {
  record(command, args, opts?.stdio);
  spawnCount += 1;
  const isFirst = spawnCount === 1;
  const child = new EventEmitter();
  child.pid = 4242;
  child.kill = () => {};
  // First spawn is the npm upgrade -> use the controlled npm exit code.
  // Any later spawn (the setup-harness re-register) -> exit 0.
  const code = isFirst ? npmExit : 0;
  setImmediate(() => child.emit("exit", code, null));
  return child;
};
`;
  fs.writeFileSync(injector, body, "utf8");
  return injector;
}

// Create a fake freshly-installed global launcher entry so globalLauncherEntry()
// resolves (<prefix>/lib/node_modules/terminal-commander/bin/terminal-commander.js
// on non-win32). The file content is irrelevant: spawn is mocked, it never runs.
function makeFakeGlobalLauncher(prefixDir) {
  const entry = path.join(
    prefixDir,
    "lib",
    "node_modules",
    "terminal-commander",
    "bin",
    "terminal-commander.js",
  );
  fs.mkdirSync(path.dirname(entry), { recursive: true });
  fs.writeFileSync(entry, "// fake launcher (never executed; spawn is mocked)\n", "utf8");
  return entry;
}

function runUpdate(npmExitCode) {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "tc-update-"));
  try {
    const recordPath = path.join(tmpDir, "spawns.json");
    fs.writeFileSync(recordPath, "[]", "utf8");
    const injector = makeSpawnRecorder(tmpDir, recordPath);
    const prefixDir = path.join(tmpDir, "global-prefix");
    const fakeEntry = makeFakeGlobalLauncher(prefixDir);

    const env = {
      ...process.env,
      __TEST_NPM_EXIT__: String(npmExitCode),
      __TEST_NPM_ROOT__: path.join(prefixDir, "lib", "node_modules"),
    };

    const result = spawnSync(
      process.execPath,
      ["--require", injector, UPDATE_SHIM, "update"],
      {
        encoding: "utf8",
        timeout: 20_000,
        stdio: ["ignore", "pipe", "pipe"],
        shell: false,
        env,
      },
    );

    let spawns = [];
    try {
      spawns = JSON.parse(fs.readFileSync(recordPath, "utf8"));
    } catch (_e) {
      spawns = [];
    }
    return { result, spawns, fakeEntry };
  } finally {
    try {
      fs.rmSync(tmpDir, { recursive: true, force: true });
    } catch (_e) {
      /* ignore */
    }
  }
}

function isSetupHarnessSpawn(s) {
  // The re-register spawn is `node <entry> setup harness`. We detect it by the
  // ["setup","harness"] argv suffix (the command is process.execPath; the entry
  // is the fake global launcher path).
  const a = s.args || [];
  for (let i = 0; i + 1 < a.length; i += 1) {
    if (a[i] === "setup" && a[i + 1] === "harness") return true;
  }
  return false;
}

test("update re-registers harnesses (spawns `setup harness`) after a SUCCESSFUL npm upgrade", () => {
  const { result, spawns, fakeEntry } = runUpdate(0);
  assert.equal(result.signal, null, `update must not be killed; stderr=${result.stderr}`);
  assert.equal(result.status, 0, `successful update must exit 0; stderr=${result.stderr}`);

  const setupSpawn = spawns.find(isSetupHarnessSpawn);
  assert.ok(
    setupSpawn,
    `expected a 'setup harness' re-register spawn after a clean upgrade; recorded spawns=${JSON.stringify(spawns)}`,
  );
  // It must spawn node + the freshly-installed global launcher entry, not in-process.
  assert.equal(setupSpawn.command, process.execPath);
  assert.ok(
    setupSpawn.args.includes(fakeEntry),
    `re-register must target the freshly-installed launcher entry ${fakeEntry}; args=${JSON.stringify(setupSpawn.args)}`,
  );
});

test("update does NOT re-register harnesses when the npm upgrade FAILS, and propagates the failure code", () => {
  const { result, spawns } = runUpdate(7);
  // The npm failure code must propagate; the update must be marked failed.
  assert.equal(result.signal, null);
  assert.equal(result.status, 7, `failed npm upgrade must propagate its exit code; stderr=${result.stderr}`);

  const setupSpawn = spawns.find(isSetupHarnessSpawn);
  assert.equal(
    setupSpawn,
    undefined,
    `a failed upgrade must NOT spawn 'setup harness'; recorded spawns=${JSON.stringify(spawns)}`,
  );
});

test("bin/terminal-commander.js wires the re-register into the npm-success branch (static guard)", () => {
  // Structural backstop for the behavioral tests above: the code==0 branch of the
  // npm child's exit handler must invoke reregisterHarnesses, which must spawn
  // `setup harness` with the freshly-installed launcher (never an in-process call).
  const src = fs.readFileSync(UPDATE_SHIM, "utf8");
  assert.match(
    src,
    /if\s*\(\s*code === 0\s*\)\s*\{[\s\S]*?reregisterHarnesses\s*\(/,
    "the npm-success (code===0) branch must call reregisterHarnesses",
  );
  assert.match(
    src,
    /\["setup", "harness"[\s\S]{0,80}spawn\(\s*process\.execPath\s*,\s*\[\s*entry\s*,\s*\.\.\.setupArgs\s*\]/,
    "reregisterHarnesses must spawn `node <entry> setup harness` (new process, new binary)",
  );
});

// Run `update` with no npm environment variables (as when typed in a shell) and
// the given answer to `npm root -g`; returns the result and recorded spawns.
function runUpdateWithNpmRoot(npmRoot, extraArgs = [], input) {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "tc-update-root-"));
  try {
    const recordPath = path.join(tmpDir, "spawns.json");
    fs.writeFileSync(recordPath, "[]", "utf8");
    const injector = makeSpawnRecorder(tmpDir, recordPath);
    const baseEnv = input === undefined ? process.env : { SystemRoot: process.env.SystemRoot, __TEST_TTY__: "1" };
    const env = { ...baseEnv, __TEST_NPM_EXIT__: "0" };
    for (const key of Object.keys(env)) {
      if (/^npm_config_prefix$|^PREFIX$|^__TEST_NPM_ROOT__$/i.test(key)) delete env[key];
    }
    let fakeEntry = null;
    if (npmRoot === "custom") {
      // A custom global prefix such as ~/.npm-global: npm reports its own root.
      const root = path.join(tmpDir, "custom-prefix", "node_modules");
      fakeEntry = path.join(root, "terminal-commander", "bin", "terminal-commander.js");
      fs.mkdirSync(path.dirname(fakeEntry), { recursive: true });
      fs.writeFileSync(fakeEntry, "// fake launcher (never executed; spawn is mocked)\n", "utf8");
      env.__TEST_NPM_ROOT__ = root;
    }
    const result = spawnSync(process.execPath, ["--require", injector, UPDATE_SHIM, "update", ...extraArgs], {
      encoding: "utf8",
      timeout: 30_000,
      stdio: [input === undefined ? "ignore" : "pipe", "pipe", "pipe"],
      input,
      shell: false,
      env,
    });
    const spawns = JSON.parse(fs.readFileSync(recordPath, "utf8"));
    return { result, spawns, fakeEntry };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

test("update re-runs setup with the launcher in npm's own global root (custom prefix, no npm env)", () => {
  // `terminal-commander update` is normally typed in a shell, so npm_config_prefix
  // / PREFIX are unset, and with a custom prefix (~/.npm-global) the node folder
  // is the wrong place. The old lookup guessed from those and printed "could not
  // locate the new launcher" after every successful update. npm installed the
  // package, so npm's `root -g` is the one right answer.
  const { result, spawns, fakeEntry } = runUpdateWithNpmRoot("custom");
  assert.equal(result.status, 0, `stderr=${result.stderr}`);
  assert.equal(result.stderr.includes("harness setup was not re-run"), false, result.stderr);
  const setupSpawn = spawns.find(isSetupHarnessSpawn);
  assert.ok(setupSpawn, `expected a 'setup harness' spawn; spawns=${JSON.stringify(spawns)}`);
  assert.equal(setupSpawn.args[0], fakeEntry);
});

// Install a copy of this package (bin, lib, package.json) at
// <tmp>/old/node_modules/terminal-commander and run ITS `update`, with npm's
// global root answered as `npmRoot(tmpDir, oldModules)`.
function runUpdateFromInstalledCopy(npmRoot) {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "tc-update-stale-"));
  try {
    const oldModules = path.join(tmpDir, "old", "node_modules");
    const oldRoot = path.join(oldModules, "terminal-commander");
    for (const part of ["bin", "lib", "package.json"]) {
      fs.cpSync(path.join(PKG_ROOT, part), path.join(oldRoot, part), { recursive: true });
    }
    const recordPath = path.join(tmpDir, "spawns.json");
    fs.writeFileSync(recordPath, "[]", "utf8");
    const injector = makeSpawnRecorder(tmpDir, recordPath);
    const root = npmRoot(tmpDir, oldModules);
    const env = { ...process.env, __TEST_NPM_EXIT__: "0", __TEST_NPM_ROOT__: root };
    const result = spawnSync(
      process.execPath,
      ["--require", injector, path.join(oldRoot, "bin", "terminal-commander.js"), "update"],
      { encoding: "utf8", timeout: 30_000, stdio: ["ignore", "pipe", "pipe"], shell: false, env },
    );
    return {
      result,
      oldRoot: fs.realpathSync(oldRoot),
      oldPrefix: fs.realpathSync(path.join(tmpDir, "old")),
    };
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

test("update warns when the launcher that ran is a stale copy, not the one npm updated", () => {
  let newRoot = null;
  const { result, oldRoot, oldPrefix } = runUpdateFromInstalledCopy((tmpDir) => {
    const modules = path.join(tmpDir, "new", "lib", "node_modules");
    const entry = makeFakeGlobalLauncher(path.join(tmpDir, "new"));
    fs.writeFileSync(
      path.join(path.dirname(path.dirname(entry)), "package.json"),
      JSON.stringify({ name: "terminal-commander", version: "99.0.0" }),
      "utf8",
    );
    newRoot = fs.realpathSync(path.join(modules, "terminal-commander"));
    return modules;
  });
  const pkgVersion = JSON.parse(fs.readFileSync(path.join(PKG_ROOT, "package.json"), "utf8")).version;
  assert.equal(result.status, 0, `a stale launcher must not fail the update; stderr=${result.stderr}`);
  assert.ok(result.stderr.includes(`${pkgVersion} at ${oldRoot}`), result.stderr);
  assert.ok(result.stderr.includes(`99.0.0 at ${newRoot}`), result.stderr);
  assert.ok(
    result.stderr.includes(`npm uninstall -g terminal-commander --prefix "${oldPrefix}"`),
    result.stderr,
  );
  assert.equal(result.stderr.includes("harness setup was not re-run"), false, result.stderr);
});

test("update does not warn when the launcher that ran is the one npm updated", () => {
  const { result } = runUpdateFromInstalledCopy((_tmpDir, oldModules) => oldModules);
  assert.equal(result.status, 0, `stderr=${result.stderr}`);
  assert.equal(result.stderr.includes("npm uninstall"), false, result.stderr);
  assert.equal(result.stderr.includes("warning"), false, result.stderr);
});

test("update says plainly why setup was not re-run when npm cannot report its root", () => {
  const { result, spawns } = runUpdateWithNpmRoot(null);
  assert.equal(result.status, 0, "a successful install must not turn into a failure");
  assert.match(result.stderr, /harness setup was not re-run \(`npm root -g` did not answer\)/);
  assert.equal(spawns.find(isSetupHarnessSpawn), undefined);
});

test("update --surface full passes the surface and --force to setup harness", () => {
  const { result, spawns } = runUpdateWithNpmRoot("custom", ["--surface", "full"], "\n");
  assert.equal(result.status, 0, `stderr=${result.stderr}`);
  const setupSpawn = spawns.find(isSetupHarnessSpawn);
  assert.ok(setupSpawn, `expected a 'setup harness' spawn; spawns=${JSON.stringify(spawns)}`);
  assert.deepEqual(setupSpawn.args.slice(1), ["setup", "harness", "--surface", "full", "--force"]);
  assert.doesNotMatch(result.stdout, /Tool surface:/);
  assert.match(result.stdout, /tool surface set to full/);
});

test("update without a terminal and without --surface keeps the configured surface", () => {
  const { result, spawns } = runUpdateWithNpmRoot("custom");
  assert.equal(result.status, 0, `stderr=${result.stderr}`);
  assert.deepEqual(spawns.find(isSetupHarnessSpawn).args.slice(1), ["setup", "harness"]);
  assert.match(result.stdout, /tool surface unchanged/);
});

test("interactive update picks Code Mode on Enter and leaves repair unattended on EOF", () => {
  for (const [input, flags] of [["\n", ["--surface", "code", "--force"]], ["", []]]) {
    const { result, spawns } = runUpdateWithNpmRoot("custom", [], input);
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /\[1\] Code mode/);
    assert.match(result.stdout, /Choose 1-3 \[1\]/);
    const setupSpawn = spawns.find(isSetupHarnessSpawn);
    assert.deepEqual(setupSpawn.args.slice(1), ["setup", "harness", ...flags]);
    assert.equal(setupSpawn.stdio[0], "ignore");
  }
});

test("Ctrl+C cancels update before npm starts", () => {
  const { result, spawns } = runUpdateWithNpmRoot("custom", [], "\x03");
  assert.equal(result.status, 130, result.stderr);
  assert.match(result.stdout, /Tool surface:/);
  assert.deepEqual(spawns, []);
});

test("update rejects an unknown surface before running npm", () => {
  const { result, spawns } = runUpdateWithNpmRoot("custom", ["--surface", "nope"]);
  assert.equal(result.status, 64);
  assert.equal(spawns.length, 0);
});

test("update --surface mcp-compact maps to the server's compact value", () => {
  const { result, spawns } = runUpdateWithNpmRoot("custom", ["--surface", "mcp-compact"]);
  assert.equal(result.status, 0, `stderr=${result.stderr}`);
  assert.deepEqual(spawns.find(isSetupHarnessSpawn).args.slice(1), ["setup", "harness", "--surface", "compact", "--force"]);
});
