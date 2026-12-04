// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright 2026 The Terminal Commander Authors

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use terminal_commander_core::{BucketId, EventId, JobId, JobState, ProbeId, RuleId, SignalEvent};
use terminal_commander_ipc::compound::{RunAndWatchOptions, run_and_watch};
use terminal_commander_ipc::{
    BucketWaitResponse, CommandStartParams, CommandStartResponse, CommandStatusResponse, IpcError,
    IpcErrorCode, IpcRequest, IpcResponse,
};

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

fn params() -> CommandStartParams {
    serde_json::from_value(serde_json::json!({"argv":["fixture"]})).unwrap()
}

fn started() -> CommandStartResponse {
    serde_json::from_value(serde_json::json!({
        "job_id": JobId::new(), "bucket_id":BucketId::new(), "probe_id":ProbeId::new(), "cursor":4
    }))
    .unwrap()
}

fn status(start: &CommandStartResponse, state: JobState) -> IpcResponse {
    IpcResponse::CommandStatus(
        serde_json::from_value::<CommandStatusResponse>(serde_json::json!({
            "job_id":start.job_id,"bucket_id":start.bucket_id,"probe_id":start.probe_id,
            "state":state,"frames_total":0,"frames_stdout":0,"frames_stderr":0,"bytes_total":0,
            "events_emitted":0,"exit_code":if state == JobState::Exited {Some(0)} else {None},
            "signal":null,"duration_ms":null,"receipt":null
        }))
        .unwrap(),
    )
}

fn signal(start: &CommandStartResponse, seq: u64, matched: bool) -> SignalEvent {
    serde_json::from_value(serde_json::json!({
        "event_id":EventId::new(),"bucket_id":start.bucket_id,"seq":seq,
        "timestamp":"2026-10-09T00:00:00Z","severity":"info","kind":"fixture","summary":"fixture",
        "source":{"probe_id":start.probe_id,"source_type":"process","stream":"stdout"},
        "rule":matched.then(||serde_json::json!({"id":RuleId::new(),"version":1}))
    }))
    .unwrap()
}

const fn bucket(
    start: &CommandStartResponse,
    from: u64,
    to: u64,
    events: Vec<SignalEvent>,
) -> IpcResponse {
    IpcResponse::BucketWait(BucketWaitResponse {
        bucket_id: start.bucket_id,
        cursor_in: from,
        next_cursor: to,
        heartbeat: events.is_empty(),
        dropped_count: 0,
        events,
        timeout_clamped_to_ms: None,
        wake_reason: Some(terminal_commander_core::BucketWakeReason::Timeout),
        job_exit: None,
    })
}

#[test]
fn zero_budget_starts_once_polls_status_then_drains_and_keeps_identity() {
    runtime().block_on(async {
        let start = started();
        let mut replies = VecDeque::from([
            Ok(IpcResponse::CommandStartCombed(start.clone())),
            Ok(status(&start, JobState::Running)),
            Ok(bucket(&start, 4, 5, vec![signal(&start, 5, false)])),
            Ok(bucket(&start, 5, 6, vec![signal(&start, 6, true)])),
            Ok(status(&start, JobState::Running)),
        ]);
        let mut calls = Vec::new();
        let outcome = run_and_watch(
            params(),
            RunAndWatchOptions {
                wait_ms: 0,
                ..Default::default()
            },
            |request| {
                calls.push(request);
                std::future::ready(replies.pop_front().expect("no extra calls"))
            },
        )
        .await
        .unwrap();
        assert!(matches!(&calls[0], IpcRequest::CommandStartCombed(_)));
        assert!(matches!(&calls[1], IpcRequest::CommandStatus(_)));
        assert_eq!(calls.len(), 5);
        assert!(
            calls[2..4]
                .iter()
                .all(|r| matches!(r,IpcRequest::BucketWait(p) if p.timeout_ms==Some(0)))
        );
        assert!(matches!(&calls[4], IpcRequest::CommandStatus(p) if p.job_id == start.job_id));
        assert_eq!(outcome.start.job_id, start.job_id);
        assert_eq!(outcome.start.bucket_id, start.bucket_id);
        assert_eq!(outcome.cursor, 6);
        assert_eq!(outcome.signals.len(), 1);
        assert_eq!(outcome.signals[0].seq, 6);
        assert!(!outcome.complete);
        assert!(outcome.wait_exhausted);
        assert!(!outcome.degraded);
        assert!(replies.is_empty());
    });
}

