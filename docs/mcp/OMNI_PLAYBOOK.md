# Omni Playbook -- the agent decision tree

Audience: an LLM agent (or the human configuring one) deciding WHICH
Terminal Commander tool to reach for. This is a how-to guide: pick the
lane, run it, read the bounded result. It is not a reference for every
field -- that is `docs/mcp/TOOL_CONTROL_SURFACE.md`.

"Omni" is the program promise: an agent should never need a separate raw
terminal tool. This page is the map from intent to tool. Every lane
returns BOUNDED, COMBED signals -- never raw stdout/stderr.

When a harness offers both native tools and TC, apply the
[pre-tool routing table](../../AGENTS.md#native-tools-or-terminal-commander)
first. The map below starts once you choose the TC lane.

Language: ASCII only.

## The one-screen decision tree

Default profile: argv first. Decompose pipelines before any shell lane.
`shell_exec` is on by default: the default `full_access` profile denies
nothing (`[policy.caps] allow_shell = false` or a hardened profile turns
it off); it is still not the first branch or the remedy when a call is denied.

```text
Need to run or observe something?
|
+-- DEFAULT: run a program by argv (do this first)
|     +-- An activated recipe matches the task
|     |     -> recipe_run { recipe_id, scope: {kind: global} }
|     |        (compact: recipe action=run; pass intended_example unchanged)
|     |        Guide: docs/integrations/recipe-registry.md
|     +-- It has a rule pack (cargo, pytest, npm, docker, kubectl, git, ...)
|     |     -> registry_import_pack <pack>   (once)   then
|     |     -> run_and_watch argv=[...] rules=[...]
|     |        OR command_start_combed argv=[...] + bucket_wait
|     |        (active pack rules apply either way)
|     +-- No pack, but you know what to match
|           -> run_and_watch argv=[...] rules=[{"pattern":"ERROR"}]
|              OR command_start_combed argv=[...]
|
+-- Read or write a file? Use file tools, not a shell reader.
|     +-- Read a bounded window / search one file
|     |     -> file_read_window { path, start_line?, max_lines? }
|     |     -> file_search { path, query }           (bounded matches + pointers)
|     +-- Write content to a file
|           -> file_write { path, content, create_dirs? }
|              (policy-gated by paths.write_allow; audited BEFORE the write;
|               bounded size; atomic temp+rename, no torn writes; MUTATING /
|               non-idempotent -- the client never auto-retries it. read_only_observer
|               denies it; repo_only confines it to $REPO_ROOT.)
|     NOT type, Get-Content, cat, or a shell pipeline.
|
+-- Interactive program / REPL (python, psql, a prompt that asks back)?
|     -> pty_command_start  then  pty_command_write_stdin
|        (dual backend: unix pty-process + Windows ConPTY)
|
+-- Pipeline, redirect, compound, or PowerShell one-liner?
|     DECOMPOSE FIRST into argv steps or the file tools above.
|     shell_exec comes only after that split, and only while allow_shell
|     is on (the full_access default; `[policy.caps] allow_shell = false`
|     hardens). Denied is not a cue to call it again.
|
+-- PolicyDenied on shell misuse?
|     Stop the denied invocation. A recovery hint can identify a direct
|     argv operation or an activated recipe. Verify the alternative's
|     independent authorization and semantics before considering it.
|     Guide: docs/integrations/recipe-registry.md.
|
+-- Multi-step work that shares cwd/env (cd build; cmake ..; make)?
|     -> shell_session_start  then  shell_session_exec (one line per step)
|        (needs allow_session; on under the default full_access, off on
|         the hardened profiles; UNIX-ONLY)
|        save/restore with workspace_snapshot_create / _apply
|        Not a substitute for a denied shell_exec.
|
+-- Output whose format you do NOT know yet?
|     -> run it on the argv lane, then command_output_tail
|        -> registry_suggest_from_samples { samples: [...] }   (DRAFT rules)
|        -> registry_test  ->  registry_upsert  ->  registry_activate
|        (suggest NEVER auto-activates; you drive the loop)
|
+-- Run any of the above on a REMOTE host?
|     -> add target_id=<id> to the command tools (needs allow_remote; on under
|        the default full_access, off on the hardened profiles;
|        reached only via an operator-established ssh -L forward, no public TCP)
|
+-- A privileged system op (install a package, restart a service)?
      -> privileged_* tools  WHEN ENABLED.  As of this program: NOT AVAILABLE
         (P4 is plan-only; omni_status reports available:false,
          reason:"threat_review_pending"). Until then this branch is closed.
```

## 1. Run something known: import a pack, then run

For a tool that has a curated rule pack, import the pack once, then run.
The pack supplies expert signal extraction so you do not hand-author
JSON.

```text
registry_import_pack pack="cargo"
run_and_watch argv=["cargo","test"] rules=[{"pattern":"FAIL"}]
```

25 packs ship (import by name): `ansible`, `apt`, `bundler`, `cargo`,
`choco`, `cleanup`, `docker`, `dotnet`, `gcc`, `generic.terminal`,
`git`, `go`, `kubectl`, `make`, `msbuild`, `npm`, `pip`, `pnpm`,
`pytest`, `ssh`, `systemd`, `terraform`, `uv`, `winget`, `yarn`.

If you run a known tool WITHOUT its pack, a command-start response may
carry a `hint: { kind: "pack_available", pack, action:
"registry_import_pack" }` -- that is the daemon telling you a pack
exists. Prefer SCOPED activation (`{"kind":"job","job_id":...}`) or
per-command inline rules over global activation, so a `warning:` matcher
meant for one tool does not fire on every command.

`run_and_watch` is the one-shot workhorse: start, wait (bounded) for
rule signals + exit, return both. A quiet command (zero matches) returns
a RECEIPT (exit code, lines suppressed, short tail), never a bare empty
success. To follow one existing job, pass its bucket and cursor to
`bucket_wait`. After pending signals are delivered, `wake_reason="exit"`
includes the terminal `job_exit` payload.

#### Repeated inline-rule matches

The default five-second folding window is measured from the last matching
event's timestamp. A repeat with the same rule ID and version, event kind,
and capture values updates the retained signal's `count` and `last_seen`.
The captures normally include the matched line. High and Critical signals
are exempt. Watch and inline-rule inputs have no folding switch.

With Node.js on PATH, this Code Mode example prints three lines in order.
Set `compact = True` to see the compact projection.

```python
compact = False
watch = run_and_watch(
    argv=["node", "-e", "console.log('repeat'); setTimeout(() => console.log('single'), 50); setTimeout(() => console.log('repeat'), 100);"],
    rules=[{"pattern": "."}],
    wait_until="exit",
    compact=compact,
)
reread = bucket_events_since(
    bucket_id=watch["bucket_id"], cursor=0, kind_filter="match", compact=compact,
)
tail = command_output_tail(job_id=watch["job_id"])
{"watch": watch, "reread": reread, "tail": tail}
```

Both watch projections and the bucket reread retain `repeat` with
`count: 2` beside `single`. An omitted compact `count` means one occurrence.
`signal_count: 2` counts signal rows in the watch response. The signal cap,
read filters, and bucket eviction can all leave matches outside that response
or a later reread.

The raw tail returns `["repeat", "single", "repeat"]` for the same job. It
reads the output frame ring, which retains up to 4,096 frames or 1 MiB per
source, whichever limit is reached first. Each frame is capped at 8 KiB.
A request returns up to 200 lines and 64 KiB. Check `evicted_frames`,
`truncated_lines` and `truncated_bytes` before using the tail as a record
of the output. For complete unbounded output, direct the child to write a file.

To wait until any of several jobs exits, call `subscription_open` with
`sources={"kind": "jobs", "jobs": job_ids}`, then `subscription_pull`. Read
terminal liveness and events such as `command_exited`, and close the
subscription when done. One pull waits up to 8 seconds. A `code_execute` call
has a 120-second default budget and a 300-second ceiling. Keep the existing
IDs across timeouts.

## 2. Pipelines and one-liners: decompose first

A pipeline, redirect, compound, or PowerShell one-liner is not a reason
to call `shell_exec`. Split it into argv calls (`run_and_watch` or
`command_start_combed`, plus a pack when one exists) or into file tools
(`file_read_window`, `file_search`, `file_write`). Do not read files
with `type`, `Get-Content`, `cat`, or a shell pipeline. Shell
interpreters as `argv[0]` on the argv lane are denied while `allow_shell`
is off (retry with a real argv array); once `allow_shell` is on they run
tagged `nested_shell` in the audit instead of being denied outright.

`shell_exec` is for a line that is still irreducible after that split,
and only while `allow_shell` is on in the daemon config TOML. It is on
in the default `full_access` profile; `[policy.caps] allow_shell =
false` hardens. It is not an MCP parameter, and it is not the first
remedy when a call is denied.

```text
shell_exec { shell_line: "grep -r TODO src | wc -l" }
```

- With `allow_shell` off (a hardened profile, or `[policy.caps]
  allow_shell = false`) this returns `PolicyDenied` (see below).
- Output is combed exactly like the argv lane -- never raw.
- Details and the residual-risk discussion: `docs/runtime/SHELL_RUNTIME.md`
  and `POLICY.md` section 4.1.

### On shell PolicyDenied

Shell misuse returns MCP `-32602` with structured `data`. The
full-surface tool and the compact `command` facade share that data.
No-match golden copy: `crates/mcp/tests/fixtures/a2/shell_capability_off.json`.
A matching recipe uses `crates/mcp/tests/fixtures/a2/retry_with_recipe.json`.

- `kind` = `policy_denied`
- `deny_class` is `shell_capability_off`, `shell_interpreter_denied`,
  or `profile_forbids_shell`
- `intended_tool` = `run_and_watch`
- `intended_example` = `{"argv":["git","status"]}` (argv only; never
  `shell_line`)
- `alternatives` lists argv, file, and PTY tools only; a denied
  `shell_exec` is never offered back
- `recover_hint` = `retry_with_argv` when no recipe matches

The hint identifies a direct `run_and_watch` or `command_start_combed`
argv operation for independently authorized, equivalent work. The deny
also names the active profile and the config key that changes it
(`[policy] profile = "full_access"`). Owner decision
(2026-09-28): `full_access` is the default and inherits the harness's trust.

When the daemon sets `recipe_id` and `recipe_scope` on that deny, three
fields change: `recover_hint` = `retry_with_recipe`, `intended_tool` =
`recipe_run`, `intended_example` =
`{"recipe_id":"...","scope":{"kind":"global"}}`. If the recipe is
independently authorized and equivalent, pass that object unchanged.
More than one runnable scope keeps the argv steer.
Alternatives stay the argv list above. Operator guide:
`docs/integrations/recipe-registry.md`.

Discover's catalogue steer stays the argv default when the daemon is up
and `allow_shell` is off. The `shell_exec` catalogue row is
`available: false` with `unavailable_reason`
`allow_shell capability is off in the active policy profile` and
`steer` (`intended_tool` `run_and_watch`, `intended_example`
`{"argv":["git","status"]}`, `recover_hint` `retry_with_argv`).
`omni_status.matrix.shell_exec` repeats `available: false`, `reason`
(that same string), and the same `steer`. `beachhead` is then a
`direct_argv` or `wsl_argv` route whose `argv_template` ends in
`{args...}`.

## 3. Multi-step shared state: shell sessions

When steps share working directory and environment, use a persistent
session instead of re-passing `cwd`/`env` on every call.

```text
shell_session_start { }                         -> { session_id, ... }
shell_session_exec  { session_id, line: "cd build" }
shell_session_exec  { session_id, line: "cmake .." }
shell_session_exec  { session_id, line: "make" }
shell_session_status{ session_id }              -> { state, cwd, env_snapshot, ... }
workspace_snapshot_create { session_id }        -> { snapshot_id }
workspace_snapshot_apply  { snapshot_id, session_id }
shell_session_stop  { session_id }
```

- Gated by `allow_session` (on under the default `full_access`, OFF on
  the hardened profiles) and UNIX-ONLY: on a non-unix
  daemon the session tools return `UnsupportedPlatform`.
- `cd` state persists because the shell process is persistent.
- `status.cwd` is BEST-EFFORT (it tracks plain `cd <single-arg>` only).
  To read the authoritative directory, `shell_session_exec` a `pwd` and
  read the combed signal. See `docs/runtime/SHELL_SESSION.md` section 6.
- A start past `max_sessions` is refused loudly (`SessionLimitExceeded`),
  never a silent hang.

## 4. Interactive / REPL: pty_command

For a program that prompts and reads back -- a REPL, an installer that
asks a question -- use the PTY lane:

```text
pty_command_start { argv: ["python3"] }         -> { job_id, bucket_id, ... }
pty_command_write_stdin { job_id, data: "print(1+1)\n" }
pty_command_stop { job_id }
```

- Dual backend: unix `pty-process` and Windows ConPTY. `system_discover`
  reports per-host availability and the `omni_status.pty.platform`
  string (`posix`, `windows_conpty`, or `unavailable`).
- The secret-prompt guard refuses LLM-supplied input while a password
  prompt is detected.
- A PTY job's lifecycle is readable with `command_status` using its `job_id`,
  and its counters are REAL -- the status read is answered by the PTY lane that
  owns the probe. This is also the only surface that reports a FINISHED PTY
  job's exit code, because `pty_command_list` filters terminal jobs out.
  Every status response carries `outcome_trust` (`observed` | `reconstructed` |
  `abandoned`) saying how the daemon knows. A job the daemon has no record of
  is the `job_lost` error, not a trust value.
- Honest host caveat: live Windows ConPTY child-output end-to-end is
  gated behind `TC_CONPTY_E2E=1` and not yet fully closed on every dev
  host; check `system_discover` before relying on it on native Windows.

## 5. Unknown output: tail, suggest, test, activate

When you do not know the output format yet, do NOT guess a rule. Run the
command, read a bounded tail, then let the daemon PROPOSE draft rules
from the samples -- and you drive them to activation.

```text
run_and_watch argv=["df","-h"] rules=[]         (or command_start_combed)
command_output_tail { job_id }                  -> bounded last lines (200 / 64 KiB)
registry_suggest_from_samples { samples: [<tail lines>] }
   -> { proposed_rules: [...], confidence: "heuristic",
        next_steps: ["registry_test","registry_upsert","registry_activate"] }
registry_test    { ... }                        (does the draft match?)
registry_upsert  { ... }                        (persist a new immutable version)
registry_activate{ ... }                        (scope it: job/bucket/probe/global)
```

Invariant: `registry_suggest_from_samples` is pure-Rust heuristics and
NEVER auto-activates. The loop is always suggest -> test -> activate, and
activation is your explicit step. `command_output_tail` is for one-off
exploration; for a recurring signal, define a rule instead of tailing
every time.

Optional always-on baseline: the operator can set
`sifters.universal_extractors = true`, which emits bounded LOW-severity
error/warning/exit/progress signal for a command that has NO
tool-specific rule. That is a config behavior, not a tool you call.

Important and intentional: universals are a FALLBACK, not an additive
layer. They emit ONLY when no scoped active rule and no inline rule
apply to the command. If ANY pack rule or inline rule is in play, the
flag adds nothing -- a real pack always out-ranks the baseline, and the
universals are NOT merged alongside it. So enabling the flag does not
sprinkle baseline LOW signal onto pack-covered commands; it only covers
the otherwise-uncovered ones. This conservative behavior is by design.

## 5b. Size a build with `limits`

Every start is governed: a memory ceiling for the whole job tree and a lower
CPU priority, from the daemon's `[governor]` defaults (`policy_status` shows
them). To size one job, pass `limits` on `run_and_watch`, `command_start_combed`,
`shell_exec`, `recipe_run` or `pty_command_start`:

