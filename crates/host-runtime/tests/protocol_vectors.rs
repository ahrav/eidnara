//! These tests compare protocol literals against independent wire vectors.
//! These tests use vectors from `docs/host-wire-protocol.md` and verify live-connection framing.
//! The host must apply the specified framing dispositions to each live connection.
//!
//! The test oracle in `support::raw_client` decodes committed expected literals.
//! These tests do not ask the host to generate expected bytes (protocol §14.1).

mod support;

use std::time::Duration;

use host_runtime::{
    BindOutcome, Client, HealthReport, HostHandler, HostInit, InitError, ManifestSnapshot,
    ProjectList, ProjectPage, RequestCtx, RequestOutcome, RouteHandle, RouteIdentity, RouteTarget,
    StoredProject,
};
use support::raw_client::{
    self, CLIENT_DOMAIN, FLAGS_INTERACTIVE, FLAGS_PURE_HEADER, HEADER_LEN, RawClient,
    SERVER_DOMAIN, TY_ERROR, TY_GOODBYE, TY_HELLO, TY_HELLO_ACK, TY_PING, TY_PUSH, TY_REQUEST,
    TY_RESPONSE, TY_STREAM_DATA, TY_STREAM_END,
};
use support::{
    CompositeTestHost, LINKED_MODULE_ID, StubComponent, StubPage, StubProjects, TestHandler,
    TestHost,
};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

const BUDGET: Duration = Duration::from_secs(5);
const VECTOR_DAEMON_VER: &str = "eidnara-host/0.1.0";

/// `vector_inputs` uses the protocol's canonical proof inputs.
fn vector_inputs() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    (
        (0x00u8..=0x1f).collect(),
        (0x20u8..=0x3f).collect(),
        (0x40u8..=0x5f).collect(),
        (0x60u8..=0x6f).collect(),
    )
}

#[test]
fn committed_auth_proof_vectors_pin_the_construction() {
    let (key, client_nonce, server_nonce, daemon_id) = vector_inputs();

    let expected_server_proof: [u8; 32] = [
        221, 41, 211, 39, 105, 38, 36, 227, 218, 146, 108, 140, 44, 161, 195, 104, 113, 23, 2, 206,
        170, 141, 151, 35, 1, 27, 126, 57, 158, 85, 209, 112,
    ];
    let expected_client_auth: [u8; 32] = [
        161, 15, 9, 216, 159, 94, 127, 234, 216, 165, 252, 37, 93, 56, 218, 59, 100, 52, 116, 18,
        7, 55, 91, 207, 160, 45, 227, 141, 45, 118, 114, 228,
    ];

    assert_eq!(
        raw_client::proof(
            &key,
            SERVER_DOMAIN,
            &client_nonce,
            &server_nonce,
            VECTOR_DAEMON_VER,
            &daemon_id
        ),
        expected_server_proof.to_vec(),
        "server proof construction drifted from the committed vector"
    );
    assert_eq!(
        raw_client::proof(
            &key,
            CLIENT_DOMAIN,
            &client_nonce,
            &server_nonce,
            VECTOR_DAEMON_VER,
            &daemon_id
        ),
        expected_client_auth.to_vec(),
        "client proof construction drifted from the committed vector"
    );

    // Server and client domains must produce distinct proofs.
    assert_ne!(expected_server_proof, expected_client_auth);
}

#[test]
fn doc_committed_auth_vectors_match_the_pinned_arrays() {
    let doc_path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/host-wire-protocol.md");
    let doc = std::fs::read_to_string(&doc_path).expect("read docs/host-wire-protocol.md");

    let json_line = |field: &str| -> serde_json::Value {
        let line = doc
            .lines()
            .find(|line| line.starts_with('{') && line.contains(&format!("\"{field}\":")))
            .unwrap_or_else(|| panic!("doc has no JSON line carrying {field}"));
        serde_json::from_str(line).unwrap_or_else(|err| panic!("doc {field} JSON: {err}"))
    };
    let bytes = |value: &serde_json::Value| -> Vec<u8> {
        value
            .as_array()
            .expect("byte array")
            .iter()
            .map(|byte| u8::try_from(byte.as_u64().expect("byte")).expect("byte range"))
            .collect()
    };

    let server = json_line("server_proof");
    assert_eq!(
        bytes(&server["server_proof"]),
        [
            221, 41, 211, 39, 105, 38, 36, 227, 218, 146, 108, 140, 44, 161, 195, 104, 113, 23, 2,
            206, 170, 141, 151, 35, 1, 27, 126, 57, 158, 85, 209, 112
        ],
        "doc server_proof drifted from the committed vector"
    );
    assert_eq!(
        server["daemon_ver"].as_str(),
        Some(VECTOR_DAEMON_VER),
        "doc ServerProof daemon_ver drifted from the vector inputs"
    );
    assert_eq!(
        bytes(&server["server_nonce"]),
        (0x40u8..=0x5f).collect::<Vec<_>>()
    );
    assert_eq!(
        bytes(&server["daemon_id"]),
        (0x60u8..=0x6f).collect::<Vec<_>>()
    );

    let client = json_line("client_auth");
    assert_eq!(
        bytes(&client["client_auth"]),
        [
            161, 15, 9, 216, 159, 94, 127, 234, 216, 165, 252, 37, 93, 56, 218, 59, 100, 52, 116,
            18, 7, 55, 91, 207, 160, 45, 227, 141, 45, 118, 114, 228
        ],
        "doc client_auth drifted from the committed vector"
    );

    let hello = json_line("client_nonce");
    assert_eq!(
        bytes(&hello["client_nonce"]),
        (0x20u8..=0x3f).collect::<Vec<_>>()
    );

    let inputs_line = doc
        .lines()
        .find(|line| line.starts_with("Those proofs use key bytes"))
        .expect("doc restates the proof inputs");
    assert!(
        inputs_line.contains(&format!("daemon version `{VECTOR_DAEMON_VER}`")),
        "doc proof-input prose names a different daemon version: {inputs_line}"
    );
}

