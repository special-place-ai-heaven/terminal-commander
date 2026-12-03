use std::time::{Duration, Instant};

use terminal_commanderd::DaemonConfig;
use terminal_commanderd::embedded::{EmbeddedEngine, IsolatedCommand, core::WakeMode};
use terminal_commanderd::ipc::protocol::{
    BucketWaitParams, CommandStartParams, CommandStatusParams, IpcErrorCode,
};

#[tokio::test]
async fn admitted_long_bucket_wait_wakes_on_shutdown_and_cleans_argv_job() {
    let data_dir = tempfile::tempdir().unwrap();
    let engine = EmbeddedEngine::bootstrap(DaemonConfig::defaults_in(data_dir.path())).unwrap();
    let mut command = CommandStartParams::new(vec![
        std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned(),
        "--exact".into(),
        "embedded_wait_shutdown_child".into(),
        "--nocapture".into(),
    ]);
    command
        .env
        .push(("TC_EMBEDDED_WAIT_CHILD".into(), "1".into()));
    let started = engine
        .command_start_isolated(IsolatedCommand::new(command, data_dir.path().to_path_buf()))
        .await
        .unwrap();
    let params = BucketWaitParams {
        bucket_id: started.bucket_id,
        cursor: started.cursor,
        severity_min: None,
        kind_filter: Some("embedded_wait_shutdown_no_match".into()),
        limit: None,
        timeout_ms: Some(30_000),
        wake_mode: Some(WakeMode::Match),
    };
    let wait = engine.bucket_wait(params);
    tokio::pin!(wait);
    tokio::select! {
        biased;
        result = &mut wait => panic!("bucket wait completed before shutdown: {result:?}"),
        () = std::future::ready(()) => {},
    }

    let shutdown_engine = engine.clone();
    let shutdown_started = Instant::now();
    let (wait_result, shutdown_result) = tokio::join!(wait, shutdown_engine.shutdown());
    assert!(shutdown_started.elapsed() < Duration::from_secs(5));
    assert_eq!(wait_result.unwrap_err().code, IpcErrorCode::ShuttingDown);
    let report = shutdown_result.unwrap();
    assert!(report.store_closed);
    assert!(report.lifecycle_drained);
    assert_eq!(report.abandoned_jobs, 0);
    assert_eq!(engine.argv_started_count(), 1);
    assert_eq!(engine.argv_process_cleanup_verified(), Some(true));
    assert_eq!(
        engine
            .command_status(CommandStatusParams {
                job_id: started.job_id,
            })
            .await
            .unwrap_err()
            .code,
        IpcErrorCode::ShuttingDown
    );
}

#[test]
fn embedded_wait_shutdown_child() {
    if std::env::var_os("TC_EMBEDDED_WAIT_CHILD").is_some() {
        std::thread::sleep(Duration::from_secs(30));
    }
}
