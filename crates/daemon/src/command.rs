// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright 2026 The Terminal Commander Authors

//! Daemon command runtime (TC38).
//!
//! Wires `command_start_combed` into the daemon. Non-PTY only. argv
//! is the only execution form accepted at TC38; shell-string
//! passthrough is forbidden by `POLICY.md` and explicitly out of
//! scope until a later goal authorizes it.
//!
//! Pipeline:
//!
//! ```text
//! CommandRuntime::start_combed
//!   -> PolicyEngine::evaluate(CommandStart)            // pre-spawn gate
//!   -> Router::bucket_create + ProbeId mint            // owns the bucket
//!   -> ProcessProbe::spawn                             // tokio child + sifter
//!        | DaemonEventSink (forwards drafts to Router::bucket_append)
//!        | ContextRingManager (raw frames for event_context only)
//!   -> JobManager::start                               // lifecycle tracking
//!   -> spawn waiter task: marks Running -> Exited/Failed/Cancelled
//!                         appends synthetic command_exited / command_failed
//!                         audits ipc_command_exit / ipc_command_killed
//! ```
//!
//! Source-status: live (TC38) for argv command execution on Unix
//! and Windows (tokio::process::Command). PTY-backed interactive
//! commands are handled SEPARATELY in `pty_command.rs` (TC44, shipped);
//! this runtime does NOT touch stdin or pseudo-terminals.
//!
//! Windows: `ProcessProbe::spawn` applies `CREATE_NO_WINDOW` for combed runtime
//! spawns. JS bridge (`lib/wsl/spawn.js`) intentionally does NOT — WWS04 EDR
//! legitimacy ritual. See `docs/release/windows-wsl-bridge-contract.md` §4.4.

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use terminal_commander_core::{
    ActivationScope, BucketConfig, BucketId, ContextRingManager, EventDraft, JobConfig, JobId,
    JobManager, JobRecord, JobState, ProbeId, RuleDefinition, shell_argv_denied,
    shell_deny::{is_wsl_carrier, launched_argv},
    shell_interpreter_denied,
};
use terminal_commander_probes::{EventSink, ProcessProbe, ProcessProbeConfig, ProcessProbeMetrics};
use terminal_commander_sifters::SifterRuntime;
use terminal_commander_store::AuditEntry;
use terminal_commander_supervisor::ensure::split_wslenv;
use tokio::sync::oneshot;

use crate::activation::ActivationRegistry;
use crate::audit::AuditSink;
use crate::governor::GovernorOutcome;
use crate::policy::{PolicyAction, PolicyDecision, PolicyEngine, PolicyProfile};
use crate::router::Router;
use crate::store_actor::StoreClient;

/// Maximum argv size accepted in a single request. Prevents an
/// operator from smuggling raw stream content as "command args".
pub const MAX_ARGV_ITEMS: usize = 256;
/// Maximum length of any single argv item (32,768 bytes).
///
/// Matches the Windows CreateProcessW command-line ceiling (UTF-16 chars),
/// so a validated item is within what the OS can spawn; Linux's per-arg
/// limit is 128 KiB. Larger payloads belong in a file (`file_write`, then
/// run the script).
pub const MAX_ARGV_ITEM_BYTES: usize = 32_768;

/// Closed-set deny list for `argv[0]` basenames at the command-
/// runtime layer.
///
/// This is the **shell-bridge guard**: `command_start_combed` MUST
/// NOT become an unrestricted shell entry point. Any known shell
/// interpreter is rejected before the policy engine even sees the
/// request. The canonical list lives in `terminal_commander_core` so
/// recipe validation cannot drift from this gate.
///
/// Distinct from `policy::COMMANDS_DENY` (which targets privilege
/// escalators: sudo, doas, su, pkexec, kexec, polkit-agent,
/// polkit-auth-agent-1).
///
/// The opt-in is `[policy.caps] allow_shell` (on in the default
/// `developer_local` profile): with it on, a matched argv runs after the
/// `PolicyAction::CommandShellStart` check with a `nested_shell` audit
/// tag; with it off, this guard denies.
pub use terminal_commander_core::SHELL_INTERPRETERS_DENY;

/// US8 (FR-060): classification of a `wsl`/`wsl.exe` argv for the
/// nested-shell gate. Inspection is argv-only; `SHELL_INTERPRETERS_DENY` is
/// the sole interpreter authority. See
/// `specs/002-dogfood-remediation/contracts/policy-wsl.md` (normative).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WslArgvClass {
    /// argv[0] is not a wsl carrier -> the existing argv[0] guard applies.
    NotWsl,
    /// A WSL management invocation (`--list`, `--status`, ...): no command
    /// payload; runs exactly as today.
    Management,
    /// `-e`/`--exec` direct-exec of a non-shell program: no shell
    /// interpretation; runs exactly as today.
    NonShellPayload,
    /// The payload is a shell, or is handed to the distro's default shell by
    /// WSL itself. Governed by `allow_shell`.
    NestedShell { interpreter: String },
    /// An unrecognized construction in payload position -> fail closed.
    UnknownConstruction,
}

/// Recognized WSL management flags (policy-wsl.md step 2). When the FIRST
/// argument is one of these, the invocation manages WSL itself and carries
/// no command payload.
const WSL_MANAGEMENT_FLAGS: &[&str] = &[
    "--list",
    "-l",
    "--status",
    "--version",
    "--help",
    "--shutdown",
    "--terminate",
    "-t",
    "--set-default",
    "-s",
    "--set-version",
    "--export",
    "--import",
    "--import-in-place",
    "--mount",
    "--unmount",
    "--update",
    "--install",
    "--uninstall",
    "--manage",
    "--set-default-user",
    "--unregister",
    "--distribution-id",
    "--system-distro-info",
];

/// Basename of an argv token, split on BOTH `/` and `\` regardless of host
/// OS. `std::path::Path::file_name` only splits on the host separator, so a
/// Windows `C:\...\wsl.exe` argv would not decompose on Linux -- the WSL gate
/// must classify identically on every platform.
fn argv_basename(token: &str) -> &str {
    token.rsplit(['/', '\\']).next().unwrap_or(token)
}

/// The carrier basename to name in a WSL deny error (e.g. `wsl.exe`).
pub(crate) fn wsl_carrier_label(argv0: &str) -> String {
    argv_basename(argv0).to_owned()
}

/// Keep secret-shaped variables out of WSL on every spawn both argv lanes make.
///
/// `wsl.exe` forwards every Windows variable NAMED in `WSLENV` into the
/// Linux process, so an ambient `WSLENV=SUDO_PASSWORD/u` hands the password
/// to whatever the model runs there, directly or through any program that
/// launches WSL further down. This sets the child's `WSLENV` to the ambient
/// value minus entries whose NAME is secret-shaped and returns those names
/// (never a value); with nothing to drop the env is left alone. A `WSLENV`
/// the caller passes in `env` is used as given. Windows only: that is the
/// side `wsl.exe` forwards from.
#[cfg_attr(
    not(windows),
    allow(clippy::missing_const_for_fn, clippy::needless_pass_by_ref_mut)
)]
pub(crate) fn filter_wslenv_for_spawn(
    env: &mut Vec<(std::ffi::OsString, std::ffi::OsString)>,
) -> Vec<String> {
    #[cfg(windows)]
    if let Some((value, dropped)) = wslenv_for_spawn(env, std::env::var("WSLENV").ok().as_deref()) {
        env.push(("WSLENV".into(), value.into()));
        return dropped;
    }
    #[cfg(not(windows))]
    let _ = env;
    Vec::new()
}

/// [`filter_wslenv_for_spawn`]'s rule with the ambient value passed in:
/// `Some((child WSLENV, dropped names))`, or `None` to leave the env alone.
#[cfg_attr(not(windows), allow(dead_code))]
fn wslenv_for_spawn(
    env: &[(std::ffi::OsString, std::ffi::OsString)],
    ambient: Option<&str>,
) -> Option<(String, Vec<String>)> {
    if env.iter().any(|(k, _)| k.eq_ignore_ascii_case("WSLENV")) {
        return None;
    }
    let (kept, dropped) = split_wslenv(ambient?);
    (!dropped.is_empty()).then_some((kept, dropped))
}

/// The dropped names a start response reports: only for a command that
/// plausibly runs WSL (an argv element, a shell line included, mentions `wsl`
/// in any case). Every spawn is still filtered; `self_check` names the
/// variables whatever runs, so `echo` does not carry the note.
pub(crate) fn wslenv_dropped_to_report(argv: &[String], dropped: Vec<String>) -> Vec<String> {
    if argv.iter().any(|a| a.to_ascii_lowercase().contains("wsl")) {
        dropped
    } else {
        Vec::new()
    }
}

/// The `self_check` line naming the secret-shaped variables an ambient
/// `wslenv` exposes to WSL. Names only; `None` when there are none.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn wslenv_exposure_line(wslenv: &str) -> Option<String> {
    let (_, names) = split_wslenv(wslenv);
    (!names.is_empty()).then(|| {
        format!(
            "warning: the daemon's WSLENV names secret-shaped variables: {}. TC keeps them \
             out of the commands it starts; any other program that launches WSL from \
             this environment forwards them.",
            names.join(", ")
        )
    })
}

/// US8 (FR-060): classify a full argv for the WSL nested-shell gate,
/// implementing policy-wsl.md steps 1-4 exactly. Argv-only; file contents
/// are never inspected. Shared by both argv lanes (`command_start` and
/// `pty_command_start`) so a payload denied on one lane is denied on the
/// other.
pub(crate) fn classify_wsl_nested_shell(argv: &[String]) -> WslArgvClass {
    // Step 1 -- carrier detection: the launched program (past wrappers such
    // as `env`/`nohup`, core `launched_argv`) has basename wsl / wsl.exe
    // (case-insensitive, any path form, plus the interpreter deny's Win32
    // trailing dot/space and `::$DATA` normalize).
    let launched = launched_argv(argv);
    let argv: Vec<&str> = launched.iter().map(String::as_str).collect();
    if !argv.first().is_some_and(|a| is_wsl_carrier(a)) {
        return WslArgvClass::NotWsl;
    }

    let rest = &argv[1..];

    // Step 2 -- management (first argument only).
    if let Some(first) = rest.first()
        && WSL_MANAGEMENT_FLAGS.contains(first)
    {
        return WslArgvClass::Management;
    }

    // Step 3 -- skip selectors, note the introducer, find the payload start.
    let mut i = 0;
    let mut exec_introduced = false;
    while let Some(tok) = rest.get(i).copied() {
        match tok {
            // Value-less selectors.
            "~" | "--system" => i += 1,
            // Selectors taking a value: skip the flag and its argument.
            "-d" | "--distribution" | "-u" | "--user" | "--cd" | "--shell-type" => i += 2,
            // Direct-exec introducer: the payload follows, no shell.
            "-e" | "--exec" => {
                exec_introduced = true;
                i += 1;
                break;
            }
            // End-of-options: the payload is handed to the default shell.
            "--" => {
                i += 1;
                break;
            }
            // An unrecognized flag before any payload/introducer -> fail closed.
            flag if flag.starts_with('-') => return WslArgvClass::UnknownConstruction,
            // A bare (non-flag) token: payload start, shell-interpreted.
            _ => break,
        }
    }

    // Step 4 -- classify the payload.
    let payload = rest.get(i..).unwrap_or(&[]);
    let Some(first_tok) = payload.first() else {
        // Empty payload (bare wsl, or selectors with no command) -> the
        // distro's default interactive shell.
        return WslArgvClass::NestedShell {
            interpreter: "default shell".to_owned(),
        };
    };

    let interpreter = shell_interpreter_denied(first_tok);
    if exec_introduced {
        // Direct exec: a shell only if the program itself is an interpreter.
        interpreter.map_or(WslArgvClass::NonShellPayload, |name| {
            WslArgvClass::NestedShell {
                interpreter: name.to_owned(),
            }
        })
    } else {
        // Bare or `--`-introduced: WSL shell-interprets the whole line, so it
        // is a nested shell regardless of the program it names.
        WslArgvClass::NestedShell {
            interpreter: interpreter
                .map_or_else(|| "default shell interpretation".to_owned(), str::to_owned),
        }
    }
}

/// Severity floor for the bucket attached to a command. Audit row
/// is emitted regardless; the bucket is the LLM-visible signal
/// stream.
pub const DEFAULT_COMMAND_SEVERITY_MIN: terminal_commander_core::Severity =
    terminal_commander_core::Severity::Info;

/// Upper bound on how long a graceful shutdown waits for in-flight
/// command lifecycle waiters to finish before aborting them. Matches
/// the IPC connection drain ceiling (`server.rs::DRAIN_CEILING`,
/// `pipe_server.rs::PIPE_DRAIN_CEILING`, 10 s) so the two drains have
/// symmetric bounds.
const LIFECYCLE_DRAIN_CEILING: Duration = Duration::from_secs(10);

/// Errors raised by the command runtime.
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("policy denied command_start: {0}")]
    PolicyDenied(String),
    #[error(
        "shell interpreter '{0}' denied: allow_shell is off. Run the program directly as argv, \
         or set [policy.caps] allow_shell = true to allow it here and in shell_exec"
    )]
    ShellInterpreterDenied(String),
    /// US8 (FR-060): a shell smuggled through a `wsl`/`wsl.exe` carrier.
    /// Distinct from [`Self::ShellInterpreterDenied`] (bare `argv[0]`) so the
    /// teaching error can name the carrier; maps to the SAME
    /// `IpcErrorCode::ShellInterpreterDenied` wire code.
    #[error(
        "nested shell interpreter '{interpreter}' denied inside a '{carrier}' invocation: \
         allow_shell is off. Run '{carrier} -e <program>' directly, or set \
         [policy.caps] allow_shell = true to allow it here and in shell_exec"
    )]
    WslNestedShellDenied {
        interpreter: String,
        carrier: String,
    },
    #[error("argv must not be empty")]
    EmptyArgv,
    #[error("argv has {0} items; cap is {MAX_ARGV_ITEMS}")]
    ArgvTooLong(usize),
    #[error("argv item {index} is {len} bytes; cap is {MAX_ARGV_ITEM_BYTES}")]
    ArgvItemTooLong { index: usize, len: usize },
    #[error("bucket create error: {0}")]
    Bucket(#[from] terminal_commander_core::BucketError),
    #[error("sifter build error: {0}")]
    Sifter(String),
    #[error("process spawn error: {0}")]
    Spawn(#[from] terminal_commander_probes::ProcessProbeError),
    /// F7: the program in `argv[0]` does not exist (the OS spawn returned
    /// `ErrorKind::NotFound`). A non-existent program is a COMMAND ATTEMPT
    /// that failed, not a daemon/transport fault: the caller fixes their
    /// `argv0` (typo, wrong PATH). Carved out of [`Self::Spawn`] so the IPC
    /// boundary can surface a structured caller-fixable receipt
    /// (`error_kind: "program_not_found"`) instead of an opaque `Internal`
    /// MCP error. Every OTHER spawn error stays [`Self::Spawn`] (Internal).
    #[error("program not found: '{argv0}'")]
    ProgramNotFound { argv0: String },
    #[error("unknown job id: {0}")]
    UnknownJob(JobId),
    /// F2: a POSIX absolute path in argv on a Windows host daemon.
    #[error("argv[{index}] looks like a Linux/WSL path on a Windows daemon: '{path}'")]
    PosixPathOnWindows { index: usize, path: String },
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// The request's `limits` could not be parsed or resolved.
    #[error("invalid limits: {0}")]
    InvalidLimits(String),
    #[error("invalid isolated command: {0}")]
    InvalidIsolation(&'static str),
}

fn validate_isolated_command(req: &CommandStartRequest) -> Result<(), CommandError> {
    use crate::ipc::protocol::{
        MAX_COMMAND_ENV_ITEMS, MAX_COMMAND_INLINE_RULES, MAX_REQUEST_BYTES,
    };
    let invalid = CommandError::InvalidIsolation;
    if !req
        .argv
        .first()
        .is_some_and(|program| std::path::Path::new(program).is_absolute())
    {
        return Err(invalid("an absolute executable is required"));
    }
    let Some(cwd) = req
        .cwd
        .as_ref()
        .filter(|path| path.is_absolute() && path.is_dir())
    else {
        return Err(invalid(
            "an existing absolute working directory is required",
        ));
    };
    if req.env.len() > MAX_COMMAND_ENV_ITEMS || req.rules.len() > MAX_COMMAND_INLINE_RULES {
        return Err(invalid("environment or rule count exceeds limit"));
    }
    let mut bytes = cwd.as_os_str().len();
    let mut keys = std::collections::HashSet::new();
    for arg in &req.argv {
        if arg.contains('\0') {
            return Err(invalid("argv contains a NUL byte"));
        }
        bytes = bytes.saturating_add(arg.len());
    }
    for (key, value) in &req.env {
        if key.is_empty() || key.contains(['=', '\0']) || value.contains('\0') {
            return Err(invalid("invalid environment entry"));
        }
        if key.len() > MAX_ARGV_ITEM_BYTES || value.len() > MAX_ARGV_ITEM_BYTES {
            return Err(invalid("environment entry exceeds byte limit"));
        }
        let normalized = if cfg!(windows) {
            key.to_ascii_uppercase()
        } else {
            key.clone()
        };
        if normalized == terminal_commander_core::DAEMON_CHILD_ENV && value != "1" {
            return Err(invalid("TC_DAEMON_CHILD is reserved and must be 1"));
        }
        if !keys.insert(normalized) {
            return Err(invalid("duplicate environment key"));
        }
        bytes = bytes.saturating_add(key.len()).saturating_add(value.len());
    }
    if bytes > MAX_REQUEST_BYTES {
        return Err(invalid("request exceeds byte limit"));
    }
    Ok(())
}

/// Which lane started this combed job, threaded through
/// [`CommandRuntime::start_combed_inner`]. `Argv` is the default
/// command path: `argv[0]` is the program and shell interpreters are
/// denied unless `allow_shell` (`SHELL_INTERPRETERS_DENY`). `Shell` is the TC49
/// `shell_exec` lane: `argv` is assembled for the selected interpreter family,
/// the interpreter guard is skipped, and the verdict comes
/// from [`PolicyAction::CommandShellStart`] (gated by `allow_shell`).
///
/// Only THREE sites in `start_combed_inner` branch on this lane: the
/// shell-interpreter guard, the policy action, and the deny/allow audit
/// label. Everything from bucket allocation onward is shared verbatim.
///
/// A small reference-only enum (unit + two `&str`), so it is `Copy`:
/// passing it by value into `start_combed_inner` aliases nothing and
/// keeps the lane selector at the call sites readable.
#[derive(Clone, Copy)]
enum StartLane<'a> {
    Argv,
    Shell { shell_line: &'a str, shell: &'a str },
}

/// `command_start_combed` request shape. Plain Rust struct today;
/// the rmcp / IPC adapter at TC41 wraps it.
#[derive(Clone, Serialize, Deserialize)]
pub struct CommandStartRequest {
    /// Non-empty argv. `argv[0]` is the program; the rest are
    /// passed verbatim. Shell-string passthrough is forbidden.
    pub argv: Vec<String>,
    /// Working directory. Resolved by the OS; the policy gate may
    /// later reject paths outside the project root.
    pub cwd: Option<PathBuf>,
    /// Explicit environment to set on the child. Empty means
    /// inherit. Sensitive variables (none today) would be stripped
    /// here in a follow-up.
    pub env: Vec<(String, String)>,
    /// Bucket config (max_events / TTL). Defaults applied if None.
    pub bucket_config: Option<BucketConfig>,
    /// Optional rule set to bind. If None, the daemon's empty
    /// sifter is used (no events emitted). Hot rule rebinding is
    /// TC42 territory.
    pub rules: Vec<RuleDefinition>,
    /// Optional grace window between graceful and forced terminate.
    pub grace: Option<Duration>,
    /// Optional per-bucket tag for subscription routing (Phase 3). Recorded on
    /// the bucket source so a tag predicate can AND-filter to this probe.
    pub tag: Option<String>,
    /// Strip ANSI/CSI/OSC escapes before sifter matching and in emitted
    /// summaries (TC-B1, FR-026). Threaded into `ProcessProbeConfig`; the
    /// frame store always keeps the raw bytes. Defaults to `true` at the
    /// IPC boundary.
    pub strip_ansi: bool,
    /// Optional in-flight dedup nonce (TC-2). Threaded from
    /// `CommandStartParams::dedup_nonce` by `handle_command_start_combed`.
    /// When `Some`, `start_combed` collapses an in-flight duplicate carrying
    /// the SAME nonce to the SAME `(job_id, bucket_id)` instead of spawning
    /// twice. `None` falls back to a very short peer-scoped signature window.
    pub dedup_nonce: Option<String>,
    /// Shape of the no-silence receipt. `None` = the default (no head,
    /// 5-line tail). Clamped when the receipt is built.
    #[serde(default)]
    pub receipt_shape: Option<ReceiptShape>,
    /// Optional pre-hashed peer discriminator (TC-2 peer-scoped fallback).
    /// Computed in `handle_command_start_combed` from the dispatching
    /// `PeerIdentity` (uid/sid). Folded into the nonce-less fallback key so a
    /// sibling local client cannot guess another client's about-to-run command
    /// and receive its live `(job_id, bucket_id)`. `None` for callers without
    /// a resolvable peer (e.g. direct in-process tests).
    pub peer_discriminator: Option<u64>,
    /// Requested resource limits (resource governor). Omitted axes take the
    /// `[governor]` default; resolved and clamped in `start_combed_inner`.
    #[serde(default)]
    pub limits: Option<terminal_commander_ipc::JobLimitsSpec>,
}

impl std::fmt::Debug for CommandStartRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CommandStartRequest")
            .field("argv_items", &self.argv.len())
            .field("env_items", &self.env.len())
            .field("cwd", &self.cwd)
            .finish_non_exhaustive()
    }
}

// `CommandStartResponse`, `CommandReceipt`, and `CommandStatusResponse`
// are plain serde data over core types (`JobId`/`BucketId`/`ProbeId`/
// `JobState`). They moved into `terminal_commander_ipc::protocol`
// (Phase P1) so every IPC client shares the wire shape. The daemon
// runtime that builds these responses keeps using them via this
// re-import, and the crate-root `pub use command::{...}` surface stays
// stable.
pub use terminal_commander_ipc::protocol::{
    CommandReceipt, CommandStartResponse, CommandStatusResponse, OutcomeTrust, ReceiptShape,
};

/// EventSink that forwards drafts to the wired `Router`.
///
/// The router writes the event to the in-memory bucket manager AND
/// emits a `bucket_append` audit row through the TC35
/// `PersistentAudit` sink. No raw stream content is ever copied.
#[derive(Clone)]
struct DaemonEventSink {
    router: Arc<Router>,
    job_id: JobId,
    jobs: Arc<JobManager>,
}

impl std::fmt::Debug for DaemonEventSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DaemonEventSink")
            .field("job_id", &self.job_id)
            .finish_non_exhaustive()
    }
}

impl EventSink for DaemonEventSink {
    fn emit(&self, draft: EventDraft) -> Option<u64> {
        let bucket_id = draft.bucket_id;
        // Append through the router so the audit row lands.
        let ev = self.router.bucket_append(bucket_id, draft).ok()?;
        self.jobs.record_event(self.job_id);
        Some(ev.seq)
    }

    fn patch_dedupe_aggregate(
        &self,
        bucket_id: BucketId,
        patch: &terminal_commander_sifters::DedupeAggregatePatch,
    ) {
        let _ = self.router.bucket_patch_aggregation(bucket_id, patch);
    }
}

