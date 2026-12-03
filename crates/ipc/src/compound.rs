// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright 2026 The Terminal Commander Authors

//! Transport-independent command start, bounded observation, and resumable results.
//! The callback selects one engine/transport before entry. This module never retries a start.

use std::future::Future;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use terminal_commander_core::{BucketId, JobId, SignalEvent};

use crate::{
    CommandStartParams, CommandStartResponse, CommandStatusResponse, IpcError, IpcRequest,
    IpcResponse,
};

pub const RUN_AND_WATCH_DEFAULT_WAIT_MS: u64 = 5_000;
pub const RUN_AND_WATCH_MAX_WAIT_MS: u64 = 60_000;
pub const RUN_AND_WATCH_DEFAULT_MAX_SIGNALS: usize = 50;
pub const RUN_AND_WATCH_MAX_SIGNALS: usize = 500;
pub const MAX_WAIT_SLICE_MS: u64 = 1_000;
const MAX_REFRESH_CONTINUATION_MS: u64 = 100;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct RunAndWatchOptions {
    /// Observation budget after start, clamped to 60 seconds. Zero still polls once.
    pub wait_ms: u64,
    /// Returned rule matches, clamped to 500. Zero preserves the initial resume cursor.
    pub max_signals: usize,
    /// Keep waiting after reaching the signal cap, up to the same wall-clock deadline.
    pub wait_until_exit: bool,
}

impl Default for RunAndWatchOptions {
    fn default() -> Self {
        Self {
            wait_ms: RUN_AND_WATCH_DEFAULT_WAIT_MS,
            max_signals: RUN_AND_WATCH_DEFAULT_MAX_SIGNALS,
            wait_until_exit: false,
        }
    }
}

/// A known start is always returned, including when later observation fails.
/// `status` is the last actual response, never a fabricated running or success state.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct RunAndWatchOutcome {
    pub start: CommandStartResponse,
    pub status: Option<CommandStatusResponse>,
    /// Resume here to recover every rule match omitted because of `max_signals`.
    pub cursor: u64,
    pub signals: Vec<SignalEvent>,
    pub complete: bool,
    pub wait_exhausted: bool,
    pub signals_capped: bool,
    pub degraded: bool,
    /// Includes typed JobLost uncertainty; callers must reconcile, never replay the start.
    pub error: Option<IpcError>,
}

/// Start exactly once, then observe through the supplied engine until completion or a bound.
/// The wait is clamped to [`RUN_AND_WATCH_MAX_WAIT_MS`]; see [`run_and_watch_with_ceiling`].
///
/// Each bucket wait is at most one second and is bounded by the remaining wall-clock budget.
/// Callback round trips may outlast that budget; in-flight operations are never cancelled or replayed.
///
/// # Errors
/// Returns an error only before a start response is known. Later failures are retained in the
/// outcome with the known identities, resume cursor, and last observed status.
pub async fn run_and_watch<F, Fut>(
    start: CommandStartParams,
    options: RunAndWatchOptions,
    call: F,
) -> Result<RunAndWatchOutcome, IpcError>
where
    F: FnMut(IpcRequest) -> Fut,
    Fut: Future<Output = Result<IpcResponse, IpcError>>,
{
    run_and_watch_with_ceiling(start, options, RUN_AND_WATCH_MAX_WAIT_MS, call).await
}

