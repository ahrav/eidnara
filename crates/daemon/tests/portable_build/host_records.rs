//! What a Find of the host's own records leaves behind on real processes: this crate's `eidnara-host` as the daemon and
//! as the gateway, over a data root of the test's own.

use std::path::Path;
use std::time::{Duration, Instant};

use portable_conformance::{BuildProvider, Memory, Provider as _, Statement};
use portable_contract::{MAX_CANDIDATE_FIELDS_TOTAL_BYTES, MAX_CANDIDATES, MemoryContent};
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};
use sha2::Digest as _;

use super::Build;
use super::data_files::scan;
use super::data_root::contents;
use super::gateway_process::{GatewayProcess, bind, find, handle_of, private_dir};

/// The text in the candidate's key and field, and the text in a memory, which the store keeps.
const MARKER: &str = "heliotrope";
const KEPT: &str = "saxifrage";

/// States `workspace` and seeds a memory with `summary` there, and waits for the daemon's row of the artifact that it
/// publishes with the text. The result is four of the places where a scan for a part of the summary finds what the store
/// keeps: the memory's row, the artifact's bytes, and its digest in its row and its name.
fn seeded(
    root: &Path,
    provider: &mut BuildProvider,
    workspace: &str,
    summary: &str,
) -> [String; 4] {
    let workspace = workspace.to_owned();
    let stated = Statement::Workspace {
        workspace: workspace.clone(),
        directory: None,
        existing_project: false,
        resolves: true,
        has_repository: true,
    };
    provider.seed(&stated).expect("the workspace is stated");
    let memory = Memory {
        content: MemoryContent {
            category: "FACT".to_owned(),
            summary: summary.to_owned(),
            rationale: String::new(),
        },
        writer: "assistant".to_owned(),
        lineage: "test".to_owned(),
        author: None,
        own: false,
    };
    let put = Statement::Put { workspace, memory };
    provider.seed(&put).expect("the memory is seeded");
    let digest = format!("{:x}", sha2::Sha256::digest(summary));
    let (directory, name) = digest.split_at(2);
    let kernel = "eidnara/context/kernel";
    let artifact = format!("{kernel}/artifacts/objects/{directory}/{name}");
    let deadline = Instant::now() + Duration::from_secs(60);
    let store = root.join(kernel).join("kernel.sqlite");
    let store = Connection::open_with_flags(store, OpenFlags::SQLITE_OPEN_READ_ONLY);
    let store = store.expect("the kernel's store opens");
    let row = "SELECT artifact_digest FROM evidence_meta WHERE artifact_digest = ?1";
    let mut row = store.prepare(row).expect("a query of the artifact's row");
    while !row.exists([&digest]).expect("the kernel's store reads") {
        assert!(Instant::now() < deadline, "no artifact holds the memory");
        std::thread::sleep(Duration::from_millis(50));
    }
    [
        format!("{kernel}/kernel.sqlite: cell decisions.decision_payload: value"),
        format!("{kernel}/kernel.sqlite: cell evidence_meta.artifact_digest: hex digest"),
        format!("{artifact}: bytes: value"),
        format!("{artifact}: name: hex digest"),
    ]
}

