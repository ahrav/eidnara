//! The wire shape matches JSON `HistorySummarizerProducer` sends and parses.

// ModelExecution conformance drives a LocalEmbeddings primary, which ships for the supported platforms alone.
#![cfg(target_os = "linux")]
mod support;

use std::sync::Arc;
use std::{ffi::OsString, time::Duration};

use host_runtime::CancellationToken;
use host_runtime::model_execution::aws_source::AwsProfileSource;
use host_runtime::model_execution::backend::{
    BackendFuture, BackendRequest, BackendTerminal, EventSink, FinishReason, Harness,
    HarnessDispatchBackend, LlmExecutionBackend,
};
use host_runtime::model_execution::protocol::{self, Request};
use host_runtime::model_execution::subprocess::EnvSnapshot;
use host_runtime::model_execution::{ModelExecutionComponent, config};
use host_runtime::{
    AddressDifference, BindOutcome, CompositeComponent, CredentialDifference, RouteHandle,
    RouteIdentity, RunnerQuestion,
};

use support::local_embeddings::REFUSED_SESSION;
use support::model_execution::{
    ScriptedBackend, call, drain_subscribe, open_model_execution_route, send_call, send_params,
    start_model_execution_host,
};

fn body(value: serde_json::Value) -> Vec<u8> {
    serde_json::to_vec(&value).expect("body serializes")
}

fn send_body(prompt: &str, system: Option<&str>) -> Vec<u8> {
    body(serde_json::json!({
        "method": "session.send",
        "params": send_params(prompt, system, "prov/model-a"),
    }))
}

fn mutate(text: &str, needle: &str, replacement: &str) -> Vec<u8> {
    assert!(
        text.contains(needle),
        "mutation needle vanished; the case would test an unmutated valid body: {needle}"
    );
    text.replace(needle, replacement).into_bytes()
}

#[test]
fn generation_carries_the_output_bound_alone() {
    let mut params = send_params("hello", None, "amazon-bedrock/profile-model");
    params["generation"] = serde_json::json!({"max_output_tokens":8192});
    let request = body(serde_json::json!({"method":"session.send","params":params}));
    let Request::Send(send) = protocol::parse_request(&request, false).unwrap() else {
        panic!("send");
    };
    assert_eq!(send.max_output_tokens, 8192);
    // `generation` is strict: a sender that asks for a temperature is refused, and so is any other unknown field.
    for generation in [
        serde_json::json!({"max_output_tokens":8192,"temperature":0.1}),
        serde_json::json!({"max_output_tokens":8192,"temperature":null}),
        serde_json::json!({"revision":2,"max_output_tokens":8192}),
    ] {
        params["generation"] = generation;
        assert!(
            protocol::parse_request(
                &body(serde_json::json!({"method":"session.send","params":params})),
                false
            )
            .is_err()
        );
    }
}

#[test]
fn each_valid_operation_decodes_its_exact_schema() {
    let request = protocol::parse_request(&send_body("hello", Some("guidance")), false)
        .expect("valid send decodes");
    let Request::Send(send) = request else {
        panic!("expected a send");
    };
    assert_eq!(send.prompt, "hello");
    assert_eq!(send.system.as_deref(), Some("guidance"));
    assert_eq!(send.provider, "prov");
    assert_eq!(send.model, "model-a");
    assert_eq!(send.max_output_tokens, 32_000);

    // A system text that opens with the plain-system directive is admitted whole: the adapter, not admission, removes the directive.
    let flagged = format!(
        "{}guidance",
        host_runtime::model_execution::backend::PLAIN_SYSTEM_DIRECTIVE
    );
    let request = protocol::parse_request(&send_body("hello", Some(&flagged)), false)
        .expect("a directive followed by text decodes");
    let Request::Send(send) = request else {
        panic!("expected a send");
    };
    assert_eq!(send.system.as_deref(), Some(flagged.as_str()));

    // Canonical model strings split at the first slash; remaining slashes belong to the model segment.
    let request = protocol::parse_request(
        &body(serde_json::json!({
            "method": "session.send",
            "params": send_params("p", None, "google/gemini/flash"),
        })),
        false,
    )
    .expect("multi-slash model decodes");
    let Request::Send(send) = request else {
        panic!("expected a send");
    };
    assert_eq!(send.provider, "google");
    assert_eq!(send.model, "gemini/flash");
    assert_eq!(send.system, None);

    assert_eq!(
        protocol::parse_request(
            &body(serde_json::json!({
                "method": "session.subscribe",
                "params": { "from": "start" },
            })),
            false,
        )
        .expect("subscribe decodes"),
        Request::Subscribe
    );
    assert_eq!(
        protocol::parse_request(
            &body(serde_json::json!({
                "method": "run.status",
                "params": { "run_id": "model_execution-abc-1" },
            })),
            false,
        )
        .expect("status decodes"),
        Request::Status {
            run_id: "model_execution-abc-1".to_owned()
        }
    );
    assert_eq!(
        protocol::parse_request(
            &body(serde_json::json!({
                "method": "run.cancel",
                "params": { "run_id": "model_execution-abc-1" },
            })),
            false,
        )
        .expect("cancel decodes"),
        Request::Cancel {
            run_id: "model_execution-abc-1".to_owned()
        }
    );
    // Because the session is the route identity, delete accepts empty params or no `params` field.
    assert_eq!(
        protocol::parse_request(
            &body(serde_json::json!({ "method": "session.delete", "params": {} })),
            false,
        )
        .expect("delete decodes"),
        Request::Delete
    );
    assert_eq!(
        protocol::parse_request(
            &body(serde_json::json!({ "method": "session.delete" })),
            false
        )
        .expect("delete without params decodes"),
        Request::Delete
    );
}

#[test]
fn every_malformed_shape_is_rejected_with_schema_violation() {
    let ok = send_body("p", None);
    let ok_text = String::from_utf8(ok.clone()).expect("utf8");
    let cases: Vec<(&str, Vec<u8>, bool)> = vec![
        ("binary body", ok.clone(), true),
        ("non-object root", b"\"session.send\"".to_vec(), false),
        ("array root", b"[]".to_vec(), false),
        ("truncated json", ok[..ok.len() - 2].to_vec(), false),
        (
            "trailing content",
            {
                let mut trailing = ok.clone();
                trailing.extend_from_slice(b" {}");
                trailing
            },
            false,
        ),
        (
            "duplicate method",
            b"{\"method\":\"session.delete\",\"method\":\"session.delete\"}".to_vec(),
            false,
        ),
        (
            "duplicate params",
            b"{\"method\":\"session.delete\",\"params\":{},\"params\":{}}".to_vec(),
            false,
        ),
        (
            "duplicate prompt",
            mutate(&ok_text, "\"prompt\":", "\"prompt\":\"x\",\"prompt\":"),
            false,
        ),
        (
            "unknown envelope field",
            mutate(&ok_text, "\"method\":", "\"junk\":1,\"method\":"),
            false,
        ),
        (
            "unknown params field",
            mutate(&ok_text, "\"prompt\":", "\"junk\":1,\"prompt\":"),
            false,
        ),
        (
            "unknown method",
            body(serde_json::json!({ "method": "session.list", "params": {} })),
            false,
        ),
        (
            "array params",
            body(serde_json::json!({ "method": "session.send", "params": [] })),
            false,
        ),
        (
            "missing params on send",
            body(serde_json::json!({ "method": "session.send" })),
            false,
        ),
        ("empty prompt", send_body("", None), false),
        ("empty system", send_body("p", Some("")), false),
        (
            "system of a directive alone",
            send_body(
                "p",
                Some(host_runtime::model_execution::backend::PLAIN_SYSTEM_DIRECTIVE),
            ),
            false,
        ),
        (
            "flat model string",
            mutate(
                &ok_text,
                "\"model\":{\"model\":\"model-a\",\"provider\":\"prov\"}",
                "\"model\":\"prov/model-a\"",
            ),
            false,
        ),
        (
            "provider with slash",
            mutate(&ok_text, "\"provider\":\"prov\"", "\"provider\":\"pr/ov\""),
            false,
        ),
        (
            "empty provider",
            mutate(&ok_text, "\"provider\":\"prov\"", "\"provider\":\"\""),
            false,
        ),
        // The harness passes the two fields as one argv token; a leading `-` makes the token resemble a child-parser flag.
        (
            "flag-shaped provider",
            mutate(
                &ok_text,
                "\"provider\":\"prov\"",
                "\"provider\":\"--config\"",
            ),
            false,
        ),
        (
            "flag-shaped model",
            mutate(&ok_text, "\"model\":\"model-a\"", "\"model\":\"-x\""),
            false,
        ),
        (
            "nonempty tools",
            mutate(&ok_text, "\"tools\":[]", "\"tools\":[{\"name\":\"x\"}]"),
            false,
        ),
        (
            "missing tools",
            mutate(&ok_text, ",\"tools\":[]", ""),
            false,
        ),
        (
            "zero max_output_tokens",
            mutate(
                &ok_text,
                "\"max_output_tokens\":32000",
                "\"max_output_tokens\":0",
            ),
            false,
        ),
        (
            "oversized max_output_tokens",
            mutate(
                &ok_text,
                "\"max_output_tokens\":32000",
                &format!(
                    "\"max_output_tokens\":{}",
                    config::MAX_OUTPUT_TOKENS_BOUND + 1
                ),
            ),
            false,
        ),
        (
            "missing generation",
            mutate(
                &ok_text,
                "\"generation\":{\"max_output_tokens\":32000},",
                "",
            ),
            false,
        ),
        (
            "subscribe from cursor",
            body(
                serde_json::json!({ "method": "session.subscribe", "params": { "from": "cursor:3" } }),
            ),
            false,
        ),
        (
            "subscribe without from",
            body(serde_json::json!({ "method": "session.subscribe", "params": {} })),
            false,
        ),
        (
            "status without run_id",
            body(serde_json::json!({ "method": "run.status", "params": {} })),
            false,
        ),
        (
            "empty run_id",
            body(serde_json::json!({ "method": "run.cancel", "params": { "run_id": "" } })),
            false,
        ),
        (
            "oversized run_id",
            body(serde_json::json!({
                "method": "run.status",
                "params": { "run_id": "r".repeat(protocol::MAX_RUN_ID_BYTES + 1) },
            })),
            false,
        ),
        (
            "delete with junk params",
            body(
                serde_json::json!({ "method": "session.delete", "params": { "session_id": "x" } }),
            ),
            false,
        ),
        (
            "over-depth body",
            body(serde_json::json!({
                "method": "session.subscribe",
                "params": { "from": {"a": {"b": {"c": {"d": {"e": {"f": "start"}}}}}} },
            })),
            false,
        ),
    ];
    for (case, bytes, binary) in cases {
        let error = protocol::parse_request(&bytes, binary).expect_err(case);
        assert_eq!(error.code, "schema_violation", "{case}: {}", error.message);
    }
}

