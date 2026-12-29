//! Outside seat h228 (explore, fields): names that look equal, on the route a plugin opens.
//!
//! This file is the seat's probe and no test of the product: it stands on the seat's own branch
//! `eid-outside/eid-1/outside-h228-fields` and lands nowhere. It speaks to a daemon that already runs (the seat's
//! release build of the default branch's tip) under the data root that `H228_DATA_ROOT` names, as a plugin's process
//! does: a route with the harness `opencode` or `pi`, a `kernel.commit` of one memory and a `kernel.read` of the
//! explicit-search and the automatic surfaces. With the variable unset it runs nothing and passes.
//!
//! `H228_PAIRS` names a file of rows, one pair a row, with a tab between the members: a label, the kind (`root`,
//! `principal` or `session`), and the two names in lower-case hexadecimal, so that a row holds any byte. A row of kind
//! `principal` or `session` carries a fifth member, the project root in hexadecimal. The probe prints one line a
//! cell, `H228`, the label, the kind, the surface, the cell and its detail, and appends it to the file that `H228_OUT`
//! names. It asserts nothing of an answer.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::io::Write as _;
use std::os::unix::ffi::OsStringExt as _;
use std::path::{Path, PathBuf};

use daemon::kernel_route_fixtures::{commit_request, read_request, route_identity, sha256_hex};
use host_runtime::{Client, ClientRoute, RouteTarget, TargetKind};
use serde_json::{Value, json};
use support::direct_host::try_request_json;

fn bytes_of(hex: &str) -> Vec<u8> {
    (0..hex.len() / 2)
        .map(|at| u8::from_str_radix(&hex[2 * at..2 * at + 2], 16).expect("a hexadecimal byte"))
        .collect()
}

fn text_of(hex: &str) -> String {
    String::from_utf8(bytes_of(hex)).expect("a name in UTF-8")
}

struct Probe {
    client: Client,
    out: Option<std::fs::File>,
}

impl Probe {
    fn row(&mut self, label: &str, kind: &str, surface: &str, cell: &str, detail: &str) {
        let detail = detail.replace(['\n', '\t'], " ");
        let line = format!("H228\t{label}\t{kind}\t{surface}\t{cell}\t{detail}");
        println!("{line}");
        if let Some(out) = &mut self.out {
            writeln!(out, "{line}").expect("the row is written");
        }
    }

    /// A route as a plugin opens one, or the error's code and text.
    async fn open(
        &self,
        root: &Path,
        harness: &str,
        session: &str,
        principal: Option<&str>,
    ) -> Result<ClientRoute, String> {
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let mut identity = route_identity(root, harness, session);
        identity.principal = principal.map(str::to_owned);
        (self.client.open_route(target, identity).await)
            .map_err(|error| format!("{}: {error}", error.code()))
    }

    /// Writes one memory at `root` as a plugin's memory tool does; the answer's state or the error.
    async fn put(
        &self,
        route: ClientRoute,
        root: &str,
        session: &str,
        object_id: &str,
        summary: &str,
    ) -> String {
        let operations = vec![json!({"op": "insert_decision", "spec": {
            "decision_id": format!("dec-{object_id}"),
            "object_id": object_id,
            "domain_id": "memory",
            "decision_kind": "DECISION",
            "payload": {"summary": summary, "rationale": ""},
            "source_id": "eidnara_memory",
            "source_revision": 1,
        }})];
        let digest = sha256_hex(serde_json::to_string(&operations).unwrap().as_bytes());
        let mut request = commit_request(Path::new("/"), session, object_id, operations, vec![]);
        request["project_root"] = json!(root);
        request["intent"]["actor"] = json!("agent:opencode");
        request["intent"]["request_digest"] = json!(digest);
        match try_request_json(&self.client, route, request).await {
            Ok(answer) => format!("{}", answer["state"]),
            Err(error) => format!("error {}: {error}", error.code()),
        }
    }

    /// The object ids and summaries that `surface` serves the route, or the error.
    async fn served(
        &self,
        route: ClientRoute,
        root: &str,
        session: &str,
        surface: &str,
    ) -> Result<Vec<(String, String)>, String> {
        let mut request = read_request(Path::new("/"), session, surface, None);
        request["project_root"] = json!(root);
        let read = (try_request_json(&self.client, route, request).await)
            .map_err(|error| format!("error {}: {error}", error.code()))?;
        let rows = read["rows"].as_array().ok_or_else(|| format!("{read}"))?;
        Ok(rows
            .iter()
            .filter(|row| row["object"]["object_kind"] == "decision")
            .map(|row| {
                let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
                (
                    text(&row["object"]["object_id"]),
                    text(&row["decision"]["payload"]["summary"]),
                )
            })
            .collect())
    }

    async fn close(&self, route: ClientRoute) {
        let _ = self.client.close_route(route).await;
    }
}