```json
{"argv": ["cargo", "test", "--workspace"],
 "limits": {"memory": "50%", "priority": "below_normal"},
 "rules": [{"pattern": "^error|FAILED|test result"}],
 "wait_until": "exit"}
```

- `memory` is `"24GiB"`, `"512MiB"`, bytes, `"40%"` of host memory, or
  `"none"`. Read `limits_applied` in the reply: it is what the job really runs
  with. If `limits_clamped` is non-empty the daemon does not let you raise that
  axis above its default; do not retry with a bigger number.
- `exit_reason: "memory_ceiling"` (with `peak_memory_bytes`) means the job's own
  ceiling stopped it, so the failure is the limit, not your code. Retry with
  less parallelism (`cargo test -j 2`, `make -j2`) rather than a bigger limit.
- `exit_reason: "host_ceiling"` means the daemon's jobs together exceeded the
  shared ceiling while this job was under its own limit. Check which jobs were
  running, then lower their limits or `-j`; do not assume the newest job was
  the victim. On Linux the kernel's OOM killer picks the victim inside the
  shared cgroup, usually the largest job, so the job holding memory can be the
  one flagged while a newcomer finishes. On Windows the job whose commit was
  refused is the one that fails. On Windows both reasons are kernel facts
  attributed to this exact job. On Linux `memory_ceiling` is a fact but
  `host_ceiling` is an inference: a job that failed for another reason can be
  flagged while a concurrent job sits at the host ceiling. A stop never
  carries one.
