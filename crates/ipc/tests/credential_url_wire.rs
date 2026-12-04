use serde::Deserialize;
use serde_json::json;
use terminal_commander_core::JobId;
use terminal_commander_ipc::protocol::{CredentialUrlOp, CredentialUrlParams, IpcRequest};

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum LegacyOp {
    Open,
    Declined,
    Abandon,
    Accepted,
}

#[test]
fn credential_url_preserves_the_legacy_operation_names() {
    let job_id = JobId::new();
    for (op, legacy) in [
        (CredentialUrlOp::Open, "open"),
        (CredentialUrlOp::Declined, "declined"),
        (CredentialUrlOp::Abandon, "abandon"),
        (CredentialUrlOp::Accepted, "accepted"),
    ] {
        let expected = json!({
            "method": "credential_url",
            "params": {"job_id": job_id, "op": legacy},
        });
        let request = IpcRequest::CredentialUrl(CredentialUrlParams {
            job_id,
            op: op.clone(),
        });
        assert_eq!(serde_json::to_value(request).unwrap(), expected);
        assert!(serde_json::from_value::<LegacyOp>(expected["params"]["op"].clone()).is_ok());
        assert!(matches!(
            serde_json::from_value::<IpcRequest>(expected).unwrap(),
            IpcRequest::CredentialUrl(CredentialUrlParams { op: decoded, .. }) if decoded == op
        ));
    }
}

#[test]
fn conditional_credential_url_abandon_is_a_distinct_non_replayable_operation() {
    let job_id = JobId::new();
    let op = CredentialUrlOp::AbandonIfCurrent {
        elicitation_id: "fixture-page".into(),
    };
    let request = IpcRequest::CredentialUrl(CredentialUrlParams {
        job_id,
        op: op.clone(),
    });
    assert!(!request.is_idempotent());
    let mut wire = serde_json::to_value(request).unwrap();
    assert_eq!(
        wire,
        json!({
            "method": "credential_url",
            "params": {
                "job_id": job_id,
                "op": {"abandon_if_current": {"elicitation_id": "fixture-page"}},
            },
        })
    );
    assert!(serde_json::from_value::<LegacyOp>(wire["params"]["op"].clone()).is_err());
    assert!(matches!(
        serde_json::from_value::<IpcRequest>(wire.clone()).unwrap(),
        IpcRequest::CredentialUrl(CredentialUrlParams { op: decoded, .. }) if decoded == op
    ));
    wire["params"]["op"]["abandon_if_current"] = json!({});
    assert!(serde_json::from_value::<IpcRequest>(wire).is_err());
}