/// Per-job state tracked by [`CommandRuntime`]. Carries the live
/// counters, the rebind-able sifter handle, and the per-call inline
/// rules so a global activation change can recompute the merged
/// rule set without losing the inline rules the operator passed at
/// `start_combed` time (TC42b).
#[derive(Debug)]
struct JobBinding {
    process_identity: terminal_commander_core::ProcessIdentity,
    cpu_sampler: Arc<parking_lot::Mutex<terminal_commander_probes::job_cpu::JobCpuSampler>>,
    metrics: ProcessProbeMetrics,
    sifter: Arc<terminal_commander_sifters::SifterRuntime>,
    inline_rules: Vec<terminal_commander_core::RuleDefinition>,
    /// Identity triple used to resolve scoped activations on rebind
    /// (TC42c). `(bucket_id, job_id, probe_id)` is the per-job key
    /// the `ActivationRegistry::snapshot_for_job` lookup needs.
    bucket_id: BucketId,
    probe_id: ProbeId,
    /// No-silence receipt (TCE-ERG-1). Computed by the lifecycle
    /// waiter at child exit; read by `status()`. `None` until exit, or
    /// when any rule matched.
    receipt: Option<CommandReceipt>,
    /// Natural completion is externally visible only after the waiter has
    /// appended the lifecycle event, released dedup, published final metrics,
    /// and written the exit audit row. Cancellation remains immediately
    /// visible because `stop()` is itself the committing authority.
    completion_committed: bool,
    /// Bounded, ALREADY-REDACTED argv head (TC-4 Phase 4a): program name
    /// plus up to two tokens with credential spans masked. Computed once
    /// at `start_combed` via `redact_argv_head`; never holds a raw secret.
    argv_head: Vec<String>,
    /// TC-3: the probe's cancel handle, taken at spawn so `stop` can
    /// force-kill this job; `oneshot::Sender` is not Clone, which is why
    /// this struct dropped its Clone derive -- it is never whole-cloned.
    cancel: Option<oneshot::Sender<()>>,
    /// TC-3: a shared handle to the probe's LIVE metrics, cloned at spawn
    /// before the probe is moved into its lifecycle task. `stop` snapshots
    /// it to report the real frame/byte/event counts of a job it kills
    /// (the `metrics` field above is only populated at exit, so it would
    /// read zero for a still-running job). Mirrors the PTY runtime, which
    /// reads probe-side metrics before cancellation.
    metrics_live: Arc<parking_lot::Mutex<terminal_commander_probes::ProcessProbeMetrics>>,
    /// F1: argv runs a shell `-c` script holding a pipeline.
    pipeline_exit_masked: bool,
    /// Resource-governor outcome: the spawn-time mode and limit, replaced by
    /// the waiter at exit (peak included) together with the receipt. All
    /// `None` for an ungoverned job.
    governor: GovernorOutcome,
}

/// Identity triple for a single live job.
///
/// Exposed via [`CommandRuntime::live_jobs`] so the IPC layer can
/// validate a caller-supplied [`ActivationScope`] against the set of
/// known live entities before persisting an activation row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveJobIdentity {
    pub job_id: JobId,
    pub bucket_id: BucketId,
    pub probe_id: ProbeId,
}

/// Bounded report returned by [`CommandRuntime::rebind_all_jobs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RebindAllReport {
    /// Jobs that were live at the moment the rebind began.
    pub jobs_considered: u32,
    /// Jobs whose sifter was successfully rebuilt.
    pub jobs_rebound: u32,
    /// Jobs whose rebuild failed; the prior sifter is unchanged.
    pub rebuild_failures: u32,
}

/// Internal work tuple captured under the live-map read lock so the
/// rebuild loop can run without holding the lock. Refactored out so
/// the closure type stays under clippy's `type_complexity` threshold.
type RebindWork = (
    JobId,
    BucketId,
    ProbeId,
    Arc<terminal_commander_sifters::SifterRuntime>,
    Vec<terminal_commander_core::RuleDefinition>,
);

/// One in-flight dedup entry (TC-2). Holds the REAL ids minted for the
/// first start carrying a given fingerprint, plus the insertion instant
/// for the short TTL backstop. A duplicate start within the window
/// returns these ids verbatim (no fake success -- the live job they name
/// is the one already spawned). Evicted on EVERY completion path; the TTL
/// is only the backstop for a leaked entry.
#[derive(Clone, Debug)]
struct DedupEntry {
    job_id: JobId,
    bucket_id: BucketId,
    probe_id: ProbeId,
    inserted: std::time::Instant,
    /// The original start's governor fields, so a collapsed duplicate
    /// reports the same limits. `governor` is filled right after spawn.
    limits_applied: Option<terminal_commander_ipc::LimitsApplied>,
    limits_clamped: Vec<String>,
    governor: Option<terminal_commander_ipc::GovernorModeWire>,
}

/// How long a nonce-less / fallback in-flight fingerprint stays live
/// before the TTL backstop drops it. Deliberately short: it only needs
/// to span a transport re-send of a single mutating start, not the whole
/// job lifetime (eviction-on-completion is the primary mechanism).
const DEDUP_TTL: std::time::Duration = std::time::Duration::from_secs(3);

/// The command runtime owned by `DaemonState`. Single instance per
/// daemon process.
pub struct CommandRuntime {
    router: Arc<Router>,
    rings: Arc<ContextRingManager>,
    jobs: Arc<JobManager>,
    audit: Arc<dyn AuditSink>,
    policy: PolicyEngine,
    profile_label: String,
    live: Arc<RwLock<std::collections::HashMap<JobId, JobBinding>>>,
    /// Activation registry consulted at `start_combed` AND at every
    /// `rebind_all_jobs` call. The active rule snapshot is merged
    /// with the per-call inline rules before the per-job
    /// `SifterRuntime` is built (TC42) or rebuilt (TC42b).
    activation: Arc<ActivationRegistry>,
    /// Bucket source side-table (subscriptions MUST-ADD #2). Recorded
    /// at `start_combed` immediately after `bucket_create`.
    sources: Arc<crate::subscriptions::source::BucketSourceTable>,
    /// Lifecycle waiter tasks spawned by `start_combed` (one per live
    /// command). Tracked in a `JoinSet` rather than a detached
    /// `tokio::spawn` so a graceful shutdown can DRAIN them via
    /// [`CommandRuntime::drain_lifecycle_tasks`] BEFORE the store actor
    /// is torn down. A command that exits inside the shutdown window
    /// would otherwise have its waiter call `bucket_append` / `audit.emit`
    /// AFTER the store is gone, silently losing the final
    /// `command_exited` event and audit row. Mirrors the IPC-server
    /// connection-drain pattern (`server.rs::drain_connections`,
    /// `pipe_server.rs::drain_pipe_connections`). Wrapped in a
    /// `parking_lot::Mutex` so the synchronous `start_combed` can enqueue
    /// without an `.await`; the drain takes the set out under the lock and
    /// joins it without holding the lock across an await.
    lifecycle_tasks: Arc<parking_lot::Mutex<tokio::task::JoinSet<()>>>,
    /// In-flight dedup map (TC-2). A SEPARATE `parking_lot::Mutex<HashMap>`,
    /// NOT the `live` `RwLock` (different key `u64` fingerprint and value
    /// `DedupEntry` shape; keeping them apart avoids lock coupling). Keyed by
    /// a `DefaultHasher` digest of either the client nonce or the peer-scoped
    /// `(peer, argv, cwd, tag)` fallback. Cloned into the lifecycle waiter
    /// closure (`let waiter_dedup = Arc::clone(&self.dedup);`) so eviction can
    /// run on the completion paths alongside `waiter_live`. The lock is held
    /// ONLY for map ops -- never across `.await`, never across the spawn.
    dedup: Arc<parking_lot::Mutex<std::collections::HashMap<u64, DedupEntry>>>,
    /// Store client for persisting job receipts on every terminal
    /// transition (TC-B3). Cloned into the lifecycle waiter alongside the
    /// other `waiter_*` handles. A receipt write failure is logged-and-
    /// dropped, never fatal to the exit path: the receipt is a durability
    /// backstop for a post-restart status poll, not a correctness
    /// dependency of the live job. The same single-writer actor the audit
    /// sink uses, so receipt writes serialize with audit rows.
    store: StoreClient,
    /// US2 (FR-009): when true, baseline LOW-severity universal
    /// extractors are merged into a job's sifter when no tool-specific
    /// active rule applies. Set from `[sifters] universal_extractors`
    /// at bootstrap via [`CommandRuntime::with_universal_extractors`];
    /// defaults false so the signal stream is exactly what the
    /// operator opted into.
    universal_extractors: bool,
}

impl std::fmt::Debug for CommandRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CommandRuntime")
            .field("profile", &self.profile_label)
            .finish_non_exhaustive()
    }
}

impl CommandRuntime {
    /// Construct. The audit sink is the same persistent sink wired
    /// at daemon bootstrap (TC36), NOT an in-memory fallback. The
    /// `activation` registry is the TC42 source of truth for which
    /// rules are currently active; the runtime consults it at every
    /// `start_combed` call.
    #[must_use]
    #[allow(clippy::too_many_arguments)] // wired infra handles; a builder would obscure the seam
    pub fn new(
        router: Arc<Router>,
        rings: Arc<ContextRingManager>,
        jobs: Arc<JobManager>,
        audit: Arc<dyn AuditSink>,
        policy: PolicyEngine,
        activation: Arc<ActivationRegistry>,
        sources: Arc<crate::subscriptions::source::BucketSourceTable>,
        store: StoreClient,
    ) -> Self {
        let profile_label = match policy.profile {
            PolicyProfile::DeveloperLocal => "developer_local".to_owned(),
            PolicyProfile::RepoOnly => "repo_only".to_owned(),
            PolicyProfile::ReadOnlyObserver => "read_only_observer".to_owned(),
            PolicyProfile::AdminDebug => "admin_debug".to_owned(),
            PolicyProfile::FullAccess => "full_access".to_owned(),
        };
        Self {
            router,
            rings,
            jobs,
            audit,
            policy,
            profile_label,
            live: Arc::new(RwLock::new(std::collections::HashMap::default())),
            activation,
            sources,
            lifecycle_tasks: Arc::new(parking_lot::Mutex::new(tokio::task::JoinSet::new())),
            dedup: Arc::new(parking_lot::Mutex::new(std::collections::HashMap::default())),
            store,
            universal_extractors: false,
        }
    }

    /// US2 (FR-009): set whether baseline universal extractors are
    /// merged into a job's sifter when no tool-specific rule applies.
    /// Builder consumed at bootstrap from the `[sifters]
    /// universal_extractors` config flag. Defaults false.
    #[must_use]
    pub const fn with_universal_extractors(mut self, enabled: bool) -> Self {
        self.universal_extractors = enabled;
        self
    }

    /// Validate argv shape before policy. Bounded sizes only.
    fn validate_argv(argv: &[String]) -> Result<(), CommandError> {
        if argv.is_empty() {
            return Err(CommandError::EmptyArgv);
        }
        if argv.len() > MAX_ARGV_ITEMS {
            return Err(CommandError::ArgvTooLong(argv.len()));
        }
        for (i, a) in argv.iter().enumerate() {
            if a.len() > MAX_ARGV_ITEM_BYTES {
                return Err(CommandError::ArgvItemTooLong {
                    index: i,
                    len: a.len(),
                });
            }
        }
        #[cfg(windows)]
        Self::validate_windows_posix_argv_paths(argv)?;
        Ok(())
    }

    /// F2: reject bare POSIX absolute paths in argv on a Windows host daemon
    /// before the OS mis-resolves them to `C:\home\...`.
    ///
    /// A WSL carrier's payload is POSIX by definition (and is the remedy the
    /// error suggests), so it is exempt. Only a first segment naming a POSIX
    /// root directory counts (`/home/u`, `/tmp`), so Windows switches and
    /// switch values (`/C`, `/p:OutDir=bin/x/`, `/Fo./obj/`) and regex
    /// literals (`/x/.test(s)`) still run.
    // ponytail: closed root list, lowercase only; a switch spelled exactly
    // like a root (`/run`, `/bin`) is refused -- widen the exemption if one
    // shows up in practice. No `dev`: Git for Windows maps `/dev/null`.
    #[cfg(windows)]
    fn validate_windows_posix_argv_paths(argv: &[String]) -> Result<(), CommandError> {
        const POSIX_ROOTS: &[&str] = &[
            "home", "usr", "etc", "tmp", "opt", "var", "mnt", "root", "bin", "sbin", "lib", "proc",
            "srv", "run",
        ];
        if classify_wsl_nested_shell(argv) != WslArgvClass::NotWsl {
            return Ok(());
        }
        for (index, arg) in argv.iter().enumerate() {
            let first = arg
                .strip_prefix('/')
                .map(|rest| rest.split('/').next().unwrap_or(rest));
            if first.is_some_and(|segment| POSIX_ROOTS.contains(&segment)) {
                return Err(CommandError::PosixPathOnWindows {
                    index,
                    path: arg.clone(),
                });
            }
        }
        Ok(())
    }