- `peak_memory_bytes` on Windows counts a refused commit: one 1 GiB allocation
  refused under a 100 MiB limit reports about 1.1 GB with `memory_ceiling`, so
  the peak can exceed the limit. On Linux cgroup it is `memory.peak` and stays
  at or below the limit. After a stop, Windows shows `cancelled` at once and
  fills the peak when the tree is reaped, typically within about two seconds;
  Linux has it at once.
- `governor` names the mechanism (`job_object`, `cgroup`, `rlimit`) or says
  `unavailable` with a reason; in the last case the job ran with no ceiling.
  `host_ceiling_joined: false` means the job could not join the installed
  host ceiling (audited as `governor_unavailable`, reason
  `host_ceiling_join_failed`).
- Under `rlimit` (a daemon started from a plain `wsl.exe` shell, no systemd)
  the default memory is NOT applied, there is no peak and no `exit_reason`,
  and `policy_status` `host_ceiling_mode` is `unavailable`. Pass an explicit
  `limits.memory` to opt in, or run the daemon from the systemd user unit.
- This is a guardrail: work handed to `wsl.exe` or docker from Windows runs
  outside the Job Object and is not capped.

## 6. Remote hosts: target_id

To run a daemon-backed tool against a remote host, add `target_id`:

```text
target_list { }                                 -> { targets: [{ target_id, host, reachable }] }
target_probe { target_id }                      -> { reachable, daemon_version? }
run_and_watch argv=[...] rules=[...] target_id="build-box"
```