/// A marker in a candidate's key and field comes back in the answer of a Find of the candidates alone and of one of both
/// sources. Once the daemon is stopped, the scan finds neither it nor a digest of it, or of a key or field that held it,
/// under the data root, nor in the gateway's standard error behind its end, nor does it from a second
/// candidate that is no result, nor from the candidates of a Find whose budget ended before they were ranked. The control
/// is the same scan for a marker in a seeded memory, which finds the memory's words and its artifact's digest.
///
/// The scan does not see every form of a text, as its own page says: a keyed digest or the terms of an index pass it. So
/// the last two Finds are sent behind the daemon's stop, where the gateway is the one process left that can write under
/// the data root, and no byte of a file there differs behind them and behind the gateway's end; the stop itself changes a
/// file, which is the control that the comparison sees a write. A gateway that logs a candidate fails, and so does one
/// that keeps one in a file, hands it to the daemon to store, or writes an index of it behind the stop; an index that an
/// earlier Find left there, unchanged since, is not seen.
#[test]
fn a_candidate_stands_in_no_line_of_the_log_and_in_no_file_of_the_data_root() {
    let build = Build::new();
    let mut provider = build.provider();
    provider.open(None).expect("the build starts");
    let root = build.data_root();
    let (workspace, summary) = ("ws-hosted", format!("harbor {KEPT}"));
    let stored = seeded(&root, &mut provider, workspace, &summary);

    let mut gateway = GatewayProcess::start(&build.data_root(), &[]);
    let mut request = bind("b-1", workspace);
    request["bind"]["sources"] = json!(["memory", "host_records"]);
    let handle = handle_of(&gateway.exchange(&request), "b-1");
    let key = format!("key-{MARKER}");
    let asks = |id: &str, sources: Value| {
        let mut request = find(id, &handle, "harbor lantern");
        request["find"]["sources"] = sources;
        request["find"]["candidates"] = json!([{"source": "host_records", "key": key, "revision": 3,
            "fields": [format!("harbor lantern {MARKER}"), format!("{MARKER} by the pier")]},
            {"source": "host_records", "key": format!("{MARKER}-unmatched"), "revision": 1, "fields": [MARKER]}]);
        request
    };
    let first = json!({"source": "host_records", "key": key, "revision": 3});
    for (id, sources, count) in [
        ("f-1", json!(["host_records"]), 1),
        ("f-2", json!(["host_records", "memory"]), 2),
    ] {
        let found = gateway.exchange(&asks(id, sources));
        assert_eq!(found["results"][0], first, "{found}");
        assert_eq!(
            found["results"].as_array().map(Vec::len),
            Some(count),
            "{found}"
        );
    }
    let running = contents(&root);
    provider.stop().expect("the daemon stops");
    assert_eq!(build.state(), "stopped");
    let stopped = contents(&root);
    assert!(stopped != running, "the daemon's stop changed no file");
    let found = gateway.exchange(&asks("f-3", json!(["host_records"])));
    assert_eq!(found["results"], json!([first]), "{found}");
    // As many candidates and as much text as one Find may carry: its line alone takes longer to read than a millisecond.
    let field = format!("{MARKER} ").repeat(MAX_CANDIDATE_FIELDS_TOTAL_BYTES / (MARKER.len() + 1));
    let unranked: Vec<Value> = (0..MAX_CANDIDATES)
        .map(|at| json!({"source": "host_records", "key": format!("{MARKER}-{at}"), "revision": 1, "fields": [field]}))
        .collect();
    let mut spent = find("f-4", &handle, MARKER);
    spent["find"]["sources"] = json!(["host_records"]);
    spent["find"]["deadline_ms"] = json!(1);
    spent["find"]["candidates"] = json!(unranked);
    assert_eq!(
        gateway.exchange(&spent),
        json!({"request_id": "f-4", "results": [], "sources": [{"source": "host_records", "outcome": "unavailable"}]})
    );
    let behind = contents(&root);
    let lacking = |held: &[(String, Vec<u8>)], other: &[(String, Vec<u8>)]| -> Vec<String> {
        let files = held.iter().filter(|file| !other.contains(file));
        files.map(|(below, _)| below.clone()).collect()
    };
    let changed = [lacking(&behind, &stopped), lacking(&stopped, &behind)];
    assert_eq!(changed, [Vec::<String>::new(), Vec::new()]);
    let sent = [asks("", json!([])), spent];
    let sent =
        (sent.iter()).flat_map(|sent| sent["find"]["candidates"].as_array().expect("candidates"));
    let texts = sent.flat_map(|sent| [&sent["fields"][0], &sent["fields"][1], &sent["key"]]);
    let texts: Vec<&str> = texts.filter_map(Value::as_str).collect();
    assert_eq!(scan(&root, MARKER, &texts), Vec::<String>::new());
    let (status, left, log) = gateway.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
    assert!(
        contents(&root) == stopped,
        "the gateway's end changed a file"
    );

    let logged: Vec<Value> = (log.lines())
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect();
    let outcomes: Vec<_> = logged.iter().map(|note| &note["outcome"]).collect();
    assert_eq!(
        outcomes,
        [
            &json!("bound"),
            &json!("complete"),
            &json!("complete"),
            &json!("complete"),
            &json!("unavailable"),
            &Value::Null
        ]
    );
    let kept = scan(&root, KEPT, &[&summary]);
    assert!(stored.iter().all(|place| kept.contains(place)), "{kept:?}");
    let logged = private_dir();
    std::fs::write(logged.path().join("log"), log).expect("the log");
    assert_eq!(scan(logged.path(), MARKER, &texts), Vec::<String>::new());
}

/// One made-up text is a candidate's field in a first run of a build's daemon and a seeded memory in a second one, each
/// time answered by a Find. Behind the first run's stop the scan finds nothing of it under the data root, and behind the
/// second's the memory, its artifact and the artifact's digest. A scan that finds nothing anywhere fails.
#[test]
fn a_durable_value_is_found_where_a_transient_one_is_absent() {
    let (workspace, text) = ("ws-control", "a made up saffron heron waits by the lock");
    let build = Build::new();
    let root = build.data_root();
    let mut provider = build.provider();
    for source in ["host_records", "memory"] {
        provider.open(None).expect("the build starts");
        let mut request = find("f-1", "", "heron");
        request["find"]["sources"] = json!([source]);
        let mut stored = Vec::new();
        if source == "memory" {
            stored.extend(seeded(&root, &mut provider, workspace, text));
        } else {
            let own = json!({"source": source, "key": "k", "revision": 1, "fields": [text]});
            request["find"]["candidates"] = json!([own]);
        }
        let mut gateway = GatewayProcess::start(&root, &[]);
        let mut binding = bind("b-1", workspace);
        binding["bind"]["sources"] = json!([source]);
        request["find"]["handle"] = json!(handle_of(&gateway.exchange(&binding), "b-1"));
        let answer = gateway.exchange(&request);
        assert_eq!(answer["results"][0]["source"], source, "{answer}");
        assert_eq!(gateway.finish().0, 0);
        provider.stop().expect("the daemon stops");
        let found = scan(&root, "saffron heron", &[text]);
        if source == "host_records" {
            assert_eq!(found, Vec::<String>::new());
        } else {
            assert!(
                stored.iter().all(|place| found.contains(place)),
                "{found:?}"
            );
        }
    }
}
