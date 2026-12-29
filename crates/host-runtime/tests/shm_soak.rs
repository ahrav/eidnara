mod support;

use std::time::{Duration, Instant};

use host_runtime::{Client, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use support::TestHost;
use support::process_resources::{await_envelope, serial_blocking_runtime, stabilize};

const QUIESCENCE: Duration = Duration::from_secs(10);
const RSS_TOLERANCE_BYTES: u64 = 16 * 1024 * 1024;

async fn cycle(host: &TestHost, ordinal: u64) {
    let deadline = Instant::now() + QUIESCENCE;
    let client = loop {
        match Client::connect(host.publication_path()).await {
            Ok(client) => break client,
            Err(_) if Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Err(error) => panic!("connect ring: {error}"),
        }
    };
    let route = client
        .open_route(
            RouteTarget {
                module_id: support::LINKED_MODULE_ID.to_owned(),
                kind: TargetKind::ToolProvider,
            },
            RouteIdentity {
                project_root: "/tmp/shm-soak".into(),
                harness: "shm-soak".to_owned(),
                session: format!("cycle-{ordinal}"),
                principal: None,
                consumer_module_id: None,
                consumer_launch_nonce: None,
                consumer_capabilities: Vec::new(),
                admission_facts: None,
                credential_fingerprints: Default::default(),
                provider_addresses: Default::default(),
            },
        )
        .await
        .expect("open route");
    let body = support::mode_body(serde_json::json!({"mode": "echo", "cycle": ordinal}));
    let response = client
        .request(route, body.clone(), RequestOptions::default())
        .await
        .expect("ring request");
    assert_eq!(response.body, body);
    client.close_route(route).await.expect("close route");
    client.close().await.expect("close client");
}

async fn run_soak(cycles: Option<u64>, duration: Option<Duration>) {
    let host = TestHost::start_with(|config| config.limits.max_connections = 1).await;
    for ordinal in 0..4 {
        cycle(&host, ordinal).await;
    }
    let baseline = stabilize(std::process::id(), QUIESCENCE).await;
    let started = Instant::now();
    let mut ordinal = 0;
    loop {
        if cycles.is_some_and(|limit| ordinal >= limit)
            || duration.is_some_and(|limit| started.elapsed() >= limit)
        {
            break;
        }
        cycle(&host, ordinal).await;
        await_envelope(
            std::process::id(),
            baseline,
            RSS_TOLERANCE_BYTES,
            QUIESCENCE,
            &format!("soak cycle {ordinal}"),
        )
        .await;
        ordinal += 1;
    }
    assert!(ordinal > 0, "soak must execute at least one measured cycle");
    host.shutdown_gracefully().await;
}

#[test]
fn short_soak_keeps_fd_mapping_thread_and_rss_envelopes_bounded() {
    serial_blocking_runtime().block_on(run_soak(Some(8), None));
}

#[test]
#[ignore = "multi-hour resource soak; run with EIDNARA_SHM_SOAK_SECONDS=<secs> cargo test -p host-runtime --test shm_soak -- --ignored long_soak"]
fn long_soak_keeps_fd_mapping_thread_and_rss_envelopes_bounded() {
    // `--include-ignored` sweeps must not start a multi-hour run by accident, so
    // the duration is opt-in through the environment rather than defaulted.
    let Ok(value) = std::env::var("EIDNARA_SHM_SOAK_SECONDS") else {
        eprintln!("EIDNARA_SHM_SOAK_SECONDS is unset; skipping the long soak");
        return;
    };
    let seconds = value
        .parse::<u64>()
        .expect("EIDNARA_SHM_SOAK_SECONDS must be an integer");
    assert!(seconds > 0, "EIDNARA_SHM_SOAK_SECONDS must be positive");
    serial_blocking_runtime().block_on(run_soak(None, Some(Duration::from_secs(seconds))));
}