/// The production `compute_proof` and the test-local oracle must agree on every tuple, not
/// only on the committed one. Each input is perturbed alone, the daemon version is varied
/// across lengths that change its length prefix, and both domains are covered.
#[test]
fn production_proof_matches_the_oracle_across_perturbed_tuples() {
    let (key, client_nonce, server_nonce, daemon_id) = vector_inputs();
    let client_nonce: [u8; 32] = client_nonce.try_into().expect("client nonce length");
    let server_nonce: [u8; 32] = server_nonce.try_into().expect("server nonce length");
    let daemon_id: [u8; 16] = daemon_id.try_into().expect("daemon id length");

    // The version mutations vary the version's bytes and its length prefix. The multibyte
    // version has a byte length (19) that differs from its character count (18), so a
    // length prefix counted in characters diverges from the oracle.
    const MULTIBYTE_VERSION: &str = "eidnara-h\u{f6}st/0.1.0";
    assert_eq!(MULTIBYTE_VERSION.len(), 19);
    assert_eq!(MULTIBYTE_VERSION.chars().count(), 18);
    // Each entry perturbs one input of the baseline tuple and nothing else. Every array
    // flips its first, middle, and last byte; the daemon id is 16 bytes, so its flips are
    // its own. A short key and a long key exercise HMAC's key padding and key hashing paths.
    type Tuple = (Vec<u8>, [u8; 32], [u8; 32], &'static str, [u8; 16]);
    type Mutation = (&'static str, fn(&mut Tuple));
    let mutations: [Mutation; 18] = [
        ("key[0]", |t| t.0[0] ^= 0xff),
        ("key[15]", |t| t.0[15] ^= 0xff),
        ("key[31]", |t| t.0[31] ^= 0xff),
        ("client_nonce[0]", |t| t.1[0] ^= 0xff),
        ("client_nonce[15]", |t| t.1[15] ^= 0xff),
        ("client_nonce[31]", |t| t.1[31] ^= 0xff),
        ("server_nonce[0]", |t| t.2[0] ^= 0xff),
        ("server_nonce[15]", |t| t.2[15] ^= 0xff),
        ("server_nonce[31]", |t| t.2[31] ^= 0xff),
        ("daemon_id[0]", |t| t.4[0] ^= 0xff),
        ("daemon_id[7]", |t| t.4[7] ^= 0xff),
        ("daemon_id[15]", |t| t.4[15] ^= 0xff),
        ("daemon_ver \"eidnara-host/0.1.1\"", |t| {
            t.3 = "eidnara-host/0.1.1"
        }),
        ("daemon_ver \"e\"", |t| t.3 = "e"),
        (
            "daemon_ver (long)",
            |t| t.3 = "eidnara-host/10.100.1000-rc.1+build.12345678901234567890",
        ),
        ("daemon_ver (multibyte)", |t| t.3 = MULTIBYTE_VERSION),
        ("short key", |t| t.0 = vec![0x42]),
        ("long key", |t| t.0 = (0u8..=255).collect()),
    ];
    let baseline: Tuple = (
        key,
        client_nonce,
        server_nonce,
        VECTOR_DAEMON_VER,
        daemon_id,
    );
    let mut tuples: Vec<(&'static str, Tuple)> = vec![("baseline", baseline.clone())];
    for (label, mutate) in mutations {
        let mut tuple = baseline.clone();
        mutate(&mut tuple);
        assert_ne!(tuple, baseline, "{label} must change the tuple");
        tuples.push((label, tuple));
    }

    let mut seen = std::collections::BTreeSet::new();
    for (label, (key, client_nonce, server_nonce, daemon_ver, daemon_id)) in &tuples {
        for (domain_label, domain, domain_bytes) in [
            ("server", host_runtime::SERVER_PROOF_DOMAIN, SERVER_DOMAIN),
            ("client", host_runtime::CLIENT_AUTH_DOMAIN, CLIENT_DOMAIN),
        ] {
            let production = host_runtime::compute_proof(
                key,
                domain,
                client_nonce,
                server_nonce,
                daemon_ver,
                daemon_id,
            );
            let oracle = raw_client::proof(
                key,
                domain_bytes,
                client_nonce,
                server_nonce,
                daemon_ver,
                daemon_id,
            );
            assert_eq!(
                production.to_vec(),
                oracle,
                "{domain_label} proof for {label} disagrees with the oracle"
            );
            assert!(
                seen.insert(production),
                "{domain_label} proof for {label} collides with another tuple"
            );
        }
    }
}

/// The committed `route.open` control header: length 167, request,
/// Interactive/Normal, channel 0, epoch 0, correlation 1.
const ROUTE_OPEN_CONTROL_HEADER_HEX: &str = "a700000000020000000000000100000000000000";

#[test]
fn committed_header_vectors_decode_to_their_documented_fields() {
    let control = hex_to_bytes(ROUTE_OPEN_CONTROL_HEADER_HEX);
    assert_eq!(control.len(), HEADER_LEN);
    let decoded = raw_client::decode_header(&control);
    assert_eq!(decoded.len, 167);
    assert_eq!(decoded.ty, TY_REQUEST);
    assert_eq!(decoded.flags, FLAGS_INTERACTIVE);
    assert_eq!(decoded.channel, 0);
    assert_eq!(decoded.epoch, 0);
    assert_eq!(decoded.corr, 1);
    assert_eq!(
        raw_client::header(167, TY_REQUEST, FLAGS_INTERACTIVE, 0, 0, 1),
        control,
        "encoding must reproduce the committed control header"
    );

    // The routed request uses header values: length 44, Background/Normal, channel 7, and epoch 77.
    // correlation 2.
    let routed = hex_to_bytes("2c000000000407004d0000000200000000000000");
    let decoded = raw_client::decode_header(&routed);
    assert_eq!(decoded.len, 44);
    assert_eq!(decoded.ty, TY_REQUEST);
    assert_eq!(decoded.flags, 0b0000_0100);
    assert_eq!(decoded.channel, 7);
    assert_eq!(decoded.epoch, 77);
    assert_eq!(decoded.corr, 2);
    assert_eq!(
        raw_client::header(44, TY_REQUEST, 0b0000_0100, 7, 77, 2),
        routed
    );
}

#[test]
fn canonical_route_open_body_is_167_bytes() {
    let canonical = concat!(
        r#"{"op":"route.open","target":{"kind":"tool_provider","module_id":"context"},"#,
        r#""identity":{"project_root":"/workspace/project","harness":"opencode","session":"session-1"}}"#
    );
    assert_eq!(
        canonical.len(),
        167,
        "the documented control header declares 167 body bytes"
    );
    // The header fixture must encode `canonical.len()`; decoding it with the test-local
    // decoder fails if `canonical` changes without re-encoding the header.
    let control = hex_to_bytes(ROUTE_OPEN_CONTROL_HEADER_HEX);
    assert_eq!(
        raw_client::decode_header(&control).len as usize,
        canonical.len(),
        "the committed control header must declare the canonical body's length"
    );
    // The fixture literal must remain valid input to the host.
    let parsed: serde_json::Value = serde_json::from_str(canonical).expect("canonical JSON");
    assert_eq!(parsed["op"], "route.open");
    assert_eq!(parsed["target"]["module_id"], LINKED_MODULE_ID);
}

fn hex_to_bytes(hex: &str) -> Vec<u8> {
    assert!(hex.len().is_multiple_of(2), "hex must be byte-aligned");
    (0..hex.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).expect("hex digit"))
        .collect()
}

#[tokio::test]
async fn host_authenticates_against_the_independent_oracle() {
    let host = TestHost::start().await;
    let client = host.client().await;
    assert_eq!(client.daemon_ver, "eidnara-host/test");
    drop(client);
    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn every_valid_role_claim_gets_identical_admission() {
    let host = TestHost::start().await;
    for role in ["client", "watchdog", "provider", ""] {
        let mut client = RawClient::connect_with_role(&host.info, role)
            .await
            .unwrap_or_else(|err| panic!("role {role:?} must authenticate identically: {err}"));
        // Reporting metadata cannot grant access beyond the operations available without it.
        let corr = client
            .control(&serde_json::json!({"op": "catalog.list"}))
            .await
            .expect("catalog");
        let frame = client.frame_within(BUDGET).await.expect("catalog reply");
        assert_eq!(frame.corr, corr);
        assert_eq!(frame.ty, TY_RESPONSE);
        let unsupported = client
            .control(&serde_json::json!({"op": "supervisor.restart", "module_id": "x"}))
            .await
            .expect("unsupported op");
        let frame = client.frame_within(BUDGET).await.expect("reply");
        assert_eq!(frame.corr, unsupported);
        assert_eq!(frame.error_code(), "unsupported_operation");
    }
    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn auth_message_at_the_cap_is_valid_and_over_it_closes() {
    let host = TestHost::start().await;

    // JSON whitespace padding produces a valid 4,096-byte body.
    let mut stream = raw_client::connect_unauthenticated(&host.info)
        .await
        .expect("connect");
    let nonce: Vec<u8> = (0u8..32).collect();
    let base = serde_json::json!({"client_nonce": nonce, "role": "client"});
    let mut body = serde_json::to_vec(&base).expect("hello");
    let pad = 4096 - body.len();
    // Padding `role` makes the message exactly the size cap.
    let padded_role = format!("client{}", " ".repeat(pad));
    body = serde_json::to_vec(&serde_json::json!({
        "client_nonce": nonce,
        "role": padded_role
    }))
    .expect("padded hello");
    assert_eq!(body.len(), 4096, "fixture must sit exactly on the cap");
    write_len_prefixed(&mut stream, &body).await;
    // The expected response proves that the request was accepted.
    let reply = read_len_prefixed(&mut stream).await.expect("server proof");
    assert!(reply["server_proof"].is_array());
    drop(stream);

    // 4,096-byte limit.
    let mut stream = raw_client::connect_unauthenticated(&host.info)
        .await
        .expect("connect");
    let nonce: Vec<u8> = (0u8..32).collect();
    let base = serde_json::to_vec(&serde_json::json!({
        "client_nonce": nonce,
        "role": "client"
    }))
    .expect("hello");
    let padded_role = format!("client{}", " ".repeat(4097 - base.len()));
    let oversize = serde_json::to_vec(&serde_json::json!({
        "client_nonce": (0u8..32).collect::<Vec<_>>(),
        "role": padded_role
    }))
    .expect("oversize hello");
    assert_eq!(oversize.len(), 4097);
    write_len_prefixed(&mut stream, &oversize).await;
    assert!(
        read_len_prefixed(&mut stream).await.is_none(),
        "an over-cap auth message must not receive a reply"
    );

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn malformed_and_wrong_proof_handshakes_close_without_envelope_traffic() {
    let host = TestHost::start().await;

    // Malformed JSON.
    let mut stream = raw_client::connect_unauthenticated(&host.info)
        .await
        .expect("connect");
    write_len_prefixed(&mut stream, b"{not json").await;
    assert!(read_len_prefixed(&mut stream).await.is_none());

    let mut stream = raw_client::connect_unauthenticated(&host.info)
        .await
        .expect("connect");
    let short: Vec<u8> = (0u8..16).collect();
    write_len_prefixed(
        &mut stream,
        &serde_json::to_vec(&serde_json::json!({"client_nonce": short, "role": "client"}))
            .expect("hello"),
    )
    .await;
    assert!(read_len_prefixed(&mut stream).await.is_none());

    // After a valid `Hello` with an invalid client proof, the host must close without reading or writing an envelope frame.
    let mut stream = raw_client::connect_unauthenticated(&host.info)
        .await
        .expect("connect");
    let nonce: Vec<u8> = (0u8..32).collect();
    write_len_prefixed(
        &mut stream,
        &serde_json::to_vec(&serde_json::json!({"client_nonce": nonce, "role": "client"}))
            .expect("hello"),
    )
    .await;
    let _server = read_len_prefixed(&mut stream).await.expect("server proof");
    write_len_prefixed(
        &mut stream,
        &serde_json::to_vec(&serde_json::json!({"client_auth": vec![0u8; 32]})).expect("bad auth"),
    )
    .await;
    let mut buf = [0u8; 1];
    use tokio::io::AsyncReadExt;
    let read = tokio::time::timeout(BUDGET, stream.read(&mut buf))
        .await
        .expect("host must close promptly");
    assert!(
        matches!(read, Ok(0) | Err(_)),
        "a failed proof must yield EOF, never frame bytes"
    );

    host.shutdown_gracefully().await;
}

/// Each structurally illegal frame retires its generation without an `Error` frame or resynchronization (protocol §6.3, AE2, V13-V15, V17, V42).
#[tokio::test]
async fn structural_corruption_is_rejected_before_dispatch() {
    struct Case {
        name: &'static str,
        bytes: Vec<u8>,
    }

    let cases = vec![
        Case {
            // The former 21-byte layout put a version byte at offset 4. Its routed Request
            // declaring a one-byte body reads, in the 20-byte layout, as a consumer-originated
            // StreamEnd, and the host retires the generation before dispatch.
            name: "former 21-byte routed request",
            bytes: vec![
                1,
                0,
                0,
                0,
                4,
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                7,
                0,
                77,
                0,
                0,
                0,
                2,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
            ],
        },
        Case {
            name: "unknown frame type",
            bytes: raw_client::header(0, 99, FLAGS_PURE_HEADER, 0, 0, 0),
        },
        Case {
            name: "reserved flag bit",
            bytes: raw_client::header(0, TY_GOODBYE, 0b1000_0000, 0, 0, 0),
        },
        Case {
            name: "reserved priority value",
            bytes: raw_client::header(0, TY_GOODBYE, 0b0000_0110, 0, 0, 0),
        },
        Case {
            name: "reserved admission value",
            bytes: raw_client::header(0, TY_GOODBYE, 0b0011_0000, 0, 0, 0),
        },
        Case {
            name: "sheddable on a delivered frame type",
            bytes: raw_client::header(0, TY_REQUEST, 0b0010_0010, 0, 0, 1),
        },
        Case {
            name: "nonzero epoch on the control channel",
            bytes: raw_client::header(0, TY_REQUEST, FLAGS_INTERACTIVE, 0, 4, 1),
        },
        Case {
            name: "binary pure-header frame",
            bytes: raw_client::header(0, TY_GOODBYE, 0b0000_0001, 0, 0, 0),
        },
        Case {
            name: "last pure-header frame",
            bytes: raw_client::header(0, TY_GOODBYE, 0b0000_1000, 0, 0, 0),
        },
        Case {
            name: "Expedite pure-header frame",
            bytes: raw_client::header(0, TY_GOODBYE, 0b0001_0000, 0, 0, 0),
        },
        Case {
            name: "pure-header frame declaring a body",
            bytes: {
                let mut wire = raw_client::header(4, TY_CANCEL_LOCAL, FLAGS_PURE_HEADER, 1, 1, 1);
                wire.extend_from_slice(b"body");
                wire
            },
        },
        Case {
            name: "body declaration over 64 MiB",
            bytes: raw_client::header(
                MAX_BODY_LEN_LOCAL + 1,
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                7,
                1,
                1,
            ),
        },
        Case {
            name: "consumer-originated Response",
            bytes: raw_client::header(0, TY_RESPONSE, FLAGS_INTERACTIVE, 7, 1, 1),
        },
        Case {
            name: "consumer-originated StreamData",
            bytes: raw_client::header(0, TY_STREAM_DATA, FLAGS_INTERACTIVE, 7, 1, 1),
        },
        Case {
            name: "consumer-originated StreamEnd",
            bytes: raw_client::header(0, TY_STREAM_END, FLAGS_INTERACTIVE, 7, 1, 1),
        },
        Case {
            name: "consumer-originated Error",
            bytes: raw_client::header(0, TY_ERROR, FLAGS_INTERACTIVE, 7, 1, 1),
        },
        Case {
            name: "consumer-originated Push",
            bytes: raw_client::header(0, TY_PUSH, FLAGS_INTERACTIVE, 7, 1, 0),
        },
        Case {
            name: "role-invalid Hello",
            bytes: raw_client::header(0, TY_HELLO, FLAGS_INTERACTIVE, 0, 0, 1),
        },
        Case {
            name: "role-invalid HelloAck",
            bytes: raw_client::header(0, TY_HELLO_ACK, FLAGS_INTERACTIVE, 0, 0, 1),
        },
        Case {
            name: "consumer-originated Ping",
            bytes: raw_client::header(0, TY_PING, FLAGS_PURE_HEADER, 0, 0, 1),
        },
        Case {
            name: "routed request with zero epoch",
            bytes: raw_client::header(0, TY_REQUEST, FLAGS_INTERACTIVE, 7, 0, 1),
        },
        Case {
            name: "zero correlation on a control request",
            bytes: raw_client::header(0, TY_REQUEST, FLAGS_INTERACTIVE, 0, 0, 0),
        },
    ];

    let host = TestHost::start().await;
    for case in cases {
        let mut client = host.client().await;
        if let Err(error) = client.send_raw(&case.bytes).await {
            // The ring producer validates header/body agreement before
            // publication. Shapes it can reject there never reach the host.
            assert_eq!(error.kind(), std::io::ErrorKind::Other, "{}", case.name);
            let message = error.to_string();
            assert!(
                message.contains("wire header disagrees with committed body")
                    || message == "incomplete frame body",
                "{}: unexpected producer rejection: {error}",
                case.name
            );
            continue;
        }

        let frames = client.drain_until_close(Duration::from_secs(2)).await;
        assert!(
            frames.is_empty(),
            "{}: corruption must not produce a frame, got {frames:?}",
            case.name
        );
        assert!(
            client.closed_within(Duration::from_secs(2)).await,
            "{}: the generation must be retired",
            case.name
        );
    }
    assert_eq!(
        host.handler.dispatch_count(),
        0,
        "structural corruption must never reach the handler"
    );
    host.shutdown_gracefully().await;
}

const TY_CANCEL_LOCAL: u8 = 6;
const MAX_BODY_LEN_LOCAL: u32 = 64 * 1024 * 1024;

#[tokio::test]
async fn pure_header_frames_accept_any_valid_priority() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(
            LINKED_MODULE_ID,
            "/workspace/project",
            "opencode",
            "priority",
        )
        .await
        .expect("route");

    client
        .send_frame(
            TY_CANCEL_LOCAL,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            999_999,
            &[],
        )
        .await
        .expect("Interactive Cancel");
    let corr = client
        .control(&serde_json::json!({"op": "catalog.list"}))
        .await
        .expect("catalog after Cancel");
    let frame = client.frame_within(BUDGET).await.expect("catalog response");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.ty, TY_RESPONSE);

    client
        .send_frame(TY_GOODBYE, 0b0000_0100, channel, epoch, 0, &[])
        .await
        .expect("Background route Goodbye");
    let corr = client
        .control(&serde_json::json!({"op": "catalog.list"}))
        .await
        .expect("catalog after Background Goodbye");
    let frame = client.frame_within(BUDGET).await.expect("catalog response");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.ty, TY_RESPONSE);

    client
        .send_frame(TY_GOODBYE, FLAGS_PURE_HEADER, 0, 0, 0, &[])
        .await
        .expect("connection Goodbye");
    assert!(client.closed_within(BUDGET).await);
    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn clean_eof_before_a_header_is_orderly() {
    let host = TestHost::start().await;
    let client = host.client().await;
    drop(client);
    // An orderly close must leave the host serving other connections.
    let mut next = host.client().await;
    let corr = next
        .control(&serde_json::json!({"op": "catalog.list"}))
        .await
        .expect("catalog");
    let frame = next.frame_within(BUDGET).await.expect("reply");
    assert_eq!(frame.corr, corr);
    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn control_body_at_the_profile_cap_is_read_and_over_it_is_rejected() {
    let host = TestHost::start().await;
    let mut client = host.client().await;

    // JSON whitespace padding produces a valid, admitted 65,536-byte body.
    // The reply to the whitespace-padded valid JSON proves the host read the full 65,536-byte body.
    let mut body =
        serde_json::to_vec(&serde_json::json!({"op": "catalog.list"})).expect("catalog body");
    let pad = 65_536 - body.len();
    body.pop();
    body.extend(std::iter::repeat_n(b' ', pad));
    body.push(b'}');
    assert_eq!(body.len(), 65_536);
    let corr = client.next_corr();
    client
        .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, 0, 0, corr, &body)
        .await
        .expect("send at cap");
    let frame = client.frame_within(BUDGET).await.expect("reply at cap");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.ty, TY_RESPONSE);

    let prefix = br#"{"op":"catalog.list","padding":""#;
    let suffix = br#""}"#;
    let mut oversize = Vec::with_capacity(65_537);
    oversize.extend_from_slice(prefix);
    oversize.extend(std::iter::repeat_n(
        b'p',
        65_537 - prefix.len() - suffix.len(),
    ));
    oversize.extend_from_slice(suffix);
    assert_eq!(oversize.len(), 65_537);
    serde_json::from_slice::<serde_json::Value>(&oversize).expect("valid over-cap JSON");
    let corr = client.next_corr();
    client
        .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, 0, 0, corr, &oversize)
        .await
        .expect("send oversize control");
    let frame = client
        .frame_within(BUDGET)
        .await
        .expect("oversize terminal");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.error_code(), "invalid_control_request");

    // The next frame is served normally after the rejected reservation.
    let corr = client
        .control(&serde_json::json!({"op": "catalog.list"}))
        .await
        .expect("post-drain catalog");
    let frame = client.frame_within(BUDGET).await.expect("post-drain reply");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.ty, TY_RESPONSE);

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn a_maximum_size_frame_stays_interoperable() {
    let host = TestHost::start_with(|config| {
        config.limits.max_resident_bytes = host_runtime::config::MIN_RESIDENT_BYTES + 64 * 1024;
    })
    .await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, "/workspace/project", "opencode", "big")
        .await
        .expect("route");

    // Exactly 64 MiB of valid JSON: the profile must accept one such frame.
    let prefix = br#"{"mode":"len","pad":""#;
    let suffix = br#""}"#;
    let pad = MAX_BODY_LEN_LOCAL as usize - prefix.len() - suffix.len();
    let mut body = Vec::with_capacity(MAX_BODY_LEN_LOCAL as usize);
    body.extend_from_slice(prefix);
    body.extend(std::iter::repeat_n(b'a', pad));
    body.extend_from_slice(suffix);
    assert_eq!(body.len(), MAX_BODY_LEN_LOCAL as usize);

    let corr = client.next_corr();
    client
        .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, channel, epoch, corr, &body)
        .await
        .expect("send maximum-size frame");

    let frame = client
        .frame_within(Duration::from_secs(60))
        .await
        .expect("maximum-size frame must be answered");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.ty, TY_RESPONSE);
    assert_eq!(
        frame.json()["received_bytes"].as_u64(),
        Some(u64::from(MAX_BODY_LEN_LOCAL)),
        "the handler must observe every declared byte"
    );

    host.shutdown_gracefully().await;
}

