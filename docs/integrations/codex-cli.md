# Codex CLI integration

Connect Codex CLI to Terminal Commander through MCP stdio.

Install and write the MCP config:

```powershell
npm install -g terminal-commander@latest
terminal-commander setup harness --provider codex-cli
```

npm install outside CI attempts setup; the explicit command configures or
repairs the server block and protocol marker in `~/.codex/config.toml`. It leaves
Codex's optional MCP 2026-07-28 feature flag to you.

## MCP 2026-07-28 opt-in

The adapter accepts Codex's default **2025-06-18** handshake and prefers
**2026-07-28**. See
[MCP protocol floor](README.md#mcp-protocol-floor).

Codex CLI's legacy default (no opt-in) still opens `initialize` with
**2025-06-18**, which the adapter now accepts. Dogfood on **0.157.1**
speaks Discover when the opt-in is on. Prefer that path when available.

For the modern path, set both of these:

1. In `~/.codex/config.toml`, enable the feature:

```toml
[features]
mcp_2026_07_28 = true
```

2. Setup writes the protocol marker in the Terminal Commander server env block:

```toml
[mcp_servers.terminal_commander.env]
CODEX_MCP_PROTOCOL_VERSION = "2026-07-28"
```

`terminal-commander setup harness --provider codex-cli` writes
`[mcp_servers.terminal_commander]` and its env table with `TC_SESSION`,
`CODEX_MCP_PROTOCOL_VERSION`, and requested optional settings. A force
refresh writes the marker again. `[features]` sits outside the server
table, so setup leaves your feature choice alone.

Codex warns that the under-development feature `mcp_2026_07_28` is enabled.
`suppress_unstable_features_warning = true` in the same file hides that
warning.

One-shot probes can enable the feature on the command line. The env marker
on the server block is still required:

```text
codex exec --enable mcp_2026_07_28 ...
```

### Version pin

| Item | Value |
| --- | --- |
| Package | `@openai/codex` |
| Floor that can speak Discover | `>= 0.147.0`, with the opt-in above |
| Dogfood proof | **0.157.1** (`npm i -g @openai/codex@0.157.1`) |

## Config Shape

Codex CLI reads MCP servers from `~/.codex/config.toml`. The feature flag,
the server block, and the protocol env belong together:

```toml
[features]
mcp_2026_07_28 = true

[mcp_servers.terminal_commander]
command = "terminal-commander-mcp"
args = []

[mcp_servers.terminal_commander.env]
CODEX_MCP_PROTOCOL_VERSION = "2026-07-28"
```

Add `TC_SOCKET = "/path/to/terminal-commanderd.sock"` in that same env table
only when you intentionally use a non-default daemon endpoint. On Windows,
the default endpoint is a local named pipe and normally does not need
`TC_SOCKET`. On Unix, the default endpoint is a Unix domain socket.

## AV-Safe Direct-Exe Launch

On `setup` (and `update` / `restart`), Terminal Commander copies the native exe
into a stable per-user directory and writes `command` as that exe path with
`args = []` instead of the bare `terminal-commander-mcp` name:

```toml
[features]
mcp_2026_07_28 = true

[mcp_servers.terminal_commander]
command = "C:\\Users\\<you>\\AppData\\Local\\terminal-commander\\bin\\terminal-commander-mcp.exe"
args = []

[mcp_servers.terminal_commander.env]
CODEX_MCP_PROTOCOL_VERSION = "2026-07-28"
```

This removes the npm-shim -> node -> JS-shim launch chain that heuristic
antivirus reads as a loader. It is user-space and no-admin; if the copy cannot
complete it falls back to the bare-name command. See
[`cursor.md`](cursor.md#av-safe-direct-exe-launch) for the full rationale and
the opt-in logon-task option.

## Verify

1. Run `terminal-commander doctor harness`.
2. Start a new Codex CLI session.
3. Ask Codex to list available MCP tools.

Expected Terminal Commander tools include `system_discover`, `health`,
`policy_status`, `command_start_combed`, `bucket_wait`,
`bucket_events_since`, `command_status`, `file_read_window`, `file_search`,
`file_watch_start`, `file_watch_stop`, `file_watch_list`, `pty_command_start`,
`pty_command_write_stdin`, `pty_command_stop`, `pty_command_list`,
`registry_*`, `runtime_state`, `probe_list`, and `probe_status`.

## Minimal Flow

Ask the assistant to:

1. Call `system_discover`.
2. Call `command_start_combed` with argv `["echo", "hello"]`.
3. Call `bucket_wait` with the returned `bucket_id` and `cursor: 0`.
4. Call `command_status` with the returned `job_id`.

Every response is bounded JSON. Raw stdout/stderr should not be pasted into the
conversation.

`allow_shell` is on in the default `full_access` profile (TC inherits the
harness's trust); a hardened config sets `[policy.caps] allow_shell = false`. If
`system_discover` shows `shell_exec` `available: false`, or a shell call
is PolicyDenied, stop that shell invocation. The denial identifies the policy
and may suggest an independently permitted direct argv operation. Verify its
authorization and semantics before considering it.

## Choosing native tools or TC

Codex loads the [routing table in `AGENTS.md`](../../AGENTS.md#native-tools-or-terminal-commander)
with this project. To use it in another repository, copy the section into
that project's agent instructions. The policy works with native tools and
shells on Windows and Linux when both lanes are available. For small, fast,
local work with bounded output, use the equivalent native tool. For work
that could run long, flood the transcript, or need a job handle, use TC.

The model applies the table before choosing a tool, in the same decision it
already makes. The native lane makes zero calls to TC. MCP descriptions and
initialize instructions can give hints to clients that expose them. A TC
implementation or a pre-tool hook receives a call after the model picked a
tool, so neither provides this direct path. Harness setup registers the MCP
server. Other projects opt in through their own instructions.

Resolve uncertainty in favor of supervision. File size, path locality,
command resolution, and profile behavior may be unknowable from the text
alone. The policy is model guidance. Existing approvals and TC policy still
apply, and shell semantics matter. For example, TC's PowerShell shell lane
uses `-NoProfile`; use a permitted matching invocation if the profile is
required, or hold when no such invocation is available. Follow a running job
through its original handle and report its observed outcome.

For supervised work, use one `run_and_watch` when its bounded receipt is
enough. Use Code Mode to compose an irreducible shell start, bucket wait,
and status read in one model tool call. Reuse an existing bucket cursor and
active registry rules or recipes. Return the relevant signals and receipt
instead of reading all captured output back into the transcript.

### Reproduce the steering checks

Run the corpus and benchmark with Python 3.10+ and a running local TC Code Mode
daemon. `cases` shows inputs without the reference routes. Have an agent apply
the policy to that batch and save its `case_id` to `native`, `tc`, or `hold`
mapping in `decisions.json`. `grade` checks the mapping against the references.

```text
python scripts/bench/steering_benchmark.py cases
python scripts/bench/steering_benchmark.py grade decisions.json
python scripts/bench/steering_benchmark.py measure --mcp <native-adapter-path> --samples 20 --warmups 3 --decisions decisions.json
```

Use the Linux adapter and `python3` from inside WSL. For profile-independent Bash
work, `--linux-no-profile` matches the native and TC argv flags and omits the TC
shell lane, which uses a login shell. `--socket` selects an explicit endpoint.
The runner executes fixed synthetic fixtures and the selected shell's normal
startup. Shell flags, directory, and fixture environment overrides match within
a comparison. The native runner and daemon can inherit different base
environments.

The runner measures local process launch and completion, warm MCP round trips,
returned bytes, and follow-ups. Its steering arm replays the batch decisions
without an extra provider call. The native measurements use local subprocesses,
so Codex tool transport and in-turn model latency are outside those timings.

### Windows and WSL measurements

On 2026-12-02, TC 0.5.1 ran 20 samples per fixture and path on Windows
with PowerShell 7.6.6 and in WSL Ubuntu with Bash 5.2.21. Values are p50 / p95
in milliseconds. The startup fixture prints one literal after a fresh shell
launch. The supervised fixture waits 200 ms, emits one matching signal, and
produces 96 noise lines.

| Environment and fixture | Native | TC argv | TC shell | Steering replay |
| --- | ---: | ---: | ---: | ---: |
| Windows startup | 402.70 / 672.31 | 425.20 / 678.55 | 428.60 / 641.85 | 384.07 / 457.88 |
| Windows tiny read | 404.46 / 645.24 | 444.20 / 687.00 | 469.26 / 917.04 | 412.30 / 630.76 |
| Windows supervised output | 620.05 / 741.43 | 660.53 / 726.16 | 673.81 / 987.40 | 676.38 / 897.08 |
| WSL non-login startup | 1.10 / 1.52 | 6.58 / 514.68 | | 1.36 / 2.76 |
| WSL non-login tiny read | 1.50 / 2.11 | 6.99 / 74.32 | | 1.61 / 1.98 |
| WSL non-login supervised output | 203.54 / 204.83 | 233.47 / 268.12 | | 227.75 / 265.55 |
| WSL login tiny read | 32.98 / 35.67 | 32.04 / 85.95 | 8.46 / 75.03 | 33.02 / 36.47 |

The WSL login result shows that shell startup and the inherited environment
can outweigh the routing advantage. Preserve a required profile. Warm local
MCP no-op p50 / p95 was 0.16 / 0.20 ms on Windows and 0.19 / 0.27 ms in the
WSL login run. The supervised fixture returned a median 1,832 native output
bytes versus a 490-byte TC reply on Windows, and 1,735 versus 489 in the WSL
non-login run. This compares captured native output with the full MCP reply.

Windows and WSL login each measured 260 dispatches, including 100 native
launches and 160 MCP requests. WSL non-login measured 200 dispatches, split
evenly between launches and MCP requests. All three runs included 20 no-op
controls, zero routing requests, and zero follow-up MCP requests. A separate
live Windows check composed the same three start, wait, and status operations
in one Code Mode call. Across six samples per path, it used 6 versus 18 tool
calls and took 1,000 / 1,108 ms versus 1,457 / 1,712 ms.

A verifier routed all 55 blind corpus cases correctly, including all 37
cases requiring TC. Live checks verified native selection for small Windows
work, bounded TC output, and cancellation of the original job tree on both
systems. This evidence covers the tested inputs. With arbitrary scripts and
unresolved execution context, default to TC or hold for a prerequisite.

## Troubleshooting

| Symptom | Check |
| --- | --- |
| Handshake fails with `-32022` Unsupported protocol version | Old adapter build that predates legacy support (current builds accept the `2025-06-18` default). Update the adapter, or set `[features] mcp_2026_07_28 = true` and `CODEX_MCP_PROTOCOL_VERSION = "2026-07-28"`. Confirm Codex is `>= 0.147.0` (dogfood pin `0.157.1`). |
| Codex reports the MCP server failed to start | Confirm `terminal-commander-mcp --help` works from the same user account. |
| No tools listed | Restart Codex CLI or rename the server key to refresh the catalogue. |
| Daemon unavailable | Run `terminal-commander doctor daemon`; the MCP adapter normally attempts daemon auto-start on connect. |
| Non-default endpoint | Set `TC_SOCKET` explicitly in the MCP env block. |

## Smoke Evidence

A provider smoke is live only when a Codex CLI session invokes one Terminal
Commander tool and the bounded response is visible in the session transcript.
The local runtime smoke script proves Terminal Commander works without Codex in
the loop, but it is not a provider-harness smoke by itself.
