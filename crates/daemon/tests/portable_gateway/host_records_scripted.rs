//! A Find of `host_records` against the scripted double: what reaches the daemon, the one list it makes with the
//! memories, and what a spent budget, a lost daemon and a failed page leave of the candidates' results.

use super::*;

/// Binds a workspace that allows Find and Read on `sources`, with the calls of the Bind taken.
async fn bound_to(sources: &[&str]) -> (Fixture, String) {
    let mut fixture = Fixture::new();
    let request = BindRequest {
        sources: sources.iter().map(|&source| source.to_owned()).collect(),
        ..bind_request("b-1", &[1], "ws-alpha", "p-1")
    };
    let handle = fixture.bind(&request).await;
    assert_eq!(fixture.calls(), [Call::Open]);
    (fixture, handle)
}

fn candidate(source: &str, key: &str, text: &str) -> Candidate {
    Candidate {
        source: source.to_owned(),
        key: key.to_owned(),
        revision: 7,
        fields: vec![text.to_owned()],
    }
}

/// A Find of `sources` within one second that carries a candidate for each key and text.
fn carrying(
    handle: &str,
    sources: &[&str],
    query: &str,
    limit: u32,
    candidates: &[(&str, &str)],
) -> FindRequest {
    let candidates = (candidates.iter()).map(|(key, text)| candidate("host_records", key, text));
    FindRequest {
        sources: sources.iter().map(|&source| source.to_owned()).collect(),
        candidates: Some(candidates.collect()),
        ..find_request(handle, query, limit, 1000)
    }
}

/// The result of the candidate `key`.
fn hosted(key: &str) -> Value {
    json!({"source": "host_records", "key": key, "revision": 7})
}

/// The report of `host_records` that holds what `report`, one of `memory`, holds.
fn of_host(mut report: Value) -> Value {
    report["source"] = json!("host_records");
    report
}

fn denied(source: &str) -> Value {
    json!({"source": source, "outcome": "denied"})
}

fn answers(results: Vec<Value>, reports: &[Value]) -> Value {
    json!({"request_id": "f-1", "results": results, "sources": reports})
}

/// A Find of the candidates alone, with and without the member, and a Read of their source make no call, on a binding
/// that also reaches the memory and on one of `host_records` alone, where a Find that also asks `memory` makes none
/// either. A gateway that scans for a Find whatever it asks, or that looks a host's key up, meets a script that orders
/// no call.
#[tokio::test]
async fn a_find_of_candidates_alone_and_a_read_of_their_source_send_the_daemon_nothing() {
    for sources in [&["memory", "host_records"][..], &["host_records"]] {
        let (fixture, handle) = bound_to(sources).await;
        let carried = [("a", "alpha"), ("b", "beta")];
        let request = carrying(&handle, &["host_records"], "alpha", 5, &carried);
        let found = answers(vec![hosted("a")], &[of_host(complete())]);
        assert_eq!(fixture.find(&request).await, found, "{sources:?}");
        let bare = FindRequest {
            candidates: None,
            ..request
        };
        let nothing = answers(vec![], &[of_host(complete())]);
        assert_eq!(fixture.find(&bare).await, nothing, "{sources:?}");
        let read = ReadRequest {
            source: "host_records".to_owned(),
            ..read_request(&handle, "a", 7, 1000)
        };
        assert_eq!(fixture.read(&read).await, word("denied"), "{sources:?}");
        assert_eq!(fixture.calls(), [], "{sources:?}");
    }
    let (fixture, handle) = bound_to(&["host_records"]).await;
    let both = carrying(
        &handle,
        &["memory", "host_records"],
        "alpha",
        5,
        &[("a", "alpha")],
    );
    assert_eq!(
        fixture.find(&both).await,
        answers(vec![hosted("a")], &[denied("memory"), of_host(complete())])
    );
    assert_eq!(fixture.calls(), []);
}