async fn write_len_prefixed(stream: &mut tokio::net::UnixStream, body: &[u8]) {
    use tokio::io::AsyncWriteExt;
    stream
        .write_all(&(body.len() as u32).to_le_bytes())
        .await
        .expect("write length");
    stream.write_all(body).await.expect("write body");
}

async fn read_len_prefixed(stream: &mut tokio::net::UnixStream) -> Option<serde_json::Value> {
    use tokio::io::AsyncReadExt;
    let mut len_bytes = [0u8; 4];
    match tokio::time::timeout(BUDGET, stream.read_exact(&mut len_bytes)).await {
        Ok(Ok(_)) => {}
        _ => return None,
    }
    let len = u32::from_le_bytes(len_bytes);
    if len > 4096 {
        return None;
    }
    let mut body = vec![0u8; len as usize];
    match tokio::time::timeout(BUDGET, stream.read_exact(&mut body)).await {
        Ok(Ok(_)) => serde_json::from_slice(&body).ok(),
        _ => None,
    }
}

#[tokio::test]
async fn host_shutdown_response_bytes_are_pinned() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let corr = client
        .control(&serde_json::json!({"op": "host.shutdown"}))
        .await
        .expect("send shutdown");
    let deadline = tokio::time::Instant::now() + BUDGET;
    let frame = loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        let frame = client.frame_within(remaining).await.expect("frame");
        if frame.corr == corr && frame.ty != raw_client::TY_PING {
            break frame;
        }
    };
    assert_eq!(frame.ty, TY_RESPONSE);
    // `FLAGS_INTERACTIVE | FLAGS_LAST` encodes interactive priority in bits 1–2 and the last-frame flag in bit 3.
    assert_eq!(frame.flags, FLAGS_INTERACTIVE | 0b0000_1000);
    assert_eq!(frame.channel, 0);
    assert_eq!(frame.epoch, 0);
    assert_eq!(frame.body, br#"{"op":"host.shutdown"}"#.to_vec());
    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn three_component_catalog_order_is_pinned() {
    let (context, local_embeddings, model_execution) = support::stub_trio();
    let composite = host_runtime::StaticComposite::new(context, local_embeddings, model_execution)
        .expect("distinct component ids");
    let host = support::CompositeTestHost::start(composite, |_config| {}).await;
    let mut client = host.client().await;

    let corr = client
        .control(&serde_json::json!({"op": "catalog.list"}))
        .await
        .expect("send catalog.list");
    let frame = client.frame_within(BUDGET).await.expect("catalog");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.ty, TY_RESPONSE);
    let body = frame.json();
    let ids: Vec<&str> = body["modules"]
        .as_array()
        .expect("modules array")
        .iter()
        .map(|module| module["module_id"].as_str().expect("module_id"))
        .collect();
    assert_eq!(ids, ["context", "local_embeddings", "model_execution"]);
    assert_eq!(
        body["host_ops"],
        serde_json::json!([
            "route.open",
            "catalog.list",
            "host.shutdown",
            "host.status",
            "host.projects",
            "host.project.export_page"
        ])
    );

    host.shutdown().await.expect("graceful shutdown");
}