#[test]
fn the_512kib_boundary_admits_exactly_and_rejects_one_byte_over() {
    let probe = send_body("p", None);
    let envelope = probe.len() - 1;
    let at_cap = send_body(&"p".repeat(config::MAX_SEND_BODY_BYTES - envelope), None);
    assert_eq!(at_cap.len(), config::MAX_SEND_BODY_BYTES);
    assert!(matches!(
        protocol::parse_request(&at_cap, false).expect("boundary body is admitted"),
        Request::Send(_)
    ));

    let over_cap = send_body(
        &"p".repeat(config::MAX_SEND_BODY_BYTES - envelope + 1),
        None,
    );
    assert_eq!(over_cap.len(), config::MAX_SEND_BODY_BYTES + 1);
    let error = protocol::parse_request(&over_cap, false).expect_err("one byte over is rejected");
    assert_eq!(error.code, "schema_violation");
    assert!(error.message.contains("512 KiB"), "{}", error.message);
}

#[test]
fn error_unit_stays_within_terminal_headroom_after_json_escaping() {
    use host_runtime::model_execution::backend::{BackendError, ErrorClass};
    use host_runtime::model_execution::supervisor::USAGE_META_HEADROOM_BYTES;
    use host_runtime::model_execution::usage::{MAX_TOKEN_COUNT, TokenUsage};

    let hostile = "\u{1}".repeat(4096);
    let run_id = "r".repeat(protocol::MAX_RUN_ID_BYTES);
    let expected = serde_json::json!({"input": MAX_TOKEN_COUNT / 3, "output": MAX_TOKEN_COUNT,
        "cache_read": MAX_TOKEN_COUNT / 3, "cache_write": MAX_TOKEN_COUNT / 3});
    let usage = TokenUsage::from_wire(&expected).unwrap();
    let error = BackendError {
        class: ErrorClass::Transient,
        message: hostile.clone(),
        retry_after_secs: Some(u64::MAX),
        provider_code: Some(hostile),
    };
    let unit = protocol::error_unit(&run_id, &error, protocol::ErrorScope::Model, Some(usage));
    let encoded: serde_json::Value = serde_json::from_slice(&unit).unwrap();
    assert_eq!(encoded.pointer("/unit/usage"), Some(&expected));
    let credential = protocol::error_unit(
        &run_id,
        &error,
        protocol::ErrorScope::CredentialSource,
        Some(usage),
    );
    let encoded: serde_json::Value = serde_json::from_slice(&credential).unwrap();
    assert!(encoded.pointer("/unit/usage").is_none());
    let started = protocol::run_started_unit(&run_id);
    let dispatch = protocol::harness_dispatch_unit(&run_id, Harness::OpenCode);
    let answering = protocol::answering_model_unit(
        &run_id,
        &"\u{1}".repeat(protocol::MAX_ANSWERING_MODEL_BYTES),
    );
    let reserved = unit.len().max(credential.len())
        + started.len()
        + dispatch.len()
        + answering.len()
        + USAGE_META_HEADROOM_BYTES;
    assert!(
        reserved <= config::TERMINAL_HEADROOM_BYTES,
        "reserved {reserved} bytes"
    );
}

#[tokio::test]
async fn health_reports_the_cached_source_observation_for_each_mode() {
    let fifos = tempfile::tempdir().expect("tempdir");
    let fifo = |name: &str| {
        let path = fifos.path().join(name);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("parent dir");
        rustix::fs::mknodat(
            rustix::fs::CWD,
            &path,
            rustix::fs::FileType::Fifo,
            rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR,
            0,
        )
        .expect("fifo");
        path
    };
    let source: AwsProfileSource = serde_json::from_value(serde_json::json!({
        "kind": "profile", "profile": "corp", "region": "us-east-1",
        "config_file": fifo(".aws/config"), "credentials_file": fifo(".aws/credentials"),
        "sso_cache_root": fifo(".aws/sso/cache"),
    }))
    .expect("selector");
    let row = EnvSnapshot::capture_from(vec![
        (OsString::from("AWS_ACCESS_KEY_ID"), OsString::from("AKIA")),
        (OsString::from("AWS_SECRET_ACCESS_KEY"), OsString::from("s")),
        (OsString::from("AWS_REGION"), OsString::from("us-east-1")),
    ])
    .expect("row");
    let block = |component: ModelExecutionComponent| async move {
        let report = tokio::time::timeout(Duration::from_secs(1), component.health())
            .await
            .expect("health completes with selector paths that block any blocking open");
        let metrics = report.metrics.expect("metrics");
        assert!(metrics["model_execution_state"].is_string());
        metrics["aws_credentials"].clone()
    };
    let backend = || Arc::clone(&ScriptedBackend::completing("out")) as Arc<_>;
    let state_root = support::model_execution::state_root;
    assert_eq!(
        block(ModelExecutionComponent::new(backend(), state_root())).await,
        serde_json::json!({"kind": "none", "state": "unknown", "consecutive_failures": 0})
    );
    assert_eq!(
        block(ModelExecutionComponent::new_with_credentials(
            backend(),
            row.clone(),
            None,
            state_root()
        ))
        .await,
        serde_json::json!({"kind": "environment", "state": "ready", "consecutive_failures": 0})
    );
    assert_eq!(
        block(ModelExecutionComponent::new_with_credentials(
            backend(),
            row,
            Some(source),
            state_root()
        ))
        .await,
        serde_json::json!({"kind": "profile", "state": "unknown", "consecutive_failures": 0}),
        "a selected profile outranks an environment row and stays unknown until observed"
    );
}

/// A backend of which the listed harnesses cannot run.
struct Unavailable(&'static [Harness]);

impl LlmExecutionBackend for Unavailable {
    fn execute(
        &self,
        _request: BackendRequest,
        _events: EventSink,
        _cancel: CancellationToken,
    ) -> BackendFuture {
        unreachable!("no run is admitted")
    }

    fn unavailable_reason(&self, harness: Harness) -> Option<&'static str> {
        self.0.contains(&harness).then_some("closure_incomplete")
    }
}

/// `model_execution_state` follows backend availability: `ready` while any harness can run, `unavailable` when none can.
#[tokio::test]
async fn health_reports_unavailable_when_no_harness_can_run() {
    let state = |harnesses: &'static [Harness]| async move {
        let component = ModelExecutionComponent::new(
            Arc::new(Unavailable(harnesses)),
            support::model_execution::state_root(),
        );
        let report = component.health().await;
        (
            report.status,
            report.metrics.expect("model_execution reports metrics")["model_execution_state"]
                .clone(),
        )
    };
    assert_eq!(
        state(&[]).await,
        (host_runtime::HealthStatus::Ok, "ready".into())
    );
    assert_eq!(
        state(&[Harness::Pi]).await,
        (host_runtime::HealthStatus::Ok, "ready".into()),
        "one runnable harness keeps ModelExecution ready"
    );
    assert_eq!(
        state(&[Harness::OpenCode, Harness::Pi]).await,
        (host_runtime::HealthStatus::Degraded, "unavailable".into())
    );
}

/// Each health round asks for what a backend knows, through the dispatch as well, and never the question that reads a
/// whole closure.
#[tokio::test]
async fn health_does_not_have_a_closure_read() {
    struct Standing;
    impl LlmExecutionBackend for Standing {
        fn execute(
            &self,
            _request: BackendRequest,
            _events: EventSink,
            _cancel: CancellationToken,
        ) -> BackendFuture {
            unreachable!("health never executes a run")
        }
        fn unavailable_reason(&self, _harness: Harness) -> Option<&'static str> {
            Some("closure_incomplete")
        }
        fn standing_reason(&self, _harness: Harness) -> Option<&'static str> {
            None
        }
    }
    let component = ModelExecutionComponent::new(
        Arc::new(HarnessDispatchBackend::new(
            Arc::new(Standing),
            Arc::new(Unavailable(&[Harness::Pi])),
        )),
        support::model_execution::state_root(),
    );
    let report = component.health().await;
    assert_eq!(report.status, host_runtime::HealthStatus::Ok);
    assert_eq!(
        report.metrics.expect("model_execution reports metrics")["model_execution_state"],
        "ready"
    );
}

/// A probe that outlasts the budget reads as unavailable for its own harness and leaves the other's answer standing.
/// The clock is real, so the case takes the budget's five seconds.
#[tokio::test]
async fn health_stays_ready_while_the_closure_of_one_harness_still_opens() {
    struct Opening {
        held: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
    }
    impl LlmExecutionBackend for Opening {
        fn execute(
            &self,
            _request: BackendRequest,
            _events: EventSink,
            _cancel: CancellationToken,
        ) -> BackendFuture {
            unreachable!("health never executes a run")
        }
        fn unavailable_reason(&self, harness: Harness) -> Option<&'static str> {
            if harness == Harness::Pi {
                // Ends when the test drops the sender.
                let _ = self.held.lock().expect("held").recv();
            }
            None
        }
    }
    let (release, held) = std::sync::mpsc::channel();
    let component = ModelExecutionComponent::new(
        Arc::new(Opening {
            held: std::sync::Mutex::new(held),
        }),
        support::model_execution::state_root(),
    );
    let report = component.health().await;
    drop(release);
    assert_eq!(report.status, host_runtime::HealthStatus::Ok);
    assert_eq!(
        report.metrics.expect("model_execution reports metrics")["model_execution_state"],
        "ready"
    );
}

#[tokio::test]
async fn health_counts_an_attached_profile_owner_as_a_runnable_credential() {
    use host_runtime::model_execution::aws_profile::{GraphIdentity, RootIdentity};
    use host_runtime::model_execution::aws_refresh::{
        Refresh, RefreshFuture, RefreshRequest, SourceError, SourceOwner, SystemClock,
    };
    use host_runtime::model_execution::aws_transaction::{
        RenewalEvidence, TransactionFailure, TransactionOutcome,
    };
    use host_runtime::model_execution::source_health::{
        SourceHealthCell, SourceKind, SourceObservation,
    };

    struct NeverRefreshed;
    impl Refresh for NeverRefreshed {
        fn refresh(&self, _: RefreshRequest, _: CancellationToken) -> RefreshFuture {
            unreachable!("health never refreshes the source")
        }
    }
    let source: AwsProfileSource = serde_json::from_value(serde_json::json!({
        "kind": "profile", "profile": "corp", "region": "us-east-1",
        "config_file": "/home/u/.aws/config", "credentials_file": "/home/u/.aws/credentials",
        "sso_cache_root": "/home/u/.aws/sso/cache",
    }))
    .expect("selector");
    let identity = GraphIdentity {
        profile: "corp".into(),
        region: "us-east-1".into(),
        roles: Vec::new(),
        root: RootIdentity::Static {
            profile: "base".into(),
            access_key_id: "AKIA".into(),
            secret_sha256: [0; 32],
        },
    };
    let profile_only = || {
        ModelExecutionComponent::new_with_credentials(
            Arc::clone(&ScriptedBackend::completing("out")) as Arc<_>,
            EnvSnapshot::capture_from(Vec::new()).expect("empty snapshot"),
            Some(source.clone()),
            support::model_execution::state_root(),
        )
    };
    let state = |component: ModelExecutionComponent| async move {
        let report = component.health().await;
        (
            report.status,
            report.metrics.expect("model_execution reports metrics")["model_execution_state"]
                .clone(),
        )
    };
    assert_eq!(
        state(profile_only()).await,
        (host_runtime::HealthStatus::Degraded, "unavailable".into()),
        "a profile selection without an attached owner has no runnable credential"
    );
    let health = SourceHealthCell::new(SourceObservation::unknown(SourceKind::Profile));
    let owner = SourceOwner::new(NeverRefreshed, SystemClock, identity.clone(), health);
    assert_eq!(
        state(profile_only().with_source_owner(Some(owner))).await,
        (host_runtime::HealthStatus::Ok, "ready".into()),
        "the attached owner answers Bedrock for both harnesses"
    );

    struct Unproven;
    impl Refresh for Unproven {
        fn refresh(&self, _: RefreshRequest, _: CancellationToken) -> RefreshFuture {
            Box::pin(async {
                TransactionOutcome {
                    identity: None,
                    row: None,
                    successor: None,
                    observation: None,
                    renewal: RenewalEvidence::Unknown,
                    lost_succession: false,
                    record_retained: false,
                    failure: Some(TransactionFailure::CleanupUnproven),
                }
            })
        }
    }
    let health = SourceHealthCell::new(SourceObservation::unknown(SourceKind::Profile));
    let owner = SourceOwner::new(Unproven, SystemClock, identity, health);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    assert_eq!(
        owner
            .acquire(deadline, &CancellationToken::new())
            .await
            .err(),
        Some(SourceError::Invalid),
        "an unproven helper cleanup latches the owner invalid"
    );
    assert_eq!(
        state(profile_only().with_source_owner(Some(owner))).await,
        (host_runtime::HealthStatus::Degraded, "unavailable".into()),
        "an invalid owner on a profile-only host leaves no runnable credential"
    );
}