    /// US2 (FR-011): map `argv[0]`'s basename to a known curated pack
    /// id, or `None` if the tool is unrecognized. Static table; the
    /// values MUST be names in the store's seed-pack set.
    ///
    /// Recognition is by basename only (path-tail + Windows `.exe`
    /// stripped) so `/usr/bin/docker` and `docker.exe` both resolve.
    fn pack_for_argv0(argv0: &str) -> Option<&'static str> {
        let mut basename = std::path::Path::new(argv0)
            .file_name()
            .and_then(|os| os.to_str())
            .unwrap_or(argv0);
        // Strip a trailing `.exe`/`.EXE` (Windows) for the lookup.
        if let Some(stripped) = basename
            .strip_suffix(".exe")
            .or_else(|| basename.strip_suffix(".EXE"))
        {
            basename = stripped;
        }
        // Static basename -> pack id map. Every value is a seed pack
        // registered in `terminal_commander_store::SEED_PACKS`.
        let pack = match basename {
            "docker" => "docker",
            "kubectl" => "kubectl",
            "git" => "git",
            "pip" | "pip3" => "pip",
            "uv" => "uv",
            "go" => "go",
            "journalctl" | "systemctl" => "systemd",
            "msbuild" => "msbuild",
            "winget" => "winget",
            "choco" => "choco",
            "terraform" => "terraform",
            "ansible" | "ansible-playbook" => "ansible",
            "dotnet" => "dotnet",
            "bundle" | "bundler" => "bundler",
            "yarn" => "yarn",
            "pnpm" => "pnpm",
            "ssh" => "ssh",
            "apt" | "apt-get" => "apt",
            "cargo" => "cargo",
            "npm" => "npm",
            "pytest" => "pytest",
            "gcc" | "g++" | "cc" => "gcc",
            "make" => "make",
            _ => return None,
        };
        Some(pack)
    }

    /// US2 (FR-011): compute the optional `pack_available` hint for a
    /// command start. Returns `Some` only when `argv[0]` maps to a
    /// known pack AND no currently-active rule belongs to that pack
    /// (so an agent that already imported the pack is not nagged).
    ///
    /// "Pack active" is decided by rule-id prefix: a pack `docker`
    /// owns every rule id `docker.*`. The check is over the
    /// scope-resolved active rule set for this job.
    fn pack_hint_for(
        argv0: &str,
        active: &[terminal_commander_core::RuleDefinition],
    ) -> Option<terminal_commander_ipc::PackAvailableHint> {
        let pack = Self::pack_for_argv0(argv0)?;
        let prefix = format!("{pack}.");
        let already_active = active.iter().any(|r| r.id.starts_with(&prefix));
        if already_active {
            None
        } else {
            Some(terminal_commander_ipc::PackAvailableHint::for_pack(pack))
        }
    }

    /// Audit one row through the persistent sink. Best-effort: an
    /// audit-store failure must not block the command pipeline.
    fn audit(
        &self,
        action: &str,
        subject: &str,
        decision: &str,
        reason: Option<String>,
        metadata: Option<String>,
    ) {
        let mut entry = AuditEntry::new(action, subject, decision)
            .with_actor("command_runtime")
            .with_profile(self.profile_label.clone());
        if let Some(r) = reason {
            entry = entry.with_reason(r);
        }
        if let Some(m) = metadata {
            entry = entry.with_metadata_json(m);
        }
        let _ = self.audit.emit(&entry);
    }

    /// Public `command_start_combed` entry point. Validates, gates on
    /// policy, builds a bucket + probe, spawns the child, returns a
    /// bounded response. Allocates a FRESH bucket for the spawned job.
    /// IDENTICAL external behavior to the pre-TC-5 method: every existing
    /// caller and test reaches the same code path via
    /// `start_combed_inner(req, None)`.
    ///
    /// MUST be called from within a tokio runtime; ProcessProbe::spawn
    /// uses tokio::process::Command.
    pub fn start_combed(
        &self,
        req: CommandStartRequest,
    ) -> Result<CommandStartResponse, CommandError> {
        self.start_combed_with_environment(req, terminal_commander_core::EnvironmentMode::Inherit)
    }

    /// Explicit opt-in to an environment-cleared spawn through the shared runtime.
    /// Clear mode requires an absolute executable and existing absolute cwd.
    /// The reserved `TC_DAEMON_CHILD=1` marker prevents login-shell autostart;
    /// all application environment entries remain explicit.
    pub fn start_combed_with_environment(
        &self,
        mut req: CommandStartRequest,
        environment: terminal_commander_core::EnvironmentMode,
    ) -> Result<CommandStartResponse, CommandError> {
        if environment == terminal_commander_core::EnvironmentMode::Clear {
            validate_isolated_command(&req)?;
            if !req.env.iter().any(|(key, _)| {
                key == terminal_commander_core::DAEMON_CHILD_ENV
                    || (cfg!(windows)
                        && key.eq_ignore_ascii_case(terminal_commander_core::DAEMON_CHILD_ENV))
            }) {
                req.env
                    .push((terminal_commander_core::DAEMON_CHILD_ENV.into(), "1".into()));
            }
        }
        self.start_combed_inner(req, None, StartLane::Argv, environment)
    }

    /// TC-5 self-check spawn entry point. Like [`Self::start_combed`]
    /// but lets the caller REUSE an existing bucket instead of minting a
    /// fresh one. The self-check passes `None` on its first probe (which
    /// allocates and returns the bucket id to cache) and `Some(cached)`
    /// on every subsequent probe, so the daemon's `bucket_count` grows by
    /// exactly one over its whole lifetime no matter how many self-checks
    /// run. Distinct jobs land in the SAME reused bucket with DISTINCT
    /// `(job_id, probe_id)`; the bucket is never re-created, so the second
    /// reuse never trips `bucket_create`'s already-exists guard.
    pub fn start_combed_reusing(
        &self,
        req: CommandStartRequest,
        reuse_bucket: Option<BucketId>,
    ) -> Result<CommandStartResponse, CommandError> {
        self.start_combed_inner(
            req,
            reuse_bucket,
            StartLane::Argv,
            terminal_commander_core::EnvironmentMode::Inherit,
        )
    }

    /// TC49 shell-lane entry point. The single public seam into
    /// `StartLane::Shell`: it spawns the daemon-assembled
    /// `req.argv` = `[shell, "-lc", shell_line]` while SKIPPING the
    /// argv-lane shell-interpreter guard and instead gating on
    /// [`PolicyAction::CommandShellStart`] (the `allow_shell` capability).
    /// `shell_line` and `shell` MUST be the same strings the caller used to
    /// build `req.argv` — they are the audit subject and the policy inputs.
    ///
    /// SYNC, like [`Self::start_combed`]: `start_combed_inner` never awaits,
    /// so the `&str` borrows held in `StartLane::Shell` live only for the
    /// duration of this call. Async IPC/MCP handlers call it inline.
    ///
    /// MUST be called from within a tokio runtime; `ProcessProbe::spawn`
    /// uses `tokio::process::Command`.
    pub fn start_combed_shell(
        &self,
        req: CommandStartRequest,
        shell_line: &str,
        shell: &str,
    ) -> Result<CommandStartResponse, CommandError> {
        self.start_combed_inner(
            req,
            None,
            StartLane::Shell { shell_line, shell },
            terminal_commander_core::EnvironmentMode::Inherit,
        )
    }

    /// Shared `command_start_combed` engine. `reuse_bucket` is `None` for
    /// the normal public path (a fresh bucket is created + recorded) and
    /// `Some(bid)` for the TC-5 self-check reuse path (the bucket already
    /// exists; we MUST NOT re-create or re-record it, only spawn a new job
    /// into it). Every other stage -- dedup guard, argv/shell validate,
    /// policy gate, rule compile, spawn, waiter, live binding, audit, and
    /// the response -- is IDENTICAL to the pre-TC-5 method and keyed off
    /// the resolved `bucket_id`.
    #[allow(clippy::too_many_lines)] // sequential pipeline; splitting it hurts readability
    fn start_combed_inner(
        &self,
        req: CommandStartRequest,
        reuse_bucket: Option<BucketId>,
        mode: StartLane<'_>,
        environment: terminal_commander_core::EnvironmentMode,
    ) -> Result<CommandStartResponse, CommandError> {
        Self::validate_argv(&req.argv)?;
        let resolved_limits = self
            .policy
            .resolve_limits(req.limits.as_ref())
            .map_err(CommandError::InvalidLimits)?;
        let req_limits = req.limits.clone();

        // F1: flag (never rewrite) a shell pipeline: its exit code may reflect
        // only the last stage. Covers the shell lane too (`[shell, "-lc", line]`).
        let pipeline_exit_masked = argv_runs_shell_pipeline(&req.argv);

        // TC-2 in-flight dedup guard. BEFORE the id mint: if an identical
        // logical start is already in flight (same client nonce, or the
        // same peer-scoped signature within DEDUP_TTL), return the REAL
        // ids of that job instead of spawning a second process. The lock
        // is held ONLY for this map lookup -- released before any spawn or
        // await. A nonce hit is honored regardless of age (the entry is
        // evicted on completion); a nonce-less fallback hit is honored
        // only within the TTL window. probe_id is stored in the entry so
        // the duplicate response is identical to the original.
        let (mut dedup_k, fallback_gated) = dedup_key(&req);
        if environment == terminal_commander_core::EnvironmentMode::Clear {
            use std::hash::{Hash, Hasher};
            let mut hash = std::collections::hash_map::DefaultHasher::new();
            ("isolated", dedup_k, &req.argv, &req.cwd, &req.env).hash(&mut hash);
            dedup_k = hash.finish();
        }
        {
            let mut map = self.dedup.lock();
            if let Some(entry) = map.get(&dedup_k).cloned() {
                let fresh = !fallback_gated || entry.inserted.elapsed() < DEDUP_TTL;
                if fresh {
                    return Ok(CommandStartResponse {
                        job_id: entry.job_id,
                        bucket_id: entry.bucket_id,
                        probe_id: entry.probe_id,
                        cursor: 0,
                        // Dedup hit returns the EXISTING job verbatim; the
                        // pack hint (if any) was already surfaced on the
                        // original start, so we do not re-attach it.
                        hint: None,
                        wslenv_dropped: Vec::new(),
                        limits_applied: entry.limits_applied,
                        limits_clamped: entry.limits_clamped,
                        governor: entry.governor,
                    });
                }
                // Stale fallback entry the TTL backstop should have
                // dropped: remove it so this start proceeds as fresh.
                map.remove(&dedup_k);
            }
        }

        // Shell-bridge guard. Runs BEFORE the policy engine so the
        // rejection reason is precise. The predicate is
        // `shell_argv_denied` (case, Windows extensions, trailing dot/space,
        // powershell 8.3, `::$DATA`, wrappers, script flags), not a second copy.
        // Under `allow_shell=false` a matched interpreter is denied; under
        // `allow_shell=true` it runs through the same `CommandShellStart`
        // policy check and `nested_shell` audit tag as the WSL gate below.
        //
        // ARGV LANE ONLY. The TC49 shell lane (`StartLane::Shell`)
        // assembles `argv[0]` = the chosen interpreter ON PURPOSE, so
        // this guard would self-deny it. The shell lane is instead gated
        // by `PolicyAction::CommandShellStart` (allow_shell cap) below.
        //
        // WSL carriers are not handled here. `wsl.exe -e bash -lc`
        // names a shell after argv[0]; the nested-shell gate below owns
        // that decision.
        let cwd_for_policy = req.cwd.clone().unwrap_or_else(|| PathBuf::from("."));
        let mut wsl_audit_tag: Option<(&'static str, String)> = if matches!(mode, StartLane::Argv)
            && matches!(classify_wsl_nested_shell(&req.argv), WslArgvClass::NotWsl)
            && let Some(shell) = shell_argv_denied(&req.argv)
        {
            if !self.policy.caps_allow_shell() {
                self.audit(
                    "command_rejected",
                    &subject_for_argv(&req.argv),
                    "deny",
                    Some(format!(
                        "shell interpreter '{shell}' denied: allow_shell is off \
                         ([policy.caps] allow_shell = true enables it and shell_exec)"
                    )),
                    Some(format_argv_metadata(&req.argv)),
                );
                return Err(CommandError::ShellInterpreterDenied(shell.to_owned()));
            }
            let shell_verdict = self.policy.evaluate(&PolicyAction::CommandShellStart {
                shell_line: "",
                cwd: cwd_for_policy.as_path(),
                shell,
            });
            if shell_verdict.decision == PolicyDecision::Deny {
                self.audit(
                    "command_rejected",
                    &subject_for_argv(&req.argv),
                    "deny",
                    Some(shell_verdict.reason.clone()),
                    Some(format_argv_metadata(&req.argv)),
                );
                return Err(CommandError::PolicyDenied(shell_verdict.reason));
            }
            Some(("nested_shell", shell.to_owned()))
        } else {
            None
        };

        // WSL nested-shell gate (US8 / FR-060). The guard above catches an
        // interpreter launched directly; this catches a shell smuggled through a
        // `wsl`/`wsl.exe` carrier. Argv-only, reusing SHELL_INTERPRETERS_DENY.
        // Under `allow_shell=true` the classification is remembered and tagged
        // on the command-start audit row instead of denying. NotWsl /
        // Management / NonShellPayload are byte-identical to pre-US8 behavior.
        if matches!(mode, StartLane::Argv) {
            match classify_wsl_nested_shell(&req.argv) {
                WslArgvClass::NestedShell { interpreter } => {
                    if self.policy.caps_allow_shell() {
                        let shell_verdict =
                            self.policy.evaluate(&PolicyAction::CommandShellStart {
                                shell_line: "",
                                cwd: cwd_for_policy.as_path(),
                                shell: &interpreter,
                            });
                        if shell_verdict.decision == PolicyDecision::Deny {
                            self.audit(
                                "command_rejected",
                                &subject_for_argv(&req.argv),
                                "deny",
                                Some(shell_verdict.reason.clone()),
                                Some(format_argv_metadata(&req.argv)),
                            );
                            return Err(CommandError::PolicyDenied(shell_verdict.reason));
                        }
                        wsl_audit_tag = Some(("nested_shell", interpreter));
                    } else {
                        let carrier = wsl_carrier_label(
                            launched_argv(&req.argv).first().map_or("", String::as_str),
                        );
                        self.audit(
                            "command_rejected",
                            &subject_for_argv(&req.argv),
                            "deny",
                            Some(format!(
                                "nested shell interpreter '{interpreter}' denied inside a \
                                 '{carrier}' invocation; the argv lane is not a shell bridge \
                                 on either side of the WSL boundary (allow_shell is off; \
                                 [policy.caps] allow_shell = true enables it)"
                            )),
                            Some(format_argv_metadata(&req.argv)),
                        );
                        return Err(CommandError::WslNestedShellDenied {
                            interpreter,
                            carrier,
                        });
                    }
                }
                WslArgvClass::UnknownConstruction => {
                    if self.policy.caps_allow_shell() {
                        let shell_verdict =
                            self.policy.evaluate(&PolicyAction::CommandShellStart {
                                shell_line: "",
                                cwd: cwd_for_policy.as_path(),
                                shell: "unrecognized construction",
                            });
                        if shell_verdict.decision == PolicyDecision::Deny {
                            self.audit(
                                "command_rejected",
                                &subject_for_argv(&req.argv),
                                "deny",
                                Some(shell_verdict.reason.clone()),
                                Some(format_argv_metadata(&req.argv)),
                            );
                            return Err(CommandError::PolicyDenied(shell_verdict.reason));
                        }
                        wsl_audit_tag = Some(("wsl_construction", "unknown".to_owned()));
                    } else {
                        let carrier = wsl_carrier_label(
                            launched_argv(&req.argv).first().map_or("", String::as_str),
                        );
                        self.audit(
                            "command_rejected",
                            &subject_for_argv(&req.argv),
                            "deny",
                            Some(format!(
                                "unrecognized '{carrier}' construction denied (fail closed); \
                                 the argv lane is not a shell bridge on either side of the \
                                 WSL boundary (allow_shell is off; [policy.caps] allow_shell = true \
                                 enables it)"
                            )),
                            Some(format_argv_metadata(&req.argv)),
                        );
                        return Err(CommandError::WslNestedShellDenied {
                            interpreter: "unrecognized construction".to_owned(),
                            carrier,
                        });
                    }
                }
                WslArgvClass::NotWsl | WslArgvClass::Management | WslArgvClass::NonShellPayload => {
                }
            }
        }
        // Audit reason for a tagged start; only a WSL carrier gets the `wsl` prefix.
        let tag_reason = wsl_audit_tag.as_ref().map(|(key, val)| {
            if launched_argv(&req.argv)
                .first()
                .is_some_and(|a| is_wsl_carrier(a))
            {
                format!("wsl {key} classification: {val}")
            } else {
                format!("{key}: {val}")
            }
        });

        // Pre-spawn policy gate. The lane selects BOTH the policy action
        // and the audit-row labels (a denied argv start is
        // `command_rejected`; a denied shell start is
        // `command_shell_rejected`). The deny path is otherwise identical
        // across lanes.
        let verdict = match mode {
            StartLane::Argv => self.policy.evaluate(&PolicyAction::CommandStart {
                argv: &req.argv,
                cwd: cwd_for_policy.as_path(),
            }),
            StartLane::Shell { shell_line, shell } => {
                self.policy.evaluate(&PolicyAction::CommandShellStart {
                    shell_line,
                    cwd: cwd_for_policy.as_path(),
                    shell,
                })
            }
        };
        if verdict.decision == PolicyDecision::Deny {
            match mode {
                StartLane::Argv => self.audit(
                    "command_rejected",
                    &subject_for_argv(&req.argv),
                    "deny",
                    Some(verdict.reason.clone()),
                    Some(format_argv_metadata(&req.argv)),
                ),
                StartLane::Shell { shell_line, .. } => self.audit(
                    "command_shell_rejected",
                    &redact_shell_line(shell_line),
                    "deny",
                    Some(verdict.reason.clone()),
                    Some(format_shell_argv_metadata(&req.argv, shell_line)),
                ),
            }
            return Err(CommandError::PolicyDenied(verdict.reason));
        }

        // Shell lane: the verdict is allowed (AllowWithAudit). Emit the
        // dedicated `command_shell_start` audit row with a redacted shell
        // line BEFORE spawning, so the allow decision is recorded even if
        // the spawn itself later fails. The argv lane's own
        // `command_start` row is emitted further down the shared core.
        if let StartLane::Shell { shell_line, .. } = mode {
            self.audit(
                "command_shell_start",
                &redact_shell_line(shell_line),
                "allow_with_audit",
                Some(verdict.reason),
                Some(format_shell_argv_metadata(&req.argv, shell_line)),
            );
        }

        // Probe-kind gate (TC22 A2; POLICY.md section 6 steps 2c / 2e).
        // SECONDARY deny-first filter layered ON TOP of the primary lane gate
        // above: both lanes (Argv and Shell) create a Command probe, so a
        // single `ProbeCreate { kind: "command" }` check after the lane-select
        // covers both. It can only NARROW -- if `[policy.probes]` denies the
        // `command` kind, the start is rejected even though the primary gate
        // allowed it. On deny we emit the SAME lane-aware deny audit row the
        // primary gate uses (`command_rejected` / `command_shell_rejected`)
        // with the probe-kind reason, then return the same `PolicyDenied`.
        let probe_verdict = self
            .policy
            .evaluate(&PolicyAction::ProbeCreate { kind: "command" });
        if probe_verdict.decision == PolicyDecision::Deny {
            match mode {
                StartLane::Argv => self.audit(
                    "command_rejected",
                    &subject_for_argv(&req.argv),
                    "deny",
                    Some(probe_verdict.reason.clone()),
                    Some(format_argv_metadata(&req.argv)),
                ),
                StartLane::Shell { shell_line, .. } => self.audit(
                    "command_shell_rejected",
                    &redact_shell_line(shell_line),
                    "deny",
                    Some(probe_verdict.reason.clone()),
                    Some(format_shell_argv_metadata(&req.argv, shell_line)),
                ),
            }
            return Err(CommandError::PolicyDenied(probe_verdict.reason));
        }

        // Allocate identifiers. These are pure value allocations (no
        // backing resource), so generating them before any side effect
        // is free and lets the scope snapshot + rule compile run first.
        //
        // TC-5: when `reuse_bucket` is `Some`, the bucket already exists
        // (a prior self-check spawn created it); reuse its id verbatim so
        // this new job lands in the SAME immortal bucket. `BucketId` is
        // `Copy`, so reading `reuse_bucket` here and again at the guard
        // below is free and aliases nothing.
        let bucket_id = reuse_bucket.unwrap_or_default();
        let probe_id = ProbeId::new();
        let job_id = JobId::new();

        // Merge scope-resolved active rules (TC42c) with the per-call
        // inline rules, then COMPILE them BEFORE allocating the bucket.
        // An invalid inline rule is a caller-fixable error: failing the
        // compile here (before `bucket_create`) means a bad rule fails
        // fast with no orphaned bucket left behind. `bucket_create` has
        // no inverse on the Router, so allocating it only after the rule
        // set is known good avoids a leak on the build-failure path.
        // Same merge helper TC42b uses on every rebind so semantics stay
        // identical. The scoped snapshot returns only entries whose scope
        // matches `(global ∪ matching-bucket ∪ matching-job ∪
        // matching-probe)`.
        let active_for_job = self
            .activation
            .snapshot_for_job(bucket_id, job_id, probe_id);
        // US2 (FR-011): compute the pack-available hint while argv +
        // the scoped active set are both in hand. The hint is advisory
        // and activates nothing. `req.argv[0]` is the program for both
        // lanes (the shell lane sets argv[0] = the interpreter, which
        // never maps to a tool pack, so it yields None).
        let pack_hint = Self::pack_hint_for(&req.argv[0], &active_for_job);
        let mut merged_rules: Vec<RuleDefinition> =
            merge_active_and_inline(&active_for_job, &req.rules);
        // US2 (FR-009): when the operator enabled universal extractors
        // AND this command has NO tool-specific rule (no scoped active
        // rule and no inline rule), merge the always-on LOW-severity
        // baseline so the command still emits bounded structured signal.
        // Universals never compete with a real pack: if any rule is
        // already present we leave the set untouched.
        if self.universal_extractors && merged_rules.is_empty() {
            merged_rules = terminal_commander_sifters::universal_extractor_rules();
        }
        let sifter = Arc::new(
            SifterRuntime::build(&merged_rules).map_err(|e| CommandError::Sifter(e.to_string()))?,
        );

        // Rule set compiled cleanly: now allocate the bucket. Reaching
        // here guarantees we will not orphan it on a rule-compile error.
        //
        // TC-5: only create + record the bucket on the fresh path. On the
        // reuse path the bucket already exists and is already recorded in
        // the source side-table; re-creating it would trip the Router's
        // already-exists guard and re-recording it is redundant. The new
        // job's source identity (job_id/probe_id) is per-job and recorded
        // only for the bucket that owns it on first create -- the reuse
        // path deliberately leaves the original source row intact.
        let bucket_cfg = req.bucket_config.unwrap_or_default();
        if reuse_bucket.is_none() {
            self.router.bucket_create(bucket_id, bucket_cfg)?;
            // Record the bucket's source identity for subscription routing
            // (MUST-ADD #2). Bumps the side-table dirty epoch so a `sources: all`
            // subscription picks this new bucket up on its next pull.
            self.sources.record(
                bucket_id,
                crate::subscriptions::source::BucketSource {
                    kind: terminal_commander_ipc::ProbeKind::Command,
                    job_id: Some(job_id),
                    probe_id: Some(probe_id),
                    path: None,
                    tag: req.tag.clone(),
                },
            );
        }
        // Keep a handle for the live binding so TC42b's
        // `rebind_all_jobs` can swap this job's rule set without
        // restarting the probe.
        let sifter_for_binding = Arc::clone(&sifter);

        // Build the event sink BEFORE start so the spawn closure
        // captures the right router/job pair.
        let sink: Arc<dyn EventSink> = Arc::new(DaemonEventSink {
            router: Arc::clone(&self.router),
            job_id,
            jobs: Arc::clone(&self.jobs),
        });

        // Probe config.
        let mut env_os: Vec<(std::ffi::OsString, std::ffi::OsString)> = req
            .env
            .iter()
            .map(|(k, v)| (std::ffi::OsString::from(k), std::ffi::OsString::from(v)))
            .collect();
        let wslenv_dropped = if environment == terminal_commander_core::EnvironmentMode::Inherit {
            filter_wslenv_for_spawn(&mut env_os)
        } else {
            Vec::new()
        };
        let wslenv_reported = wslenv_dropped_to_report(&req.argv, wslenv_dropped.clone());
        let probe_cfg = ProcessProbeConfig {
            probe_id: Some(probe_id),
            bucket_id,
            cwd: req.cwd.clone(),
            env: env_os,
            grace: req
                .grace
                .unwrap_or(terminal_commander_probes::DEFAULT_GRACE),
            // TC-B1: thread the strip flag into the probe; raw bytes still
            // land in the frame store regardless.
            strip_ansi: req.strip_ansi,
            limits: resolved_limits.limits,
        };

        // TC-2: register the in-flight dedup entry NOW, BEFORE the spawn,
        // so a duplicate retry that arrives WHILE this start is still
        // spawning collapses to these ids (the slow-spawn window is the
        // exact case the guard targets). The lock is held only for the
        // insert -- never across the spawn below. The entry is evicted on
        // the spawn-failure path just below and on every completion path
        // in the lifecycle waiter; the TTL is only the backstop.
        self.dedup.lock().insert(
            dedup_k,
            DedupEntry {
                job_id,
                bucket_id,
                probe_id,
                inserted: std::time::Instant::now(),
                limits_applied: resolved_limits.applied,
                limits_clamped: resolved_limits.clamped.clone(),
                governor: None,
            },
        );

        // Windows: resolve a bare argv[0] against PATH + PATHEXT so .cmd/.bat
        // shims (npm, npx, yarn, pnpm, corepack, ...) start by bare name --
        // std::process::Command only appends .exe, never PATHEXT. `req.argv`
        // stays untouched (audit / pack-hint / receipt / job record keep the
        // bare name as typed); ONLY the OS spawn sees the resolved absolute
        // path. Runs AFTER the shell-interpreter denylist above, so a denied
        // interpreter can never reach resolution. No-op on Unix.
        let resolved_argv0 = if environment == terminal_commander_core::EnvironmentMode::Inherit {
            resolve_windows_argv0(&req.argv[0])
        } else {
            None
        };
        let spawn_argv: Cow<'_, [String]> = match resolved_argv0 {
            Some(full) => {
                let mut v = req.argv.clone();
                v[0] = full;
                Cow::Owned(v)
            }
            None => Cow::Borrowed(req.argv.as_slice()),
        };

        // Spawn the probe. If this fails, we audit and bail without
        // creating a job record.
        // Windows: ProcessProbe::spawn applies CREATE_NO_WINDOW for combed runtime
        // spawns. JS bridge (lib/wsl/spawn.js) intentionally does NOT — WWS04 EDR
        // legitimacy ritual. See docs/release/windows-wsl-bridge-contract.md §4.4.
        let mut probe = match ProcessProbe::spawn_with_environment(
            &spawn_argv,
            &probe_cfg,
            Arc::clone(&self.rings),
            sifter,
            sink,
            environment,
        ) {
            Ok(p) => p,
            Err(e) => {
                // Eviction-on-spawn-failure: the job never came to
                // life, so drop its fingerprint immediately. A leaked
                // entry must NEVER block a legitimate identical retry.
                self.dedup.lock().remove(&dedup_k);
                self.audit(
                    "command_start",
                    &subject_for_argv(&req.argv),
                    "error",
                    Some(tag_reason.as_ref().map_or_else(
                        || format!("spawn failed: {e}"),
                        |reason| format!("spawn failed: {e}; {reason}"),
                    )),
                    Some(format_argv_metadata_tagged(
                        &req.argv,
                        wsl_audit_tag.as_ref(),
                    )),
                );
                // F7: carve out "program not found" (OS spawn returned
                // `ErrorKind::NotFound`) from the generic Spawn error.
                // It is a CALLER-fixable command attempt (typo / wrong
                // PATH), not a daemon fault, so the IPC boundary can
                // surface a structured `program_not_found` receipt
                // instead of an opaque `Internal` MCP error. Every
                // other spawn failure keeps its current `Spawn` ->
                // `Internal` behavior unchanged.
                if let terminal_commander_probes::ProcessProbeError::Io(io_err) = &e
                    && io_err.kind() == std::io::ErrorKind::NotFound
                {
                    return Err(CommandError::ProgramNotFound {
                        argv0: req.argv.first().cloned().unwrap_or_default(),
                    });
                }
                return Err(CommandError::Spawn(e));
            }
        };

        // TC-3: take the probe's cancel handle out NOW, while we still own
        // `probe` by value and BEFORE it is moved into the lifecycle closure
        // via `drive_to_exit(probe)` below. The handle is stored in the live
        // binding so `stop()` can fire the one-shot kill itself. `probe`
        // retains its own `cancel()` path for in-probe teardown, but that
        // sender has been moved here, so only `stop()` (via this handle) can
        // trigger the kill from outside.
        let cancel_handle = probe.take_cancel_handle();
        // TC-3: clone the LIVE metrics handle (a shared Arc) BEFORE `probe`
        // is moved into the lifecycle closure, so `stop()` can snapshot the
        // real frame/byte/event counts of a job it kills.
        let metrics_live = probe.metrics_handle();
        let process_identity = probe.identity();
        let cpu_sampler = probe.cpu_sampler_handle();
        // Resource governor: the mode is final right after spawn, so the
        // start response, a collapsed duplicate, and a running status all
        // report it. Peak and exit reason come from the waiter at exit.
        let spawn_governor =
            GovernorOutcome::at_spawn(&probe.governor_report(), resolved_limits.applied);
        if let Some(entry) = self.dedup.lock().get_mut(&dedup_k)
            && entry.job_id == job_id
        {
            entry.governor.clone_from(&spawn_governor.governor);
        }

        // Register the job and audit the allow decision. Consume
        // req.argv exactly once here; downstream code uses
        // job_cfg.argv (already moved into the JobManager record)
        // or a stored argv_for_meta clone.
        let argv_for_meta = req.argv.clone();
        // Snapshot the inline rules into the binding so a future
        // `rebind_all_jobs` can recompute `(active ∪ inline)` for
        // this job without losing the operator's per-call rules.
        let inline_rules_for_binding = req.rules.clone();
        let job_cfg = JobConfig {
            job_id,
            argv: req.argv,
            bucket_id,
            probe_id,
            source_type: terminal_commander_core::SourceType::Process,
            grace_secs: req
                .grace
                .unwrap_or(terminal_commander_probes::DEFAULT_GRACE)
                .as_secs(),
        };
        let _ = self.jobs.start(job_cfg);
        self.jobs.mark_running(job_id);
        self.live.write().insert(
            job_id,
            JobBinding {
                process_identity,
                cpu_sampler,
                metrics: ProcessProbeMetrics::default(),
                sifter: sifter_for_binding,
                inline_rules: inline_rules_for_binding,
                bucket_id,
                probe_id,
                receipt: None,
                completion_committed: false,
                // TC-4: store the redacted, bounded argv head so probe
                // listings can surface it without re-touching the raw argv.
                // Computed from the `argv_for_meta` clone (req.argv was
                // already moved into `job_cfg.argv` above).
                argv_head: redact_argv_head(&argv_for_meta),
                // TC-3: the probe's cancel handle, taken just above. `stop()`
                // fires this to force-kill the job.
                cancel: cancel_handle,
                // TC-3: shared handle to the probe's live metrics for `stop()`.
                metrics_live,
                pipeline_exit_masked,
                governor: spawn_governor.clone(),
            },
        );
        let mut audit_meta = format_argv_metadata_tagged(&argv_for_meta, wsl_audit_tag.as_ref());
        if !wslenv_dropped.is_empty()
            && let Ok(mut obj) = serde_json::from_str::<serde_json::Value>(&audit_meta)
        {
            obj["wslenv_dropped"] = serde_json::json!(wslenv_dropped);
            audit_meta = obj.to_string();
        }
        self.audit(
            "command_start",
            &job_id.to_wire_string(),
            "allow",
            tag_reason,
            Some(audit_meta),
        );
        self.audit_governor_start(
            job_id,
            &resolved_limits,
            req_limits.as_ref(),
            &spawn_governor,
        );

        // Spawn the lifecycle waiter task. When the child exits we
        // emit a synthetic lifecycle event into the bucket and an
        // audit row.
        let waiter_jobs = Arc::clone(&self.jobs);
        let waiter_router = Arc::clone(&self.router);
        let waiter_audit = Arc::clone(&self.audit);
        let waiter_profile = self.profile_label.clone();
        let waiter_profile_ceiling = self.profile_label.clone();
        let waiter_live = Arc::clone(&self.live);
        let waiter_rings = Arc::clone(&self.rings);
        // TC-2: clone the dedup map into the waiter so the in-flight entry
        // is evicted on EVERY terminal outcome (normal exit AND cancel --
        // both reach `drive_to_exit` and the eviction below). The fixed
        // `dedup_k` (a Copy `u64`) is moved in. Eviction-on-completion is
        // the PRIMARY release; the TTL is only the backstop for a leak.
        let waiter_dedup = Arc::clone(&self.dedup);
        let waiter_spawn_governor = spawn_governor.clone();
        // TC-B3: clone the store actor handle into the waiter so the
        // terminal transition persists a compact job receipt. Cheap
        // (an Arc/sender clone); a write failure is logged-and-dropped.
        let waiter_store = self.store.clone();
        // Captured for the receipt's bucket_id field (req.bucket_id is not
        // available in the waiter; reuse the bound bucket).
        let waiter_bucket = bucket_id;
        let waiter_receipt_shape = req.receipt_shape.unwrap_or_default();
        // Enqueue into the lifecycle JoinSet (not a detached
        // `tokio::spawn`) so a graceful shutdown can await this waiter
        // BEFORE the store actor closes; otherwise a command exiting in
        // the shutdown window loses its final command_exited event +
        // audit row. `JoinSet::spawn` needs an active runtime context,
        // which every `start_combed` caller has (IPC handlers run on the
        // daemon runtime). The lock is held only for the enqueue.
        self.lifecycle_tasks.lock().spawn(async move {
            let (mut final_metrics, outcome, governor_report) = drive_to_exit(probe).await;
            let mut governor = waiter_spawn_governor;
            governor.finish(&governor_report);
            // A probe-side cancel is not the ceiling, whatever the peak says.
            if matches!(outcome, ProbeOutcome::Cancelled) {
                governor.exit_reason = None;
            }

            // TCE-ERG-1: build the no-silence receipt while
            // `final_metrics.events_emitted` still reflects ONLY
            // rule-driven events. The lifecycle bump below would
            // otherwise inflate it by one. The receipt is emitted only
            // when zero rules matched (the sanctioned carve-out to the
            // "never raw output" contract); any rule match leaves it
            // `None`. Process-only by construction.
            let rule_driven_events = final_metrics.events_emitted;
            let receipt_exit_code = match &outcome {
                ProbeOutcome::Exited { code, .. } => *code,
                ProbeOutcome::Cancelled => None,
            };
            let receipt = (rule_driven_events == 0).then(|| {
                build_receipt(
                    &waiter_rings,
                    probe_id,
                    waiter_receipt_shape,
                    final_metrics.frames_total,
                    receipt_exit_code,
                )
            });

            // Publish the receipt into the live binding BEFORE the job
            // state flips terminal. `status()` reads the state from
            // `jobs` (set by `finish`/`cancel` below) and the receipt
            // from `live`; if `finish` ran first, a `command_status` /
            // `run_and_watch` poll landing in the gap would observe a
            // terminal state with a still-`None` receipt and wrongly
            // conclude the quiet command produced no receipt. Writing
            // the receipt first makes "terminal" imply "receipt present"
            // for the no-rule path. Metrics are refreshed after the
            // lifecycle append below (they depend on its `events_emitted`
            // bump), so only the receipt is published here.
            if let Some(b) = waiter_live.write().get_mut(&job_id) {
                // `stop()` sets the job terminal under this same lock, so a
                // terminal state here means the kill was a stop: a stop never
                // carries the ceiling's exit_reason.
                if waiter_jobs.get(job_id).is_some_and(|r| {
                    matches!(
                        r.state,
                        terminal_commander_core::JobState::Exited
                            | terminal_commander_core::JobState::Failed
                            | terminal_commander_core::JobState::Cancelled
                    )
                }) {
                    governor.exit_reason = None;
                }
                b.receipt = receipt;
                b.governor = governor.clone();
            }

            // TC-3: if `stop()` already finalized this job (set it terminal under the
            // live write lock), skip -- do not double-finish / double-append. Mirrors the
            // PTY waiter guard. Unlike the PTY waiter, the combed runtime owns the TC-2
            // in-flight dedup entry, so we MUST still evict it on this early-return path:
            // `stop()` does not touch the dedup map, and a nonce-keyed entry is NOT
            // TTL-gated (it is released ONLY on completion). Skipping the eviction here
            // would leak a stopped job's fingerprint forever and block a future
            // identical-nonce start (the TC-2 never-block invariant). The kill IS the
            // completion, so evict now, then return.
            if let Some(state) = waiter_jobs.get(job_id).map(|r| r.state).filter(|s| {
                matches!(
                    s,
                    terminal_commander_core::JobState::Exited
                        | terminal_commander_core::JobState::Failed
                        | terminal_commander_core::JobState::Cancelled
                )
            }) {
                // TC-B3: `stop()` finalized this job. It is terminal, so persist
                // the receipt here too (this path bypasses the finish/cancel
                // block below). The exit code is whatever the outcome carried
                // (a graceful stop may still have an exit code).
                //
                // spec 004 R1: this path performs NO `bucket_append`, so the
                // reap-time count IS the final count. Adding one here would
                // invent an event that never happened.
                let stop_duration_ms = waiter_jobs
                    .get(job_id)
                    .and_then(|r| r.exit_info.as_ref().map(|e| e.duration_ms));
                let stop_evidence =
                    evidence_json(&final_metrics, stop_duration_ms, probe_id, &governor);
                persist_job_receipt(
                    &waiter_store,
                    job_id,
                    waiter_bucket,
                    state,
                    receipt_exit_code,
                    rule_driven_events,
                    Some(&stop_evidence),
                    None,
                );
                waiter_dedup.lock().remove(&dedup_k);
                if let Some(binding) = waiter_live.write().get_mut(&job_id) {
                    binding.metrics = final_metrics;
                    binding.completion_committed = true;
                }
                return;
            }

            // Lifecycle draft.
            let draft = match outcome {
                ProbeOutcome::Exited { code, signal } => waiter_jobs.finish(job_id, code, signal),
                ProbeOutcome::Cancelled => waiter_jobs.cancel(job_id),
            };

            // TC-B3: the authoritative terminal state is read back from the job
            // manager (set by finish/cancel just above); fall back to the
            // outcome if the record vanished. `outcome` was moved into the
            // draft match above. The fallback (record vanished) cannot normally
            // happen because finish/cancel keep the record; `Failed` is the
            // safe conservative default that never overstates success.
            let terminal_state = waiter_jobs
                .get(job_id)
                .map_or(terminal_commander_core::JobState::Failed, |r| r.state);

            // TC-2 eviction-on-completion (PRIMARY release). The job is now
            // terminal on BOTH outcomes (normal exit and cancel reach here),
            // so the in-flight fingerprint can no longer collapse a future
            // identical start -- drop it. A re-run AFTER completion must get
            // a FRESH job (the never-block invariant). Lock held only for the
            // remove.
            waiter_dedup.lock().remove(&dedup_k);

            // Append the lifecycle event to the bucket (router does
            // the audit on bucket_append).
            if let Some(d) = draft.as_ref()
                && waiter_router.bucket_append(bucket_id, d.clone()).is_ok()
            {
                final_metrics.events_emitted = final_metrics.events_emitted.saturating_add(1);
                waiter_jobs.record_event(job_id);
            }

            // spec 004 R1: persist the receipt HERE -- after the lifecycle
            // append -- and pass the POST-append `final_metrics.events_emitted`.
            //
            // Both halves are required and each alone is wrong. Persisting at
            // the old site (before the append) recorded one event fewer than a
            // live observer saw, so every reconstructed status carried a
            // permanent off-by-one. Merely relocating the call would change
            // nothing, because the count travels as a by-value argument.
            // Computing `+1` at the old site would be wrong too: the bump is
            // conditional on `bucket_append` succeeding, so a failed append
            // would have us claim an event that does not exist.
            //
            // `rule_driven_events` is deliberately NOT reused as the persisted
            // count -- it is the PRE-bump value and still gates the TCE-ERG-1
            // no-silence receipt above. Redefining it would silently disable
            // that carve-out for every command.
            let exit_duration_ms = waiter_jobs
                .get(job_id)
                .and_then(|r| r.exit_info.as_ref().map(|e| e.duration_ms));
            let exit_evidence =
                evidence_json(&final_metrics, exit_duration_ms, probe_id, &governor);
            persist_job_receipt(
                &waiter_store,
                job_id,
                waiter_bucket,
                terminal_state,
                receipt_exit_code,
                final_metrics.events_emitted,
                Some(&exit_evidence),
                None,
            );

            // Update the stored metrics for command_status callers.
            // The binding's `sifter`, `inline_rules`, and the receipt
            // published above are preserved so a deactivation racing
            // with the exit still has a sifter handle to swap (the no-op
            // rebuild is harmless on a finished probe).
            if let Some(b) = waiter_live.write().get_mut(&job_id) {
                b.metrics = final_metrics;
            }

            // Emit our own structured audit row for the exit.
            let (action, decision, reason) = match draft.as_ref() {
                Some(d) if d.kind == "command_exited" => ("command_exit", "info", None),
                Some(d) if d.kind == "command_failed" => (
                    "command_exit",
                    "info",
                    Some(format!("nonzero exit: {}", d.summary)),
                ),
                _ => ("command_exit", "info", Some("no draft".to_owned())),
            };
            let mut entry = AuditEntry::new(action, job_id.to_wire_string(), decision)
                .with_actor("command_runtime")
                .with_profile(waiter_profile);
            if let Some(r) = reason {
                entry = entry.with_reason(r);
            }
            entry = entry.with_metadata_json(format_argv_metadata(&argv_for_meta));
            let _ = waiter_audit.emit(&entry);
            if let Some(ceiling) = governor.ceiling_audit(&job_id.to_wire_string()) {
                let _ = waiter_audit.emit(
                    &ceiling
                        .with_actor("command_runtime")
                        .with_profile(waiter_profile_ceiling),
                );
            }

            // Publish the terminal state last. `JobManager::finish` must run
            // earlier to build the authoritative lifecycle draft, so status
            // and job_record mask natural Exited/Failed states until this
            // commit bit proves every externally promised side effect above
            // is observable too.
            if let Some(b) = waiter_live.write().get_mut(&job_id) {
                b.completion_committed = true;
            }
            waiter_jobs.terminal_notify().notify_waiters();
        });

        Ok(CommandStartResponse {
            job_id,
            bucket_id,
            probe_id,
            cursor: 0,
            hint: pack_hint,
            wslenv_dropped: wslenv_reported,
            limits_applied: resolved_limits.applied,
            limits_clamped: resolved_limits.clamped,
            governor: spawn_governor.governor,
        })
    }

    /// Audit a governed start: a `governor_clamp` row (requested and applied
    /// values) when the request was clamped, and a `governor_unavailable` row
    /// when the enforcer could not govern the job, which still runs.
    fn audit_governor_start(
        &self,
        job_id: JobId,
        resolved: &crate::governor::ResolvedLimits,
        request: Option<&terminal_commander_ipc::JobLimitsSpec>,
        spawn_governor: &GovernorOutcome,
    ) {
        let subject = job_id.to_wire_string();
        if let Some((reason, meta)) = resolved.clamp_audit(request) {
            self.audit(
                "governor_clamp",
                &subject,
                "allow",
                Some(reason),
                Some(meta),
            );
        }
        if let Some(reason) = spawn_governor.unavailable_reason() {
            self.audit("governor_unavailable", &subject, "info", Some(reason), None);
        }
    }

    /// Force-kill a running combed command by `job_id` (TC-3).
    ///
    /// SECURITY-CRITICAL ORDERING. The steps run in this exact order so a
    /// policy-denied caller learns nothing about job existence and the deny
    /// audit row names the PEER, not the job:
    ///
    /// 1. DENY-FIRST: evaluate `CommandSignal` BEFORE any live-map lookup. A
    ///    denied caller therefore gets NO existence oracle, and the deny
    ///    row's subject is `peer_subject` (the caller identity), never a
    ///    `job_id`. No live map is touched on the deny path.
    /// 2. ALLOW: a single check-then-set critical section under the live
    ///    write lock. This is the ONLY lock held across the
    ///    already-terminal check, the handle take, and the `jobs.cancel`,
    ///    so it serializes against the natural-exit waiter (which must take
    ///    `live.write` to publish its receipt before it finishes the job).
    ///    Setting the job Cancelled under the held `live` lock guarantees
    ///    the waiter -- once it acquires `live.write` -- observes a terminal
    ///    state and guards out (no double-finish / double-append).
    /// 3. job-id-bearing ALLOW audit, then fire the one-shot kill.
    ///
    /// LOCK ORDERING: this nests `live.write()` THEN `jobs.cancel`
    /// (`jobs.write`, taken and released INSIDE `cancel`). No other code
    /// path takes these in the reverse order: the natural-exit waiter takes
    /// `live.write`, DROPS it, then touches `jobs` -- sequential, never
    /// nested -- so there is no `jobs -> live` nesting to deadlock against.
    pub fn stop(
        &self,
        job_id: JobId,
        peer_subject: &str,
    ) -> Result<(BucketId, ProcessProbeMetrics), CommandError> {
        // (1) DENY-FIRST. Evaluate the signal policy BEFORE any live-map
        // lookup so a denied caller gets no existence oracle and the deny
        // row's subject is the PEER, not the job_id.
        let verdict = self.policy.evaluate(&PolicyAction::CommandSignal);
        if verdict.decision == PolicyDecision::Deny {
            self.audit(
                "command_stop",
                peer_subject,
                "deny",
                Some(verdict.reason.clone()),
                None,
            );
            // NO live-map touch, NO job_id anywhere on this path.
            return Err(CommandError::PolicyDenied(verdict.reason));
        }

        // (2) ALLOW: check-then-set under the live write lock -- the single
        // critical section vs the natural-exit waiter (which must take
        // live.write to publish its receipt before it finishes the job).
        let (bucket_id, metrics, handle) = {
            let mut live = self.live.write();
            let Some(b) = live.get_mut(&job_id) else {
                return Err(CommandError::UnknownJob(job_id));
            };
            let bucket_id = b.bucket_id;
            // Snapshot the LIVE probe metrics (real frame/byte/event counts),
            // not the binding's terminal aggregate.
            let metrics = b.metrics_live.lock().clone();
            // Already terminal -> no-op. Preserve and return the terminal
            // aggregate, which includes the synthetic lifecycle event. Replacing
            // it with the live probe snapshot would drop that event on a
            // redundant stop.
            if self.jobs.get(job_id).is_some_and(|r| {
                matches!(
                    r.state,
                    JobState::Exited | JobState::Failed | JobState::Cancelled
                )
            }) {
                return Ok((bucket_id, b.metrics.clone()));
            }
            // `status()` switches to the terminal snapshot as soon as the job
            // ledger becomes terminal. Publish the live counters before
            // cancellation so already-observed work cannot disappear.
            b.metrics = metrics.clone();
            let handle = b.cancel.take();
            // Set Cancelled under the held live lock so the waiter (blocked on
            // live.write) observes terminal and guards out.
            let _ = self.jobs.cancel(job_id);
            (bucket_id, metrics, handle)
        }; // live dropped here

        // (3) job-id-bearing ALLOW audit BEFORE firing the kill.
        self.audit(
            "command_stop",
            &job_id.to_wire_string(),
            "allow",
            None,
            Some(format!(
                "{{\"frames\":{},\"events\":{},\"bytes\":{}}}",
                metrics.frames_total, metrics.events_emitted, metrics.bytes_total
            )),
        );
        if let Some(tx) = handle {
            let _ = tx.send(()); // fire the kill
        }
        self.jobs.terminal_notify().notify_waiters();
        Ok((bucket_id, metrics))
    }

    /// Await every in-flight lifecycle waiter task, bounded by
    /// [`LIFECYCLE_DRAIN_CEILING`]. Called by `run_ipc_server` AFTER the
    /// IPC connections have drained and BEFORE `shutdown_store`, so a
    /// command that exits inside the shutdown window still gets its
    /// `command_exited` event appended and its exit audit row emitted
    /// before the store actor is torn down.
    ///
    /// The set is taken out under the lock and joined OUTSIDE the lock so
    /// the brief enqueue lock in `start_combed` is never blocked across an
    /// await. Tasks spawned after the take (vanishingly unlikely once
    /// shutdown has begun and IPC has stopped accepting) land in a fresh
    /// set and are not awaited; this is acceptable -- the contract is to
    /// drain the waiters in flight when shutdown began. Mirrors the
    /// IPC-server drain (`server.rs::drain_connections`). Cross-platform:
    /// the command runtime is not unix-only.
    pub async fn drain_lifecycle_tasks(&self) {
        self.drain_lifecycle_tasks_report().await;
    }

    /// Drain tracked lifecycle tasks, reporting whether every task completed.
    pub async fn drain_lifecycle_tasks_report(&self) -> bool {
        let mut tasks = {
            let mut guard = self.lifecycle_tasks.lock();
            std::mem::take(&mut *guard)
        };
        if tasks.is_empty() {
            return true;
        }
        let drain = async { while tasks.join_next().await.is_some() {} };
        if tokio::time::timeout(LIFECYCLE_DRAIN_CEILING, drain)
            .await
            .is_err()
        {
            // Ceiling hit: a waiter did not finish in time (e.g. a child
            // ignoring its grace deadline). Abort the stragglers so the
            // process can exit; best-effort, not re-awaited.
            tasks.abort_all();
            while tasks.join_next().await.is_some() {}
            return false;
        }
        true
    }

    /// Runtime-independent cancellation fallback for embedded Drop.
    pub fn abort_lifecycle_tasks(&self) {
        self.lifecycle_tasks.lock().abort_all();
    }
    /// Recompute every live job's sifter from the current
    /// activation registry snapshot + that job's stored inline
    /// rules. TC42c: pass an optional scope filter to restrict the
    /// rebind to jobs the scope would touch (matching `bucket_id` /
    /// `job_id` / `probe_id`, or every job for [`ActivationScope::Global`]).
    /// Pass `None` to rebind every live job (used at bootstrap or
    /// when the caller does not have a specific scope in hand).
    ///
    /// The probe API is unchanged; the swap happens inside the
    /// `Arc<SifterRuntime>` each job already holds.
    ///
    /// This is the entry point: an LLM-issued `registry_activate` /
    /// `registry_deactivate` calls this after updating the
    /// activation registry so already-running commands see the new
    /// rule set on future frames. In-flight frames finish against
    /// the snapshot they captured (no fake historical matches).
    ///
    /// Per-job rebuild failures (e.g. the active set now contains a
    /// rule the sifter cannot compile) leave that job's prior sifter
    /// in place and are counted in the returned report. They are
    /// audited individually via the daemon's persistent audit sink
    /// using the standard `command_runtime` actor. The audit
    /// metadata includes the resolved scope so an auditor can prove
    /// only the matching jobs were touched.
    pub fn rebind_all_jobs(&self) -> RebindAllReport {
        self.rebind_jobs_in_scope(None)
    }

    /// TC42c entry point. Rebinds only the live jobs the supplied
    /// scope matches. `None` is equivalent to [`ActivationScope::Global`]
    /// (every job).
    pub fn rebind_jobs_in_scope(&self, scope: Option<ActivationScope>) -> RebindAllReport {
        // Take a snapshot of `(job_id, sifter_handle, inline_rules,
        // identity)` under the read lock so the rebuild loop does
        // not hold the map lock across a regex compile.
        let work: Vec<RebindWork> = {
            let g = self.live.read();
            g.iter()
                .filter_map(|(jid, binding)| {
                    let matches = match scope {
                        None | Some(ActivationScope::Global) => true,
                        Some(s) => s.matches(binding.bucket_id, *jid, binding.probe_id),
                    };
                    if !matches {
                        return None;
                    }
                    Some((
                        *jid,
                        binding.bucket_id,
                        binding.probe_id,
                        Arc::clone(&binding.sifter),
                        binding.inline_rules.clone(),
                    ))
                })
                .collect()
        };
        let mut report = RebindAllReport {
            jobs_considered: u32::try_from(work.len()).unwrap_or(u32::MAX),
            jobs_rebound: 0,
            rebuild_failures: 0,
        };
        let scope_label = scope.map_or("any", |s| s.kind_label());
        for (job_id, bucket_id, probe_id, sifter, inline_rules) in work {
            let active_for_job = self
                .activation
                .snapshot_for_job(bucket_id, job_id, probe_id);
            let merged = merge_active_and_inline(&active_for_job, &inline_rules);
            match sifter.rebuild(&merged) {
                Ok(rb) => {
                    report.jobs_rebound = report.jobs_rebound.saturating_add(1);
                    self.audit(
                        "command_sifter_rebind",
                        &job_id.to_wire_string(),
                        "info",
                        None,
                        Some(format!(
                            "{{\"old_rule_count\":{},\"new_rule_count\":{},\"scope\":\"{}\"}}",
                            rb.old_rule_count, rb.new_rule_count, scope_label
                        )),
                    );
                }
                Err(e) => {
                    report.rebuild_failures = report.rebuild_failures.saturating_add(1);
                    self.audit(
                        "command_sifter_rebind",
                        &job_id.to_wire_string(),
                        "error",
                        Some(e.to_string()),
                        None,
                    );
                }
            }
        }
        report
    }

    /// Snapshot of every live job's identity triple. The IPC layer
    /// uses this to validate a caller-supplied [`ActivationScope`]
    /// before persisting a scoped activation row. Returned cloned so
    /// callers can hold the values across an async boundary without
    /// keeping the live-map lock.
    #[must_use]
    pub fn live_jobs(&self) -> Vec<LiveJobIdentity> {
        let g = self.live.read();
        g.iter()
            .map(|(jid, binding)| LiveJobIdentity {
                job_id: *jid,
                bucket_id: binding.bucket_id,
                probe_id: binding.probe_id,
            })
            .collect()
    }

    /// Number of jobs that are still in a NON-TERMINAL state (S4
    /// idle-reaper guard). The live map deliberately retains exited
    /// bindings so `status` can serve final counters, so membership
    /// alone is not "running"; cross-check the job table state.
    #[must_use]
    pub fn running_job_count(&self) -> usize {
        let g = self.live.read();
        g.keys()
            .filter(|jid| {
                self.jobs
                    .get(**jid)
                    .is_some_and(|r| matches!(r.state, JobState::Starting | JobState::Running))
            })
            .count()
    }

    /// Returns the bounded, redacted argv head recorded for a live job, or None
    /// if the job is not in the live map. Single read lock, never held across await.
    pub fn argv_head(&self, job_id: JobId) -> Option<Vec<String>> {
        self.live.read().get(&job_id).map(|b| b.argv_head.clone())
    }

    /// `command_status` entry point. Returns bounded counters + the
    /// final exit state for the given job. Never returns raw text.
    ///
    /// Counters are NEAR-REAL-TIME (S1 fix): for a still-running job this
    /// snapshots the probe's shared `metrics_live` (the same handle `stop`
    /// reads), so a poller sees frames/bytes as they are captured. The
    /// binding's `metrics` field is only populated at child exit and stays
    /// authoritative for terminal jobs (it is the exit-final aggregate the
    /// lifecycle waiter wrote together with the receipt). Without this
    /// split a mid-run `command_status` reported `bytes_total: 0` while
    /// `command_output_tail` returned captured lines — an agent polling
    /// status concluded "no output yet" and misjudged progress.
    pub fn status(&self, job_id: JobId) -> Result<CommandStatusResponse, CommandError> {
        let rec = self
            .job_record(job_id)
            .ok_or(CommandError::UnknownJob(job_id))?;
        // spec 004 FR-004: the job ledger is SHARED across the combed, PTY and
        // watch lanes, so this lookup finds jobs this runtime does not own. It
        // used to answer for them anyway -- with zeroed counters, because their
        // metrics live in another runtime's map, and with `restarted: false`
        // positively asserting those zeros were observed live. Decline instead,
        // so the caller routes to the lane that actually has the numbers.
        //
        // Guarding on `source_type` rather than live-map presence deliberately:
        // there is a brief window during `start_combed_inner` where a combed job
        // is in the ledger but not yet in `live`, and a presence guard would
        // report a starting job as unknown.
        if !matches!(
            rec.config.source_type,
            terminal_commander_core::SourceType::Process
        ) {
            return Err(CommandError::UnknownJob(job_id));
        }
        let exited = rec.exit_info.is_some();
        let live_metrics = self.live.read().get(&job_id).map(|b| {
            let m = if exited {
                b.metrics.clone()
            } else {
                b.metrics_live.lock().clone()
            };
            (
                m,
                b.receipt.clone(),
                b.pipeline_exit_masked,
                b.governor.clone(),
            )
        });
        // spec 004 review (composer MEDIUM, grok/kimi LOW): with no live
        // binding there is NO observation to report, so certifying
        // `unwrap_or_default()` zeros as `Observed` would be the precise
        // over-claim this feature exists to delete. Decline instead and let
        // the caller reconstruct from the durable receipt.
        //
        // The one exception is the documented start window: between the ledger
        // registration and the live-map insert in `start_combed_inner` a job
        // legitimately has no binding yet, and its zeros are TRUE -- nothing
        // has happened. Declining there would report a starting job as
        // unknown, so `Starting` keeps answering.
        //
        // Unreachable today because terminal bindings are never evicted
        // (BACKLOG TCD-8); this is the guard that keeps TCD-8's eventual fix
        // from silently reintroducing the defect.
        let (metrics, receipt, pipeline_exit_masked, governor) = match live_metrics {
            Some(found) => found,
            None if rec.state == terminal_commander_core::JobState::Starting => (
                ProcessProbeMetrics::default(),
                None,
                false,
                GovernorOutcome::default(),
            ),
            None => return Err(CommandError::UnknownJob(job_id)),
        };
        let elapsed_ms = running_elapsed_ms(&rec);
        let (process_identity, cpu) =
            self.live
                .read()
                .get(&job_id)
                .map_or((None, None), |binding| {
                    (
                        Some(binding.process_identity),
                        Some(binding.cpu_sampler.lock().sample()),
                    )
                });
        Ok(CommandStatusResponse {
            process_observation: Some(metrics.observation),
            process_cleanup: Some(metrics.cleanup),
            process_identity,
            cpu,
            job_id,
            bucket_id: rec.config.bucket_id,
            probe_id: rec.config.probe_id,
            state: rec.state,
            frames_total: metrics.frames_total,
            frames_stdout: metrics.frames_stdout,
            frames_stderr: metrics.frames_stderr,
            bytes_total: metrics.bytes_total,
            events_emitted: metrics.events_emitted,
            frames_suppressed: metrics.frames_suppressed,
            frames_suppressed_progress: metrics.frames_suppressed_progress,
            frames_suppressed_dedupe: metrics.frames_suppressed_dedupe,
            exit_code: rec.exit_info.as_ref().and_then(|e| e.exit_code),
            signal: rec.exit_info.as_ref().and_then(|e| e.signal.clone()),
            duration_ms: rec.exit_info.as_ref().map(|e| e.duration_ms),
            receipt,
            // TC-B3: the live in-memory path is never a restart-reconstructed
            // result; the persisted-receipt fallback sets this in the handler.
            restarted: false,
            // spec 004: this counter set came from a live probe, so the agent
            // may treat every number here as a real observation.
            outcome_trust: OutcomeTrust::Observed,
            pipeline_exit_masked,
            awaiting_credential: None,
            elapsed_ms,
            last_output_age_ms: elapsed_ms.and(metrics.last_output_at).map(output_age_ms),
            governor: governor.governor,
            limits_applied: governor.limits_applied,
            peak_memory_bytes: governor.peak_memory_bytes,
            exit_reason: governor.exit_reason,
            host_ceiling_joined: governor.host_ceiling_joined,
        })
    }

    /// TC-B3 / spec 004 FR-015: reconstruct a terminal
    /// [`CommandStatusResponse`] from a persisted job receipt, or `None` if no
    /// receipt exists (the caller then decides between `JobLost` and
    /// `UnknownJob`).
    ///
    /// Lives on the ENGINE, not the IPC handler, so both delivery shapes reach
    /// it. `docs/EMBEDDING.md` documents `state.command.status` as the
    /// embedder's status read, and the constitution's Additional Constraints
    /// require both delivery shapes to terminate at the same authority. While
    /// this lived in the handler an embedding host accumulated receipt rows it
    /// had no supported typed API to read back.
    ///
    /// NOTE: reading a receipt written by an earlier boot performs a WRITE -- it
    /// stamps the receipt's restart marker so the durable row records that it
    /// was read post-restart. That is deliberate and best-effort; a failed stamp
    /// does not change the response.
    ///
    /// Counters come from the evidence captured at the terminal transition, so
    /// a reconstructed pass is USABLE rather than merely labelled. Receipts
    /// written before the evidence migration carry none, and that absence is
    /// reported as-is rather than being disguised as zero observations.
    #[must_use]
    pub fn reconstructed_status(&self, job_id: JobId) -> Option<CommandStatusResponse> {
        use terminal_commander_core::{BucketId, ProbeId};

        let wire = job_id.to_wire_string();
        let row = self.store.get_job_receipt(&wire).ok().flatten()?;

        let state_enum = match row.terminal_state.as_str() {
            "exited" => JobState::Exited,
            "cancelled" => JobState::Cancelled,
            // Any other persisted label (incl. "failed" and the conservative
            // fallback) maps to Failed: a terminal, non-success state.
            _ => JobState::Failed,
        };
        // Recover the bucket id from the receipt; a parse failure (corrupt row)
        // falls back to a fresh id rather than failing the whole status read.
        let bucket_id = BucketId::parse_wire(&row.bucket_id).unwrap_or_default();
        let events_emitted = serde_json::from_str::<serde_json::Value>(&row.final_signal_counts)
            .ok()
            .and_then(|v| v.get("events_emitted").and_then(serde_json::Value::as_u64))
            .unwrap_or(0);

        // spec 004 FR-002: the evidence a live observer would have had. `None`
        // for pre-migration rows.
        let evidence = row
            .metrics_json
            .as_deref()
            .and_then(|m| serde_json::from_str::<serde_json::Value>(m).ok());
        let num = |key: &str| -> u64 {
            evidence
                .as_ref()
                .and_then(|v| v.get(key).and_then(serde_json::Value::as_u64))
                .unwrap_or(0)
        };
        let duration_ms = evidence
            .as_ref()
            .and_then(|v| v.get("duration_ms").and_then(serde_json::Value::as_u64));
        let probe_id = evidence
            .as_ref()
            .and_then(|v| v.get("probe_id").and_then(serde_json::Value::as_str))
            .and_then(|s| ProbeId::parse_wire(s).ok())
            .unwrap_or_default();

        let governor = GovernorOutcome::from_evidence(evidence.as_ref());

        // spec 004 D1: abandonment rides the trust indicator. The terminal
        // state stays the truthful `Cancelled` and the exit code stays absent --
        // an abandoned job did not fail, and reporting it as a failure would be
        // the exact false negative this feature exists to remove.
        let abandoned =
            row.end_cause.as_deref() == Some(terminal_commander_store::ABANDONED_END_CAUSE);
        // The job ledger is in memory only and starts empty on every boot, so a
        // job it still holds was started -- and its receipt written -- by the
        // daemon answering now. That outcome was observed live; it is served
        // from the receipt only because the lane dropped its live binding (an
        // operator stop, a reaped watch). Only a receipt from an earlier boot is
        // a reconstruction.
        let this_boot = self.jobs.get(job_id).is_some();
        let (state_enum, exit_code, outcome_trust) = if abandoned {
            (JobState::Cancelled, None, OutcomeTrust::Abandoned)
        } else if this_boot {
            (state_enum, row.exit_code, OutcomeTrust::Observed)
        } else {
            (state_enum, row.exit_code, OutcomeTrust::Reconstructed)
        };

        if !this_boot {
            let _ = self.store.mark_job_receipt_restarted(&wire);
        }

        Some(CommandStatusResponse {
            process_observation: evidence
                .as_ref()
                .and_then(|v| v.get("process_observation"))
                .and_then(|v| serde_json::from_value(v.clone()).ok()),
            process_cleanup: evidence
                .as_ref()
                .and_then(|v| v.get("process_cleanup"))
                .and_then(|v| serde_json::from_value(v.clone()).ok()),
            process_identity: None,
            cpu: None,
            job_id,
            bucket_id,
            probe_id,
            state: state_enum,
            frames_total: num("frames_total"),
            frames_stdout: num("frames_stdout"),
            frames_stderr: num("frames_stderr"),
            bytes_total: num("bytes_total"),
            events_emitted,
            frames_suppressed: num("frames_suppressed"),
            frames_suppressed_progress: num("frames_suppressed_progress"),
            frames_suppressed_dedupe: num("frames_suppressed_dedupe"),
            exit_code,
            signal: None,
            duration_ms,
            // The no-silence frame tail is memory-only by design (spec D2:
            // constitution III bars raw frames from persistent output). Its
            // absence here does NOT mean the command produced no output.
            receipt: None,
            // Derived, never set independently.
            restarted: outcome_trust != OutcomeTrust::Observed,
            outcome_trust,
            pipeline_exit_masked: false,
            awaiting_credential: None,
            // Reconstructed statuses are always terminal.
            elapsed_ms: None,
            last_output_age_ms: None,
            governor: governor.governor,
            limits_applied: governor.limits_applied,
            peak_memory_bytes: governor.peak_memory_bytes,
            exit_reason: governor.exit_reason,
            host_ceiling_joined: governor.host_ceiling_joined,
        })
    }

    /// Test helper.
    #[must_use]
    pub fn job_record(&self, job_id: JobId) -> Option<JobRecord> {
        let mut record = self.jobs.get(job_id)?;
        let natural_completion_pending =
            matches!(record.state, JobState::Exited | JobState::Failed)
                && self
                    .live
                    .read()
                    .get(&job_id)
                    .is_some_and(|binding| !binding.completion_committed);
        if natural_completion_pending {
            record.state = JobState::Running;
            record.ended_at = None;
            record.exit_info = None;
        }
        Some(record)
    }
}