#[test]
fn signal_cap_keeps_observation_cursor_separate_from_resume_cursor() {
    runtime().block_on(async {
        let start = started();
        let captured = signal(&start, 5, true);
        let mut replies = VecDeque::from([
            Ok(IpcResponse::CommandStartCombed(start.clone())),
            Ok(status(&start, JobState::Running)),
            Ok(bucket(&start, 4, 5, vec![captured.clone()])),
            Ok(status(&start, JobState::Exited)),
            Ok(bucket(&start, 5, 6, vec![signal(&start, 6, true)])),
            Ok(bucket(&start, 4, 5, vec![captured])),
        ]);
        let mut cursors = Vec::new();
        let outcome = run_and_watch(
            params(),
            RunAndWatchOptions {
                wait_ms: 1000,
                max_signals: 1,
                wait_until_exit: true,
            },
            |r| {
                if let IpcRequest::BucketWait(p) = r {
                    cursors.push(p.cursor);
                    assert_eq!(p.limit, Some(1));
                }
                std::future::ready(replies.pop_front().expect("no extra calls"))
            },
        )
        .await
        .unwrap();
        assert_eq!(cursors, [4, 5, 4]);
        assert_eq!(outcome.cursor, 5);
        assert_eq!(outcome.signals.len(), 1);
        assert!(outcome.complete);
        assert!(outcome.signals_capped);
        assert!(!outcome.wait_exhausted);
    });
}

#[test]
fn refreshes_captured_repeat_after_terminal_drain() {
    runtime().block_on(async {
        let mut start = started();
        start.cursor = 0;
        let mut captured = signal(&start, 2, true);
        captured.first_seen = Some(captured.timestamp);
        captured.last_seen = captured.first_seen;
        let mut repeated = captured.clone();
        repeated.count = 2;
        repeated.last_seen = Some(captured.timestamp + Duration::from_secs(1));
        let final_signal = signal(&start, 3, true);
        let mut replies = VecDeque::from([
            Ok(IpcResponse::CommandStartCombed(start.clone())),
            Ok(status(&start, JobState::Running)),
            Ok(bucket(&start, 0, 2, vec![captured.clone()])),
            Ok(status(&start, JobState::Exited)),
            Ok(bucket(&start, 2, 3, vec![final_signal.clone()])),
            Ok(bucket(
                &start,
                1,
                3,
                vec![repeated.clone(), final_signal.clone()],
            )),
        ]);
        let mut waits = Vec::new();
        let outcome = run_and_watch(
            params(),
            RunAndWatchOptions {
                wait_ms: 1000,
                max_signals: 2,
                wait_until_exit: true,
            },
            |request| {
                if let IpcRequest::BucketWait(p) = request {
                    assert_eq!(p.bucket_id, start.bucket_id);
                    waits.push((p.cursor, p.timeout_ms));
                }
                std::future::ready(replies.pop_front().expect("no extra calls"))
            },
        )
        .await
        .unwrap();

        assert_eq!(outcome.signals[0].count, 2);
        assert_eq!(outcome.signals[0].last_seen, repeated.last_seen);
        assert_eq!(outcome.signals[0].first_seen, captured.first_seen);
        assert_eq!(outcome.signals[0].event_id, captured.event_id);
        assert_eq!(outcome.signals[1].event_id, final_signal.event_id);
        assert_eq!(outcome.signals.len(), 2);
        assert_eq!(outcome.cursor, 3);
        assert!(outcome.complete);
        assert!(outcome.signals_capped);
        assert!(!outcome.degraded);
        assert_eq!(waits.len(), 3);
        assert_eq!(waits[1..], [(2, Some(0)), (1, Some(0))]);
        assert!(replies.is_empty());
    });
}