/// One or two: whether the rows served hold the memory `object_id`.
fn cell(served: &Result<Vec<(String, String)>, String>, object_id: &str) -> String {
    match served {
        Ok(rows) if rows.iter().any(|(id, _)| id == object_id) => "one".to_owned(),
        Ok(_) => "two".to_owned(),
        Err(error) => format!("refused:{}", error.split(':').next().unwrap_or_default()),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn h228_plugin_route_pairs() {
    let Some(root) = std::env::var_os("H228_DATA_ROOT") else {
        eprintln!("H228_DATA_ROOT is unset: nothing was run");
        return;
    };
    let pairs = std::env::var_os("H228_PAIRS").expect("H228_PAIRS names the rows");
    let pairs = std::fs::read_to_string(pairs).expect("the rows are read");
    let out = std::env::var_os("H228_OUT").map(|path| {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path);
        file.expect("the output opens")
    });
    let connection_file = host_runtime::runtime_dir_path(Some(&PathBuf::from(root)))
        .expect("the runtime directory's path")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let client = Client::connect(connection_file)
        .await
        .expect("the probe's client connects");
    let mut probe = Probe { client, out };
    for line in pairs
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let members: Vec<&str> = line.split('\t').collect();
        let (label, kind) = (members[0], members[1]);
        let (x, y) = (text_of(members[2]), text_of(members[3]));
        let tag = label.to_lowercase();
        match kind {
            "root" => {
                for harness in ["opencode", "pi"] {
                    let object_id = format!("h228-{tag}-{harness}");
                    let (writer, reader) = (
                        format!("h228-w-{tag}-{harness}"),
                        format!("h228-r-{tag}-{harness}"),
                    );
                    let opened = probe.open(Path::new(&x), harness, &writer, None).await;
                    let wrote = match &opened {
                        Ok(route) => {
                            let summary = format!("the qr{tag}lume crane is parked at pier nine");
                            let wrote = probe.put(*route, &x, &writer, &object_id, &summary).await;
                            probe.close(*route).await;
                            wrote
                        }
                        Err(error) => format!("route refused {error}"),
                    };
                    probe.row(
                        label,
                        kind,
                        &format!("route-{harness}-write-X"),
                        if opened.is_ok() { "opened" } else { "refused" },
                        &wrote,
                    );
                    match probe.open(Path::new(&y), harness, &reader, None).await {
                        Ok(route) => {
                            let list = probe.served(route, &y, &reader, "explicit_search").await;
                            let block = probe.served(route, &y, &reader, "auto_inject").await;
                            probe.close(route).await;
                            let count =
                                |served: &Result<Vec<(String, String)>, String>| match served {
                                    Ok(rows) => format!("{} rows", rows.len()),
                                    Err(error) => error.clone(),
                                };
                            probe.row(
                                label,
                                kind,
                                &format!("route-{harness}-list-Y"),
                                &cell(&list, &object_id),
                                &count(&list),
                            );
                            probe.row(
                                label,
                                kind,
                                &format!("route-{harness}-block-Y"),
                                &cell(&block, &object_id),
                                &count(&block),
                            );
                        }
                        Err(error) => probe.row(
                            label,
                            kind,
                            &format!("route-{harness}-open-Y"),
                            "refused",
                            &error,
                        ),
                    }
                }
            }
            "principal" => {
                let root = text_of(members[4]);
                let object_id = members.get(5).copied().unwrap_or_default();
                for harness in ["opencode", "pi"] {
                    let session = format!("h228-p-{tag}-{harness}");
                    match probe
                        .open(Path::new(&root), harness, &session, Some(&y))
                        .await
                    {
                        Ok(route) => {
                            let list = probe
                                .served(route, &root, &session, "explicit_search")
                                .await;
                            let block = probe.served(route, &root, &session, "auto_inject").await;
                            probe.close(route).await;
                            let ids = |served: &Result<Vec<(String, String)>, String>| match served
                            {
                                Ok(rows) => format!("{} rows", rows.len()),
                                Err(error) => error.clone(),
                            };
                            probe.row(
                                label,
                                kind,
                                &format!("route-{harness}-list-Y"),
                                &cell(&list, object_id),
                                &ids(&list),
                            );
                            probe.row(
                                label,
                                kind,
                                &format!("route-{harness}-block-Y"),
                                &cell(&block, object_id),
                                &ids(&block),
                            );
                        }
                        Err(error) => probe.row(
                            label,
                            kind,
                            &format!("route-{harness}-open-Y"),
                            "refused",
                            &error,
                        ),
                    }
                }
            }
            "session" => {
                let root = text_of(members[4]);
                for harness in ["opencode", "pi"] {
                    for (which, session) in [("X", &x), ("Y", &y)] {
                        let session = format!("{session}-{harness}");
                        match probe.open(Path::new(&root), harness, &session, None).await {
                            Ok(route) => {
                                let list = probe
                                    .served(route, &root, &session, "explicit_search")
                                    .await;
                                probe.close(route).await;
                                let detail = match &list {
                                    Ok(rows) => format!("{} rows", rows.len()),
                                    Err(error) => error.clone(),
                                };
                                probe.row(
                                    label,
                                    kind,
                                    &format!("route-{harness}-open-{which}"),
                                    "opened",
                                    &detail,
                                );
                            }
                            Err(error) => probe.row(
                                label,
                                kind,
                                &format!("route-{harness}-open-{which}"),
                                "refused",
                                &error,
                            ),
                        }
                    }
                }
            }
            other => panic!("a row of the unknown kind {other:?}"),
        }
    }
    // A root whose bytes are no UTF-8, as no plugin can spell it: the route's own answer.
    if let Some(raw) = std::env::var_os("H228_RAW_ROOT_HEX") {
        let raw = PathBuf::from(std::ffi::OsString::from_vec(bytes_of(
            raw.to_str().expect("hexadecimal"),
        )));
        let opened = probe.open(&raw, "opencode", "h228-raw", None).await;
        let detail = opened
            .as_ref()
            .map(|_| "opened".to_owned())
            .unwrap_or_else(Clone::clone);
        probe.row(
            "RAW",
            "root",
            "route-opencode-open",
            if opened.is_ok() { "opened" } else { "refused" },
            &detail,
        );
    }
}