const PROJECTS: &[u8] = br#"{"op":"host.projects"}"#;

/// A host whose `context` answers `projects`, and its three components.
async fn projects_host(
    projects: StubProjects,
    bound: Option<Duration>,
) -> (CompositeTestHost, [StubComponent; 3]) {
    let (context, local_embeddings, model_execution) = support::stub_trio();
    let context = context.with_projects(projects);
    let stubs = [context, local_embeddings, model_execution];
    let [context, local_embeddings, model_execution] = stubs.clone();
    let composite = host_runtime::StaticComposite::new(context, local_embeddings, model_execution)
        .expect("distinct component ids");
    let host = CompositeTestHost::start(composite, |config| {
        if let Some(bound) = bound {
            config.timing.projects_bound = bound;
        }
    })
    .await;
    (host, stubs)
}

/// Sends the committed request and returns the body of the one answer to it.
async fn projects_answer(client: &mut RawClient) -> Vec<u8> {
    let corr = client.next_corr();
    client
        .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, 0, 0, corr, PROJECTS)
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("answer");
    assert_eq!((frame.ty, frame.corr), (TY_RESPONSE, corr));
    assert_eq!(raw_client::control_response_violation(&frame), None);
    frame.body
}

fn stored(at: usize, path_bytes: usize) -> StoredProject {
    StoredProject {
        digest: format!("{at:064x}"),
        path: Some(format!("/{}", "p".repeat(path_bytes - 1))),
        directory: Some("absent"),
        memories: 1,
        ..StoredProject::default()
    }
}

