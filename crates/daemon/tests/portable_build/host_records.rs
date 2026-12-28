//! What a Find of the host's own records leaves behind on real processes: this crate's `eidnara-host` as the daemon and
//! as the gateway, over a data root of the test's own.

use portable_conformance::{Memory, Provider as _, Statement};
use portable_contract::{MAX_CANDIDATE_FIELDS_TOTAL_BYTES, MAX_CANDIDATES, MemoryContent};
use serde_json::{Value, json};

use super::Build;
use super::data_root::{contents, files, holding};
use super::gateway_process::{GatewayProcess, bind, find, handle_of};

/// The text in the candidate's key and field, and the text in a memory, which the store keeps.
const MARKER: &str = "heliotrope";
const KEPT: &str = "saxifrage";

/// A marker in a candidate's key and field comes back in the answer of a Find of the candidates alone and of one of both
/// sources, and once the gateway and the daemon are stopped it stands in no line of the gateway's standard error and in
/// no file or file name under the data root, nor does it from a second candidate that is no result, nor from the
/// candidates of a Find whose budget ended before they were ranked. A marker in a seeded memory is the control that the
/// search of the files finds what is kept.
///
/// The search finds a candidate's text as it was sent, and a copy in another form passes it. So the last two Finds are
/// sent behind the daemon's stop, where the gateway is the one process left that can write under the data root, and no
/// byte of a file there differs behind them; the stop itself changes a file, which is the control that the comparison
/// sees a write. A gateway that logs a candidate, keeps it or an index of it in a file, hands it to the daemon to store,
/// or does one of these only for the candidates it left unranked, fails.
#[test]
fn a_candidate_stands_in_no_line_of_the_log_and_in_no_file_of_the_data_root() {
    let build = Build::new();
    let mut provider = build.provider();
    provider.open(None).expect("the build starts");
    let workspace = "ws-hosted";
    let stated = Statement::Workspace {
        workspace: workspace.to_owned(),
        directory: None,
        existing_project: false,
        resolves: true,
    };
    provider.seed(&stated).expect("the workspace is stated");
    let put = Statement::Put {
        workspace: workspace.to_owned(),
        memory: Memory {
            content: MemoryContent {
                category: "FACT".to_owned(),
                summary: format!("harbor {KEPT}"),
                rationale: String::new(),
            },
            writer: "assistant".to_owned(),
            lineage: "test".to_owned(),
            author: None,
            own: false,
        },
    };
    provider.seed(&put).expect("the memory is seeded");

    let mut gateway = GatewayProcess::start(&build.data_root(), &[]);
    let mut request = bind("b-1", workspace);
    request["bind"]["sources"] = json!(["memory", "host_records"]);
    let handle = handle_of(&gateway.exchange(&request), "b-1");
    let key = format!("key-{MARKER}");
    let asks = |id: &str, sources: Value| {
        let mut request = find(id, &handle, "harbor lantern");
        request["find"]["sources"] = sources;
        request["find"]["candidates"] = json!([{"source": "host_records", "key": key, "revision": 3,
            "fields": [format!("harbor lantern {MARKER}")]},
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
    let root = build.data_root();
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
    let (status, left, log) = gateway.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));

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
    assert!(!log.contains(MARKER), "{log}");
    let [kept, marked] = holding(&root, &[KEPT, MARKER])
        .try_into()
        .expect("two lists");
    assert_ne!(kept, Vec::<String>::new());
    assert_eq!(marked, Vec::<String>::new());
    for file in files(&root) {
        let below = file.strip_prefix(&root).expect("below the root");
        assert!(!below.to_string_lossy().contains(MARKER), "{below:?}");
    }
}
