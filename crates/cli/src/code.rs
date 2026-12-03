// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright 2026 The Terminal Commander Authors

//! CLI handlers for `terminal-commander code {run, stubs, idioms}` and
//! `terminal-commander q <op> [ARGS_JSON] [-a KEY=VALUE] [--args-file FILE]`.
//!
//! Offline subcommands (`code stubs`, `code idioms`) render directly from
//! `terminal-commander-codemode` and exit 0 without probing a daemon.
//!
//! Live subcommands (`code run`, `q`) honor the CLI honesty contract: they probe
//! the daemon via `ensure_daemon` (`allow_spawn: false`) first, exit 69
//! (`EX_UNAVAILABLE`) with empty stdout when unreachable, and run over a 2-thread
//! multi-thread Tokio runtime backed by [`DaemonClientCaller`] when live.

#![allow(clippy::redundant_pub_crate)]

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use clap::{Args, Subcommand};
use serde_json::{Map, Value};
use terminal_commander_codemode::backend::BoxFuture;
use terminal_commander_codemode::{
    AsyncBridgeBackend, AsyncIpcCaller, CodeBackendError, DaemonClientCaller, EMBEDDED_CODE_OPS,
    ExecuteOutcome, ExecuteRequest, ExecuteStatus, TcCodeLimits, TcCodeOp, dispatch_op_async,
    execute_script_async, render_idioms, render_stubs, render_stubs_filtered,
};
use terminal_commander_supervisor::ensure::{
    Endpoint, EnsureDaemonOptions, EnsureDaemonStatus, ensure_daemon,
};
use terminal_commander_supervisor::paths::{
    endpoint_from_socket_path, resolve_socket_path, resolve_state_dir,
};
use terminal_commanderd::embedded::{EmbeddedEngine, IsolatedCommand, ShutdownReport, core::JobId};
use terminal_commanderd::{
    CommandStatusParams, DaemonConfig, IpcRequest, IpcResponse, policy::PolicyProfile,
};

use crate::ipc::EX_UNAVAILABLE;

const PROBE_TIMEOUT: Duration = Duration::from_secs(2);

/// Subcommands under `terminal-commander code`.
#[derive(Subcommand, Debug)]
pub(crate) enum CodeCommand {
    /// Execute a Python 3.14-subset Code Mode script against the live daemon and print compact JSON.
    ///
    /// Windows `.cmd` shim caution: `cmd.exe` mangles embedded newlines in `-c "..."` arguments.
    /// Prefer `terminal-commander code run -` (pipe via stdin) or `terminal-commander code run script.py`
    /// for multiline scripts.
    Run(CodeRunArgs),
    /// Print Python `TypedDict` stubs for Code Mode functions (offline; no daemon required).
    Stubs {
        /// Optional keyword or function-name filter; omit to list all 60 one-line signatures.
        query: Option<String>,
        /// Maximum full `TypedDict` stubs to print when `query` is provided (default 5, max 60).
        #[arg(long)]
        limit: Option<usize>,
        /// Render only the operations available to the socket-free backend.
        #[arg(long)]
        embedded: bool,
    },
    /// Print the self-contained Code Mode Python idioms manual (offline; no daemon required).
    Idioms,
}

/// Arguments for `terminal-commander code run`.
#[derive(Args, Debug)]
pub(crate) struct CodeRunArgs {
    /// Script source path, or `-` to read Python source from stdin (recommended on Windows `.cmd`).
    #[arg(value_name = "FILE_OR_DASH", conflicts_with = "inline_code")]
    pub source: Option<String>,
    /// Inline one-line Python snippet (caution on Windows `.cmd`: multiline `-c` is mangled by `cmd.exe`; use `-` or a file instead).
    #[arg(short = 'c', long = "code")]
    pub inline_code: Option<String>,
    /// Optional wall-clock execution budget in milliseconds (default 120000, max 300000).
    #[arg(long)]
    pub timeout_ms: Option<u64>,
    /// Optional mutating-call cap override (default 8, max 32).
    #[arg(long)]
    pub max_mutations: Option<usize>,
    /// Run with a private in-process engine and no daemon IPC.
    #[arg(long)]
    pub embedded: bool,
}

/// Arguments for `terminal-commander q` / `terminal-commander query`.
#[derive(Args, Debug)]
pub(crate) struct QueryArgs {
    /// Granular operation name (one of the 60 TC operations, e.g. `health`, `run_and_watch`, `policy_status`).
    pub op: String,
    /// Optional JSON object string of keyword arguments (e.g. `'{"limit":5}'`).
    #[arg(value_name = "ARGS_JSON")]
    pub args_json: Option<String>,
    /// Individual `KEY=VALUE` argument overrides (VALUE parsed as JSON if valid, else string).
    #[arg(short = 'a', long = "arg", value_name = "KEY=VALUE")]
    pub kv_args: Vec<String>,
    /// Optional path to a JSON file containing an argument object (`-` for stdin).
    #[arg(long = "args-file", value_name = "FILE")]
    pub args_file: Option<PathBuf>,
    /// Optional wall-clock budget in milliseconds (default 30000, max 300000).
    #[arg(long)]
    pub timeout_ms: Option<u64>,
}