/// V57: the first projects that fit 65,536 bytes, in the order of their digests, with the count of the others.
///
/// Rejects an answer over the bound, which a client drops, a cut that nobody is told of, and one that passes over a
/// project that does not fit for a shorter one behind it.
#[tokio::test]
async fn v57_projects_stop_at_the_channel_0_bound_and_count_the_rest() {
    // Around the array and a count of one digit stand 65 bytes, and 134 around the path of an object.
    let whole = 65_536 - 65 - 134;
    for (paths, left_out, held) in [
        (vec![whole], 0, 1),
        (vec![whole + 1], 0, 0),
        (vec![whole + 1, 10], 3, 0),
        // The comma between two objects counts, and so does a second digit of the count.
        (vec![32_601, 32_601], 0, 2),
        (vec![32_601, 32_602], 0, 1),
        (vec![whole, 10], 9, 0),
        // Ten are one digit longer than the nine that are left once the object is held.
        (vec![whole], 9, 1),
        (vec![whole + 1], 9, 0),
        (vec![4_096; 256], 0, 15),
        (vec![4_096; 256], 44, 15),
    ] {
        let projects = paths.iter().enumerate();
        let list = ProjectList {
            projects: projects.map(|(at, bytes)| stored(at, *bytes)).collect(),
            more: left_out,
        };
        let (host, stubs) = projects_host(StubProjects::List(list), None).await;
        let mut client = host.client().await;
        let body = projects_answer(&mut client).await;
        assert!(body.len() <= 65_536, "{}", body.len());
        if paths == [whole] || paths == [32_601, 32_601] {
            assert_eq!(body.len(), 65_536);
        }
        let answer: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
        assert_eq!(answer["op"], "host.projects");
        assert_eq!(answer["state"], "available");
        let digests = answer["projects"].as_array().expect("projects").iter();
        let digests: Vec<_> = digests.map(|project| project["digest"].clone()).collect();
        let expected: Vec<_> = (0..held).map(|at| format!("{at:064x}")).collect();
        assert_eq!(digests, expected);
        assert_eq!(answer["more"], paths.len() + left_out - held);
        // The read is of `context` alone, and no route is bound or dispatched to.
        assert_eq!(stubs.each_ref().map(StubComponent::bind_count), [0, 0, 0]);
        assert_eq!(
            stubs.each_ref().map(StubComponent::project_read_count),
            [1, 0, 0]
        );
        assert_eq!(
            stubs.each_ref().map(StubComponent::dispatch_count),
            [0, 0, 0]
        );
        host.shutdown().await.expect("graceful shutdown");
    }
}

