# Repository instructions

## Cursor Cloud specific instructions

- Standard development commands live in `README.md`, `CONTRIBUTING.md`, and `TESTING.md`; prefer those sources for routine lint, test, and build commands.
- The product is local-only: `terminal-commanderd` is the daemon, `terminal-commander-mcp` is the stdio MCP adapter, and `terminal-commander` is the admin CLI. No external database, cache, Docker service, or network listener is required for core development.
- When starting a manual daemon in Cursor Cloud, use an explicit data directory and pass the matching socket to clients, for example set `TC_SOCKET=/tmp/terminal-commander-dev-data/terminal-commanderd.sock` for CLI or MCP checks. Set `TC_IDLE_TTL_SECS=0` only for long-lived manual dev sessions; the documented default self-reaps idle daemons.
- The npm wrapper package has a stale committed lockfile shape relative to `package.json`. For dependency refreshes, use the approved startup update script rather than a plain `npm install`, which can dirty `packages/terminal-commander/package-lock.json`.
- When a change touches `cfg(unix)` / `cfg(windows)` / `target_os` code or any test, run the OS gates before pushing as described in `CONTRIBUTING.md` section 6.1 ("OS-specific code").
- `cargo-nextest` is required for workspace tests and `scripts/linux-gate.sh`; the VM update script installs it on first boot when missing.
- JS wrapper unit tests (`npm --prefix packages/terminal-commander test`) do not require `npm install` or platform optional-deps.
- `bash scripts/smoke/verify-runtime-smoke.sh` is the quickest daemon+MCP end-to-end check; it builds into `target-wsl/` by default (`CARGO_TARGET_DIR`), separate from `target/`.

## Native tools or Terminal Commander

On Windows and Linux, choose before calling a tool. Use the first matching
row and give its reason when reporting the choice. Use facts already in
context. Skip classifier calls, discovery probes, and extra shell launches
solely to make this decision.

| Condition | Choice and reason |
|---|---|
| The action lacks authorization or no permitted tool preserves its required execution context | Hold for the missing prerequisite. A denial never triggers a fallback to another tool. |
| The request or existing rules require TC, or the work needs supervision, cancellation, a job handle, or bounded capture of noisy output | TC for lifecycle and output control. This includes builds, tests, installs, servers, watchers, remote work, broad or recursive work, and potentially large output. |
| An available native tool can do the same known fast, local operation with bounded work and small output | Call it directly. For a shell, require known command resolution and bounds for every stage and input. Preserve the requested interpreter, profile, environment and working directory. |
| Scope, resolution, behavior, or output is uncertain | TC for supervision. If TC cannot preserve required semantics or lacks authorization, hold. |

Judge the entire operation. Account for aliases, functions, dynamic
invocations, expansions, nested expressions, pipelines, compounds, loops,
UNC paths, remote mounts, and links. Any hidden or unresolved work goes to
TC. A literal `Get-Content` or `cat` of one known small local regular file
is a native candidate. A huge or unknown file, `Get-Content -Wait`, and
`tail -f` go to TC. Confirm byte size and upstream work even if the command
limits the number of lines returned.

For native work, use an equivalent direct tool when available, such as a
bounded file read, and reserve shell startup for work that needs it.
Use the existing TC argv, shell, or specialized operation that preserves the
required semantics. Follow an unfinished invocation by its existing job or
session handle. Exceeding an estimate never triggers a rerun or a route switch.