#[tokio::test]
async fn bind_requires_absolute_root_nonempty_session_and_supported_harness() {
    let component = ModelExecutionComponent::new(
        ScriptedBackend::completing("out"),
        support::model_execution::state_root(),
    );
    let identity = |root: &str, harness: &str, session: &str| RouteIdentity {
        project_root: root.into(),
        harness: harness.to_owned(),
        session: session.to_owned(),
        principal: None,
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: std::collections::BTreeMap::new(),
        provider_addresses: Default::default(),
    };
    let route = |channel| RouteHandle { channel, epoch: 1 };
    let rejects = [
        ("relative root", identity("relative/path", "opencode", "s1")),
        ("empty root", identity("", "pi", "s1")),
        ("empty session", identity("/root", "opencode", "")),
        ("unsupported harness", identity("/root", "codex", "s1")),
        ("empty harness", identity("/root", "", "s1")),
    ];
    for (index, (case, identity)) in rejects.into_iter().enumerate() {
        let outcome = component.bind(route(index as u16), identity).await;
        let BindOutcome::Reject { code, .. } = outcome else {
            panic!("{case} must reject");
        };
        assert_eq!(code, "invalid_identity", "{case}");
    }
    for (index, harness) in ["opencode", "pi"].into_iter().enumerate() {
        let outcome = component
            .bind(route(100 + index as u16), identity("/root", harness, "s1"))
            .await;
        assert!(
            matches!(outcome, BindOutcome::Accept),
            "{harness} must bind"
        );
    }
}

#[test]
fn harness_vocabulary_is_closed() {
    assert_eq!(Harness::parse("opencode"), Some(Harness::OpenCode));
    assert_eq!(Harness::parse("pi"), Some(Harness::Pi));
    for alias in ["OpenCode", "PI", "opencode ", "codex", ""] {
        assert_eq!(Harness::parse(alias), None, "{alias:?} must not parse");
    }
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&protocol::harness_dispatch_unit(
            "model_execution-run-1",
            Harness::Pi,
        ))
        .expect("dispatch unit JSON"),
        serde_json::json!({
            "kind": "control",
            "unit": {
                "type": "harness_dispatch",
                "run_id": "model_execution-run-1",
                "harness": "pi",
            },
        })
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&protocol::answering_model_unit(
            "model_execution-run-1",
            "prov-model-1",
        ))
        .expect("answering model unit JSON"),
        serde_json::json!({
            "kind": "control",
            "unit": {
                "type": "answering_model",
                "run_id": "model_execution-run-1",
                "model": "prov-model-1",
            },
        })
    );
}

#[tokio::test]
async fn credential_snapshot_must_match_before_backend_spawn() {
    let env = EnvSnapshot::capture_from(vec![(
        OsString::from("ANTHROPIC_API_KEY"),
        OsString::from("frozen-secret"),
    )])
    .expect("credential snapshot");
    let backend = ScriptedBackend::completing("out");
    let component = ModelExecutionComponent::new_with_credentials(
        Arc::clone(&backend) as Arc<_>,
        env.clone(),
        None,
        support::model_execution::state_root(),
    );
    let host = start_model_execution_host(component).await;
    let mut client = host.client().await;

    let (bad_ch, bad_ep) = open_model_execution_route(&mut client, "opencode", "bad").await;
    let rejected = call(
        &mut client,
        bad_ch,
        bad_ep,
        "session.send",
        send_params("prompt", None, "anthropic/model"),
    )
    .await;
    assert_eq!(rejected.ty, support::raw_client::TY_ERROR);
    assert_eq!(rejected.error_code(), "credential_unavailable");
    assert_eq!(rejected.json()["message"], "credential_snapshot_mismatch");
    assert_eq!(backend.starts(), 0, "mismatch must precede backend spawn");

    let key: [u8; 32] = host.info.key.clone().try_into().expect("32-byte key");
    let fingerprint = env
        .source_claim(&key, "opencode", "anthropic", None)
        .expect("fingerprint");
    let route_with = |claim: String| {
        serde_json::Map::from_iter([("anthropic".to_owned(), serde_json::Value::String(claim))])
    };

    let other_claim = EnvSnapshot::capture_from(vec![(
        OsString::from("ANTHROPIC_API_KEY"),
        OsString::from("another-secret"),
    )])
    .expect("credential snapshot")
    .source_claim(&key, "opencode", "anthropic", None)
    .expect("fingerprint");
    // The second is the claim of a session whose harness calls the provider elsewhere.
    for (session, claim) in [("other", other_claim), ("moved", "0".repeat(64))] {
        let (other_ch, other_ep) = client
            .route_open_target_with_fingerprints(
                "management_surface",
                "model_execution",
                support::model_execution::ROOT,
                "opencode",
                session,
                route_with(claim),
            )
            .await
            .expect("a route with another key opens");
        let refused = call(
            &mut client,
            other_ch,
            other_ep,
            "session.send",
            send_params("prompt", None, "anthropic/model"),
        )
        .await;
        assert_eq!(refused.error_code(), "credential_unavailable", "{session}");
        let reason = &refused.json()["message"];
        assert_eq!(reason, "credential_snapshot_mismatch", "{session}");
        assert_eq!(backend.starts(), 0, "{session} must reach no backend");
    }

    let (good_ch, good_ep) = client
        .route_open_target_with_fingerprints(
            "management_surface",
            "model_execution",
            support::model_execution::ROOT,
            "opencode",
            "good",
            route_with(fingerprint),
        )
        .await
        .expect("credential-bound route");
    // The host has no row for the other provider.
    let refused = call(
        &mut client,
        good_ch,
        good_ep,
        "session.send",
        send_params("prompt", None, "openai/model"),
    )
    .await;
    assert_eq!(refused.error_code(), "credential_unavailable");
    assert_eq!(backend.starts(), 0);
    let accepted = call(
        &mut client,
        good_ch,
        good_ep,
        "session.send",
        send_params("prompt", None, "anthropic/model"),
    )
    .await;
    assert_eq!(accepted.ty, support::raw_client::TY_RESPONSE);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(1);
    while backend.starts() == 0 && tokio::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(backend.starts(), 1);
    drop(client);
    host.shutdown().await.expect("host shutdown");
}

/// The answer to a route names each provider whose credentials are not the same on both sides, on the route that a
/// harness opens first and with no model call. An empty object says that they were compared and are the same; no
/// member says that nothing was compared.
#[tokio::test]
async fn a_route_answer_names_the_providers_whose_credentials_differ() {
    let keys = |names: &[&str]| {
        EnvSnapshot::capture_from(
            names
                .iter()
                .map(|name| (OsString::from(name), OsString::from("frozen-secret"))),
        )
        .expect("credential snapshot")
    };
    let held = keys(&["ANTHROPIC_API_KEY", "OPENAI_API_KEY"]);
    let component = |env: Option<EnvSnapshot>| {
        let backend = ScriptedBackend::completing("out") as Arc<_>;
        let state_root = support::model_execution::state_root();
        match env {
            Some(env) => {
                ModelExecutionComponent::new_with_credentials(backend, env, None, state_root)
            }
            None => ModelExecutionComponent::new(backend, state_root),
        }
    };
    // The harness, whether the daemon has credentials, what the route claims, and what the answer says.
    let (own, other) = (Some(true), Some(false));
    let cases = [
        ("pi", true, [own, None, own], Some(serde_json::json!({}))),
        (
            "opencode",
            true,
            [other, own, None],
            Some(serde_json::json!({
                "anthropic": "differs", "google": "absent_on_host", "openai": "absent_on_route",
            })),
        ),
        (
            "opencode",
            true,
            [None; 3],
            Some(serde_json::json!({
                "anthropic": "absent_on_route", "openai": "absent_on_route",
            })),
        ),
        (
            "pi",
            false,
            [own, None, None],
            Some(serde_json::json!({"anthropic": "absent_on_host"})),
        ),
        ("pi", false, [None; 3], Some(serde_json::json!({}))),
        ("cli", true, [None; 3], None),
    ];
    for (index, (harness, credentialed, claimed, expected)) in cases.into_iter().enumerate() {
        let host = start_model_execution_host(component(credentialed.then(|| held.clone()))).await;
        let mut client = host.client().await;
        let key: [u8; 32] = host.info.key.clone().try_into().expect("32-byte key");
        let presenter = keys(&["ANTHROPIC_API_KEY", "GEMINI_API_KEY", "OPENAI_API_KEY"]);
        let claims = ["anthropic", "google", "openai"]
            .into_iter()
            .zip(claimed)
            .filter_map(|(provider, own)| {
                let claim = if own? {
                    presenter
                        .source_claim(&key, harness, provider, None)
                        .expect("fingerprint")
                } else {
                    "0".repeat(64)
                };
                Some((provider.to_owned(), serde_json::Value::String(claim)))
            })
            .collect();
        let answer = client
            .route_open_answer(
                "tool_provider",
                "context",
                support::model_execution::ROOT,
                harness,
                "first",
                claims,
            )
            .await
            .expect("the route binds whatever its credentials are");
        assert_eq!(
            answer.get("credential_differences"),
            expected.as_ref(),
            "case {index}"
        );
        drop(client);
        host.shutdown().await.expect("host shutdown");
    }
}

