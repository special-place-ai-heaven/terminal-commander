<p align="center">
  <img src="./docs/logo.jpg" alt="Terminal Commander" width="520">
</p>

# Terminal Commander

Terminal Commander is a local MCP server for coding agents. It supervises builds, tests, and other long-running or noisy work, returning matching output and a verifiable job outcome in place of a full terminal transcript.

[![npm version](https://img.shields.io/npm/v/terminal-commander)](https://www.npmjs.com/package/terminal-commander)
[![Build status](https://github.com/special-place-ai-heaven/terminal-commander/actions/workflows/npm-binary-build.yml/badge.svg?branch=main)](https://github.com/special-place-ai-heaven/terminal-commander/actions/workflows/npm-binary-build.yml)

[Install](#quick-start) · [Connect an agent](#harness-configuration) · [Run a command](#mcp-tool-surface) · [Capabilities](#what-you-can-do) · [Embed](#embed-in-a-platform) · [Platforms](#platform-support)

## Quick start

Install with Node.js 18+ and npm 8+ on a [supported platform](#platform-support). Run the install as the user and in the operating system where your agent runs.

```sh
npm install -g terminal-commander@latest
```

Outside CI, the installer tries to register the MCP server with detected clients. Set `TC_NO_AUTO_SETUP=1` for the install if you want to configure clients yourself. Restart the client, look for `code_search`, `code_execute`, and `status`, then call Terminal Commander's `status` and confirm the reply reports `ok: true`, `surface: "code"`, and a daemon version.

Run `terminal-commander setup` from a terminal to choose the surface yourself.
Interactive setup and update both select Code Mode on Enter. For scripts, pass
`--surface code`, `--surface mcp-full`, or `--surface mcp-compact` explicitly.
Unattended runs keep a configured surface and default new entries to Code Mode.

## Harness configuration

If setup missed your client or it still shows the compact or full tool surface, select the provider and Code Mode explicitly. This example repairs Codex CLI. Substitute the provider ID for your client.

```sh
terminal-commander setup harness --provider codex-cli --surface code
terminal-commander doctor harness
terminal-commander doctor daemon
```

Omit `--provider` to refresh every detected client. Restart or reload the client after any change.

| Client | Provider ID | After setup |
| --- | --- | --- |
| [Codex CLI](docs/integrations/codex-cli.md) | `codex-cli` | Start a new session. Trust the project if using project config. |
| [Claude Code](docs/integrations/claude-code.md) | `claude-code` | Start a new session and check `/mcp`. |
| [Oh My Pi (OMP)](docs/integrations/omp.md) | `omp` | Run `/mcp reload` or start a new session. Explicit setup enables the server in existing OMP server lists. |
| [Gemini CLI](docs/integrations/gemini.md) | `gemini` | In a trusted folder, run `/mcp reload` or start a new session. |
| [Grok Build](https://docs.x.ai/build/features/mcp-servers) | `grok` | Start a new session. |
| [Cursor](docs/integrations/cursor.md) | `cursor` | Restart the client session. |
| Claude Desktop | `claude-desktop` | Fully quit and reopen the app. |
| Kilo Code | `kilo-code` | Refresh the client's MCP connection. |

Use `--project <path>` for a project configuration where the provider supports it. Claude Desktop uses user scope. Setup normally preserves existing settings and makes a backup before writing a changed file. Review any stale per-agent tool allowlist if the client connects but does not expose the three Code Mode tools. See the [provider configuration and repair guide](docs/integrations/harnesses.md).

For Codex, setup adds `approval_mode = "approve"` to missing Code Mode tool entries, including `code_execute`. It preserves explicit approval settings. [Codex approval defaults](docs/integrations/harnesses.md#what-a-refresh-changes)

### Manual stdio setup

For Pi, merge the following entry into `~/.pi/agent/mcp.json` or a trusted project's `.pi/mcp.json`. Terminal Commander does not detect Pi automatically. For other clients with local stdio MCP support, use the same launch settings in the client's schema. Kimi's automatic setup is an unverified stub. [Pi MCP configuration](https://docs.pi.dev/latest/mcp)

```json
{
  "mcpServers": {
    "terminal_commander": {
      "command": "/absolute/path/to/terminal-commander-mcp",
      "args": [],
      "env": { "TC_SURFACE": "code" }
    }
  }
}
```

For manual registration in Codex CLI or Grok Build, add the corresponding TOML
entry to the client's configuration.

```toml
[mcp_servers.terminal_commander]
command = "/absolute/path/to/terminal-commander-mcp"
args = []

[mcp_servers.terminal_commander.env]
TC_SURFACE = "code"
```

Point `command` at the native adapter. Setup prefers the stable per-user copy
under `%LOCALAPPDATA%\terminal-commander\bin` on Windows or
`$XDG_DATA_HOME/terminal-commander/bin` on Linux, which defaults to
`~/.local/share/terminal-commander/bin`. Use the `.exe` on Windows. Kilo uses
a local command array. See the [client-specific config shapes](docs/integrations/harnesses.md)
and [provider examples](examples/provider-harness).

To upgrade the npm install, use `terminal-commander update`. If the adapter and daemon versions disagree after upgrading, let active jobs finish before running `terminal-commander restart`. Then reload the client.

### Client-side tool exposure

`TC_SURFACE=code` selects Terminal Commander's own tool surface. Standard stdio
MCP can call it directly. Client-side tool modes control how the client presents
those tools to the model.

- If your Claude Code build supports its experimental Code Mode, add
  `"CLAUDE_CODE_EXPERIMENTAL_CODE_MODE": "1"` to the top-level `env` object in
  `~/.claude/settings.json`, restart Claude Code, and accept its first-use prompt.
  [Claude Code Mode requirements](https://code.claude.com/docs/en/code-mode)
- Pi enables its own `codemode` when MCP is active by default. Check `/mcp`
  and ask Pi to discover the `mcp__terminal_commander` namespace and call
  `status` within `codemode`. For direct declarations, set `"exposure": "direct"`
  on the server entry. [Pi tool exposure](https://docs.pi.dev/latest/mcp#control-tool-exposure)
- OMP can expose MCP namespaces to its evaluator through `mcp.evalNamespaces`
  on builds that support it. [OMP release notes](https://github.com/can1357/oh-my-pi/releases)
- Codex CLI, Grok Build, and Gemini CLI can call Terminal Commander's Code Mode
  tools through their standard MCP connection.

## MCP tool surface

Code Mode is the default. Use `code_search` to look up an operation and its keyword arguments, `code_execute` to compose operations in a bounded Python subset, and `status` to check the daemon. A script runs in the adapter and returns its final expression as JSON. You can start a job, wait on its bucket, and read its status in one tool call. Use `--surface mcp-compact` for task-oriented facades or `--surface mcp-full` for individual MCP tools.

Paste this into the `code` argument of `code_execute`. It runs a Node.js process that prints 1,000 progress lines and one matching signal.

```python
job = run_and_watch(
    argv=[
        "node", "-e",
        "for (let i = 0; i < 1000; i++) console.log('working'); console.log('CHECK ready');",
    ],
    rules=[{"pattern": "^CHECK ready$"}],
    wait_ms=5000,
    wait_until="exit",
    max_signals=5,
    compact=True,
)
{
    "job_id": job["job_id"],
    "bucket_id": job["bucket_id"],
    "cursor": job["cursor"],
    "complete": job["complete"],
    "state": job["state"],
    "exit_code": job["exit_code"],
    "outcome_trust": job["outcome_trust"],
    "pipeline_exit_masked": job["pipeline_exit_masked"],
    "signals": job["signals"],
    "receipt": job["receipt"],
}
```

Expect one signal with summary `CHECK ready` and an observed exit code of `0`.
When no rule matches, a completed job can return a bounded receipt with its exit
code, suppressed-line count, and a short output tail. If `complete` is false,
use the same `bucket_id` and `cursor` with `bucket_wait`, then use
`command_status` with the original `job_id`. Check the terminal state and
outcome before reporting success. See the [tool reference](docs/mcp/TOOL_CONTROL_SURFACE.md).

To run the same script from a terminal, save it as `example.py` and run
`terminal-commander code run example.py`.

## What you can do

| Task | Where to start |
| --- | --- |
| Run a build, test, or script with bounded output | `run_and_watch` for a bounded wait. Use `command_start_combed` and keep the job ID for follow-up or cancellation. Pass argv for ordinary commands and use `shell_exec` when you need shell syntax and policy allows it. |
| Follow errors while a job runs | Rules turn keyword or regex matches into structured signals. Read a bucket of events by cursor or subscribe to filtered events. Use `event_context` or `command_output_tail` for a bounded look at the source. |
| Reuse rules or commands | Import, test, and activate [rule packs](docs/rules/README.md) to recognize familiar output. Use [recipes](docs/integrations/recipe-registry.md) to validate and reuse parameterized argv. |
| Read, search, write, or watch files | Use `file_read_window`, `file_search`, `file_write`, and `file_watch_start`. File operations follow daemon policy. |
| Run an interactive program or keep shell state | Use `pty_command_start` for a PTY on Linux or Windows. On Linux and in WSL, persistent shell sessions can preserve working directory and environment and save workspace snapshots. |
| Ask the operator for a password | Use `credential_request` when a PTY job is waiting for input. The daemon delivers the operator's answer to the job and returns only its status. |
| Inspect or limit the runtime | Use `system_discover` for available tools and execution routes, `policy_status` for policy, and `audit_since` for audit records. Set per-job memory or priority limits where supported. |
| Administer the installation | Use the CLI to list jobs and buckets, inspect rules, or list and reap per-harness runtime sessions. |
| Work on a registered remote host | Use `target_list` and `target_probe`, then pass an approved `target_id`. Remote operation requires a configured target and daemon policy permission. |

The [agent playbook](docs/mcp/OMNI_PLAYBOOK.md) covers operation selection, long waits, and recovery.

## Choose a native tool or Terminal Commander

Choose before dispatch. Use a native tool for a known fast, local operation with bounded work and small output, such as a direct read of one known small file. Use Terminal Commander for builds, tests, installs, servers, watchers, remote work, broad scans, and commands whose scope or output is uncertain. Preserve the interpreter, profile, environment, and working directory the task requires. Hold when authorization or an equivalent execution context is missing.

All three MCP surfaces publish the same steering guidance. The model applies
it during its existing tool choice and makes zero TC calls on the native path.
The [project routing table](AGENTS.md#native-tools-or-terminal-commander) gives
more detail for agents and for clients that omit MCP metadata.

| Local benchmark | Observed result |
| --- | --- |
| Tiny read, 20 samples per path | Steering replay reduced median time from 444 to 412 ms on Windows PowerShell and from 6.99 to 1.61 ms on WSL with non-login Bash, compared with sending the same fixture through TC argv. |
| Supervised output, 20 samples per path | Median returned bytes fell from 1,832 to 490 on Windows (73%) and from 1,735 to 489 on WSL (72%), comparing native output with the full MCP reply. |
| Start, wait, and status, six live Windows samples per path | Code Mode reduced model tool calls from three to one per run and reduced median time from 1,457 to 1,000 ms. |
| Blind routing check | A verifier matched the expected route for all 55 cases, including all 37 that required Terminal Commander. |

In the tested 0.5.1 build, the `tools/list` array serialized to 2,106 bytes for
Code Mode's three tools, 56,302 bytes for six compact facades, and 87,548 bytes
for 60 individual tools. The Code Mode tool list was 97.6% smaller than the full
tool list. Actual token use depends on the client and model.

These measurements use fixed local fixtures. Shell profiles can change the timing. See the [benchmark method and full results](docs/integrations/codex-cli.md#windows-and-wsl-measurements).

## Architecture

```mermaid
flowchart LR
    accTitle: Terminal Commander runtime
    accDescr: The coding agent connects to the MCP adapter over stdio. The adapter and CLI use local IPC to reach the daemon, which supervises jobs and stores signals locally.
    subgraph clients["Clients"]
        agent["Coding agent"]
        cli["terminal-commander CLI"]
    end
    subgraph runtime["Local runtime"]
        mcp["terminal-commander-mcp"]
        daemon["terminal-commanderd"]
        jobs["Jobs and probes"]
        store["SQLite event and audit store"]
    end
    agent -->|MCP over stdio| mcp
    mcp -->|Local IPC| daemon
    cli -->|Local IPC| daemon
    daemon -->|Supervises| jobs
    jobs -->|Output and events| daemon
    daemon -->|Persists signals and audit records| store
```

The adapter starts or reuses the local daemon when startup policy allows it. The daemon owns execution, policy, and signal storage. Use the CLI to configure clients or inspect the runtime. See the [IPC contract](docs/runtime/UDS_IPC.md).

## Embed in a platform

Rust hosts can run Terminal Commander in process with `EmbeddedEngine`. Use the
typed API directly for jobs, files, rules, recipes, and audit, or attach the
shared `terminal-commander-codemode` runner by implementing `AsyncIpcCaller`
against `EmbeddedEngine::execute`. The same Code Mode catalogue and engine
dispatcher provide local execution, policy, and receipts without an MCP
connection. Hosts that also offer native tools can include the shared
`TOOL_STEERING_INSTRUCTIONS` in their tool registration. The host supplies its
own authorization, owner interaction, and remote transport. Pin all TC crates
to the same tested revision. [Embedding guide](docs/EMBEDDING.md#code-mode-in-a-host) · [Parity matrix](docs/embedding/PARITY.md)

## Platform support

| Environment | Current npm distribution |
| --- | --- |
| Linux x64 and arm64 | Native GNU/Linux binaries target glibc 2.35 or newer, including Ubuntu 22.04 and Debian 12. The daemon uses a Unix domain socket. |
| Windows x64 | Native binaries use a named pipe. PTYs use ConPTY, which requires Windows 10 version 1809 or later. |
| WSL | Install the Linux package from inside the distribution. A Windows client uses the native Windows runtime by default. To use the legacy bridge, opt in with `TC_USE_LEGACY_WSL_BRIDGE=1` or select a distro with `--distro` or `TC_WSL_DISTRO`. |
| macOS | The current npm package and release build matrix omit macOS. |

## Safety and policy

> [!IMPORTANT]
> The default daemon profile is `full_access`. Run Terminal Commander under the account you intend the agent to use. To harden the daemon, choose a restricted profile and set `[policy.caps] allow_shell = false` if you want to disable shell execution. The same daemon policy applies across MCP surfaces.

Read the [policy reference](POLICY.md), [example configuration](config/terminal-commanderd.example.toml), and [privilege model](docs/security/PRIVILEGE_MODEL.md).

## Develop from source

Use the Rust toolchain pinned in [rust-toolchain.toml](rust-toolchain.toml). The repository includes [Linux](scripts/linux-gate.sh) and [Windows](scripts/windows-gate.ps1) checks. See [Contributing](CONTRIBUTING.md) and [Testing](TESTING.md) for prerequisites and commands.

[Release notes](https://github.com/special-place-ai-heaven/terminal-commander/releases)

## License

[PolyForm Noncommercial License 1.0.0](LICENSE). Commercial use requires a separate license. See [NOTICE](NOTICE) for attribution.
