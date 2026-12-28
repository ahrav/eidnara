//! Outside seat h193 (explore, system): one digest held by two workspaces under two classes, measured through the
//! daemon's routes and the gateway over the fixture daemon. Every line that starts `H193|` is one cell of the seat's
//! table: the store layout (`one` data root for both workspaces, or a data root `each`), the state, the workspace
//! whose answer it is, the record, the surface, and the answer word for word.
//!
//! The run is a measurement: it asserts nothing about the answers it prints. `H193_EXPECT_EQUAL=1` turns the last
//! step into a check that every answer of the shared store equals the control's.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use daemon::kernel_route_fixtures::{
    egress_request, eligibility_request, ingest_begin_request, ingest_finish_request,
    ingest_page_request, read_request, sha256_hex,
};
use portable_contract::{FindRequest, ReadAnswer, ReadRequest};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::{Daemon, bind_request, decoded, find, handle_of, insert_decision};
use crate::support::direct_host::{request_json, try_request_json};

const SESSION: &str = "h193-session";

/// One workspace on one fixture daemon.
struct Holder<'a> {
    daemon: &'a Daemon,
    name: &'static str,
    workspace: &'static str,
    root: PathBuf,
}

/// The cells of one layout: (state, workspace, record, surface) to the answer.
type Table = BTreeMap<(String, String, String, String), String>;

impl<'a> Holder<'a> {
    fn new(daemon: &'a Daemon, name: &'static str, workspace: &'static str) -> Self {
        Self {
            daemon,
            name,
            workspace,
            root: unmapped_root(workspace),
        }
    }

    /// One request through a plugin's route at this workspace's root, whatever the daemon answers.
    async fn call(&self, request: Value) -> Value {
        let route = self.daemon.route(&self.root, "opencode", SESSION).await;
        let answer = match try_request_json(&self.daemon.client, route, request).await {
            Ok(answer) => answer,
            Err(error) => json!({"call_error": format!("{error:?}")}),
        };
        self.daemon
            .client
            .close_route(route)
            .await
            .expect("route closes");
        answer
    }

    /// Ingests `payload` through the route's three steps as the evidence `evidence-{id}`, declared at `class`.
    async fn ingest(&self, id: &str, payload: &[u8], class: &str) -> Value {
        let route = self.daemon.route(&self.root, "opencode", SESSION).await;
        let mut begin = ingest_begin_request(&self.root, SESSION, id, payload, 1);
        begin["request"]["domain_id"] = json!("memory");
        begin["request"]["asserted_sensitivity"] = json!(class);
        let client = &self.daemon.client;
        let began = request_json(client, route, begin).await;
        let page = ingest_page_request(&self.root, SESSION, id, 0, payload);
        let paged = request_json(client, route, page).await;
        let finish = ingest_finish_request(&self.root, SESSION, id);
        let finished = request_json(client, route, finish).await;
        client.close_route(route).await.expect("route closes");
        json!({"begin": began["state"], "page": paged["state"], "finish": finished})
    }

    /// Writes the memory `object_id` with `summary`, citing `evidence_id` where given.
    async fn remember(&self, object_id: &str, summary: &str, evidence_id: Option<&str>) -> Value {
        let extra = evidence_id.map_or(json!({}), |id| json!({"evidence_id": id}));
        let operation = insert_decision(object_id, summary, extra);
        let route = self.daemon.route(&self.root, "opencode", SESSION).await;
        let answer = self
            .daemon
            .commit_answer(route, &self.root, SESSION, object_id, vec![operation])
            .await;
        self.daemon
            .client
            .close_route(route)
            .await
            .expect("route closes");
        answer
    }

    async fn operate(&self, key: &str, operation: Value) -> Value {
        let route = self.daemon.route(&self.root, "opencode", SESSION).await;
        let answer = self
            .daemon
            .commit_answer(route, &self.root, SESSION, key, vec![operation])
            .await;
        self.daemon
            .client
            .close_route(route)
            .await
            .expect("route closes");
        answer
    }

    /// What this workspace is answered by `kernel.egress.decide` about `payload`'s digest under its base memory, which
    /// cites no evidence.
    async fn asks(&self, table: &mut Table, state: &str, payload: &[u8]) {
        let digest = sha256_hex(payload);
        let owner = format!("mem-base-{}", self.name);
        for destination in ["local", "remote"] {
            for asserted in ["normal", "sensitive"] {
                let request =
                    egress_request(&self.root, SESSION, &digest, destination, asserted, &owner);
                let answer = self.call(request).await;
                table.insert(
                    (
                        state.to_owned(),
                        self.name.to_owned(),
                        owner.clone(),
                        format!("kernel.egress.decide {destination} asserted={asserted}"),
                    ),
                    words(&answer, "decision"),
                );
            }
            let candidate =
                json!({"object_id": owner, "source_revision": 1, "artifact_digest": digest});
            let request = eligibility_request(&self.root, SESSION, destination, vec![candidate]);
            let answer = self.call(request).await;
            table.insert(
                (
                    state.to_owned(),
                    self.name.to_owned(),
                    owner.clone(),
                    format!("kernel.eligibility.batch {destination}"),
                ),
                words(&answer, "verdicts"),
            );
        }
    }