pub(crate) fn run_code(cmd: CodeCommand) -> ExitCode {
    match cmd {
        CodeCommand::Stubs {
            query,
            limit,
            embedded,
        } => {
            let rendered = if embedded {
                render_stubs_filtered(query.as_deref(), limit, EMBEDDED_CODE_OPS)
            } else {
                render_stubs(query.as_deref(), limit)
            };
            print!("{rendered}");
            ExitCode::SUCCESS
        }
        CodeCommand::Idioms => {
            print!("{}", render_idioms());
            ExitCode::SUCCESS
        }
        CodeCommand::Run(args) => run_code_execute(&args),
    }
}

fn read_script_source(args: &CodeRunArgs) -> Result<String, String> {
    if let Some(inline) = &args.inline_code {
        return Ok(inline.clone());
    }
    match args.source.as_deref() {
        Some("-") | None => {
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| format!("failed reading script from stdin: {e}"))?;
            if buf.trim().is_empty() {
                return Err(
                    "empty script on stdin; pipe Python source to `terminal-commander code run -` or pass a file path"
                        .to_owned(),
                );
            }
            Ok(buf)
        }
        Some(path_str) => std::fs::read_to_string(Path::new(path_str))
            .map_err(|e| format!("failed reading script file '{path_str}': {e}")),
    }
}

fn build_multi_thread_runtime() -> Result<tokio::runtime::Runtime, ExitCode> {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|e| {
            eprintln!("terminal-commander: tokio runtime build failed: {e}");
            ExitCode::from(2)
        })
}

async fn probe_live_daemon_endpoint(command_label: &str) -> Result<PathBuf, ExitCode> {
    let state_dir = resolve_state_dir();
    let socket_path = resolve_socket_path();
    let endpoint = endpoint_from_socket_path(&socket_path);
    let opts = EnsureDaemonOptions {
        daemon_binary: PathBuf::from("terminal-commanderd"),
        state_dir: state_dir.clone(),
        log_dir: state_dir.join("logs"),
        endpoint,
        startup_timeout: PROBE_TIMEOUT,
        allow_spawn: false,
    };

    match ensure_daemon(opts).await {
        EnsureDaemonStatus::AlreadyRunning { endpoint, .. }
        | EnsureDaemonStatus::Started { endpoint, .. } => Ok(endpoint_path_buf(&endpoint)),
        EnsureDaemonStatus::Unavailable {
            reason,
            diagnostics,
        } => {
            eprintln!(
                "terminal-commander: {command_label} unavailable: requires live daemon IPC; \
                 refusing to synthesize empty or not-found data."
            );
            eprintln!("  reason   : {reason:?}");
            if let Some(err) = &diagnostics.last_error {
                eprintln!("  detail   : {err}");
            }
            Err(ExitCode::from(EX_UNAVAILABLE))
        }
    }
}

fn endpoint_path_buf(endpoint: &Endpoint) -> PathBuf {
    match endpoint {
        Endpoint::UnixSocket { path } => path.clone(),
        Endpoint::WindowsPipe { name } => PathBuf::from(name),
    }
}

fn run_code_execute(args: &CodeRunArgs) -> ExitCode {
    let source = match read_script_source(args) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("terminal-commander: code run: {msg}");
            return ExitCode::from(2);
        }
    };

    let mut limits = TcCodeLimits::default();
    if let Some(timeout_ms) = args.timeout_ms {
        limits.max_wall_duration = Duration::from_millis(timeout_ms);
    }
    if let Some(max_mutations) = args.max_mutations {
        limits.max_mutation_calls = max_mutations;
    }
    let request = ExecuteRequest {
        code: source,
        limits: limits.clamped(),
        spill_dir: None,
    };

    if args.embedded {
        return run_embedded(request);
    }

    let Ok(rt) = build_multi_thread_runtime() else {
        return ExitCode::from(2);
    };

    rt.block_on(async move {
        let endpoint = match probe_live_daemon_endpoint("code run").await {
            Ok(ep) => ep,
            Err(code) => return code,
        };
        let caller = DaemonClientCaller::new(endpoint);
        let backend = AsyncBridgeBackend::new(tokio::runtime::Handle::current(), caller);
        match execute_script_async(request, backend).await {
            Ok(outcome) => {
                match serde_json::to_string(&outcome) {
                    Ok(json_line) => println!("{json_line}"),
                    Err(e) => {
                        eprintln!("terminal-commander: code run serialize failed: {e}");
                        return ExitCode::from(1);
                    }
                }
                match outcome.status {
                    ExecuteStatus::Ok => ExitCode::SUCCESS,
                    ExecuteStatus::Error => ExitCode::from(1),
                }
            }
            Err(err) => {
                eprintln!("terminal-commander: code run failed: {err}");
                ExitCode::from(1)
            }
        }
    })
}

#[derive(Debug, Clone)]
struct EmbeddedJobOutcome {
    job_id: String,
    state: String,
    outcome: &'static str,
    observation: Option<&'static str>,
    exit_code: Option<i32>,
}

#[derive(Debug)]
struct EmbeddedCleanup {
    shutdown: Option<ShutdownReport>,
    argv_process_cleanup_verified: bool,
    argv_jobs_started: usize,
    state_dir_removed: bool,
    verified: bool,
    errors: Vec<String>,
}

#[derive(Debug, Clone)]
struct StartedJob {
    id: JobId,
    wait_exhausted: bool,
}