/// A host without a credential for a provider goes by the first claim that a route of each harness makes for it. A route
/// that claims the same is told that the host has none; any other claim differs, as from a host that has one. A route
/// that claims none sets nothing, and neither does one whose harness calls the provider elsewhere: it always differs.
#[tokio::test]
async fn a_host_without_a_credential_tells_two_claims_of_one_harness_apart() {
    let held = EnvSnapshot::capture_from([(
        OsString::from("OPENAI_API_KEY"),
        OsString::from("frozen-secret"),
    )])
    .expect("credential snapshot");
    let backend = || ScriptedBackend::completing("out") as Arc<dyn LlmExecutionBackend>;
    let state_root = support::model_execution::state_root;
    let (absent, differs) = (Some("absent_on_host"), Some("differs"));
    for (host_has, component) in [
        (
            "nothing",
            ModelExecutionComponent::new(backend(), state_root()),
        ),
        (
            "a key for another provider",
            ModelExecutionComponent::new_with_credentials(backend(), held, None, state_root()),
        ),
    ] {
        let host = start_model_execution_host(component).await;
        let mut client = host.client().await;
        // What each route claims for the provider, in their order, and what it is told.
        for (index, (harness, claimed, expected)) in [
            ("pi", Some("0"), differs),
            ("pi", Some("1"), absent),
            ("pi", Some("0"), differs),
            ("pi", Some("2"), differs),
            ("pi", None, None),
            ("pi", Some("1"), absent),
            ("opencode", None, None),
            ("opencode", Some("2"), absent),
            ("opencode", Some("1"), differs),
        ]
        .into_iter()
        .enumerate()
        {
            let claims = claimed.map(|digit| ("anthropic".to_owned(), digit.repeat(64).into()));
            let answer = client
                .route_open_answer(
                    "tool_provider",
                    "context",
                    support::model_execution::ROOT,
                    harness,
                    &format!("session-{index}"),
                    claims.into_iter().collect(),
                )
                .await
                .expect("the route binds whatever its credentials are");
            assert_eq!(
                answer["credential_differences"]["anthropic"].as_str(),
                expected,
                "the host has {host_has}, route {index}"
            );
        }
        drop(client);
        host.shutdown().await.expect("host shutdown");
    }
}

/// The host of an end-to-end test takes the claim of a harness that calls the test's peer for its own where it has a
/// credential, and for a first one where it has none. A route that states an address beside it says where the harness calls
/// the provider, and gets no call as on any other host.
#[tokio::test]
async fn a_host_for_tests_takes_the_claim_of_a_harness_that_calls_elsewhere() {
    let held = EnvSnapshot::capture_from([(
        OsString::from("ANTHROPIC_API_KEY"),
        OsString::from("frozen-secret"),
    )])
    .expect("credential snapshot");
    let backend = ScriptedBackend::completing("out");
    let component = ModelExecutionComponent::new_with_credentials(
        Arc::clone(&backend) as Arc<_>,
        held,
        None,
        support::model_execution::state_root(),
    );
    let host = start_model_execution_host(component.taking_moved_claims()).await;
    let mut client = host.client().await;
    let claims =
        |provider: &str| serde_json::Map::from_iter([(provider.to_owned(), "0".repeat(64).into())]);
    for (provider, expected) in [
        ("anthropic", serde_json::json!({})),
        (
            "openai",
            serde_json::json!({"anthropic": "absent_on_route", "openai": "absent_on_host"}),
        ),
    ] {
        let answer = client
            .route_open_answer(
                "tool_provider",
                "context",
                support::model_execution::ROOT,
                "pi",
                provider,
                claims(provider),
            )
            .await
            .expect("the route binds whatever its credentials are");
        assert_eq!(answer["credential_differences"], expected, "{provider}");
    }
    let (channel, epoch) = client
        .route_open_target_with_fingerprints(
            "management_surface",
            "model_execution",
            support::model_execution::ROOT,
            "pi",
            "sends",
            claims("anthropic"),
        )
        .await
        .expect("the route opens");
    let accepted = call(
        &mut client,
        channel,
        epoch,
        "session.send",
        send_params("prompt", None, "anthropic/model"),
    )
    .await;
    assert_eq!(accepted.ty, support::raw_client::TY_RESPONSE);
    let zeros = serde_json::json!({"anthropic": "0".repeat(64)});
    let elsewhere = serde_json::json!({"anthropic": GATEWAY});
    let (channel, epoch) = runs_route(&mut client, ("pi", "states"), &zeros, elsewhere).await;
    let send = send_params("prompt", None, "anthropic/model");
    let refused = call(&mut client, channel, epoch, "session.send", send).await;
    assert_eq!(refused.error_code(), "credential_unavailable");
    assert_eq!(refused.json()["message"], "provider_address_mismatch");
    drop(client);
    host.shutdown().await.expect("host shutdown");
}

/// A route that was refused leaves the place of the first claim to the next one.
#[tokio::test]
async fn a_refused_route_sets_no_first_claim() {
    let backend = ScriptedBackend::completing("out") as Arc<dyn LlmExecutionBackend>;
    let state_root = support::model_execution::state_root();
    let host = start_model_execution_host(ModelExecutionComponent::new(backend, state_root)).await;
    let mut client = host.client().await;
    for (session, claimed, expected) in [
        (REFUSED_SESSION, "1", Err("bind_rejected")),
        ("second", "2", Ok(Some("absent_on_host"))),
        ("third", "1", Ok(Some("differs"))),
    ] {
        let claim = ("anthropic".to_owned(), claimed.repeat(64).into());
        let answer = client
            .route_open_answer(
                "tool_provider",
                "context",
                support::model_execution::ROOT,
                "pi",
                session,
                [claim].into_iter().collect(),
            )
            .await;
        let told = answer
            .as_ref()
            .map(|answer| answer["credential_differences"]["anthropic"].as_str())
            .map_err(String::as_str);
        assert_eq!(told, expected, "{session}");
    }
    drop(client);
    host.shutdown().await.expect("host shutdown");
}

/// A route of `harness` to the `context` module that claims `claims` and states `addresses`, and what its answer says of
/// each: `credential_differences` and `address_differences`, `null` where the answer has no such member.
async fn compared(
    client: &mut support::raw_client::RawClient,
    (harness, session): (&str, &str),
    claims: serde_json::Value,
    addresses: serde_json::Value,
) -> [serde_json::Value; 2] {
    let identity = serde_json::json!({
        "project_root": support::model_execution::ROOT,
        "harness": harness,
        "session": session,
        "credential_fingerprints": claims,
        "provider_addresses": addresses,
    });
    let answer = client
        .route_open_identity("tool_provider", "context", &identity)
        .await
        .expect("the route binds whatever it shows");
    ["credential_differences", "address_differences"].map(|member| answer[member].clone())
}

fn anthropic_key(value: &str) -> EnvSnapshot {
    EnvSnapshot::capture_from([(OsString::from("ANTHROPIC_API_KEY"), OsString::from(value))])
        .expect("credential snapshot")
}

const GATEWAY: &str = "https://gw.corp/v1";

/// The host keeps the first entry that comes under its own claim, for each harness by itself, and compares each later
/// route with it. A route under another claim, or without an entry, leaves the place free.
#[tokio::test]
async fn a_route_answer_names_the_providers_whose_addresses_differ() {
    let held = anthropic_key("frozen-secret");
    let component = ModelExecutionComponent::new_with_credentials(
        ScriptedBackend::completing("out") as Arc<_>,
        held.clone(),
        None,
        support::model_execution::state_root(),
    );
    let host = start_model_execution_host(component).await;
    let mut client = host.client().await;
    let key: [u8; 32] = host.info.key.clone().try_into().expect("32-byte key");
    let claim = |env: &EnvSnapshot, harness: &str| {
        let claim = env.source_claim(&key, harness, "anthropic", None);
        Some(claim.expect("fingerprint"))
    };
    let own = claim(&held, "pi");
    let another = claim(&anthropic_key("another-secret"), "pi");
    let moved = Some("0".repeat(64));
    let (absent, differs) = (Some("absent_on_route"), Some("differs"));
    // The harness, what the route claims and states for the provider, and the word for its address.
    for (index, (harness, claimed, stated, expected)) in [
        ("pi", &own, None, absent),
        ("pi", &another, Some("not_moved"), None),
        ("pi", &moved, Some("http://127.0.0.1:1"), None),
        ("pi", &None, Some("http://127.0.0.1:2"), None),
        ("pi", &own, Some(GATEWAY), None),
        ("pi", &own, Some("not_moved"), differs),
        ("pi", &own, Some("https://gw.corp/v1/"), differs),
        ("pi", &own, Some(GATEWAY), None),
        ("pi", &own, None, absent),
        ("pi", &another, Some("not_moved"), differs),
        ("pi", &another, Some(GATEWAY), None),
        (
            "opencode",
            &claim(&held, "opencode"),
            Some("not_moved"),
            None,
        ),
        ("opencode", &None, Some(GATEWAY), differs),
    ]
    .into_iter()
    .enumerate()
    {
        let claims = claimed.as_ref().map(|claim| ("anthropic", claim));
        // The host keeps nothing for the other three, so these entries have no word.
        let mut addresses = serde_json::json!({
            "amazon-bedrock": "not_moved", "google": GATEWAY, "openai": "not_moved",
        });
        if let Some(stated) = stated {
            addresses["anthropic"] = stated.into();
        }
        let route = (harness, &*format!("session-{index}"));
        let claims = serde_json::json!(std::collections::BTreeMap::from_iter(claims));
        let [_, told] = compared(&mut client, route, claims, addresses).await;
        let expected = expected.map(|word| ("anthropic", word));
        let expected = serde_json::json!(std::collections::BTreeMap::from_iter(expected));
        assert_eq!(told, expected, "route {index}");
    }
    let every = serde_json::json!({
        "amazon-bedrock": "absent_on_route", "anthropic": "absent_on_route",
        "google": "absent_on_route", "openai": "absent_on_route",
    });
    let nothing = || serde_json::json!({});
    let [_, told] = compared(&mut client, ("pi", "silent"), nothing(), nothing()).await;
    assert_eq!(told, every);
    let told = compared(&mut client, ("cli", "other"), nothing(), nothing()).await;
    assert_eq!(told, [serde_json::Value::Null, serde_json::Value::Null]);
    drop(client);
    host.shutdown().await.expect("host shutdown");
}