    /// What this workspace is answered about its memory `record` and the bytes `payload` it cites, on each surface.
    async fn answers(
        &self,
        table: &mut Table,
        state: &str,
        record: &str,
        query: &str,
        payload: &[u8],
    ) {
        let digest = sha256_hex(payload);
        let mut cell = |surface: &str, answer: String| {
            table.insert(
                (
                    state.to_owned(),
                    self.name.to_owned(),
                    record.to_owned(),
                    surface.to_owned(),
                ),
                answer,
            );
        };
        // kernel.read by id, on the three surfaces.
        for surface in ["explicit_search", "auto_search", "auto_inject"] {
            let mut request = read_request(&self.root, SESSION, surface, None);
            request["object_ids"] = json!([record]);
            let read = self.call(request).await;
            cell(&format!("kernel.read {surface} by id"), row_words(&read));
        }
        // kernel.read, the surface's first page: is the record among the rows, and how many rows.
        let page = self
            .call(read_request(&self.root, SESSION, "explicit_search", None))
            .await;
        let rows = page["rows"].as_array().cloned().unwrap_or_default();
        let listed = rows.iter().any(|row| row["object"]["object_id"] == record);
        cell(
            "kernel.read explicit_search page",
            format!(
                "state={} listed={listed} rows={}",
                page["state"]["kind"],
                rows.len()
            ),
        );
        // The evidence object's own row.
        let evidence_object = record.replacen("mem-", "evidence-object-ev-", 1);
        let mut request = read_request(&self.root, SESSION, "explicit_search", None);
        request["object_ids"] = json!([evidence_object]);
        let read = self.call(request).await;
        cell("kernel.read evidence object by id", row_words(&read));
        // kernel.egress.decide and kernel.eligibility.batch.
        for destination in ["local", "remote"] {
            for asserted in ["normal", "sensitive"] {
                let request =
                    egress_request(&self.root, SESSION, &digest, destination, asserted, record);
                let answer = self.call(request).await;
                cell(
                    &format!("kernel.egress.decide {destination} asserted={asserted}"),
                    words(&answer, "decision"),
                );
            }
            let candidate =
                json!({"object_id": record, "source_revision": 1, "artifact_digest": digest});
            let request = eligibility_request(&self.root, SESSION, destination, vec![candidate]);
            let answer = self.call(request).await;
            cell(
                &format!("kernel.eligibility.batch {destination}"),
                words(&answer, "verdicts"),
            );
        }
        // The gateway's Find and Read under versions 1 and 2.
        for version in [1_u32, 2] {
            let mut gateway = self.daemon.gateway();
            let bound = gateway
                .bind(&bind_request("b-1", &[version], self.workspace, "p-1"))
                .await;
            let handle = handle_of(&bound);
            let request = FindRequest {
                request_id: "f-1".to_owned(),
                handle: handle.clone(),
                query: query.to_owned(),
                sources: vec!["memory".to_owned()],
                limit: 8,
                deadline_ms: 5000,
                candidates: None,
            };
            let found = decoded(&find(&gateway, &request).await);
            cell(&format!("gateway Find v{version}"), found.to_string());
            let request = ReadRequest {
                request_id: "r-1".to_owned(),
                handle,
                source: "memory".to_owned(),
                key: record.to_owned(),
                revision: 1,
                deadline_ms: 5000,
            };
            let answer: ReadAnswer = gateway.read(&request, Instant::now()).await;
            cell(
                &format!("gateway Read v{version}"),
                serde_json::to_value(&answer).unwrap().to_string(),
            );
            gateway.close().await;
        }
    }
}

/// The state of an answer and its member `member`, as one line.
fn words(answer: &Value, member: &str) -> String {
    if answer.get("call_error").is_some() {
        return answer.to_string();
    }
    let state = &answer["state"];
    match state.get("reason") {
        Some(reason) => format!(
            "state={}/{} {member}={}",
            state["kind"], reason, answer[member]
        ),
        None => format!("state={} {member}={}", state["kind"], answer[member]),
    }
}

