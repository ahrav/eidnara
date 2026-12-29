//! A Find of `memory` and `host_records` against the fixture daemon: another workspace's rows move no byte of its
//! answer, and a binding that reaches no memory still ranks the host's candidates.

use std::path::Path;

use portable_contract::{BindRequest, Candidate, FindRequest};
use portable_gateway::Gateway;
use serde_json::{Value, json};

use super::find::find_request;
use super::memory_off::{KEPT, OFF, checkout, end, project_tier, switch_memory, user_tier};
use super::{
    BETA_ROOT, Daemon, bind_request, decoded, find, handle_of, insert_decision, mapped, put,
    seeded, start,
};

/// `request` for a binding of both sources.
pub(super) fn of_both(request: BindRequest) -> BindRequest {
    BindRequest {
        sources: vec!["memory".to_owned(), "host_records".to_owned()],
        ..request
    }
}

/// A Find of both sources for `query` that carries the candidates `strong` and `weak`.
pub(super) fn find_both(handle: &str, query: &str, strong: &str, weak: &str) -> FindRequest {
    let candidate = |key: &str, text: &str| Candidate {
        source: "host_records".to_owned(),
        key: key.to_owned(),
        revision: 4,
        fields: vec![text.to_owned()],
    };
    FindRequest {
        sources: vec!["memory".to_owned(), "host_records".to_owned()],
        candidates: Some(vec![candidate("weak", weak), candidate("strong", strong)]),
        ..find_request(handle, query, 2)
    }
}

pub(super) fn hosted(key: &str) -> Value {
    json!({"source": "host_records", "key": key, "revision": 4})
}

pub(super) fn answer(results: Vec<Value>) -> Value {
    let complete =
        |source| json!({"source": source, "outcome": "complete", "freshness": "current"});
    json!({"request_id": "f-1", "results": results, "sources": [complete("memory"), complete("host_records")]})
}

/// Another workspace's newer rows, more than the first page of a scan asks for and each with more of the words than any
/// record of the answer, move no byte of it: a gateway or a page that gives one a place, or counts one, changes it.
#[tokio::test]
async fn a_find_of_both_sources_is_byte_equal_beside_another_workspaces_newer_rows() {
    let daemon = Daemon::start().await;
    let kept = seeded(&daemon, "ws-alpha", &put("kept", "harbor lantern")).await;
    // The one row of the workspace fills the scan bound, so a row of another that counted would pass it.
    let mut gateway = daemon.gateway().with_clock(start).with_scan_bound(1);
    let bound = gateway
        .bind(&of_both(bind_request("b-1", &[1], "ws-alpha", "p-1")))
        .await;
    let request = find_both(
        &handle_of(&bound),
        "harbor lantern quay beacon",
        "harbor lantern quay",
        "quay",
    );
    let before = find(&gateway, &request).await;
    let kept =
        json!({"source": "memory", "key": kept.object_id, "revision": 1, "label": "inferred"});
    assert_eq!(decoded(&before), answer(vec![hosted("strong"), kept]));

    let beta = Path::new(BETA_ROOT);
    for part in 0..3 {
        let rows = (0..200)
            .map(|row| {
                let id = format!("beta-{part}-{row}");
                insert_decision(&id, "harbor lantern quay beacon", json!({}))
            })
            .collect();
        daemon.commit(beta, &format!("beta-{part}"), rows).await;
    }
    let served = daemon.read(beta, None).await;
    let rows = served["rows"].as_array().expect("rows").len();
    assert!(
        rows > 512,
        "the other workspace's rows pass a first page: {rows}"
    );
    let after = find(&gateway, &request).await;
    assert_eq!(after, before, "{}", String::from_utf8_lossy(&after));
    gateway.close().await;
}

