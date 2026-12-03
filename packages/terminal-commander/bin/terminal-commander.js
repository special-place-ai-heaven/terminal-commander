#!/usr/bin/env node
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright 2026 The Terminal Commander Authors
//
// Shim for the admin CLI `terminal-commander`. Version and update are
// handled here so users can inspect or refresh the npm-managed install
// even if the native binary is missing.
//
// Native inspection commands spawn the resolved platform binary with
// shell:false and stdio:inherit. JS-only setup/pair/update commands
// stay in this wrapper so they work even when the native CLI is present.

"use strict";

const { spawn, execFileSync } = require("child_process");
const fs = require("fs");
const https = require("https");
const path = require("path");
const pkg = require("../package.json");
const { resolveBinary, formatResolveError } = require("../lib/resolve-binary.js");
const { describeError } = require("../lib/cli/runtime_environment.js");
const { runUpdatePreflight } = require("../lib/cli/update_preflight.js");

const args = process.argv.slice(2);

function isVersionRequest(argv) {
  return argv.length === 1 && (argv[0] === "--version" || argv[0] === "-V");
}

function isUpdateRequest(argv) {
  return argv[0] === "update";
}

const UPDATE_MODES = new Set(["code", "full", "compact"]);

/** `update [--surface <code|full|compact>]` -> { mode } or { error }. */
function parseUpdateArgs(argv) {
  const rest = argv.slice(1);
  if (rest.length === 0) return { mode: undefined };
  let flag = rest[0];
  let value = rest[1];
  const eq = flag.indexOf("=");
  if (eq > 0) {
    value = flag.slice(eq + 1);
    flag = flag.slice(0, eq);
  }
  const used = eq > 0 ? 1 : 2;
  if (flag !== "--surface" || rest.length !== used) {
    return { error: "usage: terminal-commander update [--surface code|mcp-full|mcp-compact]" };
  }
  const mode = require("../lib/cli/surface_prompt.js").normalizeSurface(value || "");
  if (!UPDATE_MODES.has(mode)) {
    return { error: `terminal-commander: --surface must be code, mcp-full or mcp-compact (got '${value || ""}')` };
  }
  return { mode };
}

function askLine(question) {
  const input = process.stdin;
  if (input.readableEnded || input.destroyed) return Promise.resolve(undefined);
  const readline = require("node:readline");
  const rl = readline.createInterface({ input, output: process.stdout });
  return new Promise((resolve) => {
    rl.once("close", resolve);
    rl.once("SIGINT", () => {
      rl.close();
      process.exit(130);
    });
    rl.question(question, (answer) => {
      resolve(answer);
      rl.close();
    });
  });
}

function resolveSurface(flag) {
  const { chooseSurface } = require("../lib/cli/surface_prompt.js");
  const { isCiOrNonInteractive } = require("../lib/bootstrap/skip.js");
  const { npm_lifecycle_event: event, npm_lifecycle_script: script } = process.env;
  const npmInstallHook = script != null && ["preinstall", "install", "postinstall"].includes(event);
  const interactive = !flag && Boolean(process.stdin.isTTY && process.stdout.isTTY)
    && !isCiOrNonInteractive() && !npmInstallHook;
  return chooseSurface({ flag, interactive, ask: askLine });
}

function isJsCliRequest(argv) {
  const command = argv[0];
  if (command === "setup" || command === "pair" || command === "restart") {
    return true;
  }
  if (command === "doctor") {
    return argv[1] === "wsl" || argv[1] === "harness" || argv[1] === "daemon";
  }
  return false;
}

function npmInvocation(args = ["install", "-g", "terminal-commander@latest"]) {
  if (process.platform !== "win32") {
    return { command: "npm", args };
  }

  const candidates = [];
  if (process.env.npm_execpath && path.extname(process.env.npm_execpath).toLowerCase() === ".js") {
    candidates.push(process.env.npm_execpath);
  }
  candidates.push(path.join(path.dirname(process.execPath), "node_modules", "npm", "bin", "npm-cli.js"));

  const npmCli = candidates.find((candidate) => candidate && fs.existsSync(candidate));
  if (npmCli) {
    return { command: process.execPath, args: [npmCli, ...args] };
  }

  return null;
}

