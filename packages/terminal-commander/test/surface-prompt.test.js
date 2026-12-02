// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright 2026 The Terminal Commander Authors
//
// update's tool-surface menu: flag wins, terminal gets a menu, otherwise keep.

"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const path = require("node:path");

const { chooseSurface } = require("../lib/cli/surface_prompt.js");

function asker(answers) {
  const seen = [];
  return { seen, ask: async (q) => { seen.push(q); return answers.shift(); } };
}

test("an explicit flag wins without asking", async () => {
  const a = asker([]);
  assert.equal(await chooseSurface({ flag: "full", interactive: true, ask: a.ask }), "full");
  assert.equal(a.seen.length, 0);
});

test("no terminal and no flag keeps the configured surface", async () => {
  assert.equal(await chooseSurface({ interactive: false, ask: async () => "2" }), undefined);
});

test("Enter selects Code Mode", async () => {
  const a = asker([""]);
  assert.equal(await chooseSurface({ interactive: true, ask: a.ask }), "code");
  assert.match(a.seen[0], /\[1\] Code mode/);
  assert.doesNotMatch(a.seen[0], /\(current\)/);
  assert.match(a.seen[0], /\[1\]: $/);
});

test("a number or a name picks; anything else asks again", async () => {
  assert.equal(await chooseSurface({ interactive: true, ask: asker(["3"]).ask }), "compact");
  const a = asker(["9", "mcp-full"]);
  assert.equal(await chooseSurface({ interactive: true, ask: a.ask }), "full");
  assert.equal(a.seen.length, 2);
});

function runSetup(args, { input = "\n", stdinTTY = true, stdoutTTY = true, env } = {}) {
  const packageRoot = path.resolve(__dirname, "..");
  const child = spawnSync(process.execPath, ["-e", `
    Object.defineProperty(process.stdin, "isTTY", { value: ${stdinTTY} });
    Object.defineProperty(process.stdout, "isTTY", { value: ${stdoutTTY} });
    require("./lib/bootstrap/orchestrator.js").runBootstrap = async (options) => ({
      exit_code: 0,
      output: "bootstrap surface=" + options.surface,
    });
    require("./lib/cli/setup_daemon_autostart.js").runSetupDaemonAutostart = async () => ({
      exit_code: 0, output: "daemon-autostart",
    });
    require("./lib/cli/setup_daemon_logon.js").runSetupDaemonLogon = async () => ({
      exit_code: 0, output: "daemon-logon",
    });
    require("./bin/terminal-commander.js");
  `, "./bin/terminal-commander.js", ...args], {
    cwd: packageRoot,
    encoding: "utf8",
    timeout: 5000,
    input,
    env: { SystemRoot: process.env.SystemRoot, ...env },
  });
  assert.equal(child.error, undefined);
  return child;
}

test("both setup commands show the menu and forward the chosen surface", () => {
  const implicit = runSetup(["setup"]);
  assert.equal(implicit.status, 0, implicit.stderr);
  assert.match(implicit.stdout, /Tool surface:/);
  assert.match(implicit.stdout, /bootstrap surface=code/);

  const explicit = runSetup(["setup", "harness"], { input: "3\n" });
  assert.equal(explicit.status, 0, explicit.stderr);
  assert.match(explicit.stdout, /Tool surface:/);
  assert.match(explicit.stdout, /bootstrap surface=compact/);
});

test("setup bypasses the menu for explicit flags and unattended invocations", () => {
  const flag = runSetup(["setup", "--surface", "mcp-compact"]);
  assert.equal(flag.status, 0, flag.stderr);
  assert.doesNotMatch(flag.stdout, /Tool surface:/);
  assert.match(flag.stdout, /bootstrap surface=compact/);

  for (const options of [
    { stdinTTY: false },
    { stdoutTTY: false },
    { env: { CI: "1" } },
    ...["preinstall", "install", "postinstall"].map((event) => ({
      env: { npm_lifecycle_event: event, npm_lifecycle_script: "node scripts/setup.js" },
    })),
  ]) {
    const child = runSetup(["setup", "harness"], options);
    assert.equal(child.status, 0, child.stderr);
    assert.doesNotMatch(child.stdout, /Tool surface:/);
    assert.match(child.stdout, /bootstrap surface=undefined/);
  }

  for (const args of [
    ["setup", "--help"],
    ["setup", "harness", "--dry-run"],
    ["setup", "harness", "--print-config"],
    ["setup", "daemon-autostart"],
    ["setup", "daemon-logon"],
  ]) {
    const child = runSetup(args);
    assert.equal(child.status, 0, child.stderr);
    assert.doesNotMatch(child.stdout, /Tool surface:/);
  }
});

test("EOF exits the setup picker without choosing a surface", () => {
  for (const input of ["", "invalid\n"]) {
    const child = runSetup(["setup", "harness"], { input });
    assert.equal(child.status, 0, child.stderr);
    assert.match(child.stdout, /Tool surface:/);
    assert.match(child.stdout, /bootstrap surface=undefined/);
  }
});

test("Ctrl+C cancels setup before bootstrap starts", () => {
  const child = runSetup(["setup", "harness"], { input: "\x03" });
  assert.equal(child.status, 130, child.stderr);
  assert.match(child.stdout, /Tool surface:/);
  assert.doesNotMatch(child.stdout, /bootstrap surface=/);
});