/// [`run_and_watch`] with the observation budget clamped to `ceiling_ms`
/// (the daemon's `run_and_watch_max_wait_ms`, read from `policy_status`)
/// instead of the compiled-in [`RUN_AND_WATCH_MAX_WAIT_MS`].
///
/// # Errors
/// Same as [`run_and_watch`].
pub async fn run_and_watch_with_ceiling<F, Fut>(
    start: CommandStartParams,
    options: RunAndWatchOptions,
    ceiling_ms: u64,
    mut call: F,
) -> Result<RunAndWatchOutcome, IpcError>
where
    F: FnMut(IpcRequest) -> Fut,
    Fut: Future<Output = Result<IpcResponse, IpcError>>,
{
    let wait_ms = options.wait_ms.min(ceiling_ms);
    let max_signals = options.max_signals.min(RUN_AND_WATCH_MAX_SIGNALS);
    let IpcResponse::CommandStartCombed(started) =
        call(IpcRequest::CommandStartCombed(start)).await?
    else {
        return Err(unexpected_response());
    };
    let mut cursor = started.cursor;
    let mut outcome = RunAndWatchOutcome {
        start: started,
        status: None,
        cursor,
        signals: Vec::new(),
        complete: false,
        wait_exhausted: true,
        signals_capped: false,
        degraded: false,
        error: None,
    };
    let deadline = Instant::now() + Duration::from_millis(wait_ms);
    // Always obtain a real status first, even for a zero wait budget.
    let refresh_count = loop {
        let status = match read_status(outcome.start.job_id, &mut call).await {
            Ok(status) => status,
            Err(error) => {
                outcome.error = Some(error);
                break 0;
            }
        };
        let terminal = terminal(status.state);
        outcome.status = Some(status);
        let remaining = u64::try_from(
            deadline
                .saturating_duration_since(Instant::now())
                .as_millis(),
        )
        .unwrap_or(u64::MAX);
        let slice = if terminal {
            0
        } else {
            remaining.min(MAX_WAIT_SLICE_MS)
        };
        let captured = outcome.signals.len();
        let limit = max_signals.saturating_sub(captured).max(1);
        let request = wait_request(outcome.start.bucket_id, cursor, limit, slice);
        if let Err(error) =
            collect_wait(call(request).await, &mut outcome, &mut cursor, max_signals)
        {
            outcome.error = Some(error);
            break 0;
        }
        if terminal || (!options.wait_until_exit && outcome.signals.len() >= max_signals) {
            break captured;
        }
        if Instant::now() >= deadline {
            // One final nonblocking drain preserves events arriving at the deadline.
            let captured = outcome.signals.len();
            let limit = max_signals.saturating_sub(captured).max(1);
            let request = wait_request(outcome.start.bucket_id, cursor, limit, 0);
            if let Err(error) =
                collect_wait(call(request).await, &mut outcome, &mut cursor, max_signals)
            {
                outcome.error = Some(error);
                break 0;
            }
            match read_status(outcome.start.job_id, &mut call).await {
                Ok(status) => outcome.status = Some(status),
                Err(error) => {
                    outcome.error = Some(error);
                    break 0;
                }
            }
            break captured;
        }
    };
    refresh_repeats(
        outcome.start.bucket_id,
        &mut outcome.signals[..refresh_count],
        deadline,
        &mut call,
    )
    .await;
    outcome.degraded = outcome.error.is_some();
    outcome.complete = !outcome.degraded
        && outcome
            .status
            .as_ref()
            .is_some_and(|status| terminal(status.state));
    outcome.wait_exhausted = !outcome.complete;
    // Match the existing interrupted-wait presentation: degradation already marks
    // incompleteness; a signal-cap claim is made only on an uninterrupted result.
    outcome.signals_capped = !outcome.degraded && outcome.signals.len() >= max_signals;
    Ok(outcome)
}

async fn read_status<F, Fut>(job_id: JobId, call: &mut F) -> Result<CommandStatusResponse, IpcError>
where
    F: FnMut(IpcRequest) -> Fut,
    Fut: Future<Output = Result<IpcResponse, IpcError>>,
{
    let request = IpcRequest::CommandStatus(crate::CommandStatusParams { job_id });
    let IpcResponse::CommandStatus(status) = call(request).await? else {
        return Err(unexpected_response());
    };
    Ok(status)
}

const fn terminal(state: terminal_commander_core::JobState) -> bool {
    use terminal_commander_core::JobState;
    matches!(
        state,
        JobState::Exited | JobState::Failed | JobState::Cancelled
    )
}

fn unexpected_response() -> IpcError {
    IpcError::new(
        crate::IpcErrorCode::Internal,
        "daemon returned a response that did not match the request method",
    )
}

const fn wait_request(
    bucket_id: BucketId,
    cursor: u64,
    limit: usize,
    timeout_ms: u64,
) -> IpcRequest {
    IpcRequest::BucketWait(crate::BucketWaitParams {
        bucket_id,
        cursor,
        severity_min: None,
        kind_filter: None,
        limit: Some(limit),
        timeout_ms: Some(timeout_ms),
        wake_mode: None,
    })
}

fn collect_wait(
    response: Result<IpcResponse, IpcError>,
    outcome: &mut RunAndWatchOutcome,
    observation_cursor: &mut u64,
    max_signals: usize,
) -> Result<(), IpcError> {
    let IpcResponse::BucketWait(response) = response? else {
        return Err(unexpected_response());
    };
    let remaining = max_signals.saturating_sub(outcome.signals.len());
    *observation_cursor = response.next_cursor;
    outcome.signals.extend(
        response
            .events
            .into_iter()
            .filter(|event| event.rule.is_some())
            .take(remaining),
    );
    if remaining > 0 {
        outcome.cursor = *observation_cursor;
    }
    Ok(())
}

async fn refresh_repeats<F, Fut>(
    bucket_id: BucketId,
    mut captured: &mut [SignalEvent],
    deadline: Instant,
    call: &mut F,
) where
    F: FnMut(IpcRequest) -> Fut,
    Fut: Future<Output = Result<IpcResponse, IpcError>>,
{
    let continuation_deadline =
        deadline.min(Instant::now() + Duration::from_millis(MAX_REFRESH_CONTINUATION_MS));
    let mut first_page = true;
    while let Some(first) = captured.first() {
        if !first_page && Instant::now() >= continuation_deadline {
            break;
        }
        first_page = false;
        let request = wait_request(bucket_id, first.seq.saturating_sub(1), captured.len(), 0);
        let Ok(IpcResponse::BucketWait(page)) = call(request).await else {
            break;
        };
        let covered = captured.partition_point(|event| event.seq <= page.next_cursor);
        if covered == 0 {
            break;
        }
        let (observed, next) = captured.split_at_mut(covered);
        for event in observed {
            if let Ok(index) = page
                .events
                .binary_search_by_key(&event.seq, |event| event.seq)
                && page.events[index].event_id == event.event_id
            {
                event.count = page.events[index].count;
                event.last_seen = page.events[index].last_seen;
            }
        }
        captured = next;
    }
}