- Gated by `allow_remote` (on under the default `full_access`, OFF on the
  hardened profiles).
- Transport is an operator-established `ssh -L` forward to the REMOTE
  daemon's LOCAL socket. There is NO public TCP listener, and the
  adapter never spawns ssh -- the operator sets up the tunnel.
- Combing happens on the remote daemon, so the bounded/structured signal
  contract is identical local vs remote.
- Honest caveat: federation is proven via a second-local-socket
  simulation; real-SSH transit is not yet exercised in CI (no sshd in
  the smoke env). `target_id` is wired on the command path; it is not
  yet threaded through all 60 full-surface tools.

## 7. Privileged system ops: NOT AVAILABLE (plan-only)

Installing a package or restarting a service would use the `privileged_*`
tools WHEN ENABLED. They are NOT shipped in this program: P4 is
plan-only, blocked on a threat review. `system_discover` reports
`omni_status.privileged_helper = { available: false, reason:
"threat_review_pending" }`. Do not attempt this branch until that
review is signed off. Design and rationale:
`docs/security/PRIVILEGE_HELPER_THREAT_REVIEW.md`.

## 8. Cross-cutting rules

These apply to every lane:

- `wait_exhausted: true` means STILL RUNNING -- poll `command_status`,
  do not treat it as finished.