enum ProbeOutcome {
    Exited {
        code: Option<i32>,
        signal: Option<String>,
    },
    Cancelled,
}

/// F1: the script a shell interpreter in `argv` runs with `-c`: the argument
/// after the first single-dash flag cluster holding `c` (`-c`, `-lc`, `-ec`,
/// `-xc`), so options between the shell and `-c` (`bash -e -c`,
/// `bash --norc -c`, `bash -ox pipefail -c`) are skipped. The search stops at
/// the first positional argument: in `bash script.sh -c x` the `-c` belongs
/// to the script. `None` for non-shells (`python -c`).
fn shell_script_arg(argv: &[String]) -> Option<&str> {
    let shell = argv
        .iter()
        .position(|arg| shell_interpreter_denied(arg).is_some())?;
    let mut rest = argv[shell + 1..].iter();
    while let Some(arg) = rest.next() {
        let script_flag = arg.strip_prefix('-').is_some_and(|body| {
            body.bytes().all(|b| b.is_ascii_alphabetic()) && body.contains('c')
        });
        if script_flag {
            return rest.next().map(String::as_str);
        }
        if !arg.starts_with(['-', '+']) {
            return None;
        }
        for _ in 0..terminal_commander_core::shell_deny::posix_option_value_words(arg) {
            rest.next();
        }
    }
    None
}