function numericVersionParts(version) {
  const core = String(version || "").split(/[+-]/, 1)[0];
  if (!core) return null;
  const parts = core.split(".").map((part) => {
    if (!/^\d+$/.test(part)) return null;
    return Number.parseInt(part, 10);
  });
  return parts.some((part) => part == null) ? null : parts;
}

function isNewerVersion(latest, current) {
  const l = numericVersionParts(latest);
  const c = numericVersionParts(current);
  if (!l || !c) return false;
  const len = Math.max(l.length, c.length);
  for (let i = 0; i < len; i += 1) {
    const lp = l[i] || 0;
    const cp = c[i] || 0;
    if (lp > cp) return true;
    if (lp < cp) return false;
  }
  return false;
}

function parseLatestVersion(body) {
  try {
    const parsed = JSON.parse(body);
    const version = parsed && typeof parsed.version === "string" ? parsed.version.trim() : "";
    return /^[0-9A-Za-z.+-]+$/.test(version) ? version : null;
  } catch (_err) {
    return null;
  }
}

function latestNpmVersion(timeoutMs) {
  return new Promise((resolve) => {
    let settled = false;
    const done = (value) => {
      if (settled) return;
      settled = true;
      resolve(value || null);
    };

    const req = https.get(
      "https://registry.npmjs.org/terminal-commander/latest",
      {
        timeout: timeoutMs,
        headers: {
          Accept: "application/json",
          "User-Agent": `terminal-commander/${pkg.version}`,
        },
      },
      (res) => {
        if (!res.statusCode || res.statusCode < 200 || res.statusCode >= 300) {
          res.resume();
          done(null);
          return;
        }

        let body = "";
        res.setEncoding("utf8");
        res.on("data", (chunk) => {
          body += chunk;
          if (body.length > 8192) {
            req.destroy();
            done(null);
          }
        });
        res.on("end", () => done(parseLatestVersion(body)));
      },
    );

    req.on("timeout", () => {
      req.destroy();
      done(null);
    });
    req.on("error", () => done(null));
  });
}

async function runVersion() {
  process.stdout.write(`terminal-commander ${pkg.version}\n`);
  const latest = await latestNpmVersion(1500);
  if (latest && isNewerVersion(latest, pkg.version)) {
    process.stdout.write(`Update available: ${latest} (run \`terminal-commander update\`)\n`);
  }
}

async function runUpdate() {
  const parsed = parseUpdateArgs(args);
  if (parsed.error) {
    process.stderr.write(`${parsed.error}\n`);
    process.exit(64);
  }
  const mode = await resolveSurface(parsed.mode);
  const invocation = npmInvocation();
  if (!invocation) {
    process.stderr.write(
      "terminal-commander: npm CLI entrypoint not found; reinstall Node/npm and retry `terminal-commander update`.\n",
    );
    process.exit(126);
  }

  runUpdatePreflight().then((preflightCode) => {
    if (preflightCode !== 0) {
      process.stderr.write(
        `terminal-commander: update preflight failed with exit code ${preflightCode}; installed version unchanged. Follow the preflight lines above, then retry \`terminal-commander update\`.\n`,
      );
      process.exit(preflightCode || 1);
      return;
    }
    const child = spawn(invocation.command, invocation.args, {
      stdio: "inherit",
      shell: false,
      env: process.env,
    });

    child.on("exit", (code, signal) => {
      if (signal) {
        process.kill(process.pid, signal);
        return;
      }
      if (code === 0) {
        // The npm update landed a NEW package version on disk. This process is
        // still the OLD launcher, so re-run harness setup by spawning the
        // freshly-installed launcher in a NEW process (mirrors SymForge
        // update.rs re-spawning the new binary) — never in-process, which would
        // re-register the OLD paths. Best-effort: never turn a successful update
        // into a failure.
        reregisterHarnesses(mode, () => process.exit(0));
        return;
      }
      process.exit(code == null ? 1 : code);
    });

    child.on("error", (err) => {
      process.stderr.write(
        `terminal-commander: failed to start npm update: ${err.code || err.message}\n`,
      );
      process.exit(126);
    });
  }).catch((err) => {
    process.stderr.write(
      `terminal-commander: update preflight failed unexpectedly: ${describeError(err)}\n`,
    );
    process.exit(1);
  });
}