- `degraded: true` means an IPC error interrupted a wait -- follow the
  `recover_hint` (re-attach with the returned `job_id`).
- Pass `compact: true` on signal-returning tools for a smaller
  projection when you only need summary/stream/seq/severity. Compact is
  PRESENTATION-ONLY and DROPS the id and rule metadata (`event_id`,
  `bucket_id`, `source`, `pointer`, rule fields); the event store keeps
  the full record. If you need an `event_id` -- e.g. to call
  `event_context` -- do NOT read it off a compact response (it is not
  there): re-fetch the full event via `bucket_events_since` /
  `bucket_wait`. Do not drive automated actions off compact alone.
- Pass `wait_until: "exit"` on wait-capable tools to wait for exit
  (server-capped; a still-running response carries `poll_hint_ms`).
- `strip_ansi` defaults true on `command_start_combed` / `run_and_watch`
  (the raw frame is kept internally for context).
- Never ask for unbounded output. Every response is intentionally
  capped and truncation is always flagged.

## 9. See also

- `docs/mcp/TOOL_CONTROL_SURFACE.md` -- the full per-tool contract.
- `docs/runtime/SHELL_RUNTIME.md` -- `shell_exec` (one-shot lane).
- `docs/runtime/SHELL_SESSION.md` -- persistent sessions + snapshots.
- `POLICY.md` section 4.1 -- the `[policy.caps]` capabilities.
- `README.md` -- the omni tool surface and safety posture.
- A2 teach envelopes. With no matching recipe, `recover_hint` is
  `retry_with_argv` and `intended_tool` is `run_and_watch`. When the
  daemon sets `recipe_id` and `recipe_scope`, `recover_hint` is
  `retry_with_recipe`, `intended_tool` is `recipe_run`, and
  `intended_example` includes both fields. `allow_shell` is on in the
  default `full_access` profile; `[policy.caps] allow_shell = false`
  hardens. Guide: `docs/integrations/recipe-registry.md`.