/// The ranges step weighs the candidates against the build's capabilities ahead of the handle: under a handle no Bind
/// gave, a Find it refuses is malformed and one it passes is denied. A step that weighs the first entry alone, passes an
/// empty list on any source or asks the binding first answers a row otherwise.
#[tokio::test]
async fn candidates_pass_the_ranges_step_only_where_each_source_named_takes_them() {
    let (fixture, _) = bound_to(&["memory", "host_records"]).await;
    let (host, memory) = (
        || candidate("host_records", "k", "alpha"),
        || candidate("memory", "k", "alpha"),
    );
    for (sources, candidates, passes) in [
        (&["host_records"][..], vec![], true),
        (&["memory", "host_records"], vec![], true),
        (&["memory", "host_records"], vec![host()], true),
        (&["memory"], vec![], false),
        (&["memory"], vec![memory()], false),
        (&["memory", "host_records"], vec![host(), memory()], false),
        (&["memory", "host_records"], vec![memory(), host()], false),
    ] {
        let request = FindRequest {
            candidates: Some(candidates),
            ..carrying("no-binding", sources, "alpha", 5, &[])
        };
        let reports: Vec<Value> = sources.iter().map(|source| denied(source)).collect();
        let expected = if passes {
            answers(vec![], &reports)
        } else {
            json!({"request_id": "f-1", "refusal": "malformed_request"})
        };
        assert_eq!(fixture.find(&request).await, expected, "{request:?}");
    }
    assert_eq!(fixture.calls(), []);
}

/// The budget is read before each candidate and once behind the ranking. The clock moves a millisecond at each reading,
/// so of two candidates the first is weighed at 2 ms, the second at 3 ms and the ranking ends at 4 ms: a budget of 3 ms
/// ends between the two, and only one of 5 ms or more outlasts the ranking. A gateway that reads the clock around the
/// candidates alone answers `complete` at 3 ms and 4 ms.
#[tokio::test]
async fn a_budget_that_ends_between_two_candidates_answers_unavailable() {
    let (fixture, handle) = bound_to(&["host_records"]).await;
    let carried = [("a", "alpha"), ("b", "alpha")];
    let request = carrying(&handle, &["host_records"], "alpha", 5, &carried);
    fixture
        .double
        .clock
        .tick_ns
        .store(1_000_000, Ordering::SeqCst);
    for deadline_ms in 1..=5 {
        let request = FindRequest {
            deadline_ms,
            ..request.clone()
        };
        let expected = if deadline_ms < 5 {
            answers(vec![], &[of_host(outcome("unavailable"))])
        } else {
            answers(vec![hosted("a"), hosted("b")], &[of_host(complete())])
        };
        assert_eq!(fixture.find(&request).await, expected, "{deadline_ms} ms");
    }
    assert_eq!(fixture.calls(), []);
}

/// The steps of a scan of one page of `rows`, whose results are looked up and read under `ids`.
fn scanned(rows: Vec<Value>, ids: &[&str]) -> Vec<Step> {
    vec![read(0, page(rows, false)), lookup(0, ids), heads(0, ids)]
}

/// One list, one cut: more distinct terms first, then a memory ahead of a candidate, then the lower key, whatever order
/// the request gives. A gateway that joins the two without a cut, cuts each alone, or sets a candidate ahead of a memory
/// of as many terms fails at one of the limits.
#[tokio::test]
async fn a_find_of_both_sources_ranks_and_cuts_one_list() {
    let (fixture, handle) = bound_to(&["memory", "host_records"]).await;
    let rows = || vec![memory(9, "m-9", "alpha"), memory(8, "m-8", "alpha beta")];
    let carried = [
        ("d", "alpha"),
        ("none", "delta"),
        ("c", "gamma"),
        ("b", "beta alpha"),
        ("a", "alpha beta gamma"),
    ];
    let ranked = [
        hosted("a"),
        result("m-8"),
        hosted("b"),
        result("m-9"),
        hosted("c"),
        hosted("d"),
    ];
    let reports = [complete(), of_host(complete())];
    for limit in [2, 3, 4, 5, 8] {
        fixture.script(scanned(rows(), &["m-8", "m-9"]));
        let request = carrying(
            &handle,
            &["memory", "host_records"],
            "alpha beta gamma",
            limit,
            &carried,
        );
        let within = ranked[..ranked.len().min(limit as usize)].to_vec();
        let found = fixture.find(&request).await;
        assert_eq!(found, answers(within, &reports), "{limit}");
        fixture.calls();
    }
}

/// A memory inside the cut that is left out behind the ranking, as one whose key leads to another head is, leaves its
/// place empty: neither the next memory nor the next candidate moves up. So do all of them where the lookup fails.
#[tokio::test]
async fn a_memory_left_out_leaves_its_place_empty() {
    let (fixture, handle) = bound_to(&["memory", "host_records"]).await;
    let carried = [("a", "alpha beta gamma"), ("b", "alpha")];
    let request = carrying(
        &handle,
        &["memory", "host_records"],
        "alpha beta gamma",
        3,
        &carried,
    );
    let rows = || vec![memory(9, "moved", "alpha beta"), memory(8, "m-8", "alpha")];
    let reports = [partial("read_interrupted"), of_host(complete())];
    fixture.script(scanned(rows(), &["moved", "m-8"]));
    let found = fixture.find(&request).await;
    assert_eq!(found, answers(vec![hosted("a"), result("m-8")], &reports));
    fixture.script(vec![read(0, page(rows(), false)), chain(0, None)]);
    let found = fixture.find(&request).await;
    assert_eq!(found, answers(vec![hosted("a")], &reports));
}