/// Where the host holds no credential, the first claim stands in the place of its own, and the first entry under that
/// claim is the one that is kept, on whichever of its routes it comes.
#[tokio::test]
async fn a_host_without_a_credential_keeps_the_address_of_the_first_claim() {
    let backend = || ScriptedBackend::completing("out") as Arc<dyn LlmExecutionBackend>;
    let state_root = support::model_execution::state_root;
    let openai = EnvSnapshot::capture_from([(
        OsString::from("OPENAI_API_KEY"),
        OsString::from("frozen-secret"),
    )])
    .expect("credential snapshot");
    for component in [
        ModelExecutionComponent::new(backend(), state_root()),
        ModelExecutionComponent::new_with_credentials(backend(), openai, None, state_root()),
    ] {
        let host = start_model_execution_host(component).await;
        let mut client = host.client().await;
        // What each route claims and states, and the words for its credential and its address.
        for (index, (claimed, stated, expected)) in [
            (Some("0"), Some(GATEWAY), [Some("differs"), None]),
            (None, Some(GATEWAY), [None, None]),
            (
                Some("1"),
                None,
                [Some("absent_on_host"), Some("absent_on_route")],
            ),
            (Some("2"), Some(GATEWAY), [Some("differs"), None]),
            (Some("1"), Some("not_moved"), [Some("absent_on_host"), None]),
            (Some("2"), Some(GATEWAY), [Some("differs"), Some("differs")]),
            (
                Some("1"),
                Some(GATEWAY),
                [Some("absent_on_host"), Some("differs")],
            ),
            (Some("1"), Some("not_moved"), [Some("absent_on_host"), None]),
        ]
        .into_iter()
        .enumerate()
        {
            let member = |value: Option<String>| {
                let member = value.map(|value| ("anthropic", value));
                serde_json::json!(std::collections::BTreeMap::from_iter(member))
            };
            let told = compared(
                &mut client,
                ("pi", &format!("session-{index}")),
                member(claimed.map(|digit| digit.repeat(64))),
                member(stated.map(str::to_owned)),
            )
            .await;
            let words = told.each_ref().map(|words| words["anthropic"].as_str());
            assert_eq!(words, expected, "route {index}");
        }
        drop(client);
        host.shutdown().await.expect("host shutdown");
    }
}

/// A route that was refused leaves the place of the kept entry to the next one.
#[tokio::test]
async fn a_refused_route_keeps_no_address() {
    let backend = ScriptedBackend::completing("out") as Arc<dyn LlmExecutionBackend>;
    let state_root = support::model_execution::state_root();
    let host = start_model_execution_host(ModelExecutionComponent::new(backend, state_root)).await;
    let mut client = host.client().await;
    let identity = |session: &str, stated: &str| {
        serde_json::json!({
            "project_root": support::model_execution::ROOT, "harness": "pi", "session": session,
            "credential_fingerprints": {"anthropic": "1".repeat(64)},
            "provider_addresses": {"anthropic": stated},
        })
    };
    for (session, stated, expected) in [
        (REFUSED_SESSION, GATEWAY, Err("bind_rejected")),
        ("second", "not_moved", Ok(None)),
        ("third", GATEWAY, Ok(Some("differs"))),
    ] {
        let answer = client
            .route_open_identity("tool_provider", "context", &identity(session, stated))
            .await;
        let told = answer
            .as_ref()
            .map(|answer| answer["address_differences"]["anthropic"].as_str())
            .map_err(String::as_str);
        assert_eq!(told, expected, "{session}");
    }
    drop(client);
    host.shutdown().await.expect("host shutdown");
}

/// An identity of Pi for a component that no host runs. `claim` and `stated` are what it shows of Anthropic.
fn pi_identity(claim: String, stated: Option<String>) -> RouteIdentity {
    let stated = stated.map(|stated| ("anthropic".to_owned(), stated));
    RouteIdentity {
        project_root: support::model_execution::ROOT.into(),
        harness: "pi".to_owned(),
        session: "first".to_owned(),
        principal: None,
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: [("anthropic".to_owned(), claim)].into(),
        provider_addresses: stated.into_iter().collect(),
    }
}

/// What a component says of the credential and of the address that a route shows of Anthropic.
type Words = (Option<CredentialDifference>, Option<AddressDifference>);

fn words(component: &ModelExecutionComponent, identity: &RouteIdentity) -> Words {
    let found = component.route_differences(identity).expect("compared");
    (
        found.credentials.get("anthropic").copied(),
        found.addresses.get("anthropic").copied(),
    )
}

/// First routes that open at once, each with an entry of its own: one of them has its claim and its entry kept, and never
/// one the claim and another the entry. That holds where the host has the credential, and where the first claim stands in
/// its place. The rounds sample the schedules that the machine has: with two routes in place of eight they missed a host
/// with a lock for each.
#[test]
fn of_first_routes_at_once_one_alone_has_its_address_kept() {
    const ROUTES: usize = 8;
    let key = [7; 32];
    let held = anthropic_key("frozen-secret");
    let own = held
        .source_claim(&key, "pi", "anthropic", None)
        .expect("fingerprint");
    let differs = Some(AddressDifference::Differs);
    for (env, kept, other) in [
        (Some(held), (None, None), (None, differs)),
        (
            None,
            (Some(CredentialDifference::AbsentOnHost), None),
            (Some(CredentialDifference::Differs), differs),
        ),
    ] {
        let routes: [RouteIdentity; ROUTES] = std::array::from_fn(|at| {
            let claim = match &env {
                Some(_) => own.clone(),
                None => format!("{:064x}", at + 1),
            };
            pi_identity(claim, Some(format!("https://gw.corp/{at}")))
        });
        for round in 0..100 {
            let backend = ScriptedBackend::completing("out") as Arc<dyn LlmExecutionBackend>;
            let state_root = support::model_execution::state_root();
            let component = match env.clone() {
                Some(env) => {
                    ModelExecutionComponent::new_with_credentials(backend, env, None, state_root)
                }
                None => ModelExecutionComponent::new(backend, state_root),
            };
            component.install_connection_key(key, [0; 16]);
            let start = std::sync::Barrier::new(ROUTES);
            let told = std::thread::scope(|scope| {
                routes
                    .each_ref()
                    .map(|identity| {
                        scope.spawn(|| {
                            start.wait();
                            words(&component, identity)
                        })
                    })
                    .map(|route| route.join().expect("the comparison ends"))
            });
            let count = |wanted| told.iter().filter(|words| **words == wanted).count();
            assert_eq!(
                (count(kept), count(other)),
                (1, ROUTES - 1),
                "round {round}: {told:?}"
            );
            for (at, identity) in routes.iter().enumerate().rev() {
                assert_eq!(words(&component, identity), told[at], "round {round}, {at}");
            }
        }
    }
}

/// The host keeps an entry for as long as it runs, and not for as long as the route that brought it is open.
#[tokio::test]
async fn a_kept_address_outlives_its_route() {
    let backend = ScriptedBackend::completing("out") as Arc<dyn LlmExecutionBackend>;
    let component = ModelExecutionComponent::new(backend, support::model_execution::state_root());
    let stating = |stated: &str| pi_identity("1".repeat(64), Some(stated.to_owned()));
    let route = RouteHandle {
        channel: 1,
        epoch: 1,
    };
    let bound = component.bind(route, stating("not_moved")).await;
    assert!(matches!(bound, BindOutcome::Accept));
    let absent = Some(CredentialDifference::AbsentOnHost);
    assert_eq!(words(&component, &stating("not_moved")), (absent, None));
    component.route_gone(route).await;
    assert_eq!(
        words(&component, &stating(GATEWAY)),
        (absent, Some(AddressDifference::Differs))
    );
}

/// The health names what the host keeps for each harness and provider, an address by its scheme and host alone, and has no
/// such member while it keeps nothing.
#[tokio::test]
async fn the_health_shows_each_kept_address_without_its_path() {
    let backend = ScriptedBackend::completing("out") as Arc<dyn LlmExecutionBackend>;
    let component = ModelExecutionComponent::new(backend, support::model_execution::state_root());
    let shown = async || {
        let metrics = component.health().await.metrics.expect("metrics");
        metrics.get("provider_addresses").cloned()
    };
    words(&component, &pi_identity("1".repeat(64), None));
    assert_eq!(shown().await, None);
    words(
        &component,
        &pi_identity("1".repeat(64), Some(GATEWAY.to_owned())),
    );
    let mut opencode = pi_identity("1".repeat(64), Some("not_moved".to_owned()));
    opencode.harness = "opencode".to_owned();
    words(&component, &opencode);
    // A later route changes nothing of what is kept.
    words(
        &component,
        &pi_identity("1".repeat(64), Some("not_moved".to_owned())),
    );
    let expected = serde_json::json!({
        "opencode": {"anthropic": "not_moved"}, "pi": {"anthropic": "https://gw.corp"},
    });
    assert_eq!(shown().await, Some(expected));
}

/// A route of `harness` to the model runs that shows `claims` and `addresses`.
async fn runs_route(
    client: &mut support::raw_client::RawClient,
    (harness, session): (&str, &str),
    claims: &serde_json::Value,
    addresses: serde_json::Value,
) -> (u16, u32) {
    let identity = serde_json::json!({
        "project_root": support::model_execution::ROOT, "harness": harness, "session": session,
        "credential_fingerprints": claims,
        "provider_addresses": addresses,
    });
    let answer = client
        .route_open_identity("management_surface", "model_execution", &identity)
        .await
        .expect("the route binds whatever it shows");
    let handle = |member: &str| answer[member].as_u64().expect("a handle");
    (
        u16::try_from(handle("route_channel")).expect("a channel"),
        u32::try_from(handle("route_epoch")).expect("an epoch"),
    )
}