#[derive(Clone)]
struct EmbeddedCaller {
    engine: EmbeddedEngine,
    repo_root: PathBuf,
    jobs: Arc<Mutex<Vec<StartedJob>>>,
    stopping: Arc<AtomicBool>,
    start_gate: Arc<tokio::sync::Mutex<()>>,
}

impl EmbeddedCaller {
    fn new(engine: EmbeddedEngine, repo_root: PathBuf) -> Self {
        Self {
            engine,
            repo_root,
            jobs: Arc::new(Mutex::new(Vec::new())),
            stopping: Arc::new(AtomicBool::new(false)),
            start_gate: Arc::new(tokio::sync::Mutex::new(())),
        }
    }

    fn jobs(&self) -> Vec<StartedJob> {
        self.jobs
            .lock()
            .map_or_else(|_| Vec::new(), |jobs| jobs.clone())
    }

    fn mark_wait_exhausted(&self, job_id: &str) {
        if let Ok(mut jobs) = self.jobs.lock()
            && let Some(job) = jobs.iter_mut().find(|job| job.id.to_string() == job_id)
        {
            job.wait_exhausted = true;
        }
    }

    async fn freeze_starts(&self) {
        self.stopping.store(true, Ordering::Release);
        drop(self.start_gate.lock().await);
    }

    fn prepare_start(
        &self,
        mut start: terminal_commanderd::CommandStartParams,
    ) -> Result<IpcRequest, CodeBackendError> {
        prepare_isolated_start(&self.repo_root, &mut start)
    }
}

fn prepare_isolated_start(
    repo_root: &Path,
    start: &mut terminal_commanderd::CommandStartParams,
) -> Result<IpcRequest, CodeBackendError> {
    if !start.env.is_empty() || start.environment.is_some() {
        return Err(CodeBackendError::refusal(
            "embedded_environment_denied",
            "embedded child environments must be empty; inherited and caller-supplied variables are unavailable",
        ));
    }
    let Some(executable) = start.argv.first() else {
        return Err(CodeBackendError::invalid_args(
            "argv must contain an absolute executable",
        ));
    };
    if !Path::new(executable).is_absolute() {
        return Err(CodeBackendError::refusal(
            "embedded_executable_must_be_absolute",
            "embedded commands require an absolute executable path",
        ));
    }
    let requested_cwd = start.cwd.take().unwrap_or_else(|| repo_root.to_path_buf());
    let candidate = if requested_cwd.is_absolute() {
        requested_cwd
    } else {
        repo_root.join(requested_cwd)
    };
    let cwd = std::fs::canonicalize(&candidate).map_err(|error| {
        CodeBackendError::invalid_args(format!("cannot resolve embedded cwd: {error}"))
    })?;
    if !cwd.starts_with(repo_root) {
        return Err(CodeBackendError::refusal(
            "embedded_cwd_outside_repo",
            "embedded command cwd must resolve within the invocation repository",
        ));
    }
    start.cwd = Some(cwd.clone());
    Ok(IpcRequest::CommandStartIsolated(IsolatedCommand::new(
        start.clone(),
        cwd,
    )))
}

impl AsyncIpcCaller for EmbeddedCaller {
    fn call_ipc<'a>(
        &'a self,
        request: IpcRequest,
        target_id: Option<&'a str>,
        _timeout: Duration,
    ) -> BoxFuture<'a, Result<IpcResponse, CodeBackendError>> {
        Box::pin(async move {
            if target_id.is_some() {
                return Err(CodeBackendError::refusal(
                    "embedded_target_denied",
                    "embedded execution is local-only; target_id is unavailable",
                ));
            }
            let starting = matches!(&request, IpcRequest::CommandStartCombed(_));
            let _admission = if starting {
                Some(self.start_gate.lock().await)
            } else {
                None
            };
            if self.stopping.load(Ordering::Acquire) {
                return Err(CodeBackendError::refusal(
                    "embedded_stopping",
                    "embedded invocation is shutting down; new operations are closed",
                ));
            }
            let request = match request {
                IpcRequest::CommandStartCombed(start) => self.prepare_start(start)?,
                IpcRequest::PolicyStatus
                | IpcRequest::BucketWait(_)
                | IpcRequest::CommandStatus(_)
                | IpcRequest::CommandOutputTail(_)
                | IpcRequest::CommandStop(_) => request,
                _ => {
                    return Err(CodeBackendError::refusal(
                        "embedded_operation_denied",
                        "typed IPC request is not available in embedded Code Mode",
                    ));
                }
            };
            let response = self
                .engine
                .execute(request)
                .await
                .map_err(|error| CodeBackendError::from_ipc_error(&error))?;
            if let IpcResponse::CommandStartCombed(start) = &response {
                self.jobs
                    .lock()
                    .map_err(|_| {
                        CodeBackendError::refusal(
                            "embedded_tracking_failed",
                            "job tracking is unavailable",
                        )
                    })?
                    .push(StartedJob {
                        id: start.job_id,
                        wait_exhausted: false,
                    });
            }
            Ok(response)
        })
    }
}

#[derive(Debug)]
enum EmbeddedStop {
    Interrupt,
    Terminate,
    Timeout,
}