/// V57: one `unavailable` answer where the handler has no list, panics or is still at work at the bound, and the
/// connection serves on. Rejects a host that ends with the callback's bound, and one that answers a second time.
#[tokio::test]
async fn v57_projects_are_unavailable_once_where_the_handler_gives_no_list() {
    for (projects, bound) in [
        (StubProjects::Unavailable, None),
        (StubProjects::Panic, None),
        (StubProjects::Hang, Some(Duration::from_millis(1))),
    ] {
        let (host, stubs) = projects_host(projects, bound).await;
        let mut client = host.client().await;
        for reads in 1..=2 {
            let body = projects_answer(&mut client).await;
            let answer: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
            let unavailable = serde_json::json!({"op": "host.projects", "state": "unavailable"});
            assert_eq!(answer, unavailable);
            assert_eq!(stubs[0].project_read_count(), reads);
        }
        // The next frame answers the next request.
        let corr = client
            .control(&serde_json::json!({"op": "host.status"}))
            .await
            .expect("send");
        let frame = client.frame_within(BUDGET).await.expect("status");
        assert_eq!((frame.ty, frame.corr), (TY_RESPONSE, corr));
        host.shutdown().await.expect("graceful shutdown");
    }
}

/// V57: a handler that has no list of projects answers `unavailable`, and a peer without the key reaches none.
#[tokio::test]
async fn v57_projects_ask_nothing_of_a_handler_without_a_list_or_for_a_peer_without_the_key() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let body = projects_answer(&mut client).await;
    let answer: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
    assert_eq!(answer["state"], "unavailable");
    host.shutdown_gracefully().await;

    let (host, stubs) = projects_host(StubProjects::List(ProjectList::default()), None).await;
    // The request itself on the setup socket, in the place of the proof: the host ends the connection.
    let mut keyless = raw_client::connect_unauthenticated(&host.info)
        .await
        .expect("connects");
    let len = u32::try_from(PROJECTS.len()).unwrap();
    let mut request = raw_client::header(len, TY_REQUEST, FLAGS_INTERACTIVE, 0, 0, 1);
    request.extend_from_slice(PROJECTS);
    let _ = keyless.write_all(&request).await;
    let mut answered = Vec::new();
    let read = tokio::time::timeout(BUDGET, keyless.read_to_end(&mut answered)).await;
    assert!(read.is_ok(), "the host ends the connection");
    let answered = String::from_utf8_lossy(&answered);
    assert!(!answered.contains("host.projects"), "{answered}");
    assert_eq!(stubs[0].project_read_count(), 0);
    // A peer with the key is answered, and the handler is told the deadline of one second.
    let ahead = std::time::Instant::now();
    let mut client = host.client().await;
    projects_answer(&mut client).await;
    assert_eq!(stubs[0].project_read_count(), 1);
    let (one, told) = (Duration::from_secs(1), stubs[0].project_deadline().unwrap());
    assert!(ahead + one <= told && told <= std::time::Instant::now() + one);
    assert_eq!(host_runtime::HostTiming::default().projects_bound, one);
    // The bind count rises with a route, so its zeros above say something.
    let route = client
        .route_open("context", "/made-up", "opencode", "s")
        .await;
    route.expect("route");
    assert_eq!(stubs[0].bind_count(), 1);
    host.shutdown().await.expect("graceful shutdown");
}

