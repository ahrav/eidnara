//! A Find of `host_records` against the scripted double: what reaches the daemon, the one list it makes with the
//! memories, and what a spent budget, a lost daemon and a failed page leave of the candidates' results.

use super::*;

/// Binds a workspace that allows Find and Read on `sources`, with the calls of the Bind taken.
async fn bound_to(sources: &[&str]) -> (Fixture, String) {
    bound_for(1, sources, &["find", "read"]).await
}

async fn bound_for(version: u32, sources: &[&str], operations: &[&str]) -> (Fixture, String) {
    let mut fixture = Fixture::new();
    let request = BindRequest {
        sources: sources.iter().map(|&source| source.to_owned()).collect(),
        operations: operations.iter().map(|&word| word.to_owned()).collect(),
        ..bind_request("b-1", &[version], "ws-alpha", "p-1")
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
pub(super) fn carrying(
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
pub(super) fn hosted(key: &str) -> Value {
    json!({"source": "host_records", "key": key, "revision": 7})
}

/// The report of `host_records` that holds what `report`, one of `memory`, holds.
pub(super) fn of_host(mut report: Value) -> Value {
    report["source"] = json!("host_records");
    report
}

fn denied(source: &str) -> Value {
    json!({"source": source, "outcome": "denied"})
}

pub(super) fn answers(results: Vec<Value>, reports: &[Value]) -> Value {
    json!({"request_id": "f-1", "results": results, "sources": reports})
}

/// A Find of the candidates alone, with and without the member, and a Read of their source make no call, on a binding
/// that also reaches the memory and on one of `host_records` alone, where a Find that also asks `memory` makes none
/// either. A gateway that scans for a Find whatever it asks, or that looks a host's key up, meets a script that orders
/// no call. A binding that leaves the source out, or allows no Find, answers `denied` for it with no result and no call:
/// a gateway that ranks candidates for every valid handle fails there, and so does one that answers `unavailable` for want
/// of the member ahead of the binding. Under version 2 a Find without the member reports the source `unavailable`, and one
/// with an empty list `complete`, each with a term and with none; under version 1 both read `complete`.
#[tokio::test]
async fn a_find_of_candidates_alone_and_a_read_of_their_source_send_the_daemon_nothing() {
    for (version, sources) in [1, 2].into_iter().flat_map(|version| {
        [&["memory", "host_records"][..], &["host_records"]].map(|sources| (version, sources))
    }) {
        let (fixture, handle) = bound_for(version, sources, &["find", "read"]).await;
        let carried = [("a", "alpha"), ("b", "beta")];
        let request = carrying(&handle, &["host_records"], "alpha", 5, &carried);
        let found = answers(vec![hosted("a")], &[of_host(complete())]);
        assert_eq!(fixture.find(&request).await, found, "{sources:?}");
        let not_sent = if version == 1 {
            complete()
        } else {
            outcome("unavailable")
        };
        for (candidates, query, report) in [
            (None, "alpha", &not_sent),
            (None, "", &not_sent),
            (Some(vec![]), "alpha", &complete()),
            (Some(vec![]), "", &complete()),
        ] {
            let bare = FindRequest {
                candidates,
                query: query.to_owned(),
                ..request.clone()
            };
            let nothing = answers(vec![], &[of_host(report.clone())]);
            assert_eq!(fixture.find(&bare).await, nothing, "{version}: {bare:?}");
        }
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
    for (version, sources, operations) in [
        (1, &["memory"][..], &["find", "read"][..]),
        (1, &["host_records"], &["read"]),
        (2, &["memory"], &["find", "read"]),
        (2, &["host_records"], &["read"]),
    ] {
        let (fixture, handle) = bound_for(version, sources, operations).await;
        let request = carrying(&handle, &["host_records"], "alpha", 5, &[("a", "alpha")]);
        let bare = FindRequest {
            candidates: None,
            ..request.clone()
        };
        let nothing = answers(vec![], &[denied("host_records")]);
        let no_term = FindRequest {
            query: String::new(),
            ..bare.clone()
        };
        for request in [request, bare, no_term] {
            assert_eq!(
                fixture.find(&request).await,
                nothing,
                "{version}: {request:?}"
            );
        }
        assert_eq!(fixture.calls(), [], "{version}: {sources:?}");
    }
}

/// A candidate counts the terms the scan asks its pages for, each once, in any letter case and in any of its fields: the
/// stop word `the` is none of them beside another term, and one alone. A gateway that counts a candidate against the
/// whole query, sums the counts of its fields or matches the letters as sent orders these otherwise.
#[tokio::test]
async fn a_candidate_is_counted_against_the_terms_of_the_scan() {
    let (fixture, handle) = bound_to(&["memory", "host_records"]).await;
    let fields = |key: &str, fields: &[&str]| Candidate {
        fields: fields.iter().map(|&field| field.to_owned()).collect(),
        ..candidate("host_records", key, "")
    };
    let request = FindRequest {
        candidates: Some(vec![
            fields("a", &["the harbor", "harbor"]),
            fields("b", &["HARBOR", "lantern"]),
            fields("c", &["the", "tide"]),
        ]),
        ..carrying(
            &handle,
            &["memory", "host_records"],
            "the harbor lantern",
            5,
            &[],
        )
    };
    fixture.script(scanned(vec![memory(9, "m-9", "harbor")], &["m-9"]));
    assert_eq!(
        fixture.find(&request).await,
        answers(
            vec![hosted("b"), result("m-9"), hosted("a")],
            &[complete(), of_host(complete())]
        )
    );
    // The page is asked for the query's terms and no word of a candidate.
    let Call::Read(None, ask, _) = &fixture.calls()[0] else {
        panic!("the first call is no page");
    };
    assert_eq!(*ask, asks("harbor lantern", 512));
    let alone = FindRequest {
        query: "the".to_owned(),
        sources: vec!["host_records".to_owned()],
        ..request
    };
    let found = answers(vec![hosted("a"), hosted("c")], &[of_host(complete())]);
    assert_eq!(fixture.find(&alone).await, found);
}

/// The ranges step weighs the candidates against the build's capabilities ahead of the handle: under a handle no Bind
/// gave, a Find it refuses is malformed and one it passes is denied, alike on a gateway that holds no binding, one of
/// version 1 and one of version 2. A step that weighs the first entry alone, passes an empty list on any source, asks the
/// binding first or takes another source under one version answers a row otherwise.
#[tokio::test]
async fn candidates_pass_the_ranges_step_only_where_each_source_named_takes_them() {
    let mut fixtures = [(); 3].map(|()| Fixture::new());
    for (fixture, version) in fixtures[1..].iter_mut().zip([1, 2]) {
        let sources = ["memory", "host_records"].map(str::to_owned).to_vec();
        let request = BindRequest {
            sources,
            ..bind_request("b-1", &[version], "ws-alpha", "p-1")
        };
        fixture.bind(&request).await;
        assert_eq!(fixture.calls(), [Call::Open]);
    }
    let (host, memory) = (
        || candidate("host_records", "k", "alpha"),
        || candidate("memory", "k", "alpha"),
    );
    for (sources, candidates, passes) in [
        (&["memory", "host_records"][..], None, true),
        (&["host_records"], Some(vec![]), true),
        (&["memory", "host_records"], Some(vec![]), true),
        (&["memory", "host_records"], Some(vec![host()]), true),
        (&["memory"], Some(vec![]), false),
        (&["memory"], Some(vec![memory()]), false),
        (
            &["memory", "host_records"],
            Some(vec![host(), memory()]),
            false,
        ),
        (
            &["memory", "host_records"],
            Some(vec![memory(), host()]),
            false,
        ),
    ] {
        let request = FindRequest {
            candidates,
            ..carrying("no-binding", sources, "alpha", 5, &[])
        };
        let reports: Vec<Value> = sources.iter().map(|source| denied(source)).collect();
        let expected = if passes {
            answers(vec![], &reports)
        } else {
            json!({"request_id": "f-1", "refusal": "malformed_request"})
        };
        for (at, fixture) in fixtures.iter().enumerate() {
            let answer = fixture.find(&request).await;
            assert_eq!(answer, expected, "gateway {at}: {request:?}");
        }
    }
    for fixture in &fixtures {
        assert_eq!(fixture.calls(), []);
    }
}

/// The budget is read before each candidate and once behind the ranking. The clock moves a millisecond at each reading,
/// so of two candidates the first is weighed at 2 ms, the second at 3 ms and the ranking ends at 4 ms: a budget of 3 ms
/// ends between the two, and only one of 5 ms or more outlasts the ranking. A gateway that reads the clock around the
/// candidates alone answers `complete` at 3 ms and 4 ms. A query with no term reads no candidate: it is decided at 2 ms,
/// with no result, as a Find that carries no candidate is. A Find of both sources has one budget: at 5 ms the candidates
/// have spent it, so they keep their results and the memory is searched by no call.
#[tokio::test]
async fn a_budget_that_ends_between_two_candidates_answers_unavailable() {
    let (fixture, handle) = bound_to(&["memory", "host_records"]).await;
    let carried = [("a", "alpha"), ("b", "alpha")];
    let request = carrying(&handle, &["host_records"], "alpha", 5, &carried);
    let both = carrying(&handle, &["memory", "host_records"], "alpha", 5, &carried);
    let lost = [outcome("unavailable"), of_host(outcome("unavailable"))];
    let spent = [outcome("unavailable"), of_host(complete())];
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
        let bare = FindRequest {
            candidates: None,
            ..request.clone()
        };
        let termless = FindRequest {
            query: "?".to_owned(),
            ..request
        };
        let report = if deadline_ms < 3 {
            outcome("unavailable")
        } else {
            complete()
        };
        let nothing = answers(vec![], &[of_host(report)]);
        assert_eq!(fixture.find(&termless).await, nothing, "{deadline_ms} ms");
        assert_eq!(fixture.find(&bare).await, nothing, "{deadline_ms} ms");
        let both = FindRequest {
            deadline_ms,
            ..both.clone()
        };
        let expected = if deadline_ms < 5 {
            answers(vec![], &lost)
        } else {
            answers(vec![hosted("a"), hosted("b")], &spent)
        };
        assert_eq!(fixture.find(&both).await, expected, "{deadline_ms} ms");
    }
    assert_eq!(fixture.calls(), []);
}

/// The steps of a scan of one page of `rows`, whose results are looked up and read under `ids`.
fn scanned(rows: Vec<Value>, ids: &[&str]) -> Vec<Step> {
    vec![read(0, page(rows, false)), lookup(0, ids), heads(0, ids)]
}

/// One list, one cut: more distinct terms first, then a memory ahead of a candidate, the newest first, then the lower
/// key, whatever order the request gives its sources and candidates. A memory past the cut is not looked up. A gateway
/// that joins the two without a cut, cuts each alone, or sets a candidate ahead of a memory of as many terms, also where
/// the request names its source first, fails at one of the limits. On this version 1 binding a cut between two equal
/// memories takes the one of the lower object id, and the other is not looked up.
#[tokio::test]
async fn a_find_of_both_sources_ranks_and_cuts_one_list() {
    let (fixture, handle) = bound_to(&["memory", "host_records"]).await;
    let rows = || {
        vec![
            memory(9, "m-9", "alpha"),
            memory(8, "m-8", "alpha beta"),
            memory(7, "m-7", "alpha"),
        ]
    };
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
        result("m-7"),
        hosted("c"),
        hosted("d"),
    ];
    let mut sources = ["memory", "host_records"];
    let mut reports = [complete(), of_host(complete())];
    for _ in 0..2 {
        for (limit, ids) in [
            (1, &[][..]),
            (2, &["m-8"]),
            (3, &["m-8"]),
            (4, &["m-8", "m-9"]),
            (5, &["m-8", "m-9", "m-7"]),
            (6, &["m-8", "m-9", "m-7"]),
            (8, &["m-8", "m-9", "m-7"]),
        ] {
            let mut steps = scanned(rows(), ids);
            steps.truncate(if ids.is_empty() { 1 } else { 3 });
            fixture.script(steps);
            let request = carrying(&handle, &sources, "alpha beta gamma", limit, &carried);
            let within = ranked[..ranked.len().min(limit as usize)].to_vec();
            let found = fixture.find(&request).await;
            assert_eq!(found, answers(within, &reports), "{limit} of {sources:?}");
        }
        sources.reverse();
        reports.reverse();
    }
    let equal = ["max-key", "short-key"].map(|id| memory(9, id, "alpha"));
    fixture.script(scanned(equal.to_vec(), &["max-key"]));
    let ahead = [("a", "alpha beta")];
    let request = carrying(&handle, &sources, "alpha beta", 2, &ahead);
    let within = vec![hosted("a"), result("max-key")];
    assert_eq!(fixture.find(&request).await, answers(within, &reports));
}

/// A memory inside the cut that is left out behind the ranking, as one whose key leads to another head is, leaves its
/// place empty: neither the next memory nor the next candidate moves up. So does one whose id is past a key's bound, and
/// so do all of them where the lookup fails. One that the candidates rank past the cut is no result, so what befalls it
/// changes nothing: a gateway that looks up or reports a memory outside the joint cut fails at the limit of one.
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
    let long = "m".repeat(513);
    let unnamed = vec![memory(9, &long, "alpha beta"), memory(8, "m-8", "alpha")];
    fixture.script(scanned(unnamed, &["m-8"]));
    let found = fixture.find(&request).await;
    assert_eq!(found, answers(vec![hosted("a"), result("m-8")], &reports));
    let two = FindRequest {
        limit: 2,
        ..request.clone()
    };
    fixture.script(vec![read(0, page(rows(), false)), lookup(0, &["moved"])]);
    let found = fixture.find(&two).await;
    assert_eq!(found, answers(vec![hosted("a")], &reports));
    let one = FindRequest {
        limit: 1,
        ..request
    };
    fixture.script(vec![read(0, page(rows(), false))]);
    let found = fixture.find(&one).await;
    let whole = [complete(), of_host(complete())];
    assert_eq!(found, answers(vec![hosted("a")], &whole));
}

/// A Find of both sources at the limit of two, with a candidate `a` of two terms and `b` of one; the strongest memory of
/// each script that answers it holds three.
fn of_two(handle: &str) -> FindRequest {
    carrying(
        handle,
        &["memory", "host_records"],
        "alpha beta gamma",
        2,
        &[("a", "alpha beta"), ("b", "alpha")],
    )
}

/// The deadline ends the scan behind a page it read: the memory reports the gap and has no result, and no memory is
/// ranked yet, so both candidates, decided before it, stand within the limit beside `complete`. A gateway that answers
/// one report for both sources, that ranks the candidates behind the scan or that keeps a place for a memory of the page
/// fails.
#[tokio::test]
async fn a_deadline_inside_the_scan_leaves_the_candidates_results_alone() {
    let (fixture, handle) = bound_to(&["memory", "host_records"]).await;
    let row = memory(9, "m-9", "alpha beta gamma");
    fixture.script(vec![read(0, page(vec![row], true)), read(5000, None)]);
    let both = vec![hosted("a"), hosted("b")];
    let reports = [partial("deadline"), of_host(complete())];
    assert_eq!(
        fixture.find(&of_two(&handle)).await,
        answers(both, &reports)
    );
}

/// The deadline ends the lookup of keys behind the scan: the stronger memory is ranked, and its place stays empty, also
/// where its head moved ahead of the deadline, which then sets the gap. A gateway that gives a ranked memory's place away
/// answers the weaker candidate there.
#[tokio::test]
async fn a_deadline_behind_the_scan_leaves_a_ranked_memorys_place_empty() {
    let (fixture, handle) = bound_to(&["memory", "host_records"]).await;
    let moved = vec![
        memory(9, "moved", "alpha beta gamma"),
        memory(8, "m-8", "alpha beta"),
    ];
    fixture.script(vec![
        read(0, page(vec![memory(9, "m-9", "alpha beta gamma")], false)),
        chain(5000, None),
    ]);
    let reports = [partial("deadline"), of_host(complete())];
    assert_eq!(
        fixture.find(&of_two(&handle)).await,
        answers(vec![hosted("a")], &reports)
    );
    fixture.script(vec![
        read(0, page(moved, false)),
        lookup(0, &["moved", "m-8"]),
        heads(5000, &["m-8"]),
    ]);
    let reports = [partial("read_interrupted"), of_host(complete())];
    assert_eq!(
        fixture.find(&of_two(&handle)).await,
        answers(vec![], &reports)
    );
}

/// A daemon lost at any call of the scan takes the candidates' results with it, and each source that was searched
/// reports `unavailable`, where a first page that fails with the daemon standing, one of a store that is still opening
/// among them, or that refuses the binding's root, leaves them. The two answer
/// apart, so a gateway that reads either as the other fails. A Find of the candidates alone reads no store, so it answers
/// them behind the loss as well.
#[tokio::test]
async fn a_lost_daemon_takes_the_candidates_results_and_a_failed_first_page_leaves_them() {
    let row = || vec![memory(9, "m-9", "alpha")];
    let state = |kind: &str, reason: &str| Some(json!({"state": {"kind": kind, "reason": reason}}));
    let sources = ["other", "memory", "host_records"];
    for (script, stands) in [
        (vec![lost(Kind::Read)], false),
        (vec![read(0, page(row(), false)), lost(Kind::Chain)], false),
        (vec![read(0, state("invalid", "project_mismatch"))], true),
        (
            vec![
                read(0, page(row(), false)),
                chain(0, state("invalid", "project_mismatch")),
            ],
            true,
        ),
        (vec![read(0, state("unavailable", "store_starting"))], true),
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
        let alone = carrying(&handle, &["host_records"], "alpha", 5, &[("a", "alpha")]);
        let found = answers(vec![hosted("a")], &[of_host(complete())]);
        assert_eq!(fixture.find(&alone).await, found);
    }
    // On a later page no memory is ranked yet, and behind the scan the stronger one is, so a refusal leaves its place
    // empty.
    let (fixture, handle) = bound_to(&["memory", "host_records"]).await;
    let first = memory(9, "m-9", "alpha beta gamma");
    fixture.script(vec![
        read(0, page(vec![first], true)),
        read(0, state("invalid", "project_mismatch")),
    ]);
    let reports = [outcome("unavailable"), of_host(complete())];
    assert_eq!(
        fixture.find(&of_two(&handle)).await,
        answers(vec![hosted("a"), hosted("b")], &reports)
    );
    fixture.script(vec![
        read(0, page(vec![memory(9, "m-9", "alpha beta gamma")], false)),
        chain(0, state("invalid", "project_mismatch")),
    ]);
    let reports = [outcome("unavailable"), of_host(complete())];
    assert_eq!(
        fixture.find(&of_two(&handle)).await,
        answers(vec![hosted("a")], &reports)
    );
    // A source refused at the binding check stays `denied` behind the loss.
    let (fixture, handle) = bound_to(&["memory"]).await;
    fixture.script(vec![lost(Kind::Read)]);
    let request = carrying(&handle, &sources, "alpha", 5, &[("a", "alpha")]);
    let reports = [
        denied("other"),
        outcome("unavailable"),
        denied("host_records"),
    ];
    assert_eq!(fixture.find(&request).await, answers(vec![], &reports));
}

/// Under version 2 a Find with an empty list loses its `complete` to a spent budget and to a lost daemon alone, and one
/// with no member reads `unavailable` in each part. A budget that was
/// spent ahead of the Find reads `unavailable` for both and `denied` for a source that the binding leaves out, with no
/// call to the daemon. A daemon lost at the first page takes an empty list's `complete` with it. And a resend with no
/// member answers as the first send did, where the empty list then reads `complete`. A rule that answers `unavailable`
/// for a source the binding leaves out, one that passes an empty list over the loss, and one that takes the second send
/// for the host's word each fail a part.
#[tokio::test]
async fn a_spent_budget_a_lost_daemon_and_a_resend_answer_no_member_and_an_empty_list_under_version_2()
 {
    let bare = |handle: &str, sources: &[&str], candidates| FindRequest {
        candidates,
        ..carrying(handle, sources, "alpha", 5, &[])
    };
    let both = ["memory", "host_records"];
    let unavailable = || of_host(outcome("unavailable"));
    for (listed, report) in [
        (&both[..], unavailable()),
        (&both[..1], denied("host_records")),
    ] {
        let (fixture, handle) = bound_for(2, listed, &["find", "read"]).await;
        let late = fixture.double.clock.now() - Duration::from_secs(2);
        for candidates in [None, Some(vec![])] {
            let request = bare(&handle, &both, candidates);
            let expected = answers(vec![], &[outcome("unavailable"), report.clone()]);
            let answer = fixture.find_at(&request, late).await;
            assert_eq!(answer, expected, "{listed:?}: {request:?}");
        }
        assert_eq!(fixture.calls(), [], "{listed:?}");
    }

    let (fixture, handle) = bound_for(2, &both, &["find", "read"]).await;
    fixture.script(vec![lost(Kind::Read)]);
    let request = bare(&handle, &both, Some(vec![]));
    let expected = answers(vec![], &[outcome("unavailable"), unavailable()]);
    assert_eq!(fixture.find(&request).await, expected);

    let (fixture, handle) = bound_for(2, &both, &["find", "read"]).await;
    for (candidates, report) in [
        (None, unavailable()),
        (None, unavailable()),
        (Some(vec![]), of_host(complete())),
    ] {
        let request = bare(&handle, &both[1..], candidates);
        let expected = answers(vec![], &[report]);
        assert_eq!(fixture.find(&request).await, expected, "{request:?}");
    }
}

/// A Find's line of the log holds the least coverage among the sources that it asks for and the binding serves, wherever
/// each stands in the request, and no other member than a Find of `memory` has, with and without a candidate where the
/// Find asks their source, also where the Find saw the daemon lost. A log of the memory's word alone, or of the first
/// report's, fails, and so does a line that gains a member made from the candidates. Under version 2 a Find that asks for
/// `host_records` and carries no `candidates` member is logged with the `unavailable` of that report, also beside a
/// `memory` that was read whole.
#[tokio::test]
async fn the_log_holds_the_least_coverage_of_the_served_sources() {
    let row = || vec![memory(9, "m-9", "alpha")];
    let rows = || {
        [
            (&["host_records"][..], vec![], "complete", None),
            (&["other", "host_records"], vec![], "complete", None),
            (&["other"], vec![], "denied", Some("source_not_listed")),
            (
                &["host_records", "memory"],
                scanned(row(), &["m-9"]),
                "complete",
                None,
            ),
            (
                &["host_records", "memory"],
                vec![read(0, page(row(), false)), chain(0, None)],
                "partial",
                None,
            ),
            (
                &["memory", "host_records"],
                vec![read(0, None)],
                "unavailable",
                Some("call_failed"),
            ),
            (
                &["host_records", "memory"],
                vec![lost(Kind::Read)],
                "unavailable",
                Some("daemon_lost"),
            ),
        ]
    };
    let of_version_1 = [false, true]
        .into_iter()
        .flat_map(|carries| rows().map(|row| (1, carries, row)));
    let of_version_2 = [
        (
            2,
            false,
            (
                &["host_records"][..],
                vec![],
                "unavailable",
                Some("no_candidates"),
            ),
        ),
        (2, true, (&["host_records"], vec![], "complete", None)),
        (
            2,
            false,
            (
                &["host_records", "memory"],
                scanned(row(), &["m-9"]),
                "unavailable",
                Some("no_candidates"),
            ),
        ),
    ];
    for (version, carries, (sources, script, outcome, cause)) in of_version_1.chain(of_version_2) {
        let bound = bound_for(version, &["memory", "host_records"], &["find", "read"]);
        let (mut fixture, handle) = bound.await;
        let lost = script.iter().any(|step| step.lost.is_some());
        fixture.script(script);
        // The ranges step takes a candidate only where the Find asks its source.
        let carried = carries && sources.contains(&"host_records");
        let request = FindRequest {
            candidates: carried.then(|| vec![candidate("host_records", "a", "alpha")]),
            ..carrying(&handle, sources, "alpha", 5, &[])
        };
        let line = format!(
            "{}\n",
            serde_json::to_value(Request::Find(request)).unwrap()
        );
        let mut log = Vec::new();
        let served = serve(&mut fixture.gateway, line.as_bytes(), Vec::new(), &mut log);
        let ended = if lost { Served::Lost } else { Served::Ended };
        assert_eq!(served.await.unwrap(), ended);
        let left = fixture.double.script.lock().unwrap().steps.len();
        assert_eq!(left, 0, "every scripted call was made");
        let mut expected = json!({"event": "answered", "request_id": "f-1", "outcome": outcome, "duration_us": 0, "wait_us": 0});
        // The one `partial` row reads a page and then fails to resolve its record: `read_interrupted`.
        if outcome == "partial" {
            expected["gap"] = json!("read_interrupted");
        }
        if let Some(cause) = cause {
            expected["cause"] = json!(cause);
        }
        assert_eq!(
            json_lines(log)[0],
            expected,
            "version {version}, {sources:?}, with a candidate: {carried}"
        );
    }
}