fn private_state_parent() -> std::io::Result<PathBuf> {
    #[cfg(windows)]
    {
        use windows::Win32::System::Com::CoTaskMemFree;
        use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, SHGetKnownFolderPath};

        let wide_path =
            unsafe { SHGetKnownFolderPath(&FOLDERID_LocalAppData, Default::default(), None) }
                .map_err(|error| std::io::Error::other(error.to_string()))?;
        // SAFETY: SHGetKnownFolderPath returned a valid, NUL-terminated CoTaskMem string.
        let decoded_path = unsafe { wide_path.to_string() };
        // SAFETY: wide_path is the allocation returned by SHGetKnownFolderPath.
        unsafe { CoTaskMemFree(Some(wide_path.as_ptr().cast())) };
        let root =
            PathBuf::from(decoded_path.map_err(|error| std::io::Error::other(error.to_string()))?);
        if !root.is_absolute() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "known per-user state root must be absolute",
            ));
        }
        let root = std::fs::canonicalize(root)?;
        Ok(root.join("terminal-commanderd").join("state"))
    }
    #[cfg(unix)]
    {
        let root = std::env::var_os("HOME")
            .filter(|value| !value.is_empty())
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "HOME"))?;
        let root = PathBuf::from(root);
        if !root.is_absolute() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "per-user state root must be absolute",
            ));
        }
        let root = std::fs::canonicalize(root)?;
        Ok(root
            .join(".local")
            .join("share")
            .join("terminal-commanderd"))
    }
}

struct EmbeddedSignals {
    #[cfg(unix)]
    interrupt: tokio::signal::unix::Signal,
    #[cfg(unix)]
    terminate: tokio::signal::unix::Signal,
    #[cfg(windows)]
    interrupt: tokio::signal::windows::CtrlC,
}

impl EmbeddedSignals {
    fn new() -> Result<Self, String> {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{SignalKind, signal};
            Ok(Self {
                interrupt: signal(SignalKind::interrupt()).map_err(|error| error.to_string())?,
                terminate: signal(SignalKind::terminate()).map_err(|error| error.to_string())?,
            })
        }
        #[cfg(windows)]
        {
            Ok(Self {
                interrupt: tokio::signal::windows::ctrl_c().map_err(|error| error.to_string())?,
            })
        }
        #[cfg(not(any(unix, windows)))]
        {
            Ok(Self {})
        }
    }

    async fn recv(&mut self) -> EmbeddedStop {
        #[cfg(unix)]
        tokio::select! {
            _ = self.interrupt.recv() => EmbeddedStop::Interrupt,
            _ = self.terminate.recv() => EmbeddedStop::Terminate,
        }
        #[cfg(windows)]
        {
            let _ = self.interrupt.recv().await;
            EmbeddedStop::Interrupt
        }
        #[cfg(not(any(unix, windows)))]
        std::future::pending().await
    }
}

fn cancelled_outcome(message: &str) -> ExecuteOutcome {
    cancelled_outcome_kind("cancelled", "Interrupted", message)
}

fn cancelled_outcome_kind(kind: &str, exception_type: &str, message: &str) -> ExecuteOutcome {
    ExecuteOutcome {
        status: ExecuteStatus::Error,
        value: None,
        stdout: String::new(),
        calls: 0,
        mutations: 0,
        duration_ms: 0,
        output_bytes: 0,
        truncated: None,
        spill_path: None,
        total_bytes: None,
        error: Some(terminal_commander_codemode::ExecuteErrorInfo {
            kind: kind.to_owned(),
            exception_type: exception_type.to_owned(),
            message: message.to_owned(),
            traceback: None,
        }),
    }
}

async fn embedded_job_outcomes(
    engine: &EmbeddedEngine,
    jobs: &[StartedJob],
) -> Vec<EmbeddedJobOutcome> {
    let mut outcomes = Vec::with_capacity(jobs.len());
    for job in jobs {
        let request = IpcRequest::CommandStatus(CommandStatusParams { job_id: job.id });
        let response = engine.execute(request).await;
        match response {
            Ok(IpcResponse::CommandStatus(status)) => {
                let state = format!("{:?}", status.state).to_ascii_lowercase();
                let exit_code = status.exit_code;
                let signal = status.signal;
                let outcome = if state == "cancelled" {
                    "cancelled"
                } else if state == "exited" && exit_code == Some(0) {
                    "passed"
                } else if exit_code.is_some_and(|code| code != 0)
                    || (state == "failed" && signal.is_some())
                {
                    "failed"
                } else {
                    "not_observed"
                };
                outcomes.push(EmbeddedJobOutcome {
                    job_id: job.id.to_string(),
                    state,
                    outcome,
                    observation: job.wait_exhausted.then_some("wait_exhausted"),
                    exit_code,
                });
            }
            _ => outcomes.push(EmbeddedJobOutcome {
                job_id: job.id.to_string(),
                state: "unknown".to_owned(),
                outcome: "not_observed",
                observation: Some("status_unavailable"),
                exit_code: None,
            }),
        }
    }
    outcomes
}