#[test]
fn refresh_skips_sparse_gaps_and_keeps_captures_after_eviction_and_read_error() {
    runtime().block_on(async {
        let start = started();
        let evicted = signal(&start, 5, true);
        let mut replacement = signal(&start, 5, true);
        replacement.count = 7;
        let captured = signal(&start, 1001, true);
        let mut latest = captured.clone();
        latest.count = 2;
        latest.last_seen = Some(captured.timestamp + Duration::from_secs(1));
        let unchanged = signal(&start, 2000, true);
        let mut replies = VecDeque::from([
            Ok(IpcResponse::CommandStartCombed(start.clone())),
            Ok(status(&start, JobState::Running)),
            Ok(bucket(&start, 4, 5, vec![evicted.clone()])),
            Ok(status(&start, JobState::Running)),
            Ok(bucket(&start, 5, 1001, vec![captured.clone()])),
            Ok(status(&start, JobState::Running)),
            Ok(bucket(&start, 1001, 2000, vec![unchanged.clone()])),
            Ok(status(&start, JobState::Exited)),
            Ok(bucket(
                &start,
                2000,
                2001,
                vec![signal(&start, 2001, false)],
            )),
            Ok(bucket(&start, 4, 5, vec![replacement])),
            Ok(bucket(&start, 1000, 1001, vec![latest.clone()])),
            Err(IpcError::new(
                IpcErrorCode::Internal,
                "fixture refresh failure",
            )),
        ]);
        let mut waits = Vec::new();
        let outcome = run_and_watch(
            params(),
            RunAndWatchOptions {
                wait_ms: 1000,
                max_signals: 3,
                wait_until_exit: true,
            },
            |request| {
                if let IpcRequest::BucketWait(p) = request {
                    waits.push((p.cursor, p.limit, p.timeout_ms));
                }
                std::future::ready(replies.pop_front().expect("no extra calls"))
            },
        )
        .await
        .unwrap();

        assert_eq!(
            waits[4..],
            [
                (4, Some(3), Some(0)),
                (1000, Some(2), Some(0)),
                (1999, Some(1), Some(0)),
            ]
        );
        assert_eq!(outcome.signals.len(), 3);
        assert_eq!(outcome.signals[0].event_id, evicted.event_id);
        assert_eq!(outcome.signals[0].count, 1);
        assert_eq!(outcome.signals[1].event_id, captured.event_id);
        assert_eq!(outcome.signals[1].count, 2);
        assert_eq!(outcome.signals[1].last_seen, latest.last_seen);
        assert_eq!(outcome.signals[2].event_id, unchanged.event_id);
        assert_eq!(outcome.signals[2].count, 1);
        assert_eq!(outcome.cursor, 2000);
        assert_eq!(outcome.status.unwrap().exit_code, Some(0));
        assert!(outcome.complete);
        assert!(outcome.signals_capped);
        assert!(!outcome.degraded);
        assert!(outcome.error.is_none());
        assert!(replies.is_empty());
    });
}

#[test]
fn refresh_reads_one_page_when_observation_budget_is_exhausted() {
    runtime().block_on(async {
        let start = started();
        let mut repeated = signal(&start, 5, true);
        let singleton = signal(&start, 9, true);
        let first = bucket(
            &start,
            4,
            9,
            vec![
                repeated.clone(),
                signal(&start, 6, false),
                singleton.clone(),
            ],
        );
        repeated.count = 2;
        repeated.last_seen = Some(repeated.timestamp + Duration::from_secs(1));
        let mut replies = VecDeque::from([
            Ok(IpcResponse::CommandStartCombed(start.clone())),
            Ok(status(&start, JobState::Running)),
            Ok(first),
            Ok(bucket(&start, 9, 9, vec![])),
            Ok(status(&start, JobState::Running)),
            Ok(bucket(
                &start,
                4,
                6,
                vec![repeated.clone(), signal(&start, 6, false)],
            )),
        ]);
        let outcome = run_and_watch(
            params(),
            RunAndWatchOptions {
                wait_ms: 0,
                ..Default::default()
            },
            |_| std::future::ready(replies.pop_front().expect("only one refresh page")),
        )
        .await
        .unwrap();

        assert_eq!(outcome.signals.len(), 2);
        assert_eq!(outcome.signals[0].event_id, repeated.event_id);
        assert_eq!(outcome.signals[0].count, 2);
        assert_eq!(outcome.signals[0].last_seen, repeated.last_seen);
        assert_eq!(outcome.signals[1].event_id, singleton.event_id);
        assert_eq!(outcome.signals[1].count, 1);
        assert_eq!(outcome.cursor, 9);
        assert_eq!(outcome.status.unwrap().state, JobState::Running);
        assert!(!outcome.complete);
        assert!(outcome.wait_exhausted);
        assert!(!outcome.degraded);
        assert!(replies.is_empty());
    });
}