/// V57: a path counts with the bytes that it takes in the answer. Each escape character takes six of them there.
#[tokio::test]
async fn v57_a_path_counts_with_its_escapes() {
    // With "/" and two letters, as many bytes as the longest path that fits.
    let escapes = "\u{1b}".repeat((65_536 - 65 - 134 - 3) / 6);
    for (path, held) in [(format!("/pp{escapes}"), 1), (format!("/ppp{escapes}"), 0)] {
        let project = StoredProject {
            path: Some(path.clone()),
            ..stored(0, 1)
        };
        let list = ProjectList {
            projects: vec![project],
            more: 0,
        };
        let (host, _stubs) = projects_host(StubProjects::List(list), None).await;
        let body = projects_answer(&mut host.client().await).await;
        let answer: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
        let projects = answer["projects"].as_array().expect("projects");
        assert_eq!(
            (projects.len(), &answer["more"]),
            (held, &(1 - held).into())
        );
        if held == 1 {
            assert_eq!(body.len(), 65_536);
            assert_eq!(projects[0]["path"], path);
        }
        host.shutdown().await.expect("graceful shutdown");
    }
}

/// A host whose `context` answers `page`, and that component.
async fn page_host(page: StubPage) -> (CompositeTestHost, StubComponent) {
    let (context, local_embeddings, model_execution) = support::stub_trio();
    let context = context.with_page(page);
    let stub = context.clone();
    let composite = host_runtime::StaticComposite::new(context, local_embeddings, model_execution)
        .expect("distinct component ids");
    (CompositeTestHost::start(composite, |_| {}).await, stub)
}

fn asked(after: &str, snapshot: &str) -> ProjectPage {
    ProjectPage {
        project: "0123456789abcdef".repeat(4),
        after: after.to_owned(),
        snapshot: snapshot.to_owned(),
    }
}

/// V58: the handler's object is the `answer`, whatever its size, and the handler is told the project, the row and the
/// state that were asked. The managed client takes an answer over 65,536 bytes, and the connection serves on behind it.
/// No route is bound or dispatched to. A handler without a page, and one that panics, is answered once as
/// `unavailable`.
///
/// Rejects a client that drops the connection at the cap of a channel-0 body, and a host that cuts the answer there.
#[tokio::test]
async fn v58_a_page_of_a_whole_project_is_answered_on_no_route() {
    let unavailable =
        serde_json::json!({"state": {"kind": "unavailable", "reason": "store_unavailable"}});
    for (bytes, panics) in [(10, false), (200_000, false), (0, true), (0, false)] {
        let object =
            serde_json::json!({"state": {"kind": "available"}, "rows": ["r".repeat(bytes)]});
        let (page, expected) = match (bytes, panics) {
            (0, true) => (StubPage::Panic, &unavailable),
            (0, false) => (StubPage::Unavailable, &unavailable),
            _ => (StubPage::Answer(object.to_string().into_bytes()), &object),
        };
        let (host, stub) = page_host(page).await;
        let client = Client::connect(host.publication_path())
            .await
            .expect("connects");
        for (after, snapshot) in [("", ""), ("row\"1", "state")] {
            let page = asked(after, snapshot);
            let answer = client
                .project_export_page(&page, BUDGET)
                .await
                .expect("an answer");
            assert_eq!(answer, *expected);
            assert_eq!(stub.pages_asked().last(), Some(&page));
        }
        client
            .host_status()
            .await
            .expect("the connection serves on");
        client.close().await.expect("closes");
        assert_eq!((stub.bind_count(), stub.dispatch_count()), (0, 0));

        // The bytes of the request and of the answer as the document has them.
        let mut raw = host.client().await;
        let request = format!(
            r#"{{"op":"host.project.export_page","project":"{}","after":"","snapshot":""}}"#,
            "0123456789abcdef".repeat(4)
        );
        let corr = raw.next_corr();
        raw.send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            0,
            0,
            corr,
            request.as_bytes(),
        )
        .await
        .expect("send");
        let frame = raw.frame_within(BUDGET).await.expect("answer");
        assert_eq!((frame.ty, frame.corr), (TY_RESPONSE, corr));
        let body = format!(r#"{{"op":"host.project.export_page","answer":{expected}}}"#);
        assert!(frame.body == body.as_bytes(), "the answer differs");
        assert_eq!(stub.pages_asked().len(), 3);
        host.shutdown().await.expect("graceful shutdown");
    }
}

/// V58: a request of another form is refused and reaches no handler.
#[tokio::test]
async fn v58_a_page_of_another_form_is_refused_ahead_of_the_handler() {
    let (host, stub) = page_host(StubPage::Unavailable).await;
    let mut client = host.client().await;
    let digest = "0123456789abcdef".repeat(4);
    for body in [
        serde_json::json!({"after": "", "snapshot": ""}),
        serde_json::json!({"project": digest, "after": ""}),
        serde_json::json!({"project": digest, "snapshot": ""}),
        serde_json::json!({"project": digest, "after": null, "snapshot": null}),
        serde_json::json!({"project": digest, "after": "row", "snapshot": ""}),
        serde_json::json!({"project": digest, "after": "", "snapshot": "state"}),
        serde_json::json!({"project": digest.to_uppercase(), "after": "", "snapshot": ""}),
        serde_json::json!({"project": digest[1..], "after": "", "snapshot": ""}),
        serde_json::json!({"project": format!("project:{digest}"), "after": "", "snapshot": ""}),
    ] {
        let mut body = body;
        body["op"] = "host.project.export_page".into();
        let corr = client.control(&body).await.expect("send");
        let frame = client.frame_within(BUDGET).await.expect("the refusal");
        assert_eq!((frame.ty, frame.corr), (TY_ERROR, corr), "{body}");
        assert_eq!(frame.json()["code"], "invalid_control_request", "{body}");
    }
    assert_eq!(stub.pages_asked(), []);
    host.shutdown().await.expect("graceful shutdown");
}