fn write_embedded_outcome(
    outcome: &ExecuteOutcome,
    jobs: Vec<EmbeddedJobOutcome>,
    cleanup: &EmbeddedCleanup,
    status_override: Option<&str>,
) -> ExitCode {
    let mut wrapped = match serde_json::to_value(outcome) {
        Ok(Value::Object(value)) => value,
        Ok(_) => {
            eprintln!("terminal-commander: code run serialize produced a non-object outcome");
            return ExitCode::from(1);
        }
        Err(error) => {
            eprintln!("terminal-commander: code run serialize failed: {error}");
            return ExitCode::from(1);
        }
    };
    wrapped.insert("backend".to_owned(), Value::String("embedded".to_owned()));
    wrapped.insert(
        "handles_live_after_return".to_owned(),
        cleanup
            .verified
            .then_some(false)
            .map_or(Value::Null, Value::Bool),
    );
    let jobs = Value::Array(
        jobs.into_iter()
            .map(|job| {
                let mut value = serde_json::json!({
                    "job_id": job.job_id,
                    "state": job.state,
                    "outcome": job.outcome,
                });
                if let Some(observation) = job.observation {
                    value["observation"] = Value::String(observation.to_owned());
                }
                if let Some(exit_code) = job.exit_code {
                    value["exit_code"] = Value::from(exit_code);
                }
                value
            })
            .collect(),
    );
    let cleanup_value = match serde_json::to_value(&cleanup.shutdown) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("terminal-commander: code run serialize failed: {error}");
            return ExitCode::from(1);
        }
    };
    wrapped.insert("embedded_jobs".to_owned(), jobs);
    wrapped.insert(
        "embedded_cleanup".to_owned(),
        embedded_cleanup_value(cleanup, &cleanup_value),
    );
    apply_embedded_status_override(&mut wrapped, status_override);
    match serde_json::to_string(&wrapped) {
        Ok(json_line) => println!("{json_line}"),
        Err(error) => {
            eprintln!("terminal-commander: code run serialize failed: {error}");
            return ExitCode::from(1);
        }
    }
    if !cleanup.verified {
        return ExitCode::from(1);
    }
    match outcome.status {
        ExecuteStatus::Ok => ExitCode::SUCCESS,
        ExecuteStatus::Error => ExitCode::from(1),
    }
}

fn apply_embedded_status_override(wrapped: &mut Map<String, Value>, status: Option<&str>) {
    if let Some(status) = status {
        wrapped.insert("status".to_owned(), Value::String(status.to_owned()));
        wrapped.remove("value");
    }
}

fn jobs_for_embedded_return(
    jobs: Vec<EmbeddedJobOutcome>,
    interrupted: bool,
) -> Vec<EmbeddedJobOutcome> {
    if interrupted { Vec::new() } else { jobs }
}

fn embedded_cleanup_value(cleanup: &EmbeddedCleanup, shutdown: &Value) -> Value {
    serde_json::json!({
        "shutdown": shutdown,
        "store_closed": cleanup.shutdown.as_ref().is_some_and(|report| report.store_closed),
        "lifecycle_drained": cleanup.shutdown.as_ref().is_some_and(|report| report.lifecycle_drained),
        "abandoned_jobs": cleanup.shutdown.as_ref().map(|report| report.abandoned_jobs),
        "argv_jobs_started": cleanup.argv_jobs_started,
        "argv_process_cleanup_verified": cleanup.argv_process_cleanup_verified,
        "state_dir_removed": cleanup.state_dir_removed,
        "verified": cleanup.verified,
        "errors": &cleanup.errors,
    })
}