/// The host makes a model call only where the route's claim for the provider is its own, and the route's entry for it is
/// `not_moved` as the kept one is. It asks for the credential first, then for the claim, then for the entry, and an entry
/// refuses no call of another provider.
#[tokio::test]
async fn a_model_call_is_made_only_for_a_route_whose_address_agrees_and_is_not_moved() {
    const ADDRESS: &str = "provider_address_mismatch";
    const CLAIM: &str = "credential_snapshot_mismatch";
    let held = EnvSnapshot::capture_from(
        ["ANTHROPIC_API_KEY", "OPENAI_API_KEY"].map(|name| (name.into(), "frozen-secret".into())),
    )
    .expect("credential snapshot");
    // What the first route states of Anthropic. Then what each later route claims and states, the model it asks for, and
    // why it is refused.
    for (kept, cases) in [
        (
            Some("not_moved"),
            vec![
                ("own", Some("not_moved"), "anthropic/m", None),
                ("own", Some(GATEWAY), "anthropic/m", Some(ADDRESS)),
                ("own", None, "anthropic/m", Some(ADDRESS)),
                ("own", None, "openai/m", None),
                // Pi's second name for OpenAI is the same provider, with the same entry.
                ("own", None, "openai-codex/m", None),
                ("zeros", Some("not_moved"), "anthropic/m", Some(CLAIM)),
                ("none", Some("not_moved"), "anthropic/m", Some(CLAIM)),
                ("another", Some("not_moved"), "anthropic/m", Some(CLAIM)),
                ("another", Some(GATEWAY), "anthropic/m", Some(CLAIM)),
                ("own", Some(GATEWAY), "google/m", Some("credential_missing")),
            ],
        ),
        // No call follows an address, though each route agrees with it.
        (
            Some(GATEWAY),
            vec![
                ("own", Some(GATEWAY), "anthropic/m", Some(ADDRESS)),
                ("own", Some("not_moved"), "anthropic/m", Some(ADDRESS)),
                ("own", Some(GATEWAY), "openai/m", None),
            ],
        ),
        // The place is free until a route states something, and the call of none is made that did not.
        (
            None,
            vec![
                ("own", None, "anthropic/m", Some(ADDRESS)),
                ("own", Some("not_moved"), "anthropic/m", None),
                ("own", None, "anthropic/m", Some(ADDRESS)),
            ],
        ),
    ] {
        let started = Arc::new(std::sync::Mutex::new(Vec::new()));
        let backend = ScriptedBackend::with_behavior({
            let started = Arc::clone(&started);
            move |request, _events, _cancel| {
                started.lock().unwrap().push(request.prompt);
                Box::pin(async {
                    BackendTerminal::Completed {
                        finish_reason: FinishReason::Completed,
                    }
                })
            }
        });
        let component = ModelExecutionComponent::new_with_credentials(
            Arc::clone(&backend) as Arc<_>,
            held.clone(),
            None,
            support::model_execution::state_root(),
        );
        let host = start_model_execution_host(component).await;
        let mut client = host.client().await;
        let key: [u8; 32] = host.info.key.clone().try_into().expect("32-byte key");
        let own = |provider| {
            held.source_claim(&key, "pi", provider, None)
                .expect("a claim")
        };
        let addresses = |anthropic: Option<&str>| {
            let mut addresses = serde_json::json!({"openai": "not_moved"});
            if let Some(anthropic) = anthropic {
                addresses["anthropic"] = anthropic.into();
            }
            addresses
        };
        let claims = serde_json::json!({"anthropic": own("anthropic"), "openai": own("openai")});
        runs_route(&mut client, ("pi", "first"), &claims, addresses(kept)).await;
        let mut made = Vec::new();
        for (index, (claimed, stated, model, refused)) in cases.into_iter().enumerate() {
            let case = format!("{kept:?}, {index}");
            let mut claims = claims.clone();
            match claimed {
                "zeros" => claims["anthropic"] = "0".repeat(64).into(),
                "another" => claims["anthropic"] = "1".repeat(64).into(),
                "none" => claims = serde_json::json!({"openai": own("openai")}),
                _ => {}
            }
            let session = format!("session-{index}");
            let (channel, epoch) =
                runs_route(&mut client, ("pi", &*session), &claims, addresses(stated)).await;
            let send = send_params(&session, None, model);
            let sent = call(&mut client, channel, epoch, "session.send", send).await;
            match refused {
                None => {
                    assert_eq!(sent.ty, support::raw_client::TY_RESPONSE, "{case}");
                    made.push(session);
                }
                Some(reason) => {
                    assert_eq!(sent.error_code(), "credential_unavailable", "{case}");
                    assert_eq!(sent.json()["message"], reason, "{case}");
                }
            }
        }
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        while backend.starts() < made.len() && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let mut started = started.lock().unwrap().clone();
        started.sort();
        assert_eq!(started, made, "{kept:?}");
        drop(client);
        host.shutdown().await.expect("host shutdown");
    }
}

/// The host asks for the claim and the entry of a new run alone. A resend finds the first run, and the run is read,
/// cancelled and deleted, by a route whose entry allows no call, and a changed body is a conflict there and no refusal.
#[tokio::test]
async fn a_route_whose_address_allows_no_call_finds_the_run_that_was_made() {
    let held = anthropic_key("frozen-secret");
    let backend = ScriptedBackend::completing("out");
    let component = ModelExecutionComponent::new_with_credentials(
        Arc::clone(&backend) as Arc<_>,
        held.clone(),
        None,
        support::model_execution::state_root(),
    );
    let host = start_model_execution_host(component).await;
    let mut client = host.client().await;
    let key: [u8; 32] = host.info.key.clone().try_into().expect("32-byte key");
    let claim = held.source_claim(&key, "pi", "anthropic", None);
    let claims = serde_json::json!({"anthropic": claim.expect("fingerprint")});
    let not_moved = serde_json::json!({"anthropic": "not_moved"});
    let (channel, epoch) = runs_route(&mut client, ("pi", "one"), &claims, not_moved).await;
    let send = |prompt| send_params(prompt, None, "anthropic/m");
    let first = call(&mut client, channel, epoch, "session.send", send("a")).await;
    let run_id = first.json()["run_id"].clone();
    assert!(run_id.is_string(), "{run_id}");
    let zeros = serde_json::json!({"anthropic": "0".repeat(64)});
    for (claims, addresses) in [
        (&claims, serde_json::json!({"anthropic": GATEWAY})),
        (&claims, serde_json::json!({})),
        (&zeros, serde_json::json!({})),
    ] {
        let (channel, epoch) = runs_route(&mut client, ("pi", "one"), claims, addresses).await;
        let again = call(&mut client, channel, epoch, "session.send", send("a")).await;
        assert_eq!(again.json()["run_id"], run_id);
        let other = call(&mut client, channel, epoch, "session.send", send("b")).await;
        assert_eq!(other.error_code(), "idempotency_conflict");
        let start = serde_json::json!({"from": "start"});
        let corr = send_call(&mut client, channel, epoch, "session.subscribe", start).await;
        let (units, end) = drain_subscribe(&mut client, corr).await;
        assert_eq!(end.ty, support::raw_client::TY_STREAM_END);
        assert!(!units.is_empty(), "the run is read");
        for unit in &units {
            assert_eq!(unit["unit"]["run_id"], run_id, "{unit}");
        }
        let run = serde_json::json!({"run_id": run_id});
        let read = call(&mut client, channel, epoch, "run.status", run.clone()).await;
        assert_eq!(read.json()["state"], "completed", "{}", read.json());
        let ended = call(&mut client, channel, epoch, "run.cancel", run).await;
        assert_eq!(ended.ty, support::raw_client::TY_RESPONSE);
    }
    let nothing = serde_json::json!({});
    let (channel, epoch) = runs_route(&mut client, ("pi", "one"), &claims, nothing.clone()).await;
    let deleted = call(&mut client, channel, epoch, "session.delete", nothing).await;
    assert_eq!(deleted.ty, support::raw_client::TY_RESPONSE);
    let run = serde_json::json!({"run_id": run_id});
    let gone = call(&mut client, channel, epoch, "run.status", run).await;
    assert_eq!(gone.json()["state"], "missing", "{}", gone.json());
    assert_eq!(backend.starts(), 1);
    drop(client);
    host.shutdown().await.expect("host shutdown");
}

/// The switch for tests stands in no host that a constructor of the product builds: such a host has a word for a route
/// whose harness calls a provider elsewhere and states nothing of it.
#[test]
fn a_host_for_the_product_has_a_word_for_a_moved_provider_without_an_address() {
    let backend = || ScriptedBackend::completing("out") as Arc<dyn LlmExecutionBackend>;
    let state_root = support::model_execution::state_root;
    let with_key = || {
        let held = anthropic_key("frozen-secret");
        ModelExecutionComponent::new_with_credentials(backend(), held, None, state_root())
    };
    for (host, component, expected) in [
        (
            "without a verifier",
            ModelExecutionComponent::new(backend(), state_root()),
            Some("absent_on_route"),
        ),
        (
            "keyless",
            ModelExecutionComponent::new(backend(), state_root()).without_credentials(),
            Some("absent_on_route"),
        ),
        ("with a key", with_key(), Some("absent_on_route")),
        ("for tests", with_key().taking_moved_claims(), None),
    ] {
        component.install_connection_key([7; 32], [0; 16]);
        let identity = pi_identity("0".repeat(64), None);
        let found = component.route_differences(&identity).expect("compared");
        let told = serde_json::json!(found.addresses);
        assert_eq!(told["anthropic"].as_str(), expected, "{host}");
        assert_eq!(told["openai"].as_str(), Some("absent_on_route"), "{host}");
    }
}

/// The answer to a `route.open` names the reason of a harness that the host has no runner for. One that is there and
/// broken is for the call to find out, since a bind opens no runner.
#[tokio::test]
async fn a_route_answer_names_the_harness_without_a_runner_and_no_broken_one() {
    struct BrokenOpenCodeAndNoPi;
    impl LlmExecutionBackend for BrokenOpenCodeAndNoPi {
        fn execute(
            &self,
            _request: BackendRequest,
            _events: EventSink,
            _cancel: CancellationToken,
        ) -> BackendFuture {
            unreachable!("a bind runs no model")
        }
        fn unavailable_reason(&self, _harness: Harness) -> Option<&'static str> {
            Some("closure_incomplete")
        }
        fn missing_runner(&self, harness: Harness) -> Option<RunnerQuestion> {
            if harness != Harness::Pi {
                return None;
            }
            Some(Box::new(|| Some("descriptor_absent")))
        }
    }
    let host = start_model_execution_host(ModelExecutionComponent::new(
        Arc::new(BrokenOpenCodeAndNoPi),
        support::model_execution::state_root(),
    ))
    .await;
    let mut client = host.client().await;
    for (harness, expected) in [
        ("pi", Some("descriptor_absent")),
        ("opencode", None),
        ("cli", None),
    ] {
        let (kind, module) = ("tool_provider", "context");
        let root = support::model_execution::ROOT;
        let answer = if expected.is_some() {
            client
                .route_open_without_runner(kind, module, root, harness)
                .await
        } else {
            let none = serde_json::Map::new();
            client
                .route_open_answer(kind, module, root, harness, "first", none)
                .await
        };
        let answer = answer.expect("the route binds without a runner too");
        assert_eq!(
            answer
                .get("harness_unavailable")
                .and_then(serde_json::Value::as_str),
            expected,
            "{harness}"
        );
    }
    drop(client);
    host.shutdown().await.expect("host shutdown");
}