/// F1: detect an unquoted pipe (`|` or `|&`, not `||`) in a shell script.
// ponytail: quote/escape-aware scan, not a shell parser; a `|` in a `case`
// pattern also counts. Good enough for an advisory flag.
fn shell_script_has_pipeline(script: &str) -> bool {
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    let mut chars = script.chars().peekable();
    while let Some(ch) = chars.next() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if !in_single => escaped = true,
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            // `||` is consumed whole by the guard and falls through to `_`.
            '|' if !in_single && !in_double && chars.next_if_eq(&'|').is_none() => return true,
            _ => {}
        }
    }
    false
}

/// F1: whether `argv` runs a shell `-c` script holding a pipeline, whose exit
/// code may then reflect only the last stage (unless the script sets pipefail).
fn argv_runs_shell_pipeline(argv: &[String]) -> bool {
    shell_script_arg(argv).is_some_and(shell_script_has_pipeline)
}

/// What the lifecycle waiter learns at exit: final counters, the outcome, and
/// the resource governor's report.
type ProbeExit = (
    ProcessProbeMetrics,
    ProbeOutcome,
    terminal_commander_probes::governor::GovernorReport,
);

async fn drive_to_exit(mut probe: ProcessProbe) -> ProbeExit {
    let outcome = match probe.wait().await {
        Ok(status) => ProbeOutcome::Exited {
            code: status.code(),
            signal: extract_signal(status),
        },
        Err(terminal_commander_probes::ProcessProbeError::Cancelled) => ProbeOutcome::Cancelled,
        Err(e) => ProbeOutcome::Exited {
            code: None,
            signal: Some(format!("error:{e}")),
        },
    };
    (probe.metrics(), outcome, probe.governor_report())
}

/// Raw-text byte budget shared by the receipt's `head` and `tail`
/// (constitution III: the receipt is bounded).
const RECEIPT_MAX_BYTES: usize = 4096;
/// Most of [`RECEIPT_MAX_BYTES`] a requested head may use; the tail gets the rest.
const RECEIPT_HEAD_MAX_BYTES: usize = RECEIPT_MAX_BYTES / 2;

fn text_bytes(lines: &[String]) -> usize {
    lines.iter().map(String::len).sum()
}

/// Build the no-silence receipt from the probe's ring (TCE-ERG-1).
///
/// `head` = the first `head_lines` frames, `tail` = the last `tail_lines` of
/// what follows the head, so no line appears in both. If the ring has
/// evicted the earliest frames the true head is gone, so `head` stays empty
/// rather than presenting later lines in its place. Head and tail share
/// [`RECEIPT_MAX_BYTES`]; with no head requested the tail keeps today's
/// behavior exactly.
fn build_receipt(
    rings: &ContextRingManager,
    probe_id: ProbeId,
    shape: ReceiptShape,
    frames_total: u64,
    exit_code: Option<i32>,
) -> CommandReceipt {
    let shape = shape.clamped();
    let empty = || terminal_commander_core::RingTail {
        lines: Vec::new(),
        evicted_frames: 0,
        truncated: false,
    };
    let total = u32::try_from(frames_total).unwrap_or(u32::MAX);
    let head_want = shape.head_lines.min(total);
    let head = if head_want == 0 {
        empty()
    } else {
        rings
            .head_frames(probe_id, head_want as usize, RECEIPT_HEAD_MAX_BYTES)
            .unwrap_or_else(|_| empty())
    };
    let (mut head_lines, mut head_truncated) = if head.evicted_frames > 0 {
        (Vec::new(), false)
    } else {
        (head.lines, head.truncated)
    };
    // The ring always returns at least one line even past the cap; the
    // shared budget cannot, so an over-budget line is dropped instead.
    while text_bytes(&head_lines) > RECEIPT_HEAD_MAX_BYTES {
        head_lines.pop();
        head_truncated = true;
    }
    let tail_budget = RECEIPT_MAX_BYTES - text_bytes(&head_lines);
    let shown_head = u32::try_from(head_lines.len()).unwrap_or(u32::MAX);
    let tail_want = shape.tail_lines.min(total.saturating_sub(shown_head));
    let mut tail = rings
        .tail_frames(probe_id, tail_want as usize, tail_budget)
        .unwrap_or_else(|_| empty());
    if shape.head_lines > 0 {
        while text_bytes(&tail.lines) > tail_budget {
            tail.lines.remove(0);
            tail.truncated = true;
        }
    }
    CommandReceipt {
        exit_code,
        lines_suppressed: frames_total,
        lines_omitted: frames_total
            .saturating_sub(head_lines.len() as u64 + tail.lines.len() as u64),
        head: head_lines,
        tail: tail.lines,
        tail_incomplete: tail.evicted_frames > 0 || tail.truncated || head_truncated,
    }
}

/// Milliseconds since `rec` started, only while it is still running; `None`
/// once terminal (`duration_ms` covers that). Shared by every status lane.
pub(crate) fn running_elapsed_ms(rec: &JobRecord) -> Option<u64> {
    matches!(rec.state, JobState::Starting | JobState::Running).then(|| {
        let elapsed = time::OffsetDateTime::now_utc() - rec.started_at;
        u64::try_from(elapsed.whole_milliseconds().max(0)).unwrap_or(u64::MAX)
    })
}