#[allow(clippy::too_many_lines)]
fn run_embedded(request: ExecuteRequest) -> ExitCode {
    let repo_root = match std::env::current_dir().and_then(std::fs::canonicalize) {
        Ok(root) => root,
        Err(error) => {
            eprintln!(
                "terminal-commander: code run --embedded: cannot resolve current directory: {error}"
            );
            return ExitCode::from(2);
        }
    };
    let wall_budget = request.limits.max_wall_duration;
    let mut request = request;
    request.limits.allow_spill_files = false;
    let runtime = match build_multi_thread_runtime() {
        Ok(runtime) => runtime,
        Err(code) => return code,
    };
    runtime.block_on(async move {
        let mut signals = match EmbeddedSignals::new() {
            Ok(signals) => signals,
            Err(error) => {
                eprintln!("terminal-commander: code run --embedded: cannot register signal handlers: {error}");
                return ExitCode::from(1);
            }
        };
        let Ok(state_parent) = private_state_parent() else {
            eprintln!("terminal-commander: code run --embedded: cannot resolve private per-user state directory");
            return ExitCode::from(1);
        };
        if std::fs::create_dir_all(&state_parent).is_err() {
            eprintln!("terminal-commander: code run --embedded: cannot create private per-user state directory");
            return ExitCode::from(1);
        }
        let Ok(data_dir) = tempfile::Builder::new()
            .prefix("terminal-commander-embedded-")
            .tempdir_in(state_parent)
        else {
            eprintln!("terminal-commander: code run --embedded: cannot create private state directory");
            return ExitCode::from(1);
        };
        let mut config = DaemonConfig::defaults_in(data_dir.path());
        config.policy.profile = PolicyProfile::RepoOnly;
        config.policy.repo_root = Some(repo_root.clone());
        config.daemon.idle_ttl_secs = 0;
        let engine = match EmbeddedEngine::bootstrap(config) {
            Ok(engine) => engine,
            Err(error) => {
                eprintln!("terminal-commander: code run --embedded: engine bootstrap failed: {error}");
                return ExitCode::from(1);
            }
        };
        let caller = EmbeddedCaller::new(engine.clone(), repo_root);
        let caller_for_backend = caller.clone();
        let handle = tokio::runtime::Handle::current();
        let backend = move |op, kwargs: Map<String, Value>, remaining_wall| {
            if !EMBEDDED_CODE_OPS.contains(&op) {
                return Err(CodeBackendError::refusal(
                    "embedded_operation_denied",
                    format!("{} is not available in embedded Code Mode", op.as_str()),
                ));
            }
            if kwargs.contains_key("target_id") {
                return Err(CodeBackendError::refusal(
                    "embedded_target_denied",
                    "embedded execution is local-only; target_id is unavailable",
                ));
            }
            if caller_for_backend.stopping.load(Ordering::Acquire) {
                return Err(CodeBackendError::refusal(
                    "embedded_stopping",
                    "embedded invocation is shutting down; new operations are closed",
                ));
            }
            let mut value = handle.block_on(dispatch_op_async(&caller_for_backend, op, kwargs, remaining_wall))?;
            if op == TcCodeOp::RunAndWatch
                && value.get("wait_exhausted").and_then(Value::as_bool) == Some(true)
            {
                if let Some(job_id) = value.get("job_id").and_then(Value::as_str) {
                    caller_for_backend.mark_wait_exhausted(job_id);
                }
                value["recover_hint"] = Value::String(
                    "continue observing this job only within the current script; no live handle exists after the embedded CLI returns".to_owned(),
                );
            }
            Ok(value)
        };
        let worker = execute_script_async(request, backend);
        tokio::pin!(worker);
        let (mut outcome, mut exit_code, mut early_shutdown) = tokio::select! {
            biased;
            () = tokio::time::sleep(wall_budget) => {
                caller.freeze_starts().await;
                let shutdown_engine = engine.clone();
                let shutdown = tokio::spawn(async move { shutdown_engine.shutdown().await });
                tokio::task::yield_now().await;
                let _ = worker.await;
                (cancelled_outcome_kind("timeout", "DeadlineExceeded", "script wall-clock deadline expired"), Some(EmbeddedStop::Timeout), Some(shutdown))
            }
            event = signals.recv() => {
                caller.freeze_starts().await;
                let shutdown_engine = engine.clone();
                let shutdown = tokio::spawn(async move { shutdown_engine.shutdown().await });
                tokio::task::yield_now().await;
                let message = match &event {
                    EmbeddedStop::Interrupt => "script interrupted",
                    EmbeddedStop::Terminate => "script terminated",
                    EmbeddedStop::Timeout => "script wall-clock deadline expired",
                };
                let _ = worker.await;
                (cancelled_outcome_kind("cancelled", "Interrupted", message), Some(event), Some(shutdown))
            }
            result = &mut worker => {
                let outcome = result.unwrap_or_else(|error| cancelled_outcome(&error));
                (outcome, None, None)
            }
        };
        let argv_jobs_started = engine.argv_started_count();
        let mut jobs = Vec::new();
        let already_interrupted = matches!(
            exit_code.as_ref(),
            Some(EmbeddedStop::Interrupt | EmbeddedStop::Terminate)
        );
        if !already_interrupted {
            let started_jobs = caller.jobs();
            let job_snapshot = embedded_job_outcomes(&engine, &started_jobs);
            tokio::pin!(job_snapshot);
            tokio::select! {
                biased;
                event = signals.recv() => {
                    caller.freeze_starts().await;
                    let message = match &event {
                        EmbeddedStop::Interrupt => "script interrupted",
                        EmbeddedStop::Terminate => "script terminated",
                        EmbeddedStop::Timeout => "script wall-clock deadline expired",
                    };
                    outcome = cancelled_outcome_kind("cancelled", "Interrupted", message);
                    exit_code = Some(event);
                    if early_shutdown.is_none() {
                        let shutdown_engine = engine.clone();
                        early_shutdown = Some(tokio::spawn(async move { shutdown_engine.shutdown().await }));
                    }
                }
                snapshot = &mut job_snapshot => jobs = snapshot,
            }
        }
        if early_shutdown.is_none() {
            let shutdown_engine = engine.clone();
            early_shutdown = Some(tokio::spawn(async move { shutdown_engine.shutdown().await }));
        }
        let shutdown_task = early_shutdown.unwrap_or_else(|| {
            let shutdown_engine = engine.clone();
            tokio::spawn(async move { shutdown_engine.shutdown().await })
        });
        tokio::pin!(shutdown_task);
        let shutdown = tokio::select! {
            biased;
            event = signals.recv() => {
                caller.freeze_starts().await;
                let message = match &event {
                    EmbeddedStop::Interrupt => "script interrupted",
                    EmbeddedStop::Terminate => "script terminated",
                    EmbeddedStop::Timeout => "script wall-clock deadline expired",
                };
                outcome = cancelled_outcome_kind("cancelled", "Interrupted", message);
                exit_code = Some(event);
                (&mut shutdown_task).await
            }
            result = &mut shutdown_task => result,
        };
        let shutdown = match shutdown {
            Ok(result) => result,
            Err(error) => Err(terminal_commanderd::IpcError::new(
                terminal_commanderd::IpcErrorCode::Internal,
                format!("engine shutdown task failed: {error}"),
            )),
        };
        let argv_process_cleanup_verified = engine.argv_process_cleanup_verified() == Some(true);
        drop(caller);
        drop(engine);
        let state_dir_removed = data_dir.close().is_ok();
        tokio::select! {
            biased;
            event = signals.recv() => {
                let message = match &event {
                    EmbeddedStop::Interrupt => "script interrupted",
                    EmbeddedStop::Terminate => "script terminated",
                    EmbeddedStop::Timeout => "script wall-clock deadline expired",
                };
                outcome = cancelled_outcome_kind("cancelled", "Interrupted", message);
                exit_code = Some(event);
            }
            () = tokio::task::yield_now() => {}
        }
        let mut errors = Vec::new();
        let report = match shutdown {
            Ok(report) => Some(report),
            Err(error) => {
                errors.push(format!("engine shutdown failed: {error}"));
                None
            }
        };
        if !state_dir_removed {
            errors.push("private state directory removal failed".to_owned());
        }
        let verified = report.as_ref().is_some_and(|report| {
            report.store_closed
                && report.lifecycle_drained
                && report.abandoned_jobs == 0
        }) && argv_process_cleanup_verified && state_dir_removed;
        let cleanup = EmbeddedCleanup {
            shutdown: report,
            argv_process_cleanup_verified,
            argv_jobs_started,
            state_dir_removed,
            verified,
            errors,
        };
        let interrupted = matches!(
            exit_code.as_ref(),
            Some(EmbeddedStop::Interrupt | EmbeddedStop::Terminate)
        );
        let jobs = jobs_for_embedded_return(jobs, interrupted);
        let code = write_embedded_outcome(
            &outcome,
            jobs,
            &cleanup,
            interrupted.then_some("interrupted"),
        );
        exit_code.map_or(code, |event| ExitCode::from(match event {
                EmbeddedStop::Interrupt => 130,
                EmbeddedStop::Terminate => 143,
                EmbeddedStop::Timeout => 124,
            }))
    })
}