/// V58: the read ends with its connection, and the host stops with one under way.
///
/// Rejects a read that only a bound of its own ends, which a stop of the host would wait for.
#[tokio::test]
async fn v58_a_page_under_way_ends_with_its_connection_and_with_the_host() {
    let told = std::sync::Arc::new(tokio::sync::Notify::new());
    let (host, stub) = page_host(StubPage::UntilCancelled(told.clone())).await;
    let ask = serde_json::to_value(asked("", "")).expect("strings");
    for is_last in [false, true] {
        let mut client = host.client().await;
        let mut body = ask.clone();
        body["op"] = "host.project.export_page".into();
        client.control(&body).await.expect("send");
        let begun = async {
            while stub.pages_asked().len() < 1 + usize::from(is_last) {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        };
        tokio::time::timeout(BUDGET, begun)
            .await
            .expect("the read begins");
        if is_last {
            host.shutdown().await.expect("graceful shutdown");
            tokio::time::timeout(BUDGET, told.notified())
                .await
                .expect("the read ends");
            return;
        }
        drop(client);
        tokio::time::timeout(BUDGET, told.notified())
            .await
            .expect("the read ends");
    }
}

/// A handler that is no composite, whose projects are `answer`.
struct Direct {
    inner: TestHandler,
    answer: StubProjects,
}

impl HostHandler for Direct {
    fn manifests(&self) -> Vec<ManifestSnapshot> {
        self.inner.manifests()
    }

    async fn initialize(&self, init: HostInit) -> Result<(), InitError> {
        self.inner.initialize(init).await
    }

    async fn bind(
        &self,
        route: RouteHandle,
        target: RouteTarget,
        identity: RouteIdentity,
    ) -> BindOutcome {
        self.inner.bind(route, target, identity).await
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        self.inner.handle(ctx).await
    }

    async fn route_gone(&self, route: RouteHandle) {
        self.inner.route_gone(route).await;
    }

    fn projects(
        &self,
        _deadline: std::time::Instant,
    ) -> impl Future<Output = Option<ProjectList>> + Send {
        let is_early = matches!(self.answer, StubProjects::PanicAtOnce);
        assert!(!is_early, "the handler panics ahead of its future");
        self.answer.answer()
    }

    async fn health(&self) -> HealthReport {
        self.inner.health().await
    }

    async fn shutdown(&self) {
        self.inner.shutdown().await;
    }
}

/// V57: the host itself takes the panic of a handler, in its future, ahead of it and where the bound drops it, and the
/// connection serves on. Rejects a host that leaves it to a composite, whose request then ends with no answer.
#[tokio::test]
async fn v57_projects_are_unavailable_where_a_handler_that_is_no_composite_panics() {
    for answer in [
        StubProjects::Panic,
        StubProjects::PanicAtOnce,
        StubProjects::HangAndPanicInDrop,
    ] {
        let inner = TestHandler::new();
        let host = CompositeTestHost::start(Direct { inner, answer }, |config| {
            config.timing.projects_bound = Duration::from_millis(50);
        })
        .await;
        let mut client = host.client().await;
        for _ in 0..2 {
            let body = projects_answer(&mut client).await;
            let answer: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
            assert_eq!(answer["state"], "unavailable");
        }
        let status = serde_json::json!({"op": "host.status"});
        let corr = client.control(&status).await.expect("send");
        let status = client.frame_within(BUDGET).await.expect("the status");
        assert_eq!((status.ty, status.corr), (TY_RESPONSE, corr));
        host.shutdown().await.expect("graceful shutdown");
    }
}

/// V57: the one second bounds the read and not the way of its answer. A list that was given ahead of the bound waits for
/// its bytes of the egress budget past it, and is one `available` answer still.
#[tokio::test]
async fn v57_a_list_given_in_time_is_available_however_long_its_bytes_wait() {
    let bound = Duration::from_millis(50);
    let answer = StubProjects::List(ProjectList {
        projects: vec![stored(0, 10)],
        more: 0,
    });
    let inner = TestHandler::new();
    let handler = Direct {
        inner: inner.clone(),
        answer,
    };
    let host = CompositeTestHost::start(handler, |config| {
        config.timing.projects_bound = bound;
        config.timing.frame_deadline = Duration::from_secs(20);
    })
    .await;
    let mut holder = host.client().await;
    let mut client = host.client().await;
    // One handler reserves the whole egress budget and waits.
    let (channel, epoch) = holder
        .route_open(LINKED_MODULE_ID, "/made-up", "opencode", "holder")
        .await
        .expect("route");
    let held = holder.next_corr();
    let reserve =
        serde_json::json!({"mode": "reserve_then_await_completion", "bytes": 64 * 1024 * 1024});
    let reserve = support::mode_body(reserve);
    holder
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            held,
            &reserve,
        )
        .await
        .expect("send");
    let landed = async {
        while inner.output_reservation_count() == 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    let landed = tokio::time::timeout(Duration::from_secs(30), landed).await;
    landed.expect("the reservation lands");

    let corr = client.next_corr();
    client
        .send_frame(TY_REQUEST, FLAGS_INTERACTIVE, 0, 0, corr, PROJECTS)
        .await
        .expect("send");
    let early = client.frame_within(bound * 6).await;
    assert!(
        matches!(&early, Err(error) if error.starts_with("timed out")),
        "the answer waits for its bytes: {early:?}"
    );
    inner.release_completion();
    let frame = client.frame_within(Duration::from_secs(30)).await;
    let frame = frame.expect("the answer");
    assert_eq!((frame.ty, frame.corr), (TY_RESPONSE, corr));
    let answer = frame.json();
    assert_eq!(answer["state"], "available", "{answer}");
    assert_eq!(answer["projects"][0]["digest"], "0".repeat(64));
    // One answer: the next frame is of the next request.
    projects_answer(&mut client).await;
    host.shutdown().await.expect("graceful shutdown");
}