// Ask npm itself for its global package root (`npm root -g`), run the same
// AV-safe way as the update (node + npm-cli.js, no shell). This is right for
// any prefix, including a custom one set in .npmrc, which no environment
// variable reveals when `terminal-commander update` is typed in a shell.
function npmGlobalRoot() {
  const invocation = npmInvocation(["root", "-g"]);
  if (!invocation) return null;
  try {
    const out = execFileSync(invocation.command, invocation.args, {
      encoding: "utf8",
      timeout: 15000,
      stdio: ["ignore", "pipe", "ignore"],
      shell: false,
    });
    const root = out.trim().split(/\r?\n/).pop();
    return root || null;
  } catch (_e) {
    return null;
  }
}

// Locate the freshly-installed launcher's JS entry under the npm GLOBAL root so
// we can re-run setup with the NEW version via `node <new>/bin/terminal-commander.js`.
// Spawning `process.execPath` + the resolved JS entry (no shell, no Windows
// shim) keeps the AV-safe contract. Returns null when the global path is
// unresolvable.
//
// One source of truth: npm installed the package, so npm's own global root is
// where the new launcher is. No guessing from environment variables or the
// node folder, which are wrong for a custom prefix.
function globalLauncherEntry() {
  const root = npmGlobalRoot();
  if (!root) return { entry: null, reason: "`npm root -g` did not answer" };
  const entry = path.join(root, "terminal-commander", "bin", "terminal-commander.js");
  if (!fs.existsSync(entry)) return { entry: null, reason: `no launcher at ${entry}` };
  return { entry, reason: null };
}

// npm updated the copy in its global root, but the launcher that ran may be an
// older copy earlier on PATH (e.g. C:\Program Files\nodejs\node_modules while
// npm's root is %APPDATA%\npm\node_modules); `--version` would keep printing the
// old version. Say so, with the command that removes the stale copy. Only for a
// real install (parent dir is node_modules), never a dev checkout. Best-effort.
function warnIfStaleLauncher(installedRoot) {
  try {
    const running = fs.realpathSync(path.resolve(__dirname, ".."));
    if (path.basename(path.dirname(running)) !== "node_modules") return;
    const installed = fs.realpathSync(installedRoot);
    const same =
      process.platform === "win32"
        ? running.toLowerCase() === installed.toLowerCase()
        : running === installed;
    if (same) return;
    let installedVersion = "unknown";
    try {
      installedVersion = JSON.parse(
        fs.readFileSync(path.join(installed, "package.json"), "utf8"),
      ).version || "unknown";
    } catch (_e) {
      /* keep "unknown" */
    }
    let prefix = path.dirname(path.dirname(running));
    if (process.platform !== "win32" && path.basename(prefix) === "lib") {
      prefix = path.dirname(prefix);
    }
    process.stderr.write(
      `terminal-commander: warning: the launcher you ran (${pkg.version} at ${running}) is not the one npm just updated (${installedVersion} at ${installed}).\n` +
        "terminal-commander: an older copy is earlier on PATH and will keep running. Remove it with:\n" +
        `  npm uninstall -g terminal-commander --prefix "${prefix}"\n`,
    );
  } catch (_e) {
    /* never turn a successful update into a failure */
  }
}

// Re-run `setup harness` with the freshly-installed launcher. Always invokes
// `done` (success or not) so a setup hiccup never fails the update.
function reregisterHarnesses(mode, done) {
  const { entry, reason } = globalLauncherEntry();
  if (!entry) {
    process.stderr.write(
      `terminal-commander: update installed, but harness setup was not re-run (${reason}). Run 'terminal-commander setup harness'.\n`,
    );
    done();
    return;
  }
  const installedRoot = path.resolve(entry, "..", "..");
  warnIfStaleLauncher(installedRoot);
  reportInstalledVersion(installedRoot);
  // An explicit surface must reach every harness; Codex only rewrites its entry under --force.
  const setupArgs = mode ? ["setup", "harness", "--surface", mode, "--force"] : ["setup", "harness"];
  const child = spawn(process.execPath, [entry, ...setupArgs], {
    stdio: ["ignore", "inherit", "inherit"],
    shell: false,
    env: process.env,
  });
  child.on("exit", () => {
    process.stdout.write(
      `terminal-commander: tool surface ${mode ? `set to ${mode}` : "unchanged"}. Restart running agent sessions (Claude Code, Codex, ...) so they reconnect to the updated adapter.\n`,
    );
    done();
  });
  child.on("error", () => {
    process.stderr.write(
      "terminal-commander: update installed; harness refresh did not start. Run 'terminal-commander setup harness'.\n",
    );
    done();
  });
}