fn parse_kv_value(raw: &str) -> Value {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Value::String(String::new());
    }
    serde_json::from_str::<Value>(trimmed).unwrap_or_else(|_| Value::String(raw.to_owned()))
}

fn parse_query_kwargs(args: &QueryArgs) -> Result<Map<String, Value>, String> {
    let mut merged = Map::new();

    if let Some(file_path) = &args.args_file {
        let raw = if file_path == Path::new("-") {
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| format!("failed reading --args-file from stdin: {e}"))?;
            buf
        } else {
            std::fs::read_to_string(file_path)
                .map_err(|e| format!("failed reading --args-file '{}': {e}", file_path.display()))?
        };
        let parsed: Value = serde_json::from_str(&raw)
            .map_err(|e| format!("--args-file must contain a JSON object: {e}"))?;
        let obj = parsed
            .as_object()
            .ok_or_else(|| "--args-file JSON root must be an object".to_owned())?;
        for (k, v) in obj {
            merged.insert(k.clone(), v.clone());
        }
    }

    if let Some(raw_json) = &args.args_json {
        let parsed: Value = serde_json::from_str(raw_json)
            .map_err(|e| format!("ARGS_JSON must be valid JSON object: {e}"))?;
        let obj = parsed
            .as_object()
            .ok_or_else(|| "ARGS_JSON root must be a JSON object".to_owned())?;
        for (k, v) in obj {
            merged.insert(k.clone(), v.clone());
        }
    }

    for entry in &args.kv_args {
        let Some((key, val)) = entry.split_once('=') else {
            return Err(format!(
                "invalid -a/--arg '{entry}': expected KEY=VALUE (e.g. -a limit=5)"
            ));
        };
        let key = key.trim();
        if key.is_empty() {
            return Err(format!("invalid -a/--arg '{entry}': KEY must not be empty"));
        }
        merged.insert(key.to_owned(), parse_kv_value(val));
    }

    Ok(merged)
}