/// What a gateway newly bound to the project at `checkout` answers to a Find of both sources for a word of the kept
/// memory, which the stronger candidate holds too.
async fn found(daemon: &Daemon, checkout: &Path) -> Value {
    let mut gateway: Gateway = daemon.gateway().with_clock(start);
    let bound = gateway
        .bind(&of_both(mapped("b-1", "ws-switch", checkout)))
        .await;
    let request = find_both(
        &handle_of(&bound),
        "plugin",
        "a plugin",
        "none of the words",
    );
    let found = decoded(&find(&gateway, &request).await);
    // A Find of the candidates alone answers them whatever the binding reaches.
    let alone = FindRequest {
        sources: vec!["host_records".to_owned()],
        ..request
    };
    let alone = decoded(&find(&gateway, &alone).await);
    assert_eq!(alone["results"], json!([hosted("strong")]), "{alone}");
    assert_eq!(alone["sources"][0]["outcome"], "complete", "{alone}");
    end(daemon, gateway).await;
    found
}

/// A binding that reaches no memory, because the user or the project turned it off or because the user's file cannot be
/// read whole, answers a Find of both sources with the candidates and `complete` for each, and so one of the candidates
/// alone. The first Bind is the control
/// that the memory is there to find. A gateway that refuses the source where memory is off, or reports the memory as
/// missing, fails.
#[tokio::test]
async fn a_binding_that_reaches_no_memory_still_ranks_the_candidates() {
    for (name, tier, unread) in [
        (
            "the user's switch",
            user_tier as fn(&Daemon, &Path) -> _,
            false,
        ),
        ("the project's switch", project_tier, false),
        ("a file that is not read whole", user_tier, true),
    ] {
        let daemon = Daemon::start().await;
        let checkout = checkout(&daemon, "checkout");
        daemon.plugin_put(&checkout, KEPT).await;
        let kept = json!({"source": "memory", "key": KEPT, "revision": 1, "label": "inferred"});
        assert_eq!(
            found(&daemon, &checkout).await,
            answer(vec![kept, hosted("strong")]),
            "{name}"
        );
        let file = tier(&daemon, &checkout);
        if unread {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "").unwrap();
        } else {
            switch_memory(&daemon, &checkout, &file, OFF).await;
        }
        assert_eq!(
            found(&daemon, &checkout).await,
            answer(vec![hosted("strong")]),
            "{name}"
        );
    }
}

/// Every regular file under `root`, with its bytes.
fn files_under(root: &Path, out: &mut Vec<(std::path::PathBuf, Vec<u8>)>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            files_under(&path, out);
        } else if kind.is_file()
            && let Ok(bytes) = std::fs::read(&path)
        {
            out.push((path, bytes));
        }
    }
}