#[test]
fn post_start_job_lost_preserves_ids_and_actual_unknown_state_without_replaying() {
    runtime().block_on(async {
        let start = started();
        let mut replies = VecDeque::from([
            Ok(IpcResponse::CommandStartCombed(start.clone())),
            Err(IpcError::new(
                IpcErrorCode::JobLost,
                "fixture receipt missing",
            )),
        ]);
        let mut starts = 0;
        let outcome = run_and_watch(params(), RunAndWatchOptions::default(), |r| {
            starts += usize::from(matches!(r, IpcRequest::CommandStartCombed(_)));
            std::future::ready(replies.pop_front().expect("never retry"))
        })
        .await
        .unwrap();
        assert_eq!(starts, 1);
        assert_eq!(outcome.start.job_id, start.job_id);
        assert_eq!(outcome.cursor, start.cursor);
        assert!(outcome.status.is_none());
        assert_eq!(outcome.error.unwrap().code, IpcErrorCode::JobLost);
        assert!(outcome.degraded);
        assert!(!outcome.complete);
    });
}

#[test]
fn wall_clock_deadline_bounds_wait_slices_and_performs_final_nonblocking_drain() {
    runtime().block_on(async {
        let start = started();
        let mut waits = Vec::new();
        let beginning = Instant::now();
        let outcome = run_and_watch(
            params(),
            RunAndWatchOptions {
                wait_ms: 25,
                ..Default::default()
            },
            |r| {
                let response = match r {
                    IpcRequest::CommandStartCombed(_) => {
                        IpcResponse::CommandStartCombed(start.clone())
                    }
                    IpcRequest::CommandStatus(_) => status(&start, JobState::Running),
                    IpcRequest::BucketWait(p) => {
                        let ms = p.timeout_ms.unwrap();
                        assert!(ms <= 25);
                        waits.push(ms);
                        bucket(&start, p.cursor, p.cursor, vec![])
                    }
                    _ => panic!("unexpected request"),
                };
                let delay = waits.last().copied().unwrap_or(0);
                async move {
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    Ok(response)
                }
            },
        )
        .await
        .unwrap();
        assert_eq!(waits.last(), Some(&0));
        assert!(beginning.elapsed() < Duration::from_secs(1));
        assert!(outcome.wait_exhausted);
    });
}

#[test]
fn start_failure_is_returned_once_without_observation_or_retry() {
    runtime().block_on(async {
        let mut calls = 0;
        let result = run_and_watch(params(), RunAndWatchOptions::default(), |_| {
            calls += 1;
            std::future::ready(Err(IpcError::new(
                IpcErrorCode::ArgvInvalid,
                "fixture denied",
            )))
        })
        .await;
        assert_eq!(calls, 1);
        assert_eq!(result.unwrap_err().code, IpcErrorCode::ArgvInvalid);
    });
}

#[test]
fn bucket_failure_retains_last_observed_status_but_never_claims_completion() {
    runtime().block_on(async {
        let start = started();
        let mut replies = VecDeque::from([
            Ok(IpcResponse::CommandStartCombed(start.clone())),
            Ok(status(&start, JobState::Exited)),
            Err(IpcError::new(
                IpcErrorCode::Internal,
                "fixture bucket failure",
            )),
        ]);
        let outcome = run_and_watch(params(), RunAndWatchOptions::default(), |_| {
            std::future::ready(replies.pop_front().unwrap())
        })
        .await
        .unwrap();
        assert_eq!(outcome.start.job_id, start.job_id);
        assert_eq!(outcome.status.unwrap().state, JobState::Exited);
        assert!(!outcome.complete);
        assert!(outcome.degraded);
        assert!(outcome.wait_exhausted);
        assert!(!outcome.signals_capped);
    });
}