#[tokio::test]
async fn a_profile_only_host_admits_only_the_current_bearers_source_claim() {
    let env = EnvSnapshot::capture_from(Vec::new()).expect("empty snapshot");
    let source: AwsProfileSource = serde_json::from_value(serde_json::json!({
        "kind": "profile", "profile": "corp", "region": "us-east-1",
        "config_file": "/home/u/.aws/config", "credentials_file": "/home/u/.aws/credentials",
        "sso_cache_root": "/home/u/.aws/sso/cache",
    }))
    .expect("selector");
    let backend = ScriptedBackend::completing("out");
    let component = ModelExecutionComponent::new_with_credentials(
        Arc::clone(&backend) as Arc<_>,
        env.clone(),
        Some(source.clone()),
        support::model_execution::state_root(),
    );
    let host = start_model_execution_host(component).await;
    let mut client = host.client().await;
    let key: [u8; 32] = host.info.key.clone().try_into().expect("32-byte key");
    let claim = |key: &[u8; 32]| {
        env.source_claim(key, "pi", "amazon-bedrock", Some(&source))
            .expect("profile claim")
    };
    let send = send_params("prompt", None, "amazon-bedrock/model");

    let (bare_ch, bare_ep) = open_model_execution_route(&mut client, "pi", "bare").await;
    let missing = call(&mut client, bare_ch, bare_ep, "session.send", send.clone()).await;
    assert_eq!(missing.error_code(), "credential_unavailable");
    assert_eq!(missing.json()["message"], "credential_snapshot_mismatch");
    let mut session = 0;
    let mut run_id = None;
    for presented in [claim(&[9u8; 32]), "0".repeat(64), claim(&key)] {
        session += 1;
        let (ch, ep) = client
            .route_open_target_with_fingerprints(
                "management_surface",
                "model_execution",
                support::model_execution::ROOT,
                "pi",
                &format!("claimed-{session}"),
                serde_json::Map::from_iter([(
                    "amazon-bedrock".to_owned(),
                    serde_json::Value::String(presented),
                )]),
            )
            .await
            .expect("claim-bound route");
        let outcome = call(&mut client, ch, ep, "session.send", send.clone()).await;
        if session < 3 {
            assert_eq!(outcome.error_code(), "credential_unavailable");
            assert_eq!(outcome.json()["message"], "credential_snapshot_mismatch");
            assert_eq!(
                backend.starts(),
                0,
                "a stale or wrong claim precedes any spawn"
            );
        } else {
            assert_eq!(outcome.ty, support::raw_client::TY_RESPONSE);
            run_id = outcome.json()["run_id"].as_str().map(str::to_owned);
        }
    }
    let deadline = tokio::time::Instant::now() + Duration::from_secs(1);
    while backend.starts() == 0 && tokio::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(backend.starts(), 1);
    let (stale_ch, stale_ep) = client
        .route_open_target_with_fingerprints(
            "management_surface",
            "model_execution",
            support::model_execution::ROOT,
            "pi",
            "claimed-3",
            serde_json::Map::from_iter([(
                "amazon-bedrock".to_owned(),
                serde_json::Value::String(claim(&[9u8; 32])),
            )]),
        )
        .await
        .expect("stale-claim route");
    let status = call(
        &mut client,
        stale_ch,
        stale_ep,
        "run.status",
        serde_json::json!({ "run_id": run_id.expect("accepted run") }),
    )
    .await;
    assert_eq!(
        status.ty,
        support::raw_client::TY_RESPONSE,
        "an accepted run stays readable under a stale claim"
    );
    assert_eq!(backend.starts(), 1);
    drop(client);
    host.shutdown().await.expect("host shutdown");
}

