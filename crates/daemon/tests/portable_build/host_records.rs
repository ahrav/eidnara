//! What a Find of the host's own records leaves behind on real processes: this crate's `eidnara-host` as the daemon and
//! as the gateway, over a data root of the test's own.

use std::path::{Path, PathBuf};

use portable_conformance::{Memory, Provider as _, Statement};
use portable_contract::MemoryContent;
use serde_json::{Value, json};

use super::Build;
use super::gateway_process::{GatewayProcess, bind, find, handle_of};

/// The text in the candidate's key and field, and the text in a memory, which the store keeps.
const MARKER: &str = "heliotrope";
const KEPT: &str = "saxifrage";

/// Every regular file under `root`.
fn files(root: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(root).expect("a directory of the data root");
    let entries = entries.map(|entry| entry.expect("an entry"));
    let below = entries.flat_map(|entry| {
        let kind = entry.file_type().expect("a file type");
        match (kind.is_dir(), kind.is_file()) {
            (true, _) => files(&entry.path()),
            (_, true) => vec![entry.path()],
            _ => Vec::new(),
        }
    });
    below.collect()
}

/// A marker in a candidate's key and field comes back in the answer of a Find of the candidates alone and of one of both
/// sources, and once the gateway and the daemon are stopped it stands in no line of the gateway's standard error and in
/// no file under the data root. A marker in a seeded memory is the control that the search of the files finds what is
/// kept. A gateway that logs a candidate, keeps it in a file or hands it to the daemon to store fails.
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
        },
    };
    provider.seed(&put).expect("the memory is seeded");

    let mut gateway = GatewayProcess::start(&build.data_root(), &[]);
    let mut request = bind("b-1", workspace);
    request["bind"]["sources"] = json!(["memory", "host_records"]);
    let handle = handle_of(&gateway.exchange(&request), "b-1");
    let key = format!("key-{MARKER}");
    for (id, sources, count) in [
        ("f-1", json!(["host_records"]), 1),
        ("f-2", json!(["host_records", "memory"]), 2),
    ] {
        let mut request = find(id, &handle, "harbor lantern");
        request["find"]["sources"] = sources;
        request["find"]["candidates"] = json!([{"source": "host_records", "key": key, "revision": 3,
            "fields": [format!("harbor lantern {MARKER}")]}]);
        let found = gateway.exchange(&request);
        let first = json!({"source": "host_records", "key": key, "revision": 3});
        assert_eq!(found["results"][0], first, "{found}");
        assert_eq!(
            found["results"].as_array().map(Vec::len),
            Some(count),
            "{found}"
        );
    }
    let (status, left, log) = gateway.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
    provider.stop().expect("the daemon stops");
    assert_eq!(build.state(), "stopped");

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
            &Value::Null
        ]
    );
    assert!(!log.contains(MARKER), "{log}");
    let files = files(&build.data_root());
    let holding = |text: &str| -> Vec<&PathBuf> {
        let holds = |file: &&PathBuf| {
            let bytes = std::fs::read(file).expect("a file of the data root");
            bytes
                .windows(text.len())
                .any(|window| window == text.as_bytes())
        };
        files.iter().filter(holds).collect()
    };
    assert_ne!(holding(KEPT), Vec::<&PathBuf>::new(), "of {files:?}");
    assert_eq!(holding(MARKER), Vec::<&PathBuf>::new());
}
