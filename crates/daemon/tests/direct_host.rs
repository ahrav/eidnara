#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::fs;
use std::process::Command;
use std::time::{Duration, Instant};

use base64::Engine;
use host_runtime::{RouteTarget, TargetKind};
use memory_store::{MemoryStore, StoredHistorySegment};
use serde_json::{Value, json};
use support::applied::applied_messages;
use support::direct_host::cargo_build::without_the_tests_package;
use support::direct_host::{
    BUDGET, FixtureProcess, REDACTION_SENTINEL, fixture_binary, identity, mode, request_json,
    send_body, wait_for_store, workspace_root,
};

fn base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn redaction_forms(publication: &str) -> Vec<String> {
    let connection: Value = serde_json::from_str(publication).expect("publication JSON");
    let mut forms = vec![publication.to_owned()];
    for field in ["key", "daemon_id"] {
        let bytes = connection[field]
            .as_array()
            .expect("byte array")
            .iter()
            .map(|value| value.as_u64().unwrap() as u8)
            .collect::<Vec<_>>();
        forms.push(serde_json::to_string(&bytes).unwrap());
        forms.push(format!(
            "[{}]",
            bytes
                .iter()
                .map(u8::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ));
        forms.push(bytes.iter().map(|byte| format!("{byte:02x}")).collect());
        forms.push(base64(&bytes));
    }
    forms
}

#[tokio::test]
async fn readiness_permissions_catalog_and_real_unary_transform() {
    let fixture = FixtureProcess::start();
    let immediate_control = fixture.control(0, "counters");
    assert_eq!(immediate_control["ok"], true);
    assert_eq!(mode(fixture.root()), 0o700);
    assert_eq!(mode(&fixture.control_path()), 0o600);
    assert_eq!(mode(&fixture.connection_file()), 0o600);
    let sqlite_temporary = fixture.root().join("eidnara").join("sqlite-tmp");
    assert_eq!(mode(&sqlite_temporary), 0o700);

    host_runtime::read_connection_file(fixture.connection_file())
        .expect("strict connection publication");
    assert_eq!(
        fixture.readiness()["catalog"],
        json!(["context", "local_embeddings", "model_execution"])
    );

    let client = fixture.client().await;
    let session = "direct-unary";
    let primary = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    let local_embeddings = fixture
        .open_route(
            &client,
            "local_embeddings",
            TargetKind::ManagementSurface,
            "local_embeddings-route",
        )
        .await;
    let model_execution = fixture
        .open_route(
            &client,
            "model_execution",
            TargetKind::ManagementSurface,
            "model_execution-route",
        )
        .await;
    wait_for_store(&client, primary, session).await;

    let response = request_json(
        &client,
        primary,
        json!({
            "kind": "transform",
            "boundary": null,
            "base_revision": "direct-host-base-1",
            "session_id": session,
            "serializer_profile": "owned-llmrunner",
            "render_config": "direct-host-config",
            "messages": [{
                "mid": "m1",
                "ordinal": 1,
                "ck": {
                    "role": "user",
                    "content": [{"kind": {"type": "text", "text": "direct host request"}}],
                    "meta": {"harness_id": "m1"}
                }
            }]
        }),
    )
    .await;
    assert_eq!(response["status"], "ok");
    assert_eq!(response["served_from"], "transform");
    assert!(response.get("full_array_fingerprint").is_none());

    client
        .close_route(primary)
        .await
        .expect("primary route closes");
    client
        .close_route(local_embeddings)
        .await
        .expect("local_embeddings route closes");
    client
        .close_route(model_execution)
        .await
        .expect("model_execution route closes");
    client.close().await.expect("managed client closes");
    fixture.shutdown();
}

#[tokio::test]
async fn the_fixture_opens_its_store_below_a_permitted_root_link() {
    let root = tempfile::tempdir_in(fs::canonicalize(std::env::temp_dir()).unwrap()).unwrap();
    let real = root.path().join("real");
    let state = real.join("state");
    fs::create_dir_all(state.join("project")).unwrap();
    let name = root.path().join("linked");
    std::os::unix::fs::symlink(&real, &name).unwrap();

    let fixture = FixtureProcess::start_at(name.join("state"));
    let client = fixture.client().await;
    let session = "resolved-fixture-root";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    client.close().await.expect("managed client closes");
    fixture.shutdown();
}

/// The plugin sends a transform body unpaged up to the daemon's 32 MiB transform limit. One
/// 3 MB body, above the 1 MiB facade frame limit and with no `transform_page_id`, is one
/// request frame through the real admission and commits.
#[tokio::test]
async fn one_unpaged_three_mb_transform_body_commits() {
    let fixture = FixtureProcess::start();
    let client = fixture.client().await;
    let session = "direct-unpaged";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let text = "x".repeat(10 * 1024);
    let messages: Vec<Value> = (1..=300)
        .map(|ordinal| {
            json!({
                "mid": format!("m{ordinal}"),
                "ordinal": ordinal,
                "ck": {
                    "role": if ordinal % 2 == 1 { "user" } else { "assistant" },
                    "content": [{"kind": {"type": "text", "text": text}}],
                    "meta": {"harness_id": format!("m{ordinal}")}
                }
            })
        })
        .collect();
    let body = json!({
        "kind": "transform",
        "boundary": null,
        "base_revision": "direct-unpaged-base",
        "session_id": session,
        "serializer_profile": "owned-llmrunner",
        "render_config": "direct-unpaged-config",
        "messages": messages,
    });
    let length = serde_json::to_vec(&body).unwrap().len();
    assert!((2 << 20..4 << 20).contains(&length), "{length}");
    assert!(body.get("transform_page_id").is_none());
    let response = request_json(&client, route, body).await;
    assert_eq!(response["status"], "ok", "{}", response["status"]);
    assert_eq!(response["served_from"], "transform");
    assert_eq!(response["committed"], true);
    client.close().await.expect("managed client closes");
    fixture.shutdown();
}

#[tokio::test]
async fn direct_primary_replays_transform_state_across_fixture_restart() {
    let root = tempfile::tempdir_in(fs::canonicalize(std::env::temp_dir()).unwrap()).unwrap();
    fs::create_dir_all(root.path().join("project")).expect("project root");
    // The fixture opens its store through the production launcher's descriptor.
    let seed_history_segment = |summary: &str| {
        let descriptor = daemon::managed_store_descriptor(root.path()).expect("UTF-8 root");
        let store = MemoryStore::open(&descriptor).expect("seed store opens");
        store
            .replace_history_segments(
                "restart-transform",
                &[StoredHistorySegment {
                    sequence: 1,
                    start_message: 1,
                    end_message: 1,
                    end_message_id: "m10#0".to_owned(),
                    title: "Seeded history_segment".to_owned(),
                    content: summary.to_owned(),
                    p1: Some(summary.to_owned()),
                    importance: 50,
                    ..Default::default()
                }],
            )
            .expect("history_segment seed commits");
    };
    seed_history_segment("RESTART-SUMMARY");

    let request = json!({
        "kind": "transform",
        "boundary": null,
        "base_revision": "restart-base-1",
        "session_id": "restart-transform",
        "serializer_profile": "owned-llmrunner",
        "render_config": "restart-config",
        "messages": [
            {
                "mid": "m10",
                "ordinal": 10,
                "ck": {
                    "role": "user",
                    "content": [{"kind": {"type": "text", "text": "covered"}}],
                    "meta": {"harness_id": "m10"}
                }
            },
            {
                "mid": "m11",
                "ordinal": 11,
                "ck": {
                    "role": "user",
                    "content": [{"kind": {"type": "text", "text": "tail"}}],
                    "meta": {"harness_id": "m11"}
                }
            }
        ]
    });

    let first = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = first.client().await;
    let route = first
        .open_route(
            &client,
            "context",
            TargetKind::ToolProvider,
            "restart-transform",
        )
        .await;
    wait_for_store(&client, route, "restart-transform").await;
    let materialized = request_json(&client, route, request.clone()).await;
    assert_eq!(materialized["action"], "HARD");
    assert_eq!(materialized["project_memory"]["kind"], "canonical");
    let first_m0 = applied_messages(&request, &materialized)
        .iter()
        .find(|message| message["meta"]["synthetic"] == true)
        .expect("synthetic m0")["content"][0]["kind"]["text"]
        .as_str()
        .expect("m0 text")
        .to_owned();
    assert!(first_m0.contains("RESTART-SUMMARY"));
    client.close().await.expect("first client closes");
    first.shutdown();

    // A recomputed m0 would render the mutated history_segment; only the frozen m0 persisted by the first pass still carries the original summary.
    seed_history_segment("MUTATED-SUMMARY");

    let second = FixtureProcess::start_folding_at(root.path().to_path_buf());
    let client = second.client().await;
    let route = second
        .open_route(
            &client,
            "context",
            TargetKind::ToolProvider,
            "restart-transform",
        )
        .await;
    wait_for_store(&client, route, "restart-transform").await;
    // The plugin declares the boundary the first response named and sends the window from it.
    let mut replay_request = request.clone();
    replay_request["boundary"] = materialized["boundary"].clone();
    assert_eq!(
        replay_request["boundary"],
        json!({"mid": "m10", "sequence": 1})
    );
    let replay = request_json(&client, route, replay_request.clone()).await;
    assert_eq!(replay["action"], "SOFT+", "{replay}");
    assert_eq!(replay["project_memory"], materialized["project_memory"]);
    let replay_messages = applied_messages(&replay_request, &replay);
    let replay_m0 = replay_messages
        .iter()
        .find(|message| message["meta"]["synthetic"] == true)
        .expect("synthetic m0")["content"][0]["kind"]["text"]
        .as_str()
        .expect("m0 text");
    assert_eq!(replay_m0, first_m0);
    assert!(
        !replay_m0.contains("MUTATED-SUMMARY"),
        "replay must come from persisted transform state, not a re-render"
    );
    client.close().await.expect("second client closes");
    second.shutdown();
}

#[tokio::test]
async fn malformed_unknown_duplicate_and_overcap_controls_do_not_mutate_backend() {
    let fixture = FixtureProcess::start();
    let publication = fs::read_to_string(fixture.connection_file()).expect("publication readable");
    let redaction_forms = redaction_forms(&publication);
    let sensitive_blob = format!("{}|{}", REDACTION_SENTINEL, redaction_forms.join("|"));
    let before = fixture.counters(1);

    let unknown = fixture.control_raw(
        format!(
            "{}\n",
            json!({"id": 2, "command": {"name": format!("unknown-{REDACTION_SENTINEL}")}})
        )
        .as_bytes(),
    );
    assert_eq!(unknown["id"], 2);
    assert_eq!(unknown["ok"], false);
    assert_eq!(unknown["error"]["code"], "unknown_command");

    let malformed = fixture.control_raw(
        format!(
            "{{\"id\":3,\"secret\":{},\"command\":\n",
            json!(&sensitive_blob)
        )
        .as_bytes(),
    );
    assert_eq!(malformed["ok"], false);
    assert_eq!(malformed["error"]["code"], "malformed_request");

    let duplicate = fixture.control_raw(
        format!(
            "{{\"id\":4,\"id\":5,\"secret\":{},\"command\":{{\"name\":\"block-next-call\"}}}}\n",
            json!(&sensitive_blob)
        )
        .as_bytes(),
    );
    assert_eq!(duplicate["ok"], false);
    assert_eq!(duplicate["error"]["code"], "malformed_request");

    let mut oversized = serde_json::to_string(&sensitive_blob).unwrap().into_bytes();
    oversized.resize(64 * 1024 + 1, b'x');
    oversized.push(b'\n');
    let overcap = fixture.control_raw(&oversized);
    assert_eq!(overcap["ok"], false);
    assert_eq!(overcap["error"]["code"], "request_too_large");

    assert_eq!(fixture.counters(6), before);

    let client = fixture.client().await;
    let route = fixture
        .open_route(
            &client,
            "model_execution",
            TargetKind::ManagementSurface,
            "malformed-control",
        )
        .await;
    let sent = request_json(&client, route, send_body("state probe")).await;
    assert!(sent["run_id"].is_string());
    let deadline = Instant::now() + BUDGET;
    loop {
        let counters = fixture.counters(7);
        if counters["completed"] == 1 {
            assert_eq!(counters["blocked"], 0);
            break;
        }
        assert!(
            Instant::now() < deadline,
            "default success state was mutated"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    client.close().await.expect("managed client closes");
    let readiness = fixture.readiness().to_string();
    let output = fixture.shutdown();
    let surfaces = format!(
        "{unknown}\n{malformed}\n{duplicate}\n{overcap}\n{before}\n{readiness}\n{}\n{}",
        output.stdout, output.stderr
    );
    assert!(!surfaces.contains(REDACTION_SENTINEL));
    for form in redaction_forms {
        assert!(
            !surfaces.contains(&form),
            "secret form leaked across fixture surfaces: {form}"
        );
    }
}

#[tokio::test]
async fn control_shutdown_cleans_state_and_redacts_all_fixture_surfaces() {
    let fixture = FixtureProcess::start();
    let publication = fs::read_to_string(fixture.connection_file()).expect("publication readable");
    let client = fixture.client().await;
    let route = fixture
        .open_route(
            &client,
            "model_execution",
            TargetKind::ManagementSurface,
            "redaction",
        )
        .await;
    assert_eq!(fixture.control(1, "block-next-call")["ok"], true);
    let sent = request_json(&client, route, send_body(REDACTION_SENTINEL)).await;
    assert!(sent["run_id"].is_string());
    let deadline = Instant::now() + BUDGET;
    let counters = loop {
        let counters = fixture.counters(7);
        if counters["blocked"] == 1 {
            break counters;
        }
        assert!(Instant::now() < deadline, "backend call never blocked");
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    let readiness = fixture.readiness().to_string();
    let output = fixture.shutdown();
    drop(client);
    let surfaces = format!(
        "{readiness}\n{counters}\n{}\n{}",
        output.stdout, output.stderr
    );
    // Positive control: the searched surfaces carry the fixture's real process output, so an empty capture cannot pass the redaction scan vacuously.
    assert!(
        output.stdout.contains("\"status\":\"ready\"") && counters["blocked"] == 1,
        "the searched surfaces must carry real fixture output: {surfaces}"
    );
    assert!(!surfaces.contains(REDACTION_SENTINEL));
    for form in redaction_forms(&publication) {
        assert!(
            !surfaces.contains(&form),
            "secret form leaked across fixture surfaces: {form}"
        );
    }
}

/// A `memory.capture.next` call that finds the capture queue drained starts
/// the judging of the project's lasting memories behind its reply, and the
/// run's call reaches the host's model execution through the daemon's own
/// client. While the backend holds that call the fixture's
/// `block-order-judging-live` control answers true and its
/// `history-summarizer-live` control answers false; once the call is
/// released the run ends, with one backend call started. The backend's
/// answer names no judgement, so the store holds no record of the
/// `block-order` domain. A contract host's route drains its own queue ahead
/// of that through the client, over the same memories and the same named model,
/// and no run is live behind its reply nor has reached the backend. The host's
/// model execution refuses that harness, so a run that ended at once would not
/// show here; the library's
/// `a_hosts_waiting_part_holds_back_the_judging_of_its_own_queue_alone` counts
/// each one. What the daemon has written to its standard output and error by
/// its shutdown holds no text of the host's part.
#[tokio::test]
async fn a_drained_capture_queue_runs_the_judging_on_the_hosts_model_execution() {
    use daemon::kernel_route_fixtures::{commit_request, read_request};

    let root = tempfile::tempdir().expect("fixture state root");
    // The smallest block that a configuration can name, which the memories below do not fit.
    let config_home = support::direct_host::write_summarizer_user_tier(root.path());
    fs::write(
        config_home.join("eidnara/eidnara.jsonc"),
        r#"{ "history_summarizer": { "model": "test/model" }, "memory": { "injection_budget_tokens": 500 } }"#,
    )
    .expect("user tier");
    let fixture = support::direct_host::Launch::at(root.path().to_path_buf())
        .config_home(&config_home)
        .start();
    let client = fixture.client().await;
    let session = "block-order-judging";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let project = fixture.root().join("project");
    let live = |id: u64, name: &str| {
        let control = fixture.control(id, name);
        assert_eq!(control["ok"], true, "{control}");
        control["result"]["live"]
            .as_bool()
            .unwrap_or_else(|| panic!("the control answers with a boolean: {control}"))
    };

    let anchor = json!({
        "decision_id": "anchor-decision",
        "object_id": "anchor-object",
        "domain_id": "memory",
        "decision_kind": "PROJECT_RULES",
        "payload": {"summary": "A row that gives the project its scope.", "rationale": ""},
        "source_id": "anchor-lineage",
        "source_revision": 1,
    });
    let committed = request_json(
        &client,
        route,
        commit_request(
            &project,
            session,
            "anchor",
            vec![json!({"op": "insert_decision", "spec": anchor})],
            vec![],
        ),
    )
    .await;
    assert_eq!(committed["state"]["kind"], "available", "{committed}");
    assert!(committed["receipt"]["commit_seq"].is_i64(), "{committed}");
    let memory = format!("mem_{}", "0a".repeat(16));
    let more = (1..16).map(|n| format!("mem_{n:032x}"));
    for (n, memory) in std::iter::once(memory.clone()).chain(more).enumerate() {
        let seeded = fixture.control_raw(
            format!(
                "{}\n",
                json!({"id": 100 + n, "command": {
                    "name": "memory-seed",
                    "anchor": "anchor-object",
                    "object_id": memory,
                    "category": "PROJECT_RULES",
                    "text": format!("Tag release {n} from the main branch only, and name in its notes each service that has to be started again."),
                }})
            )
            .as_bytes(),
        );
        assert_eq!(seeded["ok"], true, "{seeded}");
    }

    assert!(!live(2, "block-order-judging-live"));
    assert_eq!(fixture.control(3, "block-next-call")["ok"], true);

    let harness = daemon::OBSERVATIONAL_HARNESS;
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let host = client
        .open_route(target, identity(fixture.root(), harness, "contract-host"))
        .await
        .expect("the contract host's route opens");
    let call = |method: &str, fields: Value| {
        let mut body = json!({"method": method, "session_id": "contract-host"});
        let fields = fields.as_object().expect("fields").clone();
        body.as_object_mut().expect("a request").extend(fields);
        request_json(&client, host, body)
    };
    let asked = "Which branch is tagged?";
    let message = json!({"id": "m1", "role": "user", "text": asked});
    let offered = call("memory.capture", json!({"messages": [message]})).await;
    assert_eq!(offered["state"], "accepted", "{offered}");
    let work = call("memory.capture.next", json!({})).await;
    assert_eq!(work["state"], "work", "{work}");
    assert_eq!(work.get("model"), None, "{work}");
    let output = json!({"version": 1, "decisions": [{"message_id": "source_1", "memories": []}]});
    let answer = json!({"lease": work["lease"], "output": output.to_string()});
    let taken = call("memory.capture.submit", answer).await;
    assert_eq!(taken["state"], "processed", "{taken}");
    let drained = call("memory.capture.next", json!({})).await;
    assert_eq!(drained["state"], "ready", "{drained}");
    assert_eq!(drained["pending"], 0, "{drained}");
    assert!(!live(11, "block-order-judging-live"));
    assert_eq!(fixture.counters(12)["started"], 0);

    let reply = request_json(
        &client,
        route,
        json!({"method": "memory.capture.next", "session_id": session, "model": "fixture/model"}),
    )
    .await;
    assert_eq!(reply["state"], "ready", "{reply}");
    assert_eq!(reply["pending"], 0, "{reply}");

    let deadline = Instant::now() + BUDGET;
    while fixture.counters(4)["blocked"] != 1 {
        assert!(
            Instant::now() < deadline,
            "the judging call never reached the backend: {}",
            fixture.counters(5)
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(
        live(6, "block-order-judging-live"),
        "the held call is the judging run's"
    );
    assert!(
        !live(7, "history-summarizer-live"),
        "the summarizer's control reports the summarizer alone"
    );

    let released = fixture.control(8, "release-blocked-call");
    assert_eq!(released["result"]["accepted"], true, "{released}");
    while live(9, "block-order-judging-live") {
        assert!(Instant::now() < deadline, "the judging run never ended");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let counters = fixture.counters(10);
    assert_eq!(counters["started"], 1, "{counters}");

    let read = request_json(
        &client,
        route,
        read_request(&project, session, "explicit_search", None),
    )
    .await;
    let rows = read["rows"].as_array().expect("the read answers rows");
    assert!(
        rows.iter()
            .any(|row| row["object"]["object_id"] == memory.as_str()),
        "the read serves the seeded memory: {read}"
    );
    assert!(
        rows.iter()
            .all(|row| row["object"]["domain_id"] == "memory"),
        "a reply that names no judgement records none: {read}"
    );
    drop(client);
    let output = fixture.shutdown();
    // The captured stream is the one that the daemon reports to: it holds the lines of its start.
    assert!(output.stderr.contains(" daemon: "), "{}", output.stderr);
    for written in [&output.stdout, &output.stderr] {
        assert!(
            !written.contains(asked),
            "the daemon wrote the host's part: {written}"
        );
    }
}

/// The plugins' memory tool commits a finding of an investigation under the kind `FINDING`, which is on no list of the
/// daemon, with what showed it as the rationale. The surface that a search reads serves both as they were sent.
#[tokio::test]
async fn a_finding_commits_through_the_route_and_is_read_back_with_its_evidence() {
    use daemon::kernel_route_fixtures::{commit_request, read_request};

    let fixture = FixtureProcess::start();
    let client = fixture.client().await;
    let session = "finding";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, route, session).await;
    let project = fixture.root().join("project");
    let payload = json!({
        "summary": "The nightly import stops at the staging queue.",
        "rationale": "src/queue.rs:41 returns AttemptsExhausted",
    });
    let spec = json!({
        "decision_id": "finding-decision",
        "object_id": "finding-object",
        "domain_id": "memory",
        "decision_kind": "FINDING",
        "payload": payload,
        "source_id": "eidnara_memory",
        "source_revision": 1,
    });
    let operations = vec![json!({"op": "insert_decision", "spec": spec})];
    let commit = commit_request(&project, session, "finding", operations, vec![]);
    let committed = request_json(&client, route, commit).await;
    assert_eq!(committed["state"]["kind"], "available", "{committed}");

    let search = read_request(&project, session, "explicit_search", None);
    let read = request_json(&client, route, search).await;
    let rows = read["rows"].as_array().expect("the read answers rows");
    assert_eq!(rows.len(), 1, "{read}");
    assert_eq!(rows[0]["object"]["object_id"], "finding-object", "{read}");
    assert_eq!(rows[0]["decision"]["decision_kind"], "FINDING", "{read}");
    assert_eq!(rows[0]["decision"]["payload"], payload, "{read}");
    assert_eq!(rows[0]["labeled"], true, "{read}");
    drop(client);
    fixture.shutdown();
}

#[tokio::test]
async fn sigterm_releases_blocked_backend_and_cleans_runtime_state() {
    let mut fixture = FixtureProcess::start();
    let block = fixture.control(1, "block-next-call");
    assert_eq!(block["id"], 1);
    assert_eq!(block["ok"], true);
    let client = fixture.client().await;
    let route = fixture
        .open_route(
            &client,
            "model_execution",
            TargetKind::ManagementSurface,
            "sigterm-blocked",
        )
        .await;
    let response = request_json(&client, route, send_body(REDACTION_SENTINEL)).await;
    assert!(response["run_id"].is_string());

    let deadline = Instant::now() + BUDGET;
    while fixture.counters(2)["blocked"] != 1 {
        assert!(Instant::now() < deadline, "backend call never blocked");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    fixture.signal_term();
    drop(client);
    let output = fixture.wait_for_exit();
    assert!(!output.stdout.contains(REDACTION_SENTINEL));
    assert!(!output.stderr.contains(REDACTION_SENTINEL));
}

/// `cargo_build.rs` says what a build that saw them would cost. A name is taken out only where the test has it, so
/// each name that is asked for here was there.
#[test]
fn a_cargo_that_a_test_starts_sees_nothing_of_the_tests_package() {
    let command = without_the_tests_package(Command::new("cargo"));
    let taken: Vec<&str> = (command.get_envs())
        .map(|(name, value)| {
            assert_eq!(value, None, "{name:?} is taken out and not set");
            name.to_str().expect("a UTF-8 name")
        })
        .collect();
    // The build script of `ring` reads these.
    for name in [
        "CARGO_MANIFEST_DIR",
        "CARGO_PKG_NAME",
        "CARGO_PKG_VERSION_MAJOR",
        "CARGO_PKG_VERSION_MINOR",
        "CARGO_PKG_VERSION_PATCH",
        "CARGO_PKG_VERSION_PRE",
    ] {
        assert!(taken.contains(&name), "{name} is left: {taken:?}");
    }
    for name in ["PATH", "HOME", "CARGO_TARGET_DIR", "RUSTUP_TOOLCHAIN"] {
        assert!(!taken.contains(&name), "{name} is taken out");
    }
}

#[test]
fn cargo_metadata_has_only_the_eidnara_host_binary() {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(workspace_root())
        .output()
        .expect("cargo metadata runs");
    assert!(output.status.success(), "cargo metadata failed");
    let metadata: Value = serde_json::from_slice(&output.stdout).expect("metadata JSON");
    // Every workspace package counts: a second binary anywhere in the workspace is a second lifecycle entry point.
    let bins: Vec<&str> = metadata["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .flat_map(|package| package["targets"].as_array().expect("targets"))
        .filter(|target| {
            target["kind"]
                .as_array()
                .expect("target kind")
                .iter()
                .any(|kind| kind == "bin")
        })
        .map(|target| target["name"].as_str().expect("target name"))
        .collect();
    assert_eq!(bins, ["eidnara-host"]);
}

/// A body the handler refuses at the byte cap or at the resident charge ends in one error
/// terminal with the code the refusal always carried, and the session it named shows no
/// trace of it: no pass was received and no row was written. The same route then serves a
/// transform.
#[tokio::test]
async fn refused_bodies_emit_one_terminal_and_leave_no_dispatch_state() {
    let fixture = FixtureProcess::start();
    let client = fixture.client().await;
    let session = "direct-refusals";
    let primary = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    wait_for_store(&client, primary, session).await;

    let refuse = |body: Vec<u8>| {
        let client = &client;
        async move {
            let error = client
                .request(
                    primary,
                    body,
                    host_runtime::RequestOptions {
                        timeout: BUDGET,
                        ..host_runtime::RequestOptions::default()
                    },
                )
                .await
                .expect_err("the body is refused");
            (error.code().to_owned(), error.message().to_owned())
        }
    };

    // Over the facade cap on a facade route.
    let padded = format!(
        r#"{{"kind":"status","session_id":"{session}","pad":"{}"}}"#,
        "x".repeat(1024 * 1024)
    );
    let (code, message) = refuse(padded.into_bytes()).await;
    assert_eq!(code, "host.invalid_params", "{message}");

    // Over the transform cap on the transform route.
    let padded = format!(
        r#"{{"kind":"transform","session_id":"{session}","pad":"{}"}}"#,
        "x".repeat(32 * 1024 * 1024)
    );
    let (code, message) = refuse(padded.into_bytes()).await;
    assert_eq!(code, "host.invalid_params", "{message}");

    let dense_values = || {
        let mut values = b"[0".to_vec();
        for _ in 1..2_000_000 {
            values.extend_from_slice(b",0");
        }
        values.push(b']');
        values
    };
    let mut dense = format!(
        r#"{{"kind":"transform","session_id":"{session}","transform_page_id":"pages","x":"#
    )
    .into_bytes();
    dense.extend_from_slice(&dense_values());
    dense.push(b'}');
    let (code, message) = refuse(dense).await;
    assert_eq!(code, "host.invalid_params", "{message}");
    let mut complete = format!(
        r#"{{"kind":"transform","session_id":"{session}","serializer_profile":"owned-llmrunner","render_config":"direct-host-config","messages":[],"junk":"#
    )
    .into_bytes();
    complete.extend_from_slice(&dense_values());
    complete.push(b'}');
    let (code, message) = refuse(complete).await;
    assert_eq!(code, "host.invalid_params", "{message}");

    let status = request_json(
        &client,
        primary,
        json!({"kind": "status", "session_id": session}),
    )
    .await;
    assert!(
        status["pass_trace"].is_null(),
        "a refused body received no pass: {}",
        status["pass_trace"]
    );
    assert!(status["row_version"].is_null(), "{}", status["row_version"]);

    let response = request_json(
        &client,
        primary,
        json!({
            "kind": "transform",
            "boundary": null,
            "base_revision": "direct-host-base-2",
            "session_id": session,
            "serializer_profile": "owned-llmrunner",
            "render_config": "direct-host-config",
            "messages": [{
                "mid": "m1",
                "ordinal": 1,
                "ck": {
                    "role": "user",
                    "content": [{"kind": {"type": "text", "text": "after the refusals"}}],
                    "meta": {"harness_id": "m1"}
                }
            }]
        }),
    )
    .await;
    assert_eq!(response["status"], "ok", "{response}");
    // A settled pass's receipt is written by its after-pass job, after the response.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let status = loop {
        let status = request_json(
            &client,
            primary,
            json!({"kind": "status", "session_id": session}),
        )
        .await;
        if status["pass_trace"]["receive_count"].as_u64().unwrap_or(0) > 0
            || std::time::Instant::now() > deadline
        {
            break status;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    };
    assert_eq!(
        status["pass_trace"]["receive_count"], 1,
        "{}",
        status["pass_trace"]
    );

    client
        .close_route(primary)
        .await
        .expect("primary route closes");
    client.close().await.expect("managed client closes");
    fixture.shutdown();
}

/// A daemon started under a configuration home that its starter could not decode, so that U+FFFD stands in the name,
/// answers a bound route with memory off, although a file under that very name turns memory on. Under a name in UTF-8 the
/// same file leaves it on. Rejects a daemon that reads the first file or takes it for missing.
#[tokio::test]
async fn a_daemon_under_a_home_that_was_not_decoded_serves_no_memory() {
    for (home, expected) in [
        (
            "home-plain",
            "memory reads are served from canonical kernel state",
        ),
        ("home-\u{fffd}", "memory is off for this project"),
    ] {
        let root = tempfile::tempdir().expect("fixture state root");
        let config_home = root.path().join(home);
        fs::create_dir_all(config_home.join("eidnara")).expect("user tier directory");
        let on = r#"{ "memory": { "enabled": true } }"#;
        fs::write(config_home.join("eidnara/eidnara.jsonc"), on).expect("user tier");
        let fixture = support::direct_host::Launch::at(root.path().to_path_buf())
            .config_home(&config_home)
            .start();
        let client = fixture.client().await;
        let session = "undecoded-home";
        let route = fixture
            .open_route(&client, "context", TargetKind::ToolProvider, session)
            .await;
        wait_for_store(&client, route, session).await;

        let get = json!({"name": "eidnara_memory", "arguments": {"action": "get"}});
        let answer = request_json(&client, route, get).await.to_string();

        assert!(answer.contains(expected), "{home}: {answer}");
        client.close().await.expect("managed client closes");
        fixture.shutdown();
    }
}

/// A kernel store whose file is no database, which no later attempt opens, settles at `store_unsupported`, also where
/// standard error refuses the line that says so. A refused line does not leave the store at `store_starting`, the word
/// of one that is still opening.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_kernel_store_that_cannot_open_reads_unavailable_while_standard_error_refuses_the_line() {
    let root = tempfile::tempdir().expect("fixture state root");
    let kernel = root.path().join("eidnara/context/kernel");
    fs::create_dir_all(&kernel).expect("the store's directory");
    fs::write(kernel.join("kernel.sqlite"), [0x5a; 8192]).expect("a file of another kind");
    let full = fs::OpenOptions::new().write(true).open("/dev/full");
    let fixture = support::direct_host::Launch::at(root.path().to_path_buf())
        .stderr(full.expect("/dev/full opens").into())
        .start();
    let client = fixture.client().await;
    let session = "refused-line";
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, session)
        .await;
    let project = root.path().join("project");
    let request =
        daemon::kernel_route_fixtures::read_request(&project, session, "explicit_search", None);
    let deadline = Instant::now() + BUDGET;
    let state = loop {
        let state = request_json(&client, route, request.clone()).await["state"].clone();
        if state["reason"] != "store_starting" || Instant::now() >= deadline {
            break state;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert_eq!(
        state,
        json!({"kind": "unavailable", "reason": "store_unsupported"})
    );
    client.close().await.expect("managed client closes");
    fixture.shutdown();
}

/// The fixture daemon ends at a temporary directory of SQLite's that it cannot secure. Its cassette destination is
/// taken, which the fixture refuses further on, so a fixture that passed over the directory would end with those words.
#[test]
fn the_fixture_daemon_ends_at_a_temporary_directory_of_sqlites_that_it_cannot_secure() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().expect("state root");
    let directory = root.path().join("eidnara").join("sqlite-tmp");
    fs::create_dir_all(&directory).expect("a standing directory");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o777))
        .expect("a directory others can write");
    let occupied = root.path().join("occupied.cassette.json");
    fs::write(&occupied, b"trusted").expect("a cassette at the destination");
    let output = Command::new(fixture_binary())
        .arg("--state-root")
        .arg(root.path())
        .arg("--cassette-record")
        .arg(&occupied)
        .args(["--cassette-namespace", "eval-run:refused-start:1"])
        .output()
        .expect("the fixture runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    assert!(
        stderr.contains("SQLite temporary directory could not be secured")
            && !stderr.contains("cassette destination exists"),
        "{stderr}"
    );
    assert_eq!(mode(&directory), 0o777);
}