#[test]
fn deadline_drain_failure_is_explicit_and_keeps_the_recovery_cursor() {
    runtime().block_on(async {
        let start = started();
        let mut replies = VecDeque::from([
            Ok(IpcResponse::CommandStartCombed(start.clone())),
            Ok(status(&start, JobState::Running)),
            Ok(bucket(&start, 4, 5, vec![signal(&start, 5, true)])),
            Err(IpcError::new(
                IpcErrorCode::JobLost,
                "fixture final drain lost",
            )),
        ]);
        let outcome = run_and_watch(
            params(),
            RunAndWatchOptions {
                wait_ms: 0,
                ..Default::default()
            },
            |_| std::future::ready(replies.pop_front().unwrap()),
        )
        .await
        .unwrap();
        assert!(outcome.degraded);
        assert_eq!(outcome.cursor, 5);
        assert_eq!(outcome.signals.len(), 1);
        assert_eq!(outcome.error.unwrap().code, IpcErrorCode::JobLost);
    });
}

#[test]
fn wrong_response_after_start_is_degraded_and_contains_no_response_payload() {
    runtime().block_on(async {
        let start = started();
        let mut unrelated = started();
        unrelated
            .wslenv_dropped
            .push("untrusted-payload-marker".into());
        let mut replies = VecDeque::from([
            Ok(IpcResponse::CommandStartCombed(start.clone())),
            Ok(IpcResponse::CommandStartCombed(unrelated)),
        ]);
        let outcome = run_and_watch(params(), RunAndWatchOptions::default(), |_| {
            std::future::ready(replies.pop_front().unwrap())
        })
        .await
        .unwrap();
        assert!(outcome.degraded);
        assert_eq!(outcome.start.job_id, start.job_id);
        assert!(outcome.status.is_none());
        assert!(
            !outcome
                .error
                .unwrap()
                .message
                .contains("untrusted-payload-marker")
        );
    });
}

#[test]
fn default_signal_cap_ends_wait_and_hard_caps_are_enforced() {
    runtime().block_on(async {
        for max in [0, 1, usize::MAX] {
            let start = started();
            let effective = max.min(500);
            let mut calls = 0;
            let outcome = run_and_watch(
                params(),
                RunAndWatchOptions {
                    wait_ms: u64::MAX,
                    max_signals: max,
                    wait_until_exit: false,
                },
                |request| {
                    calls += 1;
                    let response = match request {
                        IpcRequest::CommandStartCombed(_) => {
                            IpcResponse::CommandStartCombed(start.clone())
                        }
                        IpcRequest::CommandStatus(_) => status(&start, JobState::Running),
                        IpcRequest::BucketWait(p) => {
                            assert_eq!(p.limit, Some(effective.max(1)));
                            assert!(p.timeout_ms.unwrap() <= 1000);
                            bucket(
                                &start,
                                4,
                                504,
                                (0..effective.max(1))
                                    .map(|i| signal(&start, i as u64 + 5, true))
                                    .collect(),
                            )
                        }
                        _ => panic!("unexpected request"),
                    };
                    std::future::ready(Ok(response))
                },
            )
            .await
            .unwrap();
            assert_eq!(calls, 3);
            assert_eq!(outcome.signals.len(), effective);
            assert!(outcome.signals_capped);
            assert!(!outcome.complete);
            if effective == 0 {
                assert_eq!(outcome.cursor, 4);
            }
        }
    });
}