/// One profile source claim keeps admitting runs on routes opened before the attached owner rotates its row, for both harnesses. Each admitted run acquires its row from that one owner, so pi and opencode runs in the same round share one row and each rotation hands both the next row. A claim under another key stays refused after the rotations.
#[tokio::test]
async fn one_source_claim_and_its_routes_survive_row_rotations_on_one_owner() {
    use host_runtime::model_execution::aws_profile::{GraphIdentity, RootIdentity};
    use host_runtime::model_execution::aws_refresh::{
        OwnerClock, Refresh, RefreshFuture, RefreshRequest, SourceOwner, SystemClock,
    };
    use host_runtime::model_execution::aws_transaction::{
        CredentialRow, RenewalEvidence, TransactionOutcome,
    };
    use host_runtime::model_execution::backend::{BackendEvent, BackendTerminal, FinishReason};
    use host_runtime::model_execution::source_health::{
        SourceHealthCell, SourceKind, SourceObservation,
    };
    use std::sync::atomic::{AtomicU64, Ordering};

    const LIFETIME: u64 = 3_600;
    /// The wall clock plus an offset the test advances past each row's lifetime.
    #[derive(Clone)]
    struct Shifted(Arc<AtomicU64>);
    impl OwnerClock for Shifted {
        fn wall(&self) -> Option<Duration> {
            SystemClock
                .wall()
                .map(|wall| wall + Duration::from_secs(self.0.load(Ordering::SeqCst)))
        }
        fn jitter(&self) -> Duration {
            Duration::ZERO
        }
    }
    /// Each refresh mints the next row, valid for `LIFETIME` seconds from the shifted wall.
    struct Rows {
        calls: Arc<AtomicU64>,
        clock: Shifted,
    }
    impl Refresh for Rows {
        fn refresh(&self, _: RefreshRequest, _: CancellationToken) -> RefreshFuture {
            let call = self.calls.fetch_add(1, Ordering::SeqCst);
            let now = self.clock.wall().expect("wall").as_secs();
            Box::pin(async move {
                TransactionOutcome {
                    identity: Some(identity()),
                    row: Some(CredentialRow {
                        access_key_id: format!("ASIAROTATED{call}"),
                        secret_access_key: zeroize::Zeroizing::new(format!("secret-{call}")),
                        session_token: zeroize::Zeroizing::new(format!("session-{call}")),
                        expires_at_unix_seconds: now + LIFETIME,
                    }),
                    successor: None,
                    observation: None,
                    renewal: RenewalEvidence::NotStarted,
                    lost_succession: false,
                    record_retained: false,
                    failure: None,
                }
            })
        }
    }
    fn identity() -> GraphIdentity {
        GraphIdentity {
            profile: "corp".into(),
            region: "us-east-1".into(),
            roles: Vec::new(),
            root: RootIdentity::Static {
                profile: "base".into(),
                access_key_id: "AKIA".into(),
                secret_sha256: [0; 32],
            },
        }
    }

    let env = EnvSnapshot::capture_from(Vec::new()).expect("empty snapshot");
    let source: AwsProfileSource = serde_json::from_value(serde_json::json!({
        "kind": "profile", "profile": "corp", "region": "us-east-1",
        "config_file": "/home/u/.aws/config", "credentials_file": "/home/u/.aws/credentials",
        "sso_cache_root": "/home/u/.aws/sso/cache",
    }))
    .expect("selector");
    let calls = Arc::new(AtomicU64::new(0));
    let clock = Shifted(Arc::new(AtomicU64::new(0)));
    let owner = SourceOwner::new(
        Rows {
            calls: Arc::clone(&calls),
            clock: clock.clone(),
        },
        clock.clone(),
        identity(),
        SourceHealthCell::new(SourceObservation::unknown(SourceKind::Profile)),
    );
    let served = Arc::new(std::sync::Mutex::new(Vec::<(Harness, String)>::new()));
    let backend = ScriptedBackend::with_behavior({
        let owner = owner.clone();
        let served = Arc::clone(&served);
        move |request, events, _cancel| {
            let owner = owner.clone();
            let served = Arc::clone(&served);
            Box::pin(async move {
                let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
                let lease = owner
                    .acquire(deadline, &CancellationToken::new())
                    .await
                    .expect("the owner serves a row");
                served
                    .lock()
                    .unwrap()
                    .push((request.harness, lease.row.access_key_id.clone()));
                events.emit(BackendEvent::AssistantText {
                    text: "out".to_owned(),
                    finish_reason: None,
                });
                BackendTerminal::Completed {
                    finish_reason: FinishReason::Completed,
                }
            })
        }
    });
    let component = ModelExecutionComponent::new_with_credentials(
        Arc::clone(&backend) as Arc<_>,
        env.clone(),
        Some(source.clone()),
        support::model_execution::state_root(),
    )
    .with_source_owner(Some(owner));
    let host = start_model_execution_host(component).await;
    let mut client = host.client().await;
    let key: [u8; 32] = host.info.key.clone().try_into().expect("32-byte key");
    let send = send_params("prompt", None, "amazon-bedrock/model");
    // Every route is opened before the first rotation; each round runs on its own pair, since a session runs one send.
    let mut routes = Vec::new();
    for (round, harness) in (0..3).flat_map(|round| [(round, "pi"), (round, "opencode")]) {
        let claim = env
            .source_claim(&key, harness, "amazon-bedrock", Some(&source))
            .expect("profile claim");
        routes.push(
            client
                .route_open_target_with_fingerprints(
                    "management_surface",
                    "model_execution",
                    support::model_execution::ROOT,
                    harness,
                    &format!("rotating-{harness}-{round}"),
                    serde_json::Map::from_iter([(
                        "amazon-bedrock".to_owned(),
                        serde_json::Value::String(claim),
                    )]),
                )
                .await
                .expect("claim-bound route"),
        );
    }
    let mut expected = Vec::new();
    for (round, pair) in routes.chunks(2).enumerate() {
        for (harness, (ch, ep)) in [Harness::Pi, Harness::OpenCode].into_iter().zip(pair) {
            let outcome = call(&mut client, *ch, *ep, "session.send", send.clone()).await;
            assert_eq!(
                outcome.ty,
                support::raw_client::TY_RESPONSE,
                "round {round}: the route opened before {round} rotations admits the run"
            );
            expected.push((harness, format!("ASIAROTATED{round}")));
            let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
            while served.lock().unwrap().len() < expected.len()
                && tokio::time::Instant::now() < deadline
            {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        }
        clock.0.fetch_add(LIFETIME + 60, Ordering::SeqCst);
    }
    assert_eq!(
        *served.lock().unwrap(),
        expected,
        "both harnesses share each row, and each rotation hands both the next"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 3);

    let foreign = env
        .source_claim(&[9u8; 32], "pi", "amazon-bedrock", Some(&source))
        .expect("claim under another key");
    let (ch, ep) = client
        .route_open_target_with_fingerprints(
            "management_surface",
            "model_execution",
            support::model_execution::ROOT,
            "pi",
            "foreign",
            serde_json::Map::from_iter([(
                "amazon-bedrock".to_owned(),
                serde_json::Value::String(foreign),
            )]),
        )
        .await
        .expect("foreign-claim route");
    let refused = call(&mut client, ch, ep, "session.send", send).await;
    assert_eq!(refused.error_code(), "credential_unavailable");
    assert_eq!(backend.starts(), 6, "the refused claim starts nothing");
    drop(client);
    host.shutdown().await.expect("host shutdown");
}

#[tokio::test]
async fn five_operation_round_trip_matches_the_consumed_wire_shapes() {
    let backend = ScriptedBackend::completing("history_summarizer output");
    let component = ModelExecutionComponent::new(
        Arc::clone(&backend) as Arc<_>,
        support::model_execution::state_root(),
    );
    let supervisor = component.supervisor();
    let host = start_model_execution_host(component).await;
    let mut client = host.client().await;
    let (command_ch, command_ep) =
        open_model_execution_route(&mut client, "opencode", "hist:1").await;
    let (sub_ch, sub_ep) = open_model_execution_route(&mut client, "opencode", "hist:1").await;

    let response = call(
        &mut client,
        command_ch,
        command_ep,
        "session.send",
        send_params("summarize", Some("role guidance"), "prov/model-a"),
    )
    .await;
    assert_eq!(response.ty, support::raw_client::TY_RESPONSE);
    let run_id = response.json()["run_id"]
        .as_str()
        .expect("send returns run_id")
        .to_owned();

    // A byte-identical resend returns the original run without starting a second backend.
    let replay = call(
        &mut client,
        command_ch,
        command_ep,
        "session.send",
        send_params("summarize", Some("role guidance"), "prov/model-a"),
    )
    .await;
    assert_eq!(replay.json()["run_id"], serde_json::json!(run_id));
    assert_eq!(backend.starts(), 1, "one backend start for the resend");

    let corr = send_call(
        &mut client,
        sub_ch,
        sub_ep,
        "session.subscribe",
        serde_json::json!({ "from": "start" }),
    )
    .await;
    let (units, terminal) = drain_subscribe(&mut client, corr).await;
    assert_eq!(terminal.ty, support::raw_client::TY_STREAM_END);
    assert_eq!(
        units.len(),
        3,
        "run_started, assistant, run_finished: {units:?}"
    );
    for unit in &units {
        assert_eq!(unit["kind"], "control");
        assert_eq!(unit["unit"]["run_id"], serde_json::json!(run_id));
    }
    assert_eq!(units[0]["unit"]["type"], "run_started");
    assert_eq!(units[1]["unit"]["type"], "assistant_message");
    assert_eq!(units[1]["unit"]["message"]["role"], "assistant");
    assert_eq!(
        units[1]["unit"]["message"]["content"],
        serde_json::json!([{ "type": "text", "text": "history_summarizer output" }])
    );
    assert_eq!(units[2]["unit"]["type"], "run_finished");
    assert_eq!(units[2]["unit"]["finish_reason"], "completed");

    // Idempotency hashes exact request-body bytes, so requests that differ only by JSON whitespace conflict rather than deduplicate.
    let mut spaced_body = serde_json::to_vec(&serde_json::json!({
        "method": "session.send",
        "params": send_params("summarize", Some("role guidance"), "prov/model-a"),
    }))
    .expect("body serializes");
    spaced_body.insert(1, b' ');
    let corr = client.next_corr();
    client
        .send_frame(
            support::raw_client::TY_REQUEST,
            support::raw_client::FLAGS_INTERACTIVE,
            command_ch,
            command_ep,
            corr,
            &spaced_body,
        )
        .await
        .expect("send byte-different body");
    let (_skipped, conflict) = client
        .frames_until_corr(corr, support::model_execution::BUDGET)
        .await
        .expect("conflict terminal");
    assert_eq!(conflict.ty, support::raw_client::TY_ERROR);
    assert_eq!(conflict.error_code(), "idempotency_conflict");

    let corr = send_call(
        &mut client,
        sub_ch,
        sub_ep,
        "session.subscribe",
        serde_json::json!({ "from": "start" }),
    )
    .await;
    let (replayed_units, replay_terminal) = drain_subscribe(&mut client, corr).await;
    assert_eq!(replay_terminal.ty, support::raw_client::TY_STREAM_END);
    assert_eq!(replayed_units, units);

    let status = call(
        &mut client,
        command_ch,
        command_ep,
        "run.status",
        serde_json::json!({ "run_id": run_id }),
    )
    .await;
    assert_eq!(
        status.json(),
        serde_json::json!({ "run_id": run_id, "state": "completed" })
    );

    let cancelled = call(
        &mut client,
        command_ch,
        command_ep,
        "run.cancel",
        serde_json::json!({ "run_id": run_id }),
    )
    .await;
    assert_eq!(cancelled.json(), serde_json::json!({ "ok": true }));
    // A cancel of an already-terminal run is idempotent: it acknowledges without rewriting the committed `completed` state.
    let status = call(
        &mut client,
        command_ch,
        command_ep,
        "run.status",
        serde_json::json!({ "run_id": run_id }),
    )
    .await;
    assert_eq!(status.json()["state"], "completed");

    let deleted = call(
        &mut client,
        command_ch,
        command_ep,
        "session.delete",
        serde_json::json!({}),
    )
    .await;
    assert_eq!(deleted.json(), serde_json::json!({ "ok": true }));
    let status = call(
        &mut client,
        command_ch,
        command_ep,
        "run.status",
        serde_json::json!({ "run_id": run_id }),
    )
    .await;
    assert_eq!(
        status.json(),
        serde_json::json!({ "run_id": run_id, "state": "missing" })
    );

    let resurrect = call(
        &mut client,
        command_ch,
        command_ep,
        "session.send",
        send_params("summarize", Some("role guidance"), "prov/model-a"),
    )
    .await;
    assert_eq!(resurrect.ty, support::raw_client::TY_ERROR);
    assert_eq!(resurrect.error_code(), "session_deleted");

    let metrics = supervisor.metrics();
    assert_eq!(metrics.tombstones, 1);
    assert_eq!(metrics.live_runs, 0);
    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn malformed_requests_over_the_host_create_no_run_state() {
    let backend = ScriptedBackend::completing("out");
    let component = ModelExecutionComponent::new(
        Arc::clone(&backend) as Arc<_>,
        support::model_execution::state_root(),
    );
    let supervisor = component.supervisor();
    let host = start_model_execution_host(component).await;
    let mut client = host.client().await;
    let (channel, epoch) = open_model_execution_route(&mut client, "pi", "s1").await;

    let baseline = supervisor.metrics();
    for bytes in [
        b"not json at all".to_vec(),
        b"{\"method\":\"session.send\",\"params\":{},\"params\":{}}".to_vec(),
        serde_json::to_vec(&serde_json::json!({ "method": "run.everything" })).expect("body"),
    ] {
        let corr = client.next_corr();
        client
            .send_frame(
                support::raw_client::TY_REQUEST,
                support::raw_client::FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &bytes,
            )
            .await
            .expect("send malformed request");
        let (_skipped, frame) = client
            .frames_until_corr(corr, support::model_execution::BUDGET)
            .await
            .expect("terminal");
        assert_eq!(frame.ty, support::raw_client::TY_ERROR);
        assert_eq!(frame.error_code(), "schema_violation");
    }
    assert_eq!(backend.starts(), 0, "no backend may start");
    assert_eq!(supervisor.metrics(), baseline, "no state may exist");
    host.shutdown().await.expect("graceful shutdown");
}

/// Component shutdown signals the AWS refresh before it joins, waits for the refresh to
/// settle physically, and reports an unproven helper teardown as a shutdown failure.
#[tokio::test]
async fn shutdown_signals_and_joins_the_aws_refresh_and_reports_unproven_teardown() {
    use host_runtime::model_execution::aws_profile::{GraphIdentity, RootIdentity};
    use host_runtime::model_execution::aws_refresh::{
        Refresh, RefreshFuture, RefreshRequest, SourceOwner, SystemClock,
    };
    use host_runtime::model_execution::aws_transaction::{
        RenewalEvidence, TransactionFailure, TransactionOutcome,
    };
    use host_runtime::model_execution::source_health::{
        SourceHealthCell, SourceKind, SourceObservation,
    };

    struct Held {
        cancel: Arc<std::sync::Mutex<Option<CancellationToken>>>,
        release: Arc<tokio::sync::Notify>,
    }
    impl Refresh for Held {
        fn refresh(&self, _: RefreshRequest, cancel: CancellationToken) -> RefreshFuture {
            *self.cancel.lock().unwrap() = Some(cancel);
            let release = Arc::clone(&self.release);
            Box::pin(async move {
                release.notified().await;
                TransactionOutcome {
                    identity: None,
                    row: None,
                    successor: None,
                    observation: None,
                    renewal: RenewalEvidence::Unknown,
                    lost_succession: false,
                    record_retained: false,
                    failure: Some(TransactionFailure::CleanupUnproven),
                }
            })
        }
    }
    let identity = GraphIdentity {
        profile: "dev".into(),
        region: "us-west-2".into(),
        roles: Vec::new(),
        root: RootIdentity::Static {
            profile: "base".into(),
            access_key_id: "AKIA".into(),
            secret_sha256: [0; 32],
        },
    };
    let cancel = Arc::new(std::sync::Mutex::new(None));
    let release = Arc::new(tokio::sync::Notify::new());
    let held = Held {
        cancel: Arc::clone(&cancel),
        release: Arc::clone(&release),
    };
    let health = SourceHealthCell::new(SourceObservation::unknown(SourceKind::Profile));
    let owner = SourceOwner::new(held, SystemClock, identity, health);
    let component = ModelExecutionComponent::new(
        Arc::clone(&ScriptedBackend::completing("out")) as Arc<_>,
        support::model_execution::state_root(),
    )
    .with_source_owner(Some(owner.clone()));
    let waiter = tokio::spawn({
        let owner = owner.clone();
        async move {
            let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
            owner.acquire(deadline, &CancellationToken::new()).await
        }
    });
    while cancel.lock().unwrap().is_none() {
        tokio::task::yield_now().await;
    }
    let shutdown =
        tokio::spawn(async move { host_runtime::CompositeComponent::shutdown(&component).await });
    let token = cancel.lock().unwrap().clone().expect("refresh token");
    tokio::time::timeout(Duration::from_secs(5), token.cancelled())
        .await
        .expect("shutdown signals the refresh before it joins");
    assert!(
        !shutdown.is_finished(),
        "shutdown waits for the refresh to settle"
    );
    release.notify_one();
    let error = shutdown
        .await
        .unwrap()
        .expect_err("unproven helper teardown fails shutdown");
    assert!(
        error.to_string().contains("AWS credential refresh"),
        "{error}"
    );
    assert!(waiter.await.unwrap().is_err());
}

/// A harness that cannot run is refused ahead of the credential check, so the code says which of the two it is.
#[tokio::test]
async fn a_send_is_refused_for_its_harness_before_its_credential() {
    let component = ModelExecutionComponent::new_with_credentials(
        Arc::new(Unavailable(&[Harness::Pi])),
        EnvSnapshot::capture_from(Vec::new()).expect("empty snapshot"),
        None,
        support::model_execution::state_root(),
    );
    let host = start_model_execution_host(component).await;
    let mut client = host.client().await;
    for (harness, code, reason) in [
        ("pi", "harness_unavailable", "closure_incomplete"),
        ("opencode", "credential_unavailable", "credential_missing"),
    ] {
        let (ch, ep) = open_model_execution_route(&mut client, harness, "bare").await;
        let send = send_params("prompt", None, "anthropic/model");
        let refused = call(&mut client, ch, ep, "session.send", send).await;
        assert_eq!(refused.error_code(), code, "{harness}");
        assert_eq!(refused.json()["message"], reason, "{harness}");
    }
    drop(client);
    host.shutdown().await.expect("host shutdown");
}

/// A harness that cannot run is refused ahead of the look at the route's entry too.
#[tokio::test]
async fn a_send_is_refused_for_its_harness_before_its_address() {
    let held = anthropic_key("frozen-secret");
    let component = ModelExecutionComponent::new_with_credentials(
        Arc::new(Unavailable(&[Harness::Pi])),
        held.clone(),
        None,
        support::model_execution::state_root(),
    );
    let host = start_model_execution_host(component).await;
    let mut client = host.client().await;
    let key: [u8; 32] = host.info.key.clone().try_into().expect("32-byte key");
    for (harness, code, reason) in [
        ("pi", "harness_unavailable", "closure_incomplete"),
        (
            "opencode",
            "credential_unavailable",
            "provider_address_mismatch",
        ),
    ] {
        let claim = held.source_claim(&key, harness, "anthropic", None);
        let claims = serde_json::json!({"anthropic": claim.expect("fingerprint")});
        let nothing = serde_json::json!({});
        let (channel, epoch) = runs_route(&mut client, (harness, "bare"), &claims, nothing).await;
        let send = send_params("prompt", None, "anthropic/model");
        let refused = call(&mut client, channel, epoch, "session.send", send).await;
        assert_eq!(refused.error_code(), code, "{harness}");
        assert_eq!(refused.json()["message"], reason, "{harness}");
    }
    drop(client);
    host.shutdown().await.expect("host shutdown");
}