/// Milliseconds since an output frame was captured at `at`.
pub(crate) fn output_age_ms(at: std::time::Instant) -> u64 {
    u64::try_from(at.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// Build the bounded evidence object persisted alongside a job receipt
/// (spec 004 FR-002).
///
/// NUMERIC AND IDENTIFIER DATA ONLY. Constitution III bars raw frames from
/// persistent output, which is why the no-silence tail is deliberately absent
/// here (spec decision D2). Every value below is either a counter or an opaque
/// id, so no escaping is required and the string cannot carry stream content.
pub(crate) fn evidence_json(
    metrics: &ProcessProbeMetrics,
    duration_ms: Option<u64>,
    probe_id: ProbeId,
    governor: &GovernorOutcome,
) -> String {
    let duration = duration_ms.map_or_else(|| "null".to_owned(), |d| d.to_string());
    format!(
        "{{\"frames_total\":{},\"frames_stdout\":{},\"frames_stderr\":{},\
         \"bytes_total\":{},\"frames_suppressed\":{},\
         \"frames_suppressed_progress\":{},\"frames_suppressed_dedupe\":{},\
         \"duration_ms\":{},\"probe_id\":\"{}\",\"process_observation\":{},\"process_cleanup\":{}{}}}",
        metrics.frames_total,
        metrics.frames_stdout,
        metrics.frames_stderr,
        metrics.bytes_total,
        metrics.frames_suppressed,
        metrics.frames_suppressed_progress,
        metrics.frames_suppressed_dedupe,
        duration,
        probe_id.to_wire_string(),
        serde_json::to_string(&metrics.observation).unwrap_or_else(|_| "null".to_owned()),
        serde_json::to_string(&metrics.cleanup).unwrap_or_else(|_| "null".to_owned()),
        governor.evidence_fields(),
    )
}

/// TC-B3 (FR-027) / spec 004: persist a job receipt on a terminal transition.
///
/// Maps the terminal [`JobState`] to a stable lowercase string, encodes the
/// event count and the bounded evidence object, and writes through the
/// single-writer store actor. A write failure is logged-and-dropped: the
/// receipt is a post-restart durability backstop, never a correctness
/// dependency of the live exit path, so a store hiccup must not abort the
/// waiter or corrupt the in-memory terminal state.
///
/// `events_emitted` MUST be the count a live observer of the same run would
/// see. On the natural-exit path that means the value AFTER the lifecycle
/// append; on the `stop()` path no append occurs, so the reap-time count is
/// already correct. Passing the pre-append value on the natural-exit path
/// would bake a permanent off-by-one into every reconstructed status.
///
/// `end_cause` is `Some("abandoned")` only when the job was ended by daemon
/// shutdown or stale replacement rather than reaching its own conclusion. The
/// terminal state stays the truthful `cancelled` (spec decision D1).
#[allow(clippy::too_many_arguments)]
pub(crate) fn persist_job_receipt(
    store: &StoreClient,
    job_id: JobId,
    bucket_id: BucketId,
    state: JobState,
    exit_code: Option<i32>,
    events_emitted: u64,
    metrics_json: Option<&str>,
    end_cause: Option<&str>,
) -> bool {
    let terminal_state = match state {
        JobState::Exited => "exited",
        JobState::Cancelled => "cancelled",
        JobState::Failed => "failed",
        // Non-terminal states never reach a receipt-write site; record the
        // raw label rather than fabricate a terminal one.
        JobState::Starting => "starting",
        JobState::Running => "running",
    };
    let counts = format!("{{\"events_emitted\":{events_emitted}}}");
    if let Err(e) = store.record_job_receipt(
        &job_id.to_wire_string(),
        &bucket_id.to_wire_string(),
        terminal_state,
        exit_code,
        &counts,
        metrics_json,
        end_cause,
    ) {
        // Honest degradation: the live job is already terminal and tracked in
        // memory; only the durable backstop failed. Surface it in the log,
        // do not propagate.
        tracing::warn!(
            job_id = %job_id.to_wire_string(),
            error = %e,
            "TC-B3: failed to persist job receipt (post-restart status fallback unavailable for this job)"
        );
        return false;
    }
    true
}

#[cfg(unix)]
fn extract_signal(status: std::process::ExitStatus) -> Option<String> {
    use std::os::unix::process::ExitStatusExt;
    status.signal().map(|s| format!("SIG{s}"))
}

#[cfg(not(unix))]
const fn extract_signal(_status: std::process::ExitStatus) -> Option<String> {
    None
}

/// Compute the per-job rule set: `(active ∪ inline)`. Inline rules
/// win on `(rule_id, version)` collisions so an operator can shadow
/// an active rule for one job without deactivating it globally.
/// Deterministic ordering: active rules first (already sorted by the
/// `ActivationRegistry::snapshot` contract), then inline rules in
/// caller order.
fn merge_active_and_inline(
    active: &[terminal_commander_core::RuleDefinition],
    inline: &[terminal_commander_core::RuleDefinition],
) -> Vec<terminal_commander_core::RuleDefinition> {
    // Defense in depth against the draft-poison footgun. Only
    // runtime-eligible (Active) rules may reach `SifterRuntime::build`.
    // Filtering here means:
    //   * a daemon already holding a Draft entry (bound by a pre-gate
    //     binary) no longer fails EVERY command_start with a scope-wide
    //     `SifterError::NotActive` -> the live poison self-heals: the
    //     bad rule is skipped, the command runs, other rules still fire;
    //   * a non-eligible INLINE rule on a single command is skipped for
    //     that command instead of hard-failing the start.
    // The IPC activate gate still rejects new Draft activations up front
    // with the clear `RuleNotActive` remedy; this is the last-line guard
    // so no path can turn a non-Active rule into a blocked command.
    let mut seen: std::collections::HashSet<(String, u32)> = std::collections::HashSet::new();
    for r in inline {
        seen.insert((r.id.clone(), r.version));
    }
    let mut out = Vec::with_capacity(active.len() + inline.len());
    for r in active {
        if r.status.is_runtime_eligible() && !seen.contains(&(r.id.clone(), r.version)) {
            out.push(r.clone());
        }
    }
    out.extend(
        inline
            .iter()
            .filter(|r| r.status.is_runtime_eligible())
            .cloned(),
    );
    out
}

/// Resolve a bare `argv[0]` on Windows against `PATH` + `PATHEXT`, returning
/// the first matching absolute path, or `None` when no pre-resolution is
/// needed/possible.
///
/// WHY: `std::process::Command::new` on Windows only appends `.exe` to a bare
/// program name during its own PATH search -- it never consults `PATHEXT`. So
/// every `.cmd`/`.bat` shim (npm, npx, yarn, pnpm, corepack, ...) is unfindable
/// by bare name even though `cmd.exe`/PowerShell would find it. This helper
/// replicates the OS/shell search so `["npm", "--version"]` starts.
///
/// A name that already contains a path separator is an explicit path: return
/// `None` so `Command` handles it verbatim (matches today's absolute-path
/// behavior). A genuinely-missing program also returns `None`, so the spawn
/// still yields `ErrorKind::NotFound` -> `ProgramNotFound` unchanged.
///
/// SECURITY: this runs AFTER `shell_argv_denied` on the raw argv, so a denied
/// interpreter (`cmd.exe.`, `POWERS~1.EXE`, `cmd.exe::$DATA`, wrappers, script
/// flags) is already rejected and never reaches resolution. PATH+PATHEXT
/// lookup only maps a name to a file of the SAME stem. This helper does not
/// normalize; the shared deny list does.
#[cfg(windows)]
fn resolve_windows_argv0(argv0: &str) -> Option<String> {
    let path = std::env::var_os("PATH")?;
    // Fall back to the Windows built-in default when PATHEXT is unset.
    let pathext = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_owned());
    resolve_on_path(argv0, path.as_os_str(), &pathext)
}

/// PATH+PATHEXT search core, split out so tests can drive a synthetic `PATH`
/// and `PATHEXT` without mutating process-global env. Resolution is
/// deterministic: PATH entries are tried in order, and within each directory
/// the PATHEXT extensions are tried in their listed order. First hit wins.
#[cfg(windows)]
pub(crate) fn resolve_on_path(
    argv0: &str,
    path: &std::ffi::OsStr,
    pathext: &str,
) -> Option<String> {
    // Explicit path (already carries a separator): let the OS resolve it.
    if argv0.contains('\\') || argv0.contains('/') {
        return None;
    }
    let exts: Vec<&str> = pathext
        .split(';')
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .collect();
    // A name that already carries an extension is tried verbatim; a bare name
    // (no extension) is tried only with each PATHEXT extension appended, which
    // is what makes `.cmd`/`.bat` shims findable.
    let has_ext = std::path::Path::new(argv0).extension().is_some();
    for dir in std::env::split_paths(path) {
        if has_ext {
            let literal = dir.join(argv0);
            if literal.is_file() {
                return Some(literal.to_string_lossy().into_owned());
            }
            continue;
        }
        for ext in &exts {
            let cand = dir.join(format!("{argv0}{ext}"));
            if cand.is_file() {
                return Some(cand.to_string_lossy().into_owned());
            }
        }
    }
    None
}

/// Non-Windows: `Command` already resolves a bare name via the OS `execvp`
/// PATH search, so nothing needs pre-resolution. A uniform no-op keeps the
/// spawn site platform-agnostic.
#[cfg(not(windows))]
#[inline]
const fn resolve_windows_argv0(_argv0: &str) -> Option<String> {
    None
}

fn subject_for_argv(argv: &[String]) -> String {
    let head = argv.first().map_or("", String::as_str);
    // Limit subject size — caller has already bounded items, but
    // build a stable short label.
    let trimmed = if head.len() > 256 { &head[..256] } else { head };
    trimmed.to_owned()
}

/// Byte cap on the redacted shell-line preview that becomes the audit
/// `subject`. Matches the per-item argv head cap (`ARGV_HEAD_ITEM_BYTES`) so
/// both audit surfaces bound a single preview to the same size.
const SHELL_LINE_PREVIEW_BYTES: usize = ARGV_HEAD_ITEM_BYTES;

/// Strip ONE surrounding pair of matching shell quotes (`'...'` or `"..."`)
/// from a whitespace token. Only a balanced leading+trailing pair of the same
/// quote char is removed; an unbalanced or single-char token is returned
/// unchanged. Used before secret matching so a quoted credential value
/// (`-H 'authorization: ...'`) is recognised on its inner text.
fn strip_surrounding_quotes(tok: &str) -> &str {
    let bytes = tok.as_bytes();
    if bytes.len() >= 2 {
        let first = bytes[0];
        let last = bytes[bytes.len() - 1];
        if (first == b'\'' || first == b'"') && first == last {
            return &tok[1..tok.len() - 1];
        }
    }
    tok
}

/// For a `-H`/`--header` value that began with a shell quote in the RAW
/// `line`, return the index (into the whitespace-stripped `tokens`) of the
/// LAST token that belongs to that quoted value, so the multi-word credential
/// (`-H 'authorization: bearer SECRET'`) is masked as one span. When the value
/// was a single, already-closed token, returns `start` unchanged.
///
/// Detection reads the ORIGINAL `line` tokens (which still carry their quotes)
/// rather than the already-stripped `tokens`, since the stripping erased the
/// quote that marks the span boundary. Never panics on a missing close quote:
/// an unterminated quote extends the span to the final token.
fn header_value_span_end(line: &str, tokens: &[String], start: usize) -> usize {
    let raw: Vec<&str> = line.split_whitespace().collect();
    let last_idx = tokens.len().saturating_sub(1);

    // The value token in the RAW line still carries its quote (if any).
    let Some(first_raw) = raw.get(start) else {
        return start.min(last_idx);
    };
    let fb = first_raw.as_bytes();
    let quote = match fb.first() {
        Some(&b'\'') => b'\'',
        Some(&b'"') => b'"',
        // Not a quoted value -> single-token value; nothing to extend.
        _ => return start.min(last_idx),
    };

    // A balanced single token (`'X-Api-Key:SECRET'`) already closes the quote;
    // the span is just `start`. Require len >= 2 so a lone `'` is not "closed".
    if fb.len() >= 2 && fb.last() == Some(&quote) {
        return start.min(last_idx);
    }

    // Walk forward until a raw token ENDS with the matching close quote.
    let mut end = start + 1;
    while end < raw.len() {
        if raw[end].as_bytes().last() == Some(&quote) {
            break;
        }
        end += 1;
    }
    end.min(last_idx)
}

/// Audit-safe preview of a TC49 shell line. The `subject` of the
/// `command_shell_start` / `command_shell_rejected` audit rows -- never the
/// raw line.
///
/// SECURITY-CRITICAL. Runs the SAME two-layer credential redaction as
/// [`redact_argv`] over the whitespace-tokenized line, so the space-separated
/// secret-flag forms that the argv lane masks (`--password SECRET`,
/// `--token SECRET`, `-u user:pass`, `-H 'authorization: bearer SECRET'`) are
/// masked here too -- the previous Layer-B-only pass leaked them because a
/// flag and its space-separated value are distinct whitespace tokens.
///
/// * Each token is first stripped of one surrounding pair of shell quotes
///   (`'...'` / `"..."`) BEFORE matching, so a quoted header value
///   (`-H 'authorization: ...'`) is recognised.
/// * Layer A -- flag look-ahead over the tokens: a secret-value flag
///   (`SECRET_VALUE_FLAGS`) masks the next token wholly; `-u`/`--user`/
///   `--proxy-user` masks the next token only when it carries a `:`;
///   `-h`/`--header` masks the header credential of its value. A quoted
///   header value that spans several whitespace tokens
///   (`-H 'authorization: bearer SECRET'`) is collapsed and run through the
///   header rule as one value, so the trailing `SECRET` token cannot escape.
/// * Layer B -- per-token [`mask_token_inline`] over every token (catches the
///   attached `--flag=value`, `-pVALUE`, URL-userinfo, inline-header, and
///   env-`KEY=VALUE` forms).
///
/// Joined, then capped at `SHELL_LINE_PREVIEW_BYTES` on a char boundary
/// (panic-free on multibyte input).
pub(crate) fn redact_shell_line(line: &str) -> String {
    // Whitespace-tokenize, then strip one surrounding shell-quote pair per
    // token so a quoted secret value is matched on its inner text.
    let mut tokens: Vec<String> = line
        .split_whitespace()
        .map(|t| strip_surrounding_quotes(t).to_owned())
        .collect();

    // LAYER A -- flag look-ahead over whitespace tokens. Mirrors the argv-lane
    // Layer A (same `SECRET_VALUE_FLAGS`, same `-u`/`-h` arms) so the two
    // lanes cannot drift, with one shell-specific addition: a header value
    // quoted across several whitespace tokens is collapsed and masked as one.
    let len = tokens.len();
    let mut i = 0;
    while i < len {
        let key = tokens[i].trim().to_ascii_lowercase();
        match key.as_str() {
            k if i + 1 < len && SECRET_VALUE_FLAGS.contains(&k) => {
                // Following token is a pure secret value.
                ARGV_HEAD_REDACTED.clone_into(&mut tokens[i + 1]);
            }
            "-u" | "--user" | "--proxy-user" if i + 1 < len && tokens[i + 1].contains(':') => {
                // Basic-auth `user:pass` value (colon-gated, like the argv lane).
                ARGV_HEAD_REDACTED.clone_into(&mut tokens[i + 1]);
            }
            "-h" | "--header" if i + 1 < len => {
                // A `-H`/`--header` value that was quoted in the ORIGINAL line
                // can span several whitespace tokens (`-H 'authorization:
                // bearer SECRET'`). Re-detect that span from the RAW line so
                // the trailing value token (`SECRET'`) is included, collapse
                // it, and mask its credential as ONE header value. When the
                // value was a single token, this degrades to masking just
                // `tokens[i + 1]`.
                let span_end = header_value_span_end(line, &tokens, i + 1);
                let value = tokens[i + 1..=span_end].join(" ");
                tokens[i + 1] = mask_header_credential(&value);
                // Collapse any extra value tokens that were folded into the
                // masked value above, so they do not survive as cleartext.
                for tok in tokens.iter_mut().take(span_end + 1).skip(i + 2) {
                    tok.clear();
                }
                i = span_end;
            }
            _ => {}
        }
        i += 1;
    }

    // LAYER B -- per-token inline scan (idempotent over Layer-A output).
    for tok in &mut tokens {
        *tok = mask_token_inline(tok);
    }

    // Drop the emptied span fillers, then join and cap.
    let joined = tokens
        .into_iter()
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let mut end = joined.len().min(SHELL_LINE_PREVIEW_BYTES);
    while end > 0 && !joined.is_char_boundary(end) {
        end -= 1;
    }
    joined[..end].to_owned()
}

/// Compute the in-flight dedup key for a start request (TC-2).
///
/// PREFERS the client nonce: when `dedup_nonce` is `Some`, the key is a
/// `DefaultHasher` digest of just the nonce (the nonce is already
/// client-unique, so two DISTINCT logical starts -- which the adapter
/// gives DISTINCT nonces -- never collide). A non-empty nonce returns
/// `(key, false)`: a nonce match is exact intent and is NOT TTL-gated
/// beyond the eviction-on-completion backstop.
///
/// FALLBACK (nonce-less old-adapter blind retry): digests
/// `(peer_discriminator, argv, cwd, tag)` and returns `(key, true)` to
/// mark the entry as window-gated -- this low-entropy fingerprint is only
/// honored within `DEDUP_TTL`. Peer-scoping the fallback prevents a
/// sibling local client from guessing another client's about-to-run
/// command and receiving its live `(job_id, bucket_id)`.
fn dedup_key(req: &CommandStartRequest) -> (u64, bool) {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    match req.dedup_nonce.as_deref() {
        Some(nonce) if !nonce.is_empty() => {
            // Domain-separate the nonce path from the fallback path so a
            // nonce that happens to equal a serialized fallback can never
            // collide.
            0u8.hash(&mut h);
            nonce.hash(&mut h);
            (h.finish(), false)
        }
        _ => {
            1u8.hash(&mut h);
            req.peer_discriminator.hash(&mut h);
            req.argv.hash(&mut h);
            req.cwd.hash(&mut h);
            req.tag.hash(&mut h);
            // Same argv with different limits is a different job.
            req.limits.hash(&mut h);
            (h.finish(), true)
        }
    }
}

/// Builds compact JSON audit metadata for a command's FULL argv.
///
/// SECURITY-CRITICAL (TC-4). Reuses the security-approved `redact_argv`
/// masking core to redact credential spans across EVERY argv item (audit
/// forensics keep all items; only secret spans are masked to `<redacted>`),
/// then per-item char-boundary truncates each to `ARGV_HEAD_ITEM_BYTES`. The
/// result is capped at `MAX_AUDIT_METADATA_BYTES` on insert by the persistent
/// audit layer. Unlike the operator-facing head, this is UNBOUNDED in item
/// count, so a secret past the head window is still masked. The char-boundary
/// truncation also makes this panic-free on multibyte input.
fn format_argv_metadata(argv: &[String]) -> String {
    let v = redact_argv(argv, None);
    serde_json::json!({ "argv": v }).to_string()
}

/// US8: [`format_argv_metadata`] with an optional WSL classification tag
/// (`"nested_shell"` / `"wsl_construction"`) added to the JSON object. With
/// `tag = None` the output is byte-identical to [`format_argv_metadata`], so
/// every non-WSL command-start row is unchanged.
fn format_argv_metadata_tagged(argv: &[String], tag: Option<&(&'static str, String)>) -> String {
    match tag {
        None => format_argv_metadata(argv),
        Some((key, val)) => {
            let mut obj = serde_json::json!({ "argv": redact_argv(argv, None) });
            obj[*key] = serde_json::Value::String((*val).clone());
            obj.to_string()
        }
    }
}

/// Builds audit metadata for a TC49 shell-lane interpreter argv.
///
/// SECURITY-CRITICAL. The shell line lands WHOLE as one argv item, a single
/// token, so the generic per-token [`redact_argv`] core cannot apply its
/// Layer-A flag look-ahead INSIDE it: a space-separated secret
/// (`... --password SECRET ...`) embedded in that one token would survive.
/// This helper first replaces the matching line item with its [`redact_shell_line`]
/// preview -- which tokenizes the line and runs the SAME two-layer redaction
/// the subject uses -- then runs the standard argv redaction over the result
/// so the interpreter arguments are still bounded and masked.
fn format_shell_argv_metadata(argv: &[String], shell_line: &str) -> String {
    // Every daemon-assembled shell family places the caller's line in one
    // argv item (currently the final item). Find that exact item so Bash,
    // PowerShell, and cmd routes share the same secret redaction.
    let mut redacted = argv.to_vec();
    if let Some(index) = redacted.iter().rposition(|arg| arg == shell_line) {
        redacted[index] = redact_shell_line(shell_line);
    }
    format_argv_metadata(&redacted)
}

/// Number of leading argv tokens surfaced in a redacted head: the program
/// name plus up to two following tokens.
const ARGV_HEAD_ITEMS: usize = 3;
/// Per-item byte cap applied AFTER masking, on a UTF-8 char boundary.
const ARGV_HEAD_ITEM_BYTES: usize = 128;
/// Replacement token substituted for any masked secret span.
pub(crate) const ARGV_HEAD_REDACTED: &str = "<redacted>";

/// Flags whose VALUE is a pure secret to mask WHOLLY -- the canonical names
/// plus common real-world aliases (an external review found `--api-key=` /
/// `--passwd=` leaking because only the canonical four were listed). Lowercased;
/// matching is case-insensitive. Used by BOTH the Layer-A space form (mask the
/// next token) and the Layer-B attached `--flag=value` form, from this single
/// source so the two layers cannot drift. `-u`/`--user`/`--proxy-user` (colon-
/// gated) and `-h`/`--header` (header rule) are handled separately, NOT here.
const SECRET_VALUE_FLAGS: &[&str] = &[
    "-p",
    "--password",
    "--passwd",
    "--pass",
    "--pwd",
    "--token",
    "--secret",
    "--key",
    "--api-key",
    "--apikey",
    "--api_key",
    "--access-key",
    "--accesskey",
    "--access_key",
    "--secret-key",
    "--secretkey",
    "--auth",
    "--authorization",
    "--bearer",
    "--credential",
    "--credentials",
];

/// Shared credential-redaction core for argv views (TC-4).
///
/// Applies the SECURITY-APPROVED two-layer masking (Layer A flag look-ahead +
/// Layer B per-token inline scan) and then a per-item char-boundary truncation
/// to `ARGV_HEAD_ITEM_BYTES`. The `max_items` bound selects the scope:
///
/// * `Some(n)` — operate on the first `n` tokens only (operator-facing head).
/// * `None` — operate on the FULL argv (audit forensics: keep every item,
///   mask only secret spans).
///
/// The masking and truncation behaviour is identical in both modes; only the
/// number of tokens considered differs. Never panics on empty / single-element
/// / malformed / multibyte input (truncation respects UTF-8 char boundaries).
fn redact_argv(argv: &[String], max_items: Option<usize>) -> Vec<String> {
    // Working copy: bounded head (`Some(n)`) or the full argv (`None`).
    let mut head: Vec<String> =
        max_items.map_or_else(|| argv.to_vec(), |n| argv.iter().take(n).cloned().collect());

    // LAYER A — flag look-ahead (space-separated value form). Walk the working
    // copy; when token[i] names a secret-value flag, mask token[i+1] if present.
    let len = head.len();
    for i in 0..len {
        // Only a flag with a token AFTER it (within the working copy) can leak
        // a space-separated value; the `i + 1 < len` guard short-circuits the
        // dangling-flag case without a nested `if`.
        let key = head[i].trim().to_ascii_lowercase();
        match key.as_str() {
            k if i + 1 < len && SECRET_VALUE_FLAGS.contains(&k) => {
                // The following token is a pure secret value (a canonical
                // secret flag or a common alias -- see SECRET_VALUE_FLAGS,
                // e.g. --api-key / --passwd).
                ARGV_HEAD_REDACTED.clone_into(&mut head[i + 1]);
            }
            // Basic-auth `user:pass`. Mask the WHOLE next token (username
            // included — it is itself often sensitive here) ONLY when it
            // carries a `:`. A bare username (no `:`) is left intact, so benign
            // uses like `sort -u file` or `id -u` are untouched. A `uid:gid`
            // value (e.g. `docker -u 1000:1000`) is intentionally over-redacted
            // — a safe trade-off for an operator listing. The `:` check lives
            // in the guard so the value-bearing case is the only match.
            "-u" | "--user" | "--proxy-user" if i + 1 < len && head[i + 1].contains(':') => {
                ARGV_HEAD_REDACTED.clone_into(&mut head[i + 1]);
            }
            "-h" | "--header" if i + 1 < len => {
                // The following token is a header line; mask only its
                // credential via the header rule (Layer B rule 5). `-h` is
                // treated as `--header` here (NOT `--help`); header-flag values
                // are masked defensively, covering custom secret headers too.
                head[i + 1] = mask_header_credential(&head[i + 1]);
            }
            _ => {}
        }
    }

    // LAYER B — per-token inline scan. Applied to EVERY token independently and
    // idempotently (a token already masked by Layer A is unchanged here).
    for tok in &mut head {
        *tok = mask_token_inline(tok);
    }

    // Truncate AFTER masking, on a char boundary, so a long surviving token
    // (e.g. a URL) cannot blow the per-item budget and cannot split UTF-8.
    for tok in &mut head {
        if tok.len() > ARGV_HEAD_ITEM_BYTES {
            let mut end = ARGV_HEAD_ITEM_BYTES;
            while end > 0 && !tok.is_char_boundary(end) {
                end -= 1;
            }
            *tok = tok[..end].to_owned();
        }
    }

    head
}

/// Builds a bounded, REDACTED view of a command's leading argv tokens for
/// operator-facing probe listings.
///
/// SECURITY-CRITICAL (TC-4). The output is the program name plus up to two
/// following tokens, with credential spans masked to `<redacted>` and each
/// surviving item truncated to `ARGV_HEAD_ITEM_BYTES` on a char boundary.
/// Masking is applied in two idempotent layers:
///
/// * Layer A — flag look-ahead: a known secret-value flag (e.g. `--password`,
///   `-p`, `--token`) masks the NEXT token's value (whole token for credential
///   flags, header rule for `-h`/`--header`, basic-auth `user:pass` for
///   `-u`/`--user`/`--proxy-user`). `-h` is treated as `--header` (NOT
///   `--help`); header-flag values are masked defensively, covering custom
///   secret headers (`X-Api-Key:`, `X-Vault-Token:`) as well as
///   `Authorization`/`Bearer`. A `-u`/`--user` value is masked only when it
///   carries a `:` (the `user:pass` form), leaving bare usernames intact.
/// * Layer B — per-token inline scan: every token is independently scanned for
///   attached secret flags (`--password=`, `-p`, `-u<value>`, `--user=`),
///   attached header flags (`--header=`), URL userinfo passwords,
///   `Authorization`/`Bearer` header credentials, and env-style secret
///   `KEY=VALUE` assignments. Secret-flag values are masked WHOLLY before the
///   partial URL-userinfo rule runs, so a URL-shaped secret-flag value cannot
///   escape with only its inner password masked.
///
/// Program name and flag NAMES always stay visible; only the secret SPAN is
/// masked. Defeat-proof against casing, `=` vs space, short vs long flags,
/// URL userinfo, and rule ordering. Never panics on empty / single-element /
/// malformed input.
pub(crate) fn redact_argv_head(argv: &[String]) -> Vec<String> {
    redact_argv(argv, Some(ARGV_HEAD_ITEMS))
}

/// Redact secret-shaped VALUES in a bounded `(key, value)` env overlay,
/// reusing the SAME Layer-B credential heuristic the argv/shell lanes use
/// ([`mask_token_inline`]) so the env lane cannot drift from them.
///
/// SECURITY-CRITICAL (F-003). The session runtime calls this BEFORE recording a
/// session's env overlay, so both the `shell_session_status` response and the
/// persisted workspace snapshot carry the masked overlay, never the caller's
/// verbatim secrets.
///
/// Each pair is masked by running `KEY=VALUE` through [`mask_token_inline`]
/// (which already owns the env-`KEY=VALUE` secret-key rule + the URL-userinfo
/// and `Authorization`/`Bearer` value-shape rules) and splitting the result
/// back on the first `=`. The KEY stays visible; only a secret-shaped VALUE is
/// replaced with `<redacted>`. Effects:
///
/// * KEY names a secret (`*TOKEN*`/`*SECRET*`/`*KEY*`/`*PASSWORD*`, etc., per
///   [`env_key_is_secret`]) -> the whole value is masked.
/// * VALUE itself carries a credential (a `user:pass@` URL, an
///   `Authorization:`/`Bearer ` header) -> that span is masked even when the
///   KEY looks benign.
/// * Otherwise the pair is returned unchanged.
///
/// Env keys are caller-validated to `[A-Za-z_][A-Za-z0-9_]*` upstream, so a key
/// can never look like a `-flag`; the flag rules (1-3) of `mask_token_inline`
/// cannot mis-fire on the synthetic `KEY=VALUE` token. A value containing `=`
/// is preserved intact (the split is on the FIRST `=`, the key boundary).
// cfg_attr(not(unix), allow(dead_code)): the only production caller is the
// #[cfg(unix)] shell-session runtime (F-003), so a non-test Windows lib build
// sees this unused. The #[cfg(test)] redact_tests exercise it on every platform,
// so keep the function compiled everywhere (do NOT #[cfg(unix)]-gate it, which
// would break the Windows test build) -- this only silences the -D warnings lint.
#[cfg_attr(not(unix), allow(dead_code))]
pub(crate) fn redact_env_pairs(env: &[(String, String)]) -> Vec<(String, String)> {
    env.iter()
        .map(|(k, v)| {
            let masked = mask_token_inline(&format!("{k}={v}"));
            // Split back on the FIRST `=` (the key boundary). `mask_token_inline`
            // never removes the `KEY=` prefix, so this `=` is always present;
            // the fallback keeps the pair intact if some future rule changed
            // that, rather than dropping data.
            masked.split_once('=').map_or_else(
                || (k.clone(), v.clone()),
                |(mk, mv)| (mk.to_owned(), mv.to_owned()),
            )
        })
        .collect()
}

/// Rule (e) helper: decide whether an env-style `KEY=VALUE` key names a secret
/// whose value must be masked. `key_lower` is the already-lowercased portion of
/// the token before the first `=`. Matches a curated set of well-known bare
/// secret keys (`password`, `token`, `apikey`, ...) plus a suffix family
/// (`*_token`, `*_secret`, `*_password`, `*_key`, ...). Over-matching benign
/// keys is the SAFE direction for an operator-facing display, so the lists err
/// toward inclusion rather than precision.
fn env_key_is_secret(key_lower: &str) -> bool {
    const EXACT: [&str; 13] = [
        "password",
        "passwd",
        "pwd",
        "pgpassword",
        "mysql_pwd",
        "token",
        "secret",
        "apikey",
        "api_key",
        "access_key",
        "secret_key",
        "auth",
        "authorization",
    ];
    const SUFFIX: [&str; 10] = [
        "_token",
        "_secret",
        "_password",
        "_passwd",
        "_pwd",
        "_key",
        "_apikey",
        "_api_key",
        "_access_key",
        "_secret_key",
    ];
    EXACT.contains(&key_lower) || SUFFIX.iter().any(|s| key_lower.ends_with(s))
}

/// Layer B per-token masking. Applies, in a SECURITY-ORDERED sequence, the
/// attached-secret-flag, attached basic-auth, attached-header, URL-userinfo,
/// bare-header-credential, and env-`KEY=VALUE` rules. Each rule is
/// case-insensitive on its key/scheme/label and preserves the visible prefix
/// (`--flag=`, `-p`, `-u`, scheme/user/host, `Authorization:`, `KEY=`) while
/// replacing only the secret span with `<redacted>`. Idempotent.
///
/// Ordering invariant: a token that starts with a secret-value FLAG prefix is
/// masked WHOLLY by the flag rules (1-3) BEFORE the partial URL-userinfo rule
/// (4) can run. So `--password=postgres://u:pw@host` is fully opaque, never the
/// weaker URL-only mask that would leave `--password=postgres://u:` and
/// `@host` visible.
fn mask_token_inline(token: &str) -> String {
    let lower = token.to_ascii_lowercase();

    // Rule (1): attached long secret flag `--password=...` etc. The value is a
    // pure secret regardless of shape (including URL-shaped), so the ENTIRE
    // remainder after the `--flag=` prefix is redacted. Runs BEFORE the
    // URL-userinfo rule so a URL value cannot escape with only its inner
    // password masked.
    // Iterates the shared SECRET_VALUE_FLAGS (canonical names + aliases like
    // --api-key / --passwd) so the attached `--flag=value` form cannot drift
    // from the Layer-A space form. The `= ` requirement both selects the long
    // `--flag=` form (the short `-p<value>` form is rule (2a) below) and makes
    // matching collision-safe: `--pass` cannot mis-fire on `--password=` since
    // the longer flag's own arm matches the `=`.
    for flag in SECRET_VALUE_FLAGS {
        if let Some(after) = lower.strip_prefix(flag)
            && after.starts_with('=')
        {
            // Keep the literal `--flag=` prefix from the ORIGINAL token
            // (preserves casing), replace the whole value.
            let prefix = &token[..=flag.len()];
            return format!("{prefix}{ARGV_HEAD_REDACTED}");
        }
    }

    // Rule (2a): attached short flag `-p<value>` (e.g. `mysql -ppassw0rd`). Not
    // `--`; lowercased starts with `-p`; length > 2 means a value is attached.
    if token.starts_with('-')
        && !token.starts_with("--")
        && lower.starts_with("-p")
        && token.len() > 2
    {
        let prefix = &token[..2];
        return format!("{prefix}{ARGV_HEAD_REDACTED}");
    }

    // Rule (2b): attached short basic-auth flag `-u<value>` (e.g. curl
    // `-ualice:s3cr3t`). Masked ONLY when the value carries a `:` (the
    // `user:pass` form). A bare `-ualice` (no colon) is left intact, and a
    // benign `uid:gid` (e.g. `-u1000:1000`) is intentionally over-redacted —
    // a safe trade-off for an operator listing.
    if token.starts_with('-')
        && !token.starts_with("--")
        && lower.starts_with("-u")
        && token.len() > 2
        && token[2..].contains(':')
    {
        let prefix = &token[..2];
        return format!("{prefix}{ARGV_HEAD_REDACTED}");
    }

    // Rule (2c): attached long basic-auth flag `--user=<value>` /
    // `--proxy-user=<value>`. Masked ONLY when the value carries a `:` (the
    // `user:pass` form); a bare username is left intact.
    for flag in ["--user=", "--proxy-user="] {
        if lower.starts_with(flag) {
            let value = &token[flag.len()..];
            if value.contains(':') {
                let prefix = &token[..flag.len()];
                return format!("{prefix}{ARGV_HEAD_REDACTED}");
            }
        }
    }

    // Rule (3): attached header flag `--header=<value>`. The flag prefix stays
    // visible; the value is run through the (defensive) header rule, which
    // masks `Authorization`/`Bearer` AND custom secret headers
    // (`X-Api-Key:`, `X-Vault-Token:`, ...).
    if lower.starts_with("--header=") {
        let prefix = &token[.."--header=".len()];
        let value = &token["--header=".len()..];
        return format!("{prefix}{}", mask_header_credential(value));
    }

    // Rule (4): URL userinfo password `scheme://user:pass@authority...` for a
    // BARE connection string in a non-secret-flag position. Secret-flag values
    // were already masked wholly above, so this only narrows the password span
    // of operator-supplied bare URLs.
    if let Some(masked) = mask_url_userinfo(token) {
        return masked;
    }

    // Rule (5): header credential carried inline in a single bare token (e.g. a
    // `--header`-less `Authorization: Bearer ...` token, or the bare value).
    // Gated on a `bearer `/`authorization:` boundary so the header rule's
    // custom-header fallback cannot trigger on generic colon-bearing tokens
    // here — only the `-H`/`--header`/`--header=` callers reach that fallback.
    if lower.contains("bearer ") || lower.contains("authorization:") {
        return mask_header_credential(token);
    }

    // Rule (6): env-style `KEY=VALUE` where KEY names a secret (bare well-known
    // key or a secret suffix). Keeps `KEY=` visible, redacts the value.
    if let Some(eq) = token.find('=') {
        let key_lower = token[..eq].to_ascii_lowercase();
        if env_key_is_secret(&key_lower) {
            let prefix = &token[..=eq]; // includes the '='
            return format!("{prefix}{ARGV_HEAD_REDACTED}");
        }
    }

    token.to_owned()
}

/// Rule (4) helper: mask the password span in a `scheme://user:pass@authority`
/// URL. Keeps scheme, user, host, and path; replaces only the span between the
/// FIRST `:` of the userinfo and the `@` that terminates the userinfo. Returns
/// `None` when the token is not a URL with a `user:pass@` userinfo. Never
/// panics on malformed input.
///
/// Per RFC 3986 the userinfo precedes the LAST `@` in the authority (a `@` may
/// legally appear inside the password), so the boundary is `rfind('@')`. The
/// password then starts at the FIRST `:` within that userinfo. Example:
/// `postgres://u:pa@ss@host/db` -> `postgres://u:<redacted>@host/db`.
fn mask_url_userinfo(token: &str) -> Option<String> {
    let scheme_end = token.find("://")?;
    let after_scheme = scheme_end + 3;
    let rest = &token[after_scheme..];

    // The authority runs until the first `/`, `?`, or `#`.
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];

    // Userinfo precedes the LAST `@` in the authority (a literal `@` may appear
    // inside the password). The FIRST `:` within that userinfo splits
    // `user:pass`.
    let at = authority.rfind('@')?;
    let userinfo = &authority[..at];
    let colon = userinfo.find(':')?;

    // Reconstruct: keep everything up to and including the first `:` of the
    // userinfo, redact the password, keep `@` + the rest of the token. Offsets
    // are relative to `token`, so add `after_scheme` to the authority-relative
    // `colon`/`at` positions.
    let keep_prefix = &token[..=after_scheme + colon]; // up to and incl `:`
    let keep_suffix = &token[after_scheme + at..]; // from the terminating `@`
    Some(format!("{keep_prefix}{ARGV_HEAD_REDACTED}{keep_suffix}"))
}

/// Rule (5) helper: mask the credential in an HTTP header value.
/// Case-insensitive. Prefers a `bearer ` boundary (keeps the scheme label),
/// else falls back to an `authorization:` boundary; everything after the kept
/// boundary is replaced with `<redacted>`, with a single separating space kept
/// for readability.
///
/// Final fallback: when NEITHER `bearer ` nor `authorization:` is present but
/// the token still contains a `:` (a custom secret header such as
/// `X-Api-Key: SECRET` or `X-Vault-Token: hvs....`), keep the header NAME up to
/// and including the first `:`, then redact the value (one separating space
/// preserved). This fallback is reachable ONLY via the `-H`/`--header`/
/// `--header=` callers — the bare Layer-B rule (5) caller gates entry on a
/// `bearer `/`authorization:` boundary already being present, so generic
/// colon-bearing tokens are NOT affected. It intentionally over-redacts benign
/// custom headers (e.g. `Content-Type: application/json`) when passed via
/// `-H`, which is a safe trade-off for an operator listing. If no boundary and
/// no `:` are present the token is returned unchanged.
fn mask_header_credential(token: &str) -> String {
    let lower = token.to_ascii_lowercase();
    if let Some(pos) = lower.find("bearer ") {
        // Keep up to and including `bearer ` (with its trailing space); redact
        // the credential that follows.
        let keep_end = pos + "bearer ".len();
        let prefix = &token[..keep_end];
        return format!("{prefix}{ARGV_HEAD_REDACTED}");
    }
    if let Some(pos) = lower.find("authorization:") {
        // Keep up to and including `authorization:`; redact everything after,
        // re-inserting one space separator when the original had one.
        let keep_end = pos + "authorization:".len();
        let prefix = &token[..keep_end];
        let sep = if token[keep_end..].starts_with(' ') {
            " "
        } else {
            ""
        };
        return format!("{prefix}{sep}{ARGV_HEAD_REDACTED}");
    }
    // Fallback for custom secret headers `Name: value`. Keep up to and
    // including the first `:`, redact the value, preserve one separating space.
    if let Some(colon) = token.find(':') {
        let keep_end = colon + 1; // include the `:`
        let prefix = &token[..keep_end];
        let sep = if token[keep_end..].starts_with(' ') {
            " "
        } else {
            ""
        };
        return format!("{prefix}{sep}{ARGV_HEAD_REDACTED}");
    }
    token.to_owned()
}

#[cfg(all(test, windows))]
mod posix_argv_tests {
    use super::CommandRuntime;

    fn argv(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn posix_path_rejected_but_switches_and_wsl_payloads_pass() {
        for bad in [
            &["python", "/home/u/x.py"][..],
            &["ls", "/tmp"][..],
            &["cat", "/etc/os-release"][..],
        ] {
            assert!(
                CommandRuntime::validate_windows_posix_argv_paths(&argv(bad)).is_err(),
                "{bad:?}"
            );
        }
        for ok in [
            &["cmd", "/D", "/S", "/C", "echo hi"][..],
            &["msbuild", "/p:OutDir=bin/x/"][..],
            &["findstr", "/C:\"a/b\"", "f.txt"][..],
            &["cl", "/Fo./obj/", "a.c"][..],
            &["node", "-e", "/x/.test(s)"][..],
            &["git", "diff", "--no-index", "/dev/null", "f"][..],
            &["wsl.exe", "-e", "python3", "/home/u/x.py"][..],
            &["wsl", "cat", "/etc/os-release"][..],
        ] {
            assert!(
                CommandRuntime::validate_windows_posix_argv_paths(&argv(ok)).is_ok(),
                "{ok:?}"
            );
        }
    }
}

#[cfg(test)]
mod pipeline_tests {
    use super::{argv_runs_shell_pipeline, shell_script_has_pipeline};

    fn runs(a: &[&str]) -> bool {
        let argv: Vec<String> = a.iter().map(|s| (*s).to_owned()).collect();
        argv_runs_shell_pipeline(&argv)
    }

    #[test]
    fn detects_pipeline_outside_quotes() {
        assert!(shell_script_has_pipeline("false | head -1"));
        assert!(shell_script_has_pipeline("make 2>&1 |& tee log"));
        assert!(!shell_script_has_pipeline("echo 'a|b'"));
        assert!(!shell_script_has_pipeline("echo a\\|b"));
        assert!(!shell_script_has_pipeline("false || true"));
    }

    #[test]
    fn flags_pipelines_in_any_shell_script_only() {
        for a in [
            &["bash", "-lc", "a | b"][..],
            &["sh", "-c", "a | b"][..],
            &["fish", "-c", "a | b"][..],
            &["bash", "-e", "-c", "a | b"][..],
            &["bash", "--norc", "-c", "a | b"][..],
            &["sh", "-ec", "a | b"][..],
            &["bash", "-xc", "a | b"][..],
            &["bash", "-o", "pipefail", "-c", "a | b"][..],
            &["bash", "-ox", "pipefail", "-c", "a | b"][..],
            &["wsl", "bash", "-lc", "a | b"][..],
        ] {
            assert!(runs(a), "{a:?}");
        }
        for a in [
            &["python", "-c", "print(1|2)"][..],
            &["node", "-e", "a | b"][..],
            &["bash", "-c", "a || b"][..],
            &["bash", "script.sh"][..],
            &["bash", "script.sh", "-c", "x|y"][..],
            &["bash", "--rcfile", "rc", "script.sh", "-c", "x|y"][..],
            &["bash", "-ox", "pipefail", "script.sh", "-c", "x|y"][..],
            &["bash", "-c"][..],
        ] {
            assert!(!runs(a), "{a:?}");
        }
    }

    /// F3 regression: `[ ... ] &&` in a `-lc` script is not a pipeline and the
    /// script is passed through untouched (nothing rewrites argv).
    #[test]
    fn bracket_test_is_not_a_pipeline() {
        let script = "for i in $(seq 1 3); do [ $i -eq 2 ] && echo HIT; done";
        assert!(!runs(&["bash", "-lc", script]));
    }
}

#[cfg(test)]
mod redact_tests {
    use super::{CommandError, CommandRuntime, MAX_ARGV_ITEM_BYTES, redact_argv_head};

    /// Joins a redacted head into one string for substring assertions. Asserts
    /// here are on the secret PATTERN, never on length, so a longer/shorter
    /// `<redacted>` token can never accidentally satisfy a "secret gone" check.
    fn joined(argv: &[&str]) -> String {
        let owned: Vec<String> = argv.iter().map(|s| (*s).to_owned()).collect();
        redact_argv_head(&owned).join("\u{1f}") // unit-separator: no real token contains it
    }

    #[test]
    fn header_bearer_value_is_masked_label_kept() {
        let out = joined(&["curl", "-H", "Authorization: Bearer abc123", "https://x"]);
        assert!(
            out.contains("<redacted>"),
            "credential must be redacted: {out}"
        );
        assert!(
            !out.contains("abc123"),
            "raw bearer token must not survive: {out}"
        );
        assert!(out.contains("curl"), "program name stays visible: {out}");
        assert!(out.contains("-H"), "flag name stays visible: {out}");
        // The `Bearer` scheme label is informational, not secret — keep it.
        assert!(
            out.contains("Bearer"),
            "Bearer scheme label stays visible: {out}"
        );
    }

    #[test]
    fn url_userinfo_password_is_masked_host_kept() {
        let out = joined(&["psql", "postgres://u:pw@h/db"]);
        assert!(!out.contains(":pw@"), "password span must be masked: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
        assert!(out.contains("psql"), "program name stays visible: {out}");
        assert!(out.contains("postgres://"), "scheme stays visible: {out}");
        assert!(out.contains("@h/db"), "host and path stay visible: {out}");
        assert!(out.contains("u:"), "username stays visible: {out}");
    }

    #[test]
    fn attached_short_password_flag_is_masked() {
        let out = joined(&["mysql", "-ppassw0rd"]);
        assert!(
            !out.contains("passw0rd"),
            "attached password must be masked: {out}"
        );
        assert!(out.contains("mysql"), "program name stays visible: {out}");
        assert!(out.contains("-p"), "the -p flag stays visible: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn attached_api_key_alias_flag_value_is_masked() {
        // External review: `--api-key=` must mask like `--password=` (it was leaking).
        let head = redact_argv_head(&[
            "curl".to_owned(),
            "--api-key=SECRETKEY123".to_owned(),
            "https://x".to_owned(),
        ]);
        let joined = head.join(" ");
        assert!(!joined.contains("SECRETKEY123"), "secret leaked: {joined}");
        assert!(joined.contains("--api-key="), "flag name kept: {joined}");
        assert!(joined.contains("<redacted>"), "redaction marker: {joined}");
    }

    #[test]
    fn attached_passwd_alias_flag_value_is_masked() {
        let head = redact_argv_head(&["app".to_owned(), "--passwd=hunter2".to_owned()]);
        let joined = head.join(" ");
        assert!(!joined.contains("hunter2"), "secret leaked: {joined}");
        assert!(joined.contains("--passwd="), "flag name kept: {joined}");
    }

    #[test]
    fn space_separated_secret_flag_aliases_are_masked() {
        for (flag, secret) in [
            ("--api-key", "SECRETKEY123"),
            ("--passwd", "hunter2"),
            ("--access-key", "AKIA_SECRET"),
            ("--bearer", "tok_SECRET"),
        ] {
            let head = redact_argv_head(&[
                "curl".to_owned(),
                flag.to_owned(),
                secret.to_owned(),
                "https://x".to_owned(),
            ]);
            let joined = head.join(" ");
            assert!(
                !joined.contains(secret),
                "secret leaked for {flag}: {joined}"
            );
            assert!(joined.contains(flag), "flag kept for {flag}: {joined}");
            assert!(
                joined.contains("<redacted>"),
                "redaction marker for {flag}: {joined}"
            );
        }
    }

    #[test]
    fn casing_does_not_bypass_alias_flag_masking() {
        // `--pass` must not mis-fire on the longer `--password=` either.
        let head = redact_argv_head(&["app".to_owned(), "--API-KEY=ZZZSECRET".to_owned()]);
        assert!(
            !head.join(" ").contains("ZZZSECRET"),
            "casing bypass: {head:?}"
        );
        let canon = redact_argv_head(&["app".to_owned(), "--password=PWSECRET".to_owned()]);
        assert!(
            !canon.join(" ").contains("PWSECRET"),
            "canonical: {canon:?}"
        );
    }

    #[test]
    fn space_separated_long_password_flag_value_is_masked() {
        let out = joined(&["app", "--password", "s3cr3t"]);
        assert!(
            !out.contains("s3cr3t"),
            "following secret must be masked: {out}"
        );
        assert!(out.contains("--password"), "flag name stays visible: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn attached_long_token_flag_value_is_masked() {
        let out = joined(&["app", "--token=abcd"]);
        assert!(
            !out.contains("abcd"),
            "attached token value must be masked: {out}"
        );
        assert!(
            out.contains("--token="),
            "flag name + '=' stays visible: {out}"
        );
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn env_style_password_assignment_is_masked() {
        let out = joined(&["run", "DB_PASSWORD=hunter2"]);
        assert!(
            !out.contains("hunter2"),
            "env secret value must be masked: {out}"
        );
        assert!(
            out.contains("DB_PASSWORD="),
            "env key + '=' stays visible: {out}"
        );
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn casing_does_not_bypass_header_masking() {
        // Lowercased flag name AND lowercased header label/scheme must still mask.
        let out = joined(&["curl", "--HEADER", "authorization: bearer ZZZ"]);
        assert!(
            !out.contains("ZZZ"),
            "casing must not bypass redaction: {out}"
        );
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn head_is_bounded_to_three_items() {
        let owned: Vec<String> = ["a", "b", "c", "d", "e", "f"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let head = redact_argv_head(&owned);
        assert_eq!(head.len(), 3, "only program + 2 tokens surface: {head:?}");
        assert_eq!(head, vec!["a", "b", "c"]);
    }

    #[test]
    fn truncation_is_char_boundary_safe_after_masking() {
        // A surviving token longer than the per-item cap must truncate on a
        // char boundary (no UTF-8 split, no panic).
        let long = format!("arg{}", "é".repeat(200)); // multibyte tail
        let head = redact_argv_head(&[long]);
        assert!(
            head[0].len() <= 128,
            "item truncated to cap: {}",
            head[0].len()
        );
        // If we got here without panicking, the slice respected char boundaries.
    }

    #[test]
    fn validate_argv_accepts_item_at_cap_and_rejects_one_over() {
        let argv = vec![
            "python".to_owned(),
            "-c".to_owned(),
            "a".repeat(MAX_ARGV_ITEM_BYTES),
        ];
        assert!(CommandRuntime::validate_argv(&argv).is_ok());
        let over = vec![
            "python".to_owned(),
            "-c".to_owned(),
            "a".repeat(MAX_ARGV_ITEM_BYTES + 1),
        ];
        assert!(matches!(
            CommandRuntime::validate_argv(&over),
            Err(CommandError::ArgvItemTooLong { index: 2, len }) if len == MAX_ARGV_ITEM_BYTES + 1
        ));
    }

    #[test]
    fn no_panic_on_degenerate_inputs() {
        // Empty argv.
        assert!(redact_argv_head(&[]).is_empty());
        // Single element.
        assert_eq!(redact_argv_head(&["only".to_owned()]), vec!["only"]);
        // Secret flag with NO following value (look-ahead must not panic).
        let dangling = redact_argv_head(&["app".to_owned(), "--password".to_owned()]);
        assert_eq!(dangling, vec!["app", "--password"]);
        // URL with an `@` but no userinfo password (`scheme://noatuserinfo/x`
        // has no `@` at all -> no mask, no panic).
        let no_userinfo =
            redact_argv_head(&["app".to_owned(), "scheme://noatuserinfo/x".to_owned()]);
        assert_eq!(no_userinfo[1], "scheme://noatuserinfo/x");
        // `=` with empty value must not panic and must keep the key visible.
        let empty_val = redact_argv_head(&["run".to_owned(), "API_TOKEN=".to_owned()]);
        assert_eq!(empty_val[1], "API_TOKEN=<redacted>");
    }

    // ---- FIX 2: bare env-secret keys (no `_suffix` required) ----

    #[test]
    fn bare_env_password_key_is_masked() {
        let out = joined(&["app", "PASSWORD=hunter2"]);
        assert!(!out.contains("hunter2"), "bare PASSWORD value leaks: {out}");
        assert!(out.contains("PASSWORD="), "env key stays visible: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn bare_env_pgpassword_key_is_masked() {
        let out = joined(&["psql", "PGPASSWORD=topsecret"]);
        assert!(!out.contains("topsecret"), "PGPASSWORD value leaks: {out}");
        assert!(out.contains("PGPASSWORD="), "env key stays visible: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn bare_env_mysql_pwd_key_is_masked() {
        let out = joined(&["m", "MYSQL_PWD=abc"]);
        assert!(!out.contains("=abc"), "MYSQL_PWD value leaks: {out}");
        assert!(out.contains("MYSQL_PWD="), "env key stays visible: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn bare_env_token_key_is_masked() {
        let out = joined(&["app", "TOKEN=tkn123"]);
        assert!(!out.contains("tkn123"), "bare TOKEN value leaks: {out}");
        assert!(out.contains("TOKEN="), "env key stays visible: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn bare_env_apikey_key_is_masked() {
        let out = joined(&["app", "APIKEY=zzz"]);
        assert!(!out.contains("=zzz"), "bare APIKEY value leaks: {out}");
        assert!(out.contains("APIKEY="), "env key stays visible: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn bare_env_secret_key_is_masked() {
        let out = joined(&["app", "SECRET=shh"]);
        assert!(!out.contains("=shh"), "bare SECRET value leaks: {out}");
        assert!(out.contains("SECRET="), "env key stays visible: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    // ---- FIX 3: basic-auth `-u`/`--user user:pass` ----

    #[test]
    fn space_separated_basic_auth_user_is_masked() {
        let out = joined(&["curl", "-u", "alice:s3cr3t", "https://x"]);
        assert!(!out.contains("s3cr3t"), "basic-auth pass leaks: {out}");
        assert!(!out.contains("alice"), "basic-auth user leaks: {out}");
        assert!(out.contains("curl"), "program name stays visible: {out}");
        assert!(out.contains("-u"), "flag name stays visible: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn attached_short_basic_auth_user_is_masked() {
        let out = joined(&["curl", "-ualice:s3cr3t"]);
        assert!(!out.contains("s3cr3t"), "basic-auth pass leaks: {out}");
        assert!(!out.contains("alice"), "basic-auth user leaks: {out}");
        assert!(out.contains("-u"), "flag prefix stays visible: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn space_separated_long_user_flag_is_masked() {
        let out = joined(&["curl", "--user", "bob:pw123"]);
        assert!(!out.contains("pw123"), "basic-auth pass leaks: {out}");
        assert!(out.contains("--user"), "flag name stays visible: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn attached_long_user_flag_is_masked() {
        let out = joined(&["curl", "--user=bob:pw123"]);
        assert!(!out.contains("pw123"), "basic-auth pass leaks: {out}");
        assert!(
            out.contains("--user="),
            "flag name + '=' stays visible: {out}"
        );
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    // ---- FIX 3: NON-over-mask sanity (bare `-u` with no colon) ----

    #[test]
    fn bare_sort_u_does_not_mask_following_arg() {
        let out = joined(&["sort", "-u", "file.txt"]);
        assert!(
            out.contains("file.txt"),
            "non-secret -u value must stay visible: {out}"
        );
        assert!(
            !out.contains("<redacted>"),
            "nothing should be masked: {out}"
        );
    }

    #[test]
    fn bare_id_u_does_not_panic_and_stays_visible() {
        let out = joined(&["id", "-u"]);
        assert!(out.contains("-u"), "dangling -u stays visible: {out}");
        assert!(
            !out.contains("<redacted>"),
            "nothing should be masked: {out}"
        );
    }

    // ---- FIX 1: secret-flag + URL value -> WHOLE value masked ----

    #[test]
    fn password_flag_url_value_is_wholly_masked() {
        let out = joined(&["app", "--password=postgres://dbuser:pw@db.internal/prod"]);
        assert!(!out.contains("dbuser"), "URL user leaks: {out}");
        assert!(!out.contains("pw@"), "URL pass leaks: {out}");
        assert!(!out.contains("db.internal"), "URL host leaks: {out}");
        assert!(
            out.contains("--password="),
            "flag name + '=' stays visible: {out}"
        );
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    // ---- FIX 4: custom header credentials ----

    #[test]
    fn custom_header_x_api_key_is_masked() {
        let out = joined(&["curl", "-H", "X-Api-Key: SECRETKEY", "https://x"]);
        assert!(
            !out.contains("SECRETKEY"),
            "custom header value leaks: {out}"
        );
        assert!(
            out.contains("X-Api-Key:"),
            "header name stays visible: {out}"
        );
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn attached_custom_header_vault_token_is_masked() {
        let out = joined(&["curl", "--header=X-Vault-Token: hvs.SEC"]);
        assert!(!out.contains("hvs.SEC"), "vault token leaks: {out}");
        assert!(
            out.contains("X-Vault-Token:"),
            "header name stays visible: {out}"
        );
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    // ---- FIX 5: embedded-`@` password (last-`@` userinfo boundary) ----

    #[test]
    fn url_userinfo_with_embedded_at_in_password_is_masked() {
        let out = joined(&["psql", "postgres://u:pa@ss@host/db"]);
        assert!(!out.contains("pa@ss"), "embedded-@ password leaks: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
        assert!(
            out.contains("postgres://u:"),
            "scheme+user stay visible: {out}"
        );
        assert!(out.contains("@host"), "host structure stays visible: {out}");
    }

    // ---- AUDIT-LOG surface (format_argv_metadata): FULL-argv redaction ----

    /// Helper: owns a `&[&str]` argv and returns the audit JSON string.
    fn audit_json(argv: &[&str]) -> String {
        let owned: Vec<String> = argv.iter().map(|s| (*s).to_owned()).collect();
        super::format_argv_metadata(&owned)
    }

    #[test]
    fn format_argv_metadata_redacts_secret_at_deep_index() {
        // The secret sits well past the 3-item operator head, proving the audit
        // surface is UNBOUNDED in item count yet still masks deep secrets.
        let out = audit_json(&[
            "myprog",
            "--verbose",
            "--out",
            "/tmp/x",
            "--retries",
            "3",
            "--password",
            "s3cr3t-DEEP",
            "tail",
        ]);
        assert!(
            !out.contains("s3cr3t-DEEP"),
            "deep secret must be masked: {out}"
        );
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
        // Non-secret items past the head window survive (unbounded coverage).
        assert!(out.contains("myprog"), "program name stays visible: {out}");
        assert!(
            out.contains("--retries"),
            "deep non-secret flag stays visible: {out}"
        );
        assert!(out.contains("tail"), "trailing arg stays visible: {out}");
    }

    #[test]
    fn format_argv_metadata_masks_url_userinfo_and_env_secret_anywhere() {
        let out = audit_json(&[
            "run",
            "step1",
            "DATABASE_URL=postgres://u:pw@host/db",
            "DB_PASSWORD=hunter2",
        ]);
        assert!(!out.contains(":pw@"), "URL userinfo password leaks: {out}");
        assert!(!out.contains("hunter2"), "env secret value leaks: {out}");
        assert!(
            out.contains("<redacted>"),
            "redaction marker present: {out}"
        );
    }

    #[test]
    fn format_argv_metadata_no_panic_on_multibyte() {
        // A single item far exceeding the 128-byte per-item cap, built from a
        // multibyte char so any naive `s[..128]` slice would split UTF-8 and
        // panic. The char-boundary truncation in `redact_argv` must keep this safe.
        let big = "\u{1f600}".repeat(64); // 64 * 4 bytes = 256 bytes, all multibyte
        let owned = vec!["prog".to_owned(), big];
        let out = super::format_argv_metadata(&owned); // must not panic
        // Result must still be parseable JSON with an `argv` array.
        let parsed: serde_json::Value =
            serde_json::from_str(&out).expect("audit metadata must be valid JSON");
        assert!(
            parsed.get("argv").and_then(|a| a.as_array()).is_some(),
            "argv array present: {out}"
        );
    }

    #[test]
    fn redact_argv_head_still_bounded_to_three() {
        // Sanity: the operator head path is unchanged — only the first 3 items
        // survive, so an item at index 3+ is dropped entirely (not just masked).
        let owned: Vec<String> = ["a", "b", "c", "DROPME"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let head = redact_argv_head(&owned);
        assert_eq!(head.len(), 3, "head bounded to ARGV_HEAD_ITEMS=3: {head:?}");
        assert!(
            !head.iter().any(|t| t.contains("DROPME")),
            "4th item must be dropped by the bounded head: {head:?}"
        );
    }

    // ---- W1: shell-line subject redaction (two-layer over whitespace tokens) ----
    //
    // This is the regression guard for the audit SUBJECT leak: `redact_shell_line`
    // previously ran ONLY the per-token Layer-B scan, so every SPACE-separated
    // secret-flag form leaked its value into the `command_shell_start` /
    // `command_shell_rejected` audit subject. Each of the six forms below is fed
    // through `redact_shell_line` and asserted to NOT contain its cleartext secret.

    /// The six secret forms that must be masked in the shell-line subject, paired
    /// with the exact cleartext substring that MUST be absent from the output.
    const SHELL_SECRET_FORMS: &[(&str, &str)] = &[
        // Multi-word quoted header value (space-separated `bearer SECRET`).
        ("curl -H 'authorization: bearer SECRET'", "SECRET"),
        // Space-separated long secret flags (Layer-A look-ahead).
        ("--password hunters3cret", "hunters3cret"),
        ("--token ghp_TOPSECRET123", "ghp_TOPSECRET123"),
        // Space-separated basic-auth (`user:pass`).
        ("-u alice:s3cr3tpw", "s3cr3tpw"),
        // Attached `--flag=value` forms (Layer-B).
        ("--password=secret", "secret"),
        ("--api-key=KEY123", "KEY123"),
    ];

    #[test]
    fn redact_shell_line_masks_all_secret_forms_in_subject() {
        for (line, secret) in SHELL_SECRET_FORMS {
            let out = super::redact_shell_line(line);
            assert!(
                !out.contains(secret),
                "shell-line subject leaked secret {secret:?} from {line:?}: {out}"
            );
            assert!(
                out.contains("<redacted>"),
                "redaction marker missing for {line:?}: {out}"
            );
        }
    }

    #[test]
    fn redact_shell_line_keeps_visible_structure() {
        // The masker must keep program names / flag names visible while masking
        // only the secret span -- it is a preview, not a blackout.
        let out = super::redact_shell_line("curl -u alice:s3cr3tpw https://api.example/x");
        assert!(!out.contains("s3cr3tpw"), "pass leaked: {out}");
        assert!(out.contains("curl"), "program name stays visible: {out}");
        assert!(out.contains("-u"), "flag name stays visible: {out}");
        assert!(
            out.contains("https://api.example/x"),
            "url tail stays: {out}"
        );
    }

    #[test]
    fn redact_shell_line_does_not_overmask_benign_line() {
        // A line with no secrets must survive intact (no false-positive masking).
        let out = super::redact_shell_line("ls -la /tmp | wc -l");
        assert!(!out.contains("<redacted>"), "benign line masked: {out}");
        assert!(out.contains("ls -la /tmp"), "tokens preserved: {out}");
    }

    #[test]
    fn redact_shell_line_is_byte_capped_on_char_boundary() {
        // A long multibyte line must cap at SHELL_LINE_PREVIEW_BYTES without
        // splitting a UTF-8 boundary (no panic) and without exceeding the cap.
        let line = format!("echo {}", "é".repeat(200));
        let out = super::redact_shell_line(&line);
        assert!(out.len() <= 128, "preview exceeds cap: {} bytes", out.len());
    }

    #[test]
    fn redact_shell_line_no_panic_on_degenerate_input() {
        assert_eq!(super::redact_shell_line(""), "");
        // Dangling secret flag with no value must not panic and must not invent a mask.
        let dangling = super::redact_shell_line("--password");
        assert_eq!(dangling, "--password");
        // Unbalanced quote on a header value must not panic.
        let _ = super::redact_shell_line("curl -H 'authorization: bearer SECRET");
    }

    #[test]
    fn redact_shell_line_masks_unterminated_quoted_header() {
        // An UNTERMINATED quote extends the span to the final token; the secret
        // must still be masked (fail closed, never leak).
        let out = super::redact_shell_line("curl -H 'authorization: bearer SECRET");
        assert!(!out.contains("SECRET"), "unterminated header leaked: {out}");
    }

    // ---- W1: shell-lane audit METADATA must also redact argv[2] ----
    //
    // The shell argv is `[shell, "-lc", shell_line]`, so the WHOLE line lands as
    // argv[2], one token. `format_argv_metadata` alone cannot reach a
    // space-separated secret inside that token; `format_shell_argv_metadata`
    // re-redacts argv[2] via the shell-line masker first. This guards that field.

    #[test]
    fn format_shell_argv_metadata_masks_all_secret_forms_in_field() {
        for (line, secret) in SHELL_SECRET_FORMS {
            let argv = vec!["/bin/bash".to_owned(), "-lc".to_owned(), (*line).to_owned()];
            let out = super::format_shell_argv_metadata(&argv, line);
            assert!(
                !out.contains(secret),
                "shell metadata leaked secret {secret:?} from {line:?}: {out}"
            );
            assert!(
                out.contains("<redacted>"),
                "redaction marker missing in metadata for {line:?}: {out}"
            );
            // Result must remain valid JSON with an `argv` array.
            let parsed: serde_json::Value =
                serde_json::from_str(&out).expect("shell metadata must be valid JSON");
            assert!(
                parsed.get("argv").and_then(|a| a.as_array()).is_some(),
                "argv array present: {out}"
            );
        }
    }

    #[test]
    fn format_shell_argv_metadata_falls_back_for_non_shell_shape() {
        // A non `[shell, -lc, line]` argv must still redact via the plain path.
        let argv = vec![
            "app".to_owned(),
            "--password".to_owned(),
            "s3cr3t".to_owned(),
        ];
        let out = super::format_shell_argv_metadata(&argv, "ignored");
        assert!(!out.contains("s3cr3t"), "plain-path secret leaked: {out}");
    }

    // ---- F-003: env-overlay value redaction (reuses mask_token_inline) ----

    #[test]
    fn redact_env_pairs_masks_secret_keyed_value_keeps_key() {
        let env = vec![("TOKEN".to_owned(), "supersecretvalue".to_owned())];
        let out = super::redact_env_pairs(&env);
        assert_eq!(out.len(), 1);
        let (k, v) = &out[0];
        assert_eq!(k, "TOKEN", "the key stays visible");
        assert_ne!(v, "supersecretvalue", "the secret value must be masked");
        assert!(v.contains("<redacted>"), "value redacted: {v}");
        // The literal secret must be gone from BOTH the value and any joined form.
        let joined = format!("{k}={v}");
        assert!(
            !joined.contains("supersecretvalue"),
            "secret leaked: {joined}"
        );
    }

    #[test]
    fn redact_env_pairs_masks_secret_suffix_keys() {
        let env = vec![
            (
                "AWS_SECRET_ACCESS_KEY".to_owned(),
                "AKIA_LIVE_xyz".to_owned(),
            ),
            ("DB_PASSWORD".to_owned(), "hunter2".to_owned()),
        ];
        let out = super::redact_env_pairs(&env);
        for (k, v) in &out {
            assert!(v.contains("<redacted>"), "{k} value must be masked: {v}");
        }
        let blob = out
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("\u{1f}");
        assert!(!blob.contains("AKIA_LIVE_xyz"), "secret leaked: {blob}");
        assert!(!blob.contains("hunter2"), "secret leaked: {blob}");
    }

    #[test]
    fn redact_env_pairs_masks_credential_shaped_value_on_benign_key() {
        // Benign KEY, but the VALUE carries a connection-string password: the
        // value-shape rule (URL userinfo) must still mask it.
        let env = vec![(
            "DATABASE_URL".to_owned(),
            "postgres://u:pw@host/db".to_owned(),
        )];
        let out = super::redact_env_pairs(&env);
        let (_k, v) = &out[0];
        assert!(!v.contains(":pw@"), "url password span must be masked: {v}");
        assert!(v.contains("<redacted>"), "value redacted: {v}");
        assert!(v.contains("postgres://"), "scheme kept: {v}");
        assert!(v.contains("@host/db"), "host/path kept: {v}");
    }

    #[test]
    fn redact_env_pairs_leaves_benign_pair_intact() {
        let env = vec![("LANG".to_owned(), "en_US.UTF-8".to_owned())];
        let out = super::redact_env_pairs(&env);
        assert_eq!(out, env, "a benign env pair must pass through unchanged");
    }

    #[test]
    fn redact_env_pairs_preserves_value_with_equals_for_benign_key() {
        // A non-secret key whose value contains `=` must keep the full value
        // (split is on the FIRST `=`, the key boundary only).
        let env = vec![("OPTS".to_owned(), "a=b=c".to_owned())];
        let out = super::redact_env_pairs(&env);
        assert_eq!(out[0], ("OPTS".to_owned(), "a=b=c".to_owned()));
    }
}

/// Secret-shaped `WSLENV` entries on every spawn.
#[cfg(test)]
mod wslenv_tests {
    use super::{
        env_key_is_secret, wslenv_dropped_to_report, wslenv_exposure_line, wslenv_for_spawn,
    };

    #[test]
    fn the_exposure_line_names_secret_entries_only() {
        assert_eq!(wslenv_exposure_line("HARMLESS/u:TC_SESSION/u"), None);
        let line = wslenv_exposure_line("SUDO_PASSWORD/u:HARMLESS/u").unwrap();
        assert!(line.contains("SUDO_PASSWORD"), "{line}");
        assert!(!line.contains("HARMLESS") && !line.contains("/u"), "{line}");
    }

    /// The masking rule also decides what a restored workspace snapshot
    /// exports as `<redacted>`, so it stays at its narrow line: config names
    /// that merely contain a secret-ish word keep their values.
    #[test]
    fn the_masking_rule_stays_narrow() {
        for name in [
            "GITHUB_TOKEN",
            "AWS_SECRET_ACCESS_KEY",
            "PGPASSWORD",
            "STRIPE_API_KEY",
            "MYSQL_PWD",
        ] {
            assert!(env_key_is_secret(&name.to_ascii_lowercase()), "{name}");
        }
        for name in [
            "TOKENIZERS_PARALLELISM",
            "SSH_AUTH_SOCK",
            "NODE_OPTIONS",
            "PATHTOKEN_X",
            "SECRET_NAME",
        ] {
            assert!(!env_key_is_secret(&name.to_ascii_lowercase()), "{name}");
        }
    }

    #[test]
    fn every_spawn_is_filtered_unless_the_caller_set_wslenv() {
        let ambient = Some("SECRET_NAME/u:HARMLESS/u");
        // No program detection: whatever runs may launch WSL further down.
        assert_eq!(
            wslenv_for_spawn(&[], ambient),
            Some(("HARMLESS/u".to_owned(), vec!["SECRET_NAME".to_owned()]))
        );
        // Nothing secret-shaped, or no ambient WSLENV: left alone.
        assert_eq!(wslenv_for_spawn(&[], Some("HARMLESS/u")), None);
        assert_eq!(wslenv_for_spawn(&[], None), None);
        // A WSLENV the caller passes is theirs: used as given.
        let explicit = [("wslenv".into(), "SECRET_NAME/u".into())];
        assert_eq!(wslenv_for_spawn(&explicit, ambient), None);
    }

    #[test]
    fn only_a_command_that_mentions_wsl_reports_the_dropped_names() {
        let dropped = || vec!["SECRET_NAME".to_owned()];
        let argv = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        for wsl in [
            argv(&["wsl", "-e", "id"]),
            argv(&[r"C:\Windows\System32\WSL.EXE", "id"]),
            argv(&["bash", "-lc", "echo hi && wsl.exe -- id"]),
        ] {
            assert_eq!(
                wslenv_dropped_to_report(&wsl, dropped()),
                dropped(),
                "{wsl:?}"
            );
        }
        for other in [argv(&["echo", "hi"]), argv(&["cmd", "/C", "echo", "hi"])] {
            assert!(
                wslenv_dropped_to_report(&other, dropped()).is_empty(),
                "{other:?}"
            );
        }
    }
}

/// Windows argv[0] PATH+PATHEXT resolution (npm/.cmd-shim fix).
#[cfg(test)]
mod resolve_tests {
    /// The shell-interpreter denylist runs on the RAW argv BEFORE any
    /// PATH+PATHEXT resolution, so `cmd` / `cmd.exe.` / `POWERS~1.EXE` /
    /// `cmd.exe::$DATA` and `env bash -ec` are rejected and never reach
    /// the resolver. Cross-platform: the guard is platform-independent.
    #[test]
    fn shell_interpreters_still_denied_by_bare_name() {
        use terminal_commander_core::{shell_argv_denied, shell_interpreter_denied};

        for name in [
            "cmd",
            "CMD",
            "powershell",
            "PowerShell",
            "pwsh",
            "cmd.exe",
            "bash.exe",
            "sh.exe",
            "powershell.exe",
            "cmd.exe.",
            "cmd.exe ",
            "POWERS~1.EXE",
            "cmd.exe::$DATA",
        ] {
            assert!(
                shell_interpreter_denied(name).is_some(),
                "shell interpreter '{name}' must remain denied by bare name"
            );
        }
        assert!(
            shell_argv_denied(&["env", "bash", "-ec", "id"]).is_some(),
            "env bash -ec must be denied before PATH resolution"
        );
        // A JS toolchain shim is NOT a shell interpreter, so it passes the
        // guard and reaches PATHEXT resolution.
        assert!(
            shell_interpreter_denied("npm").is_none(),
            "npm must not be caught by the shell-interpreter denylist"
        );
    }

    #[cfg(windows)]
    #[test]
    fn bare_name_resolves_cmd_shim_on_synthetic_path() {
        let dir = tempfile::tempdir().expect("temp dir");
        let shim = dir.path().join("mytool.cmd");
        std::fs::write(&shim, b"@echo off\r\n").expect("write shim");

        let resolved =
            super::resolve_on_path("mytool", dir.path().as_os_str(), ".COM;.EXE;.BAT;.CMD")
                .expect("bare name must resolve to the .cmd shim via PATHEXT");
        assert!(
            resolved.eq_ignore_ascii_case(&shim.to_string_lossy()),
            "resolved path {resolved} must be the .cmd shim {}",
            shim.display()
        );
    }

    #[cfg(windows)]
    #[test]
    fn pathext_order_is_deterministic_exe_before_cmd() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::write(dir.path().join("dup.cmd"), b"@echo off\r\n").expect("write cmd");
        std::fs::write(dir.path().join("dup.exe"), b"MZ").expect("write exe");

        // PATHEXT lists .EXE before .CMD, so the .exe must win regardless of
        // filesystem enumeration order.
        let resolved = super::resolve_on_path("dup", dir.path().as_os_str(), ".COM;.EXE;.BAT;.CMD")
            .expect("dup must resolve");
        assert!(
            resolved.to_ascii_lowercase().ends_with("dup.exe"),
            "PATHEXT order must pick dup.exe first, got {resolved}"
        );
    }

    #[cfg(windows)]
    #[test]
    fn missing_program_does_not_resolve() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert!(
            super::resolve_on_path("nope_xyz", dir.path().as_os_str(), ".COM;.EXE;.BAT;.CMD")
                .is_none(),
            "a genuinely-missing program must return None so spawn yields ProgramNotFound"
        );
    }

    #[cfg(windows)]
    #[test]
    fn explicit_path_is_left_for_the_os() {
        // A name that already carries a separator is an explicit path: the
        // resolver returns None so Command handles it verbatim (matches the
        // absolute-path case that already works today).
        assert!(
            super::resolve_on_path(
                r"C:\Program Files\nodejs\npm.cmd",
                std::ffi::OsStr::new(r"C:\Windows\System32"),
                ".COM;.EXE;.BAT;.CMD",
            )
            .is_none(),
            "an explicit path must not be re-resolved against PATH"
        );
    }
}

/// FCR2-001: the WSL carrier check uses the same Win32 basename normalize as
/// the interpreter deny. Cross-platform (`tests/command_runtime.rs` is unix-only).
#[cfg(test)]
mod wsl_carrier_tests {
    use super::{WslArgvClass, classify_wsl_nested_shell};

    fn classify(argv: &[&str]) -> WslArgvClass {
        let argv: Vec<String> = argv.iter().map(|arg| (*arg).to_owned()).collect();
        classify_wsl_nested_shell(&argv)
    }

    fn nested(interpreter: &str) -> WslArgvClass {
        WslArgvClass::NestedShell {
            interpreter: interpreter.to_owned(),
        }
    }

    #[test]
    fn wsl_carrier_trailing_dot_space_and_data_stream_classified() {
        assert_eq!(
            classify(&["wsl.exe.", "-e", "bash", "-lc", "id"]),
            nested("bash")
        );
        assert_eq!(
            classify(&["wsl.exe ", "--", "sh", "-c", "id"]),
            nested("sh")
        );
        assert_eq!(classify(&["WSL.EXE. ", "~"]), nested("default shell"));
        assert_eq!(classify(&["wsl.exe::$DATA", "-e", "bash"]), nested("bash"));
        assert_eq!(
            classify(&["wsl.", "echo", "$(id)"]),
            nested("default shell interpretation")
        );
        assert_eq!(
            classify(&[r"C:\Windows\System32\wsl.exe.", "-e", "zsh"]),
            nested("zsh")
        );
        assert_eq!(
            classify(&["wsl.exe.", "-e", "cargo", "build"]),
            WslArgvClass::NonShellPayload
        );
        assert_eq!(
            classify(&["wsl.exe ", "--status"]),
            WslArgvClass::Management
        );
        assert_eq!(classify(&["wslconfig.exe", "/l"]), WslArgvClass::NotWsl);
        assert_eq!(classify(&["git.exe.", "status"]), WslArgvClass::NotWsl);
    }

    /// A wrapper in front of the carrier (`env wsl.exe ...`) still reaches
    /// the WSL gate.
    #[test]
    fn wsl_carrier_behind_wrapper_classified() {
        assert_eq!(
            classify(&["env", "wsl.exe", "echo", "$(id)"]),
            nested("default shell interpretation")
        );
        assert_eq!(classify(&["nohup", "wsl", "-e", "bash"]), nested("bash"));
        assert_eq!(
            classify(&["env", "-S", "wsl.exe -e bash -lc id"]),
            nested("bash")
        );
        // A quoted `NAME=value` in the `-S` string is one word, so the
        // carrier is `wsl.exe`, not `ssh`.
        assert_eq!(
            classify(&["env", "-S", "'FOO=x ssh' wsl.exe bash -c id"]),
            nested("bash")
        );
        assert_eq!(
            classify(&["FOO=1", "nice", "-n", "5", "wsl.exe."]),
            nested("default shell")
        );
        assert_eq!(
            classify(&["env", "wsl.exe", "-e", "cargo", "build"]),
            WslArgvClass::NonShellPayload
        );
        assert_eq!(
            classify(&["time", "wsl", "--status"]),
            WslArgvClass::Management
        );
        assert_eq!(classify(&["env", "git", "status"]), WslArgvClass::NotWsl);
        // A `wsl` operand of another program is not the carrier.
        assert_eq!(classify(&["rg", "wsl", "src"]), WslArgvClass::NotWsl);
    }
}