#[test]
fn exit_during_deadline_drain_collects_late_match_and_refreshes_earlier_capture() {
    runtime().block_on(async {
        let start = started();
        let captured = signal(&start, 6, true);
        let mut repeated = captured.clone();
        repeated.count = 2;
        repeated.last_seen = Some(captured.timestamp + Duration::from_secs(1));
        let late = signal(&start, 7, true);
        let mut requests = Vec::new();
        let outcome = run_and_watch(
            params(),
            RunAndWatchOptions {
                wait_ms: 0,
                max_signals: 2,
                wait_until_exit: true,
            },
            |request| {
                let step = requests.len();
                let response = match (&request, step) {
                    (IpcRequest::CommandStartCombed(_), 0) => {
                        IpcResponse::CommandStartCombed(start.clone())
                    }
                    (IpcRequest::CommandStatus(p), 1) if p.job_id == start.job_id => {
                        status(&start, JobState::Running)
                    }
                    (IpcRequest::BucketWait(p), 2) if p.cursor == 4 && p.timeout_ms == Some(0) => {
                        bucket(&start, 4, 5, vec![signal(&start, 5, false)])
                    }
                    (IpcRequest::BucketWait(p), 3) if p.cursor == 5 && p.timeout_ms == Some(0) => {
                        bucket(&start, 5, 6, vec![captured.clone()])
                    }
                    (IpcRequest::CommandStatus(p), 4) if p.job_id == start.job_id => {
                        status(&start, JobState::Exited)
                    }
                    (IpcRequest::BucketWait(p), 5)
                        if p.bucket_id == start.bucket_id
                            && p.cursor == 6
                            && p.timeout_ms == Some(0)
                            && p.limit == Some(1) =>
                    {
                        bucket(&start, 6, 7, vec![late.clone()])
                    }
                    (IpcRequest::BucketWait(p), 6)
                        if p.bucket_id == start.bucket_id
                            && p.cursor == 5
                            && p.timeout_ms == Some(0)
                            && p.limit == Some(1) =>
                    {
                        bucket(&start, 5, 6, vec![repeated.clone()])
                    }
                    _ => panic!("unexpected request at step {step}: {request:?}"),
                };
                requests.push(request);
                std::future::ready(Ok(response))
            },
        )
        .await
        .unwrap();
        let reads = requests
            .iter()
            .filter(|r| matches!(r, IpcRequest::CommandStatus(_)))
            .count();
        let final_status = outcome.status.unwrap();
        eprintln!(
            "status_reads={reads} state={:?} exit_code={:?} complete={} wait_exhausted={}",
            final_status.state, final_status.exit_code, outcome.complete, outcome.wait_exhausted
        );
        assert_eq!(outcome.start.job_id, start.job_id);
        assert_eq!(outcome.start.bucket_id, start.bucket_id);
        assert_eq!(final_status.state, JobState::Exited);
        assert_eq!(final_status.exit_code, Some(0));
        assert!(outcome.complete);
        assert_eq!(
            outcome.signals.len(),
            2,
            "completed watch omitted the late match"
        );
        assert_eq!(outcome.cursor, 7);
        assert_eq!(outcome.signals[0].event_id, captured.event_id);
        assert_eq!(outcome.signals[0].count, 2);
        assert_eq!(outcome.signals[0].last_seen, repeated.last_seen);
        assert_eq!(outcome.signals[1].event_id, late.event_id);
        assert_eq!(requests.len(), 7);
        assert!(outcome.signals_capped);
        assert!(!outcome.wait_exhausted);
        assert!(!outcome.degraded);
        assert_eq!(reads, 2);
    });
}

#[test]
fn final_status_failure_preserves_captured_signals_and_cursor() {
    runtime().block_on(async {
        let start = started();
        let first = signal(&start, 5, true);
        let last = signal(&start, 6, true);
        let mut replies = VecDeque::from([
            Ok(IpcResponse::CommandStartCombed(start.clone())),
            Ok(status(&start, JobState::Running)),
            Ok(bucket(&start, 4, 5, vec![first.clone()])),
            Ok(bucket(&start, 5, 6, vec![last.clone()])),
            Err(IpcError::new(
                IpcErrorCode::JobLost,
                "fixture final status lost",
            )),
        ]);
        let outcome = run_and_watch(
            params(),
            RunAndWatchOptions {
                wait_ms: 0,
                max_signals: 2,
                ..Default::default()
            },
            |_| std::future::ready(replies.pop_front().expect("no optional refresh on failure")),
        )
        .await
        .unwrap();

        assert_eq!(outcome.start.job_id, start.job_id);
        assert_eq!(outcome.start.bucket_id, start.bucket_id);
        assert_eq!(outcome.cursor, 6);
        assert_eq!(outcome.signals.len(), 2);
        assert_eq!(outcome.signals[0].event_id, first.event_id);
        assert_eq!(outcome.signals[1].event_id, last.event_id);
        assert_eq!(outcome.status.unwrap().state, JobState::Running);
        assert_eq!(outcome.error.unwrap().code, IpcErrorCode::JobLost);
        assert!(!outcome.complete);
        assert!(outcome.wait_exhausted);
        assert!(!outcome.signals_capped);
        assert!(outcome.degraded);
        assert!(replies.is_empty());
    });
}