/// What a read by one id serves: no row, or the row's class, label and visibility words.
fn row_words(read: &Value) -> String {
    let state = &read["state"]["kind"];
    let Some(row) = read["rows"].as_array().and_then(|rows| rows.first()) else {
        return format!("state={state} rows=0");
    };
    format!(
        "state={state} rows=1 object.sensitivity={} visibility={} labeled={}",
        row["object"]["sensitivity"], row["visibility"], row["labeled"]
    )
}

fn payload(tag: &str) -> Vec<u8> {
    format!("h193 made-up shared bytes, case {tag}: the heron counts nine reeds at dusk.\n")
        .into_bytes()
}

const CLASSES: [&str; 3] = ["normal", "sensitive", "secret"];

/// The whole script on the holders `w` and `x`, which stand on one daemon or on one each.
async fn script(w: &Holder<'_>, x: &Holder<'_>) -> Table {
    let mut table = Table::new();
    for holder in [w, x] {
        let base = format!("mem-base-{}", holder.name);
        let answer = holder
            .remember(&base, "a base memory with no evidence", None)
            .await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    // Part 1: W holds the bytes as normal first; X then declares them at each class.
    for class in CLASSES {
        let bytes = payload(class);
        let record = format!("mem-w-{class}");
        let query = format!("wren{class}");
        let ingested = w.ingest(&format!("ev-w-{class}"), &bytes, "normal").await;
        note(
            &mut table,
            "0 W ingests as normal",
            w,
            &record,
            "ingest finish",
            &ingested["finish"],
        );
        let wrote = w
            .remember(
                &record,
                &format!("W's {query} fact"),
                Some(&format!("evidence-ev-w-{class}")),
            )
            .await;
        note(
            &mut table,
            "0 W ingests as normal",
            w,
            &record,
            "commit citing",
            &wrote,
        );
        w.answers(&mut table, "1 W holds as normal", &record, &query, &bytes)
            .await;

        let state = format!("2 X ingests as {class}");
        let theirs = format!("mem-x-{class}");
        let ingested = x.ingest(&format!("ev-x-{class}"), &bytes, class).await;
        note(
            &mut table,
            &state,
            x,
            &theirs,
            "ingest finish",
            &ingested["finish"],
        );
        let wrote = x
            .remember(
                &theirs,
                &format!("X's lark{class} fact"),
                Some(&format!("evidence-ev-x-{class}")),
            )
            .await;
        note(&mut table, &state, x, &theirs, "commit citing", &wrote);
        w.answers(&mut table, &state, &record, &query, &bytes).await;
        x.answers(&mut table, &state, &theirs, &format!("lark{class}"), &bytes)
            .await;

        let state = format!("3 X retires its record ({class})");
        let retired = x
            .operate(
                &format!("retire-{class}"),
                json!({"op": "retire_decision", "object_id": theirs}),
            )
            .await;
        note(&mut table, &state, x, &theirs, "retire_decision", &retired);
        w.answers(&mut table, &state, &record, &query, &bytes).await;

        let state = format!("4 X erases its record ({class})");
        let erased = x
            .operate(
                &format!("erase-{class}"),
                json!({"op": "erase_decision", "object_id": theirs, "operator_id": "h193"}),
            )
            .await;
        note(&mut table, &state, x, &theirs, "erase_decision", &erased);
        w.answers(&mut table, &state, &record, &query, &bytes).await;

        let state = format!("5 W ingests again as normal ({class})");
        let again = format!("mem-w2-{class}");
        let ingested = w.ingest(&format!("ev-w2-{class}"), &bytes, "normal").await;
        note(
            &mut table,
            &state,
            w,
            &again,
            "ingest finish",
            &ingested["finish"],
        );
        let wrote = w
            .remember(
                &again,
                &format!("W's second {query} fact"),
                Some(&format!("evidence-ev-w2-{class}")),
            )
            .await;
        note(&mut table, &state, w, &again, "commit citing", &wrote);
        w.answers(&mut table, &state, &record, &query, &bytes).await;
        w.answers(&mut table, &state, &again, &query, &bytes).await;
    }
    // Part 2, from X's side: W declares the bytes first at a stricter class; X then holds them as normal.
    for class in ["sensitive", "secret"] {
        let bytes = payload(&format!("reverse-{class}"));
        let state = format!("6 W holds as {class}, then X ingests as normal");
        let ingested = w.ingest(&format!("ev-wr-{class}"), &bytes, class).await;
        note(
            &mut table,
            &state,
            w,
            &format!("mem-wr-{class}"),
            "ingest finish",
            &ingested["finish"],
        );
        let wrote = w
            .remember(
                &format!("mem-wr-{class}"),
                &format!("W's finch{class} fact"),
                Some(&format!("evidence-ev-wr-{class}")),
            )
            .await;
        note(
            &mut table,
            &state,
            w,
            &format!("mem-wr-{class}"),
            "commit citing",
            &wrote,
        );
        let record = format!("mem-xr-{class}");
        let query = format!("teal{class}");
        let ingested = x.ingest(&format!("ev-xr-{class}"), &bytes, "normal").await;
        note(
            &mut table,
            &state,
            x,
            &record,
            "ingest finish",
            &ingested["finish"],
        );
        let wrote = x
            .remember(
                &record,
                &format!("X's {query} fact"),
                Some(&format!("evidence-ev-xr-{class}")),
            )
            .await;
        note(&mut table, &state, x, &record, "commit citing", &wrote);
        x.answers(&mut table, &state, &record, &query, &bytes).await;
    }
    // Part 3: an evidence id that the other workspace already used, for other bytes.
    let state = "7 X ingests other bytes under an evidence id of W's";
    let ingested = x
        .ingest("ev-w-normal", &payload("other bytes of X"), "normal")
        .await;
    note(
        &mut table,
        state,
        x,
        "-",
        "ingest finish",
        &ingested["finish"],
    );
    // Part 4: X cites W's evidence in a record of its own and asks for the egress decision.
    let state = "8 X cites W's evidence id in its own record";
    let wrote = x
        .remember(
            "mem-x-cites-w",
            "X's pipit fact",
            Some("evidence-ev-w2-normal"),
        )
        .await;
    note(
        &mut table,
        state,
        x,
        "mem-x-cites-w",
        "commit citing",
        &wrote,
    );
    x.answers(
        &mut table,
        state,
        "mem-x-cites-w",
        "pipit",
        &payload("normal"),
    )
    .await;
    // Part 5: W asks for the egress decision on bytes it never held, by their digest alone, under a record of its own
    // that cites no evidence: bytes X holds at each class, bytes X erased, and bytes nobody holds.
    for class in CLASSES {
        let bytes = payload(&format!("only-x-{class}"));
        let state = format!("9 W asks about bytes that only X holds as {class}");
        let ingested = x.ingest(&format!("ev-xo-{class}"), &bytes, class).await;
        note(
            &mut table,
            &state,
            x,
            "-",
            "ingest finish",
            &ingested["finish"],
        );
        w.asks(&mut table, &state, &bytes).await;
    }
    w.asks(
        &mut table,
        "9 W asks about bytes that nobody holds",
        &payload("nobody"),
    )
    .await;
    table
}

fn note(
    table: &mut Table,
    state: &str,
    holder: &Holder<'_>,
    record: &str,
    surface: &str,
    answer: &Value,
) {
    let said = if answer.get("state").is_some() {
        let mut short = json!({"state": answer["state"]});
        for member in ["digest", "evidence_id", "erase"] {
            if let Some(value) = answer.get(member) {
                short[member] = value.clone();
            }
        }
        short.to_string()
    } else {
        answer.to_string()
    };
    table.insert(
        (
            state.to_owned(),
            holder.name.to_owned(),
            record.to_owned(),
            surface.to_owned(),
        ),
        said,
    );
}

/// `cargo test -p daemon --test portable_gateway outside_h193 -- --nocapture`
#[tokio::test]
async fn outside_h193_one_digest_two_holders_table() {
    let shared = Daemon::start().await;
    let one = script(
        &Holder::new(&shared, "W", "ws-h193-w"),
        &Holder::new(&shared, "X", "ws-h193-x"),
    )
    .await;
    let (alone_w, alone_x) = (Daemon::start().await, Daemon::start().await);
    let each = script(
        &Holder::new(&alone_w, "W", "ws-h193-w"),
        &Holder::new(&alone_x, "X", "ws-h193-x"),
    )
    .await;
    let mut differing = 0;
    for (key, answer) in &one {
        let control = each.get(key).map_or("<no cell>", String::as_str);
        let (state, holder, record, surface) = key;
        let same = answer == control;
        differing += usize::from(!same);
        println!("H193|{state}|{holder}|{record}|{surface}|one={answer}");
        if !same {
            println!("H193|{state}|{holder}|{record}|{surface}|each={control}|DIFFERS");
        }
    }
    println!("H193-SUMMARY cells={} differing={differing}", one.len());
    if std::env::var_os("H193_EXPECT_EQUAL").is_some() {
        assert_eq!(
            differing, 0,
            "answers of the shared store differ from the control's"
        );
    }
}

#[allow(dead_code)]
fn unused(_: &Path) {}