function reportInstalledVersion(installedRoot) {
  try {
    const v = JSON.parse(fs.readFileSync(path.join(installedRoot, "package.json"), "utf8")).version;
    process.stdout.write(
      v === pkg.version
        ? `terminal-commander: already on the latest version (${v}).\n`
        : `terminal-commander: updated ${pkg.version} -> ${v}.\n`,
    );
  } catch (_e) {
    /* best-effort: never turn a successful update into a failure */
  }
}

function writeCliResult(result) {
  if (result.output) {
    const stream = result.exit_code === 0 ? process.stdout : process.stderr;
    stream.write(result.output);
    if (!result.output.endsWith("\n")) stream.write("\n");
  }
  process.exit(typeof result.exit_code === "number" ? result.exit_code : 64);
}

function runJsCli() {
  const { run } = require("../lib/cli/run.js");
  run({ argv: args, resolveSurface })
    .then(writeCliResult)
    .catch((err) => {
      process.stderr.write(
        `terminal-commander: CLI internal error: ${describeError(err)}\n`,
      );
      process.exit(64);
    });
}

if (isVersionRequest(args)) {
  runVersion()
    .then(() => process.exit(0))
    .catch(() => {
      process.stdout.write(`terminal-commander ${pkg.version}\n`);
      process.exit(0);
    });
} else if (isUpdateRequest(args)) {
  runUpdate();
} else if (isJsCliRequest(args)) {
  runJsCli();
} else {
  const result = resolveBinary({ binary: "terminal-commander" });

  if (result.reason === "bridge_required") {
    runJsCli();
  } else if (result.reason !== "ok") {
    process.stderr.write(formatResolveError(result) + "\n");
    process.exit(64);
  } else {
    const embeddedCodeRun = args[0] === "code" && args[1] === "run" && args.includes("--embedded");
    // M7 (decided): this native passthrough runs the local platform binary as
    // the SAME user on the SAME host with inherited stdio — a normal CLI exec.
    // Inheriting the full parent env is intentional and correct here: stripping
    // vars would break commands that legitimately read the operator's env. This
    // is deliberately UNLIKE the WSL bridge (lib/wsl/spawn.js) and the MCP shim,
    // which cross a process/trust boundary and therefore filter secret-shaped
    // vars via buildFilteredEnv. No filtering on the same-host native path.
    const child = spawn(result.binaryPath, args, {
      stdio: "inherit",
      shell: false,
    });

    let cancellationForwarded = false;
    const forwardCancellation = (signal) => {
      if (process.platform !== "win32" && !cancellationForwarded
        && child.exitCode === null && child.signalCode === null) {
        cancellationForwarded = true;
        child.kill(signal);
      }
    };
    const removeSignalHandlers = () => {
      process.removeListener("SIGTERM", forwardCancellation);
      process.removeListener("SIGINT", forwardCancellation);
    };
    if (embeddedCodeRun) {
      process.on("SIGTERM", forwardCancellation);
      process.on("SIGINT", forwardCancellation);
    }

    child.on("exit", (code, signal) => {
      removeSignalHandlers();
      if (signal) {
        process.kill(process.pid, signal);
      }
      process.exit(code == null ? 1 : code);
    });

    child.on("error", (err) => {
      removeSignalHandlers();
      process.stderr.write(
        `terminal-commander: failed to spawn ${result.binaryPath}: ${err.code || err.message}\n`,
      );
      process.exit(126);
    });
  }
}