pub(crate) fn run_query(args: &QueryArgs) -> ExitCode {
    let Some(op) = TcCodeOp::from_name(args.op.trim()) else {
        eprintln!(
            "terminal-commander: q: unknown operation '{}'; run `terminal-commander code stubs` to list all 60 operations",
            args.op
        );
        return ExitCode::from(1);
    };

    let kwargs = match parse_query_kwargs(args) {
        Ok(m) => m,
        Err(msg) => {
            eprintln!("terminal-commander: q {}: {msg}", op.as_str());
            return ExitCode::from(2);
        }
    };

    let wall_budget = Duration::from_millis(args.timeout_ms.unwrap_or(30_000).clamp(1, 300_000));
    let label = format!("q {}", op.as_str());

    let Ok(rt) = build_multi_thread_runtime() else {
        return ExitCode::from(2);
    };

    rt.block_on(async move {
        let endpoint = match probe_live_daemon_endpoint(&label).await {
            Ok(ep) => ep,
            Err(code) => return code,
        };
        let caller = DaemonClientCaller::new(endpoint);
        match dispatch_op_async(&caller, op, kwargs, wall_budget).await {
            Ok(val) => match serde_json::to_string(&val) {
                Ok(json_line) => {
                    println!("{json_line}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("terminal-commander: {label} serialize failed: {e}");
                    ExitCode::from(1)
                }
            },
            Err(err) => {
                eprintln!("terminal-commander: {label} failed: {err}");
                ExitCode::from(1)
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn kv_parser_coerces_json_scalars_and_falls_back_to_string() {
        let args = QueryArgs {
            op: "run_and_watch".to_owned(),
            args_json: Some(r#"{"wait_ms": 1000}"#.to_owned()),
            kv_args: vec![
                "limit=5".to_owned(),
                "compact=true".to_owned(),
                r#"argv=["echo","hi"]"#.to_owned(),
                "tag=plain-string".to_owned(),
            ],
            args_file: None,
            timeout_ms: None,
        };
        let parsed = parse_query_kwargs(&args).expect("parse kwargs");
        assert_eq!(parsed.get("wait_ms"), Some(&json!(1000)));
        assert_eq!(parsed.get("limit"), Some(&json!(5)));
        assert_eq!(parsed.get("compact"), Some(&json!(true)));
        assert_eq!(parsed.get("argv"), Some(&json!(["echo", "hi"])));
        assert_eq!(parsed.get("tag"), Some(&json!("plain-string")));
    }

    #[test]
    fn embedded_allowlist_and_stubs_share_the_same_five_operations() {
        assert_eq!(EMBEDDED_CODE_OPS.len(), 5);
        let stubs = render_stubs_filtered(None, None, EMBEDDED_CODE_OPS);
        for op in EMBEDDED_CODE_OPS {
            assert!(stubs.contains(&format!("def {}(", op.as_str())));
        }
        assert!(!stubs.contains("def command_start_combed("));
        assert!(!stubs.contains("def shell_exec("));
    }

    #[test]
    fn embedded_start_requires_empty_env_absolute_program_and_in_workspace_cwd() {
        let temp = tempfile::tempdir().expect("tempdir");
        let workspace = temp.path().join("workspace");
        let inside = workspace.join("inside");
        let outside = temp.path().join("outside");
        std::fs::create_dir_all(&inside).expect("inside");
        std::fs::create_dir_all(&outside).expect("outside");
        let workspace = std::fs::canonicalize(workspace).expect("canonical workspace");
        let exe = std::env::current_exe().expect("absolute test executable");
        let mut start =
            terminal_commanderd::CommandStartParams::new(vec![exe.display().to_string()]);
        start.cwd = Some(PathBuf::from("inside"));
        let request = prepare_isolated_start(&workspace, &mut start).expect("isolated start");
        let IpcRequest::CommandStartIsolated(request) = request else {
            panic!("start must use isolated IPC");
        };
        assert_eq!(
            request.cwd,
            std::fs::canonicalize(&inside).expect("canonical cwd")
        );

        let mut with_env =
            terminal_commanderd::CommandStartParams::new(vec![exe.display().to_string()]);
        with_env
            .env
            .push(("TC_TEST_SENTINEL".to_owned(), "value".to_owned()));
        assert!(prepare_isolated_start(&workspace, &mut with_env).is_err());

        let mut relative_exe =
            terminal_commanderd::CommandStartParams::new(vec!["test.exe".to_owned()]);
        assert!(prepare_isolated_start(&workspace, &mut relative_exe).is_err());

        let mut escaping =
            terminal_commanderd::CommandStartParams::new(vec![exe.display().to_string()]);
        escaping.cwd = Some(outside);
        assert!(prepare_isolated_start(&workspace, &mut escaping).is_err());
    }

    #[test]
    fn embedded_interrupt_uses_top_level_status_without_value_or_job_receipts() {
        let mut envelope = serde_json::Map::from_iter([
            ("status".to_owned(), json!("error")),
            ("value".to_owned(), json!({"job_id": "hidden"})),
        ]);
        apply_embedded_status_override(&mut envelope, Some("interrupted"));
        assert_eq!(envelope.get("status"), Some(&json!("interrupted")));
        assert!(!envelope.contains_key("value"));

        let jobs = vec![EmbeddedJobOutcome {
            job_id: "hidden".to_owned(),
            state: "running".to_owned(),
            outcome: "not_observed",
            observation: None,
            exit_code: None,
        }];
        assert!(jobs_for_embedded_return(jobs, true).is_empty());
    }

    #[test]
    fn embedded_cleanup_keeps_verifier_fields_at_the_cleanup_level() {
        let cleanup = EmbeddedCleanup {
            shutdown: Some(ShutdownReport {
                store_closed: true,
                abandoned_jobs: 0,
                lifecycle_drained: true,
            }),
            argv_process_cleanup_verified: true,
            argv_jobs_started: 1,
            state_dir_removed: true,
            verified: true,
            errors: Vec::new(),
        };
        let value = embedded_cleanup_value(&cleanup, &json!({"store_closed": true}));
        assert_eq!(value.get("store_closed"), Some(&json!(true)));
        assert_eq!(value.get("lifecycle_drained"), Some(&json!(true)));
        assert_eq!(value.get("abandoned_jobs"), Some(&json!(0)));
        assert_eq!(value.get("argv_jobs_started"), Some(&json!(1)));
        assert_eq!(value.get("verified"), Some(&json!(true)));
    }

    #[test]
    fn embedded_state_parent_is_an_absolute_per_user_location() {
        assert!(private_state_parent().expect("state parent").is_absolute());
    }
}