/// The deadline ends the memory's work behind a page it read, in the scan or in the lookup: the memory reports the gap
/// and has no result, and the candidates, decided before it, keep theirs beside `complete`. A gateway that answers one
/// report for both sources, or that ranks the candidates behind the scan, fails.
#[tokio::test]
async fn a_deadline_behind_a_page_leaves_the_candidates_results() {
    let (fixture, handle) = bound_to(&["memory", "host_records"]).await;
    let carried = [("a", "alpha"), ("b", "alpha")];
    let request = carrying(
        &handle,
        &["memory", "host_records"],
        "alpha beta",
        2,
        &carried,
    );
    let row = || vec![memory(9, "m-9", "alpha beta")];
    let expected = answers(
        vec![hosted("a"), hosted("b")],
        &[partial("deadline"), of_host(complete())],
    );
    for script in [
        vec![read(0, page(row(), true)), read(5000, None)],
        vec![read(0, page(row(), false)), chain(5000, None)],
    ] {
        fixture.script(script);
        assert_eq!(fixture.find(&request).await, expected);
    }
}

/// A daemon lost at any call of the scan takes the candidates' results with it, and each source that was searched
/// reports `unavailable`, where a first page that fails with the daemon standing leaves them. The two answer apart, so a
/// gateway that reads either as the other fails.
#[tokio::test]
async fn a_lost_daemon_takes_the_candidates_results_and_a_failed_first_page_leaves_them() {
    let row = || vec![memory(9, "m-9", "alpha")];
    let sources = ["other", "memory", "host_records"];
    for (script, stands) in [
        (vec![lost(Kind::Read)], false),
        (vec![read(0, page(row(), false)), lost(Kind::Chain)], false),
        (vec![read(0, None)], true),
        (vec![read(5000, None)], true),
    ] {
        let (fixture, handle) = bound_to(&["memory", "host_records"]).await;
        fixture.script(script);
        let request = carrying(&handle, &sources, "alpha", 5, &[("a", "alpha")]);
        let (results, report) = if stands {
            (vec![hosted("a")], of_host(complete()))
        } else {
            (vec![], of_host(outcome("unavailable")))
        };
        let reports = [denied("other"), outcome("unavailable"), report];
        assert_eq!(fixture.find(&request).await, answers(results, &reports));
    }
}

/// A Find's line of the log holds the least coverage among the sources it searched, wherever each stands in the
/// request, and no other member than a Find of `memory` has. A log of the memory's word alone, or of the first
/// report's, fails.
#[tokio::test]
async fn the_log_holds_the_least_coverage_of_the_searched_sources() {
    let row = || vec![memory(9, "m-9", "alpha")];
    for (sources, script, outcome) in [
        (&["host_records"][..], vec![], "complete"),
        (&["other", "host_records"], vec![], "complete"),
        (&["other"], vec![], "denied"),
        (
            &["host_records", "memory"],
            scanned(row(), &["m-9"]),
            "complete",
        ),
        (
            &["host_records", "memory"],
            vec![read(0, page(row(), false)), chain(0, None)],
            "partial",
        ),
        (
            &["memory", "host_records"],
            vec![read(0, None)],
            "unavailable",
        ),
    ] {
        let (mut fixture, handle) = bound_to(&["memory", "host_records"]).await;
        fixture.script(script);
        let request = FindRequest {
            candidates: None,
            ..carrying(&handle, sources, "alpha", 5, &[])
        };
        let line = format!(
            "{}\n",
            serde_json::to_value(Request::Find(request)).unwrap()
        );
        let mut log = Vec::new();
        let served = serve(&mut fixture.gateway, line.as_bytes(), Vec::new(), &mut log);
        assert_eq!(served.await.unwrap(), Served::Ended);
        assert_eq!(
            json_lines(log)[0],
            json!({"event": "answered", "request_id": "f-1", "outcome": outcome, "duration_us": 0, "wait_us": 0}),
            "{sources:?}"
        );
    }
}