/// Outside seat h264: the contract says of `host_records` that "the provider keeps nothing", and a Bind of version 2
/// names the source `transient` and `memory` `durable`, with no source of the class `reference`. Four marked candidates
/// go through forty Finds (of both sources and of the candidates alone, as results and as records that the query does
/// not match), and then no file under the daemon's data root or under the gateway's home and user tier holds a word of a
/// candidate, a piece of one (its first and its last six letters), or the SHA-256 of a candidate's text. A wrong
/// implementation that this rejects: one that writes a candidate, a part of it or its digest into a store, a queue, a
/// cache file or a log under those roots. The words are the contract cell's of the seat's `markers.ts`.
#[tokio::test]
async fn a_finds_candidates_leave_no_byte_under_the_data_root() {
    use sha2::{Digest, Sha256};
    const WORDS: [[&str; 3]; 4] = [
        ["hxrufikugane", "hxfikatekudi", "hxraligomuro"],
        ["hxdonasapogu", "hxpepifisova", "hxbusapuvime"],
        ["hxnitidebibo", "hxbazanofepu", "hxmobibekega"],
        ["hxzedumomate", "hxlugizanuli", "hxvikuliruzo"],
    ];
    let daemon = Daemon::start().await;
    seeded(&daemon, "ws-alpha", &put("kept", "harbor lantern")).await;
    let mut gateway = daemon.gateway().with_clock(start);
    let bound = gateway
        .bind(&of_both(bind_request("b-1", &[1, 2], "ws-alpha", "p-1")))
        .await;
    let classes: Vec<(String, Value)> = serde_json::to_value(&bound).unwrap()["capabilities"]
        .as_array()
        .expect("capabilities")
        .iter()
        .map(|capability| {
            (
                capability["source"].as_str().unwrap().to_owned(),
                capability["retention"].clone(),
            )
        })
        .collect();
    assert_eq!(
        classes,
        [
            ("memory".to_owned(), json!("durable")),
            ("host_records".to_owned(), json!("transient"))
        ]
    );
    let texts: Vec<String> = WORDS
        .iter()
        .enumerate()
        .map(|(n, [s, q, k])| {
            format!(
                "marked candidate {n}: harbor silent {s} quoted {q} handle {k} {}",
                "lorem ".repeat(300 + 7 * n)
            )
        })
        .collect();
    let candidates: Vec<Candidate> = texts
        .iter()
        .enumerate()
        .map(|(n, text)| Candidate {
            source: "host_records".to_owned(),
            key: format!("host-key-{n}"),
            revision: 4,
            fields: vec![text.clone()],
        })
        .collect();
    let handle = handle_of(&bound);
    let mut found = 0;
    for round in 0..10 {
        for (sources, query) in [
            (
                vec!["memory", "host_records"],
                format!("harbor {}", WORDS[round % 4][2]),
            ),
            (vec!["host_records"], WORDS[(round + 1) % 4][2].to_owned()),
            (vec!["memory", "host_records"], "lantern".to_owned()),
            (
                vec!["host_records"],
                "no candidate holds this term".to_owned(),
            ),
        ] {
            let request = FindRequest {
                sources: sources.into_iter().map(str::to_owned).collect(),
                candidates: Some(candidates.clone()),
                ..find_request(&handle, &query, 8)
            };
            let answer = decoded(&find(&gateway, &request).await);
            let results = answer["results"].as_array().expect("results");
            found += results
                .iter()
                .filter(|result| result["source"] == "host_records")
                .count();
        }
    }
    assert!(found >= 60, "the candidates were ranked: {found}");
    gateway.close().await;

    let mut needles: Vec<Vec<u8>> = Vec::new();
    for word in WORDS.iter().flatten() {
        needles.push(word.as_bytes().to_vec());
        needles.push(word.as_bytes()[..6].to_vec());
        needles.push(word.as_bytes()[6..].to_vec());
    }
    for text in &texts {
        let digest = Sha256::digest(text.as_bytes());
        needles.push(digest.to_vec());
        needles.push(
            digest
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
                .into_bytes(),
        );
    }
    needles.push(b"host-key-".to_vec());
    let mut files = Vec::new();
    files_under(daemon._state.path(), &mut files);
    files_under(daemon.scratch.path(), &mut files);
    let bytes: usize = files.iter().map(|(_, bytes)| bytes.len()).sum();
    let hits: Vec<(&Path, String)> = files
        .iter()
        .flat_map(|(path, bytes)| {
            needles
                .iter()
                .filter(|needle| {
                    bytes
                        .windows(needle.len())
                        .any(|window| window == needle.as_slice())
                })
                .map(|needle| (path.as_path(), String::from_utf8_lossy(needle).into_owned()))
        })
        .collect();
    println!(
        "h264: {} files, {bytes} bytes under the two roots; {found} candidate results in 40 Finds; hits {hits:?}",
        files.len()
    );
    assert!(
        files.len() > 3 && bytes > 100_000,
        "the roots were read: {} files, {bytes} bytes",
        files.len()
    );
    // The control: the scan sees a text that the store does keep, the seeded memory.
    assert!(
        files
            .iter()
            .any(|(_, bytes)| bytes.windows(14).any(|window| window == b"harbor lantern")),
        "the seeded memory stands in no file"
    );
    assert!(hits.is_empty(), "{hits:?}");
}