#[test]
fn terminal_deadline_drain_respects_cap_and_preserves_partial_failure() {
    runtime().block_on(async {
        for max_signals in [2, 3] {
            let capped = max_signals == 2;
            let start = started();
            let first = signal(&start, 5, true);
            let second = signal(&start, 6, true);
            let final_reply = if capped {
                Ok(bucket(&start, 4, 5, vec![first.clone()]))
            } else {
                Err(IpcError::new(
                    IpcErrorCode::JobLost,
                    "fixture terminal drain lost",
                ))
            };
            let mut replies = VecDeque::from([
                Ok(IpcResponse::CommandStartCombed(start.clone())),
                Ok(status(&start, JobState::Running)),
                Ok(bucket(&start, 4, 5, vec![first.clone()])),
                Ok(bucket(&start, 5, 6, vec![second.clone()])),
                Ok(status(&start, JobState::Exited)),
                final_reply,
            ]);
            let mut waits = Vec::new();
            let outcome = run_and_watch(
                params(),
                RunAndWatchOptions {
                    wait_ms: 0,
                    max_signals,
                    wait_until_exit: true,
                },
                |request| {
                    if let IpcRequest::BucketWait(p) = request {
                        assert_eq!(p.bucket_id, start.bucket_id);
                        assert_eq!(p.timeout_ms, Some(0));
                        waits.push((p.cursor, p.limit));
                    }
                    std::future::ready(replies.pop_front().expect("no extra calls"))
                },
            )
            .await
            .unwrap();

            let final_cursor = if capped { 4 } else { 6 };
            assert_eq!(
                waits,
                [
                    (4, Some(max_signals)),
                    (5, Some(max_signals - 1)),
                    (final_cursor, Some(1)),
                ]
            );
            assert_eq!(outcome.start.job_id, start.job_id);
            assert_eq!(outcome.start.bucket_id, start.bucket_id);
            assert_eq!(outcome.cursor, 6);
            assert_eq!(outcome.signals.len(), 2);
            assert_eq!(outcome.signals[0].event_id, first.event_id);
            assert_eq!(outcome.signals[1].event_id, second.event_id);
            let final_status = outcome.status.unwrap();
            assert_eq!(final_status.state, JobState::Exited);
            assert_eq!(final_status.exit_code, Some(0));
            assert_eq!(outcome.complete, capped);
            assert_eq!(outcome.wait_exhausted, !capped);
            assert_eq!(outcome.signals_capped, capped);
            assert_eq!(outcome.degraded, !capped);
            assert_eq!(
                outcome.error.map(|error| error.code),
                (!capped).then_some(IpcErrorCode::JobLost)
            );
            assert!(replies.is_empty());
        }
    });
}

#[test]
fn terminal_deadline_drain_rereads_from_before_an_empty_heartbeat() {
    runtime().block_on(async {
        let start = started();
        let late = signal(&start, 6, true);
        let mut replies = VecDeque::from([
            IpcResponse::CommandStartCombed(start.clone()),
            status(&start, JobState::Running),
            bucket(&start, 4, 5, vec![signal(&start, 5, false)]),
            bucket(&start, 5, 6, vec![]),
            status(&start, JobState::Exited),
        ]);
        let mut waits = Vec::new();
        let outcome = run_and_watch(
            params(),
            RunAndWatchOptions {
                wait_ms: 0,
                ..Default::default()
            },
            |request| {
                if let IpcRequest::BucketWait(p) = &request {
                    assert_eq!(p.bucket_id, start.bucket_id);
                    assert_eq!(p.timeout_ms, Some(0));
                    waits.push(p.cursor);
                }
                let response = replies.pop_front().unwrap_or_else(|| {
                    let IpcRequest::BucketWait(p) = request else {
                        panic!("expected terminal drain");
                    };
                    assert_eq!(waits.len(), 3);
                    let events = (p.cursor < late.seq)
                        .then(|| late.clone())
                        .into_iter()
                        .collect();
                    bucket(&start, p.cursor, late.seq, events)
                });
                std::future::ready(Ok(response))
            },
        )
        .await
        .unwrap();

        assert!(outcome.complete);
        assert_eq!(
            outcome.signals.len(),
            1,
            "completed watch skipped the match behind the heartbeat"
        );
        assert_eq!(outcome.signals[0].event_id, late.event_id);
        assert_eq!(outcome.cursor, 6);
        assert_eq!(waits, [4, 5, 5]);
        assert!(!outcome.degraded);
        assert!(replies.is_empty());
    });
}
