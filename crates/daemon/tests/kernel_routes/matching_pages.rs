//! `kernel.read`'s matching pages: the members `matching`, `decisions_of`, `max_rows`, `top` and `room`, which stand
//! together, and the pages they ask for. A matching page holds, of one domain's decisions, those whose summary, a line
//! feed and rationale hold a term of the query, as the contract crate's term functions count them; asked with `top`,
//! it holds the best of the rows a scan of the portable gateway counts and answers a count, where it can rank them
//! ahead of its reads by id.

use super::*;

/// The code a read with `members` beside today's members answers: `Some(code)` for an error, `None` for an answer.
async fn refused(daemon: &Daemon, members: Value) -> Option<String> {
    let request = read_with(&daemon.project, &members);
    match daemon
        .handler
        .dispatch_value_for_test(daemon.route, request)
        .await
    {
        PreparedOutcome::Response(_) => None,
        PreparedOutcome::Error { code, .. } => Some(code),
        PreparedOutcome::Streamed => panic!("kernel route streamed"),
    }
}

/// Each body that misuses the five members is refused with `invalid_params` before the route reads a row: a
/// member without `matching`, `matching` without `decisions_of`, `room` without `top`, any of them beside
/// `object_ids` or `gated: true`,
/// a member out of its bound or of another type, and a query with no term. The route's decoding of the body refuses
/// a member of another type, and `ReadRequest::matching` refuses the rest.
#[tokio::test]
async fn a_read_that_misuses_the_matching_members_is_refused_with_invalid_params() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let query = "needle";
    for (case, members) in [
        ("matching alone", json!({"matching": query})),
        ("decisions_of alone", json!({"decisions_of": DOMAIN})),
        ("max_rows alone", json!({"max_rows": 10})),
        (
            "decisions_of and max_rows",
            json!({"decisions_of": DOMAIN, "max_rows": 10}),
        ),
        (
            "matching and max_rows",
            json!({"matching": query, "max_rows": 10}),
        ),
        (
            "beside object_ids",
            json!({"matching": query, "decisions_of": DOMAIN, "object_ids": ["a"]}),
        ),
        (
            "decisions_of beside object_ids",
            json!({"decisions_of": DOMAIN, "object_ids": ["a"]}),
        ),
        (
            "beside gated",
            json!({"matching": query, "decisions_of": DOMAIN, "gated": true}),
        ),
        (
            "an empty query",
            json!({"matching": "", "decisions_of": DOMAIN}),
        ),
        (
            "a query of 4,097 bytes",
            json!({"matching": "a".repeat(4_097), "decisions_of": DOMAIN}),
        ),
        (
            "a query of 4,097 bytes of two-byte characters",
            json!({"matching": format!("a{}", "é".repeat(2_048)), "decisions_of": DOMAIN}),
        ),
        (
            "a query with no term",
            json!({"matching": "!? -- ,", "decisions_of": DOMAIN}),
        ),
        (
            "max_rows 0",
            json!({"matching": query, "decisions_of": DOMAIN, "max_rows": 0}),
        ),
        (
            "max_rows 8,193",
            json!({"matching": query, "decisions_of": DOMAIN, "max_rows": 8_193}),
        ),
        (
            "a negative max_rows",
            json!({"matching": query, "decisions_of": DOMAIN, "max_rows": -1}),
        ),
        (
            "a fractional max_rows",
            json!({"matching": query, "decisions_of": DOMAIN, "max_rows": 1.5}),
        ),
        (
            "max_rows as text",
            json!({"matching": query, "decisions_of": DOMAIN, "max_rows": "10"}),
        ),
        (
            "matching as a number",
            json!({"matching": 7, "decisions_of": DOMAIN}),
        ),
        (
            "matching as a list",
            json!({"matching": [query], "decisions_of": DOMAIN}),
        ),
        (
            "decisions_of as a list",
            json!({"matching": query, "decisions_of": [DOMAIN]}),
        ),
        (
            "decisions_of as a number",
            json!({"matching": query, "decisions_of": 7}),
        ),
        (
            "a null decisions_of beside matching",
            json!({"matching": query, "decisions_of": null}),
        ),
        (
            "decisions_of beside a null matching",
            json!({"matching": null, "decisions_of": DOMAIN}),
        ),
        ("top alone", json!({"top": 10})),
        ("room alone", json!({"room": 10})),
        ("top and room", json!({"top": 10, "room": 10})),
        (
            "top beside object_ids",
            json!({"top": 10, "object_ids": ["a"]}),
        ),
        ("room beside gated", json!({"room": 10, "gated": true})),
        (
            "top without decisions_of",
            json!({"matching": query, "top": 10}),
        ),
    ] {
        assert_eq!(
            refused(&daemon, members).await.as_deref(),
            Some("invalid_params"),
            "{case}"
        );
    }
    // Beside `matching` and `decisions_of`: `room` without `top`, and each of the two out of its bound or of another
    // type.
    for beside in [
        json!({"room": 10}),
        json!({"room": 0, "top": null}),
        json!({"top": 0}),
        json!({"top": 8_193}),
        json!({"top": -1}),
        json!({"top": 1.5}),
        json!({"top": "10"}),
        json!({"top": 10, "room": -1}),
        json!({"top": 10, "room": 9_007_199_254_740_992_u64}),
        json!({"top": 10, "room": 1.5}),
        json!({"top": 10, "room": "10"}),
        json!({"top": 10, "object_ids": ["a"]}),
        json!({"top": 10, "room": 10, "gated": true}),
    ] {
        let mut members = beside.clone();
        members["matching"] = json!(query);
        members["decisions_of"] = json!(DOMAIN);
        assert_eq!(
            refused(&daemon, members).await.as_deref(),
            Some("invalid_params"),
            "{beside}"
        );
    }
    // The bounds themselves are no refusal of the shape: a plain read beside them answers.
    assert_eq!(refused(&daemon, json!({})).await, None);
    daemon.handler.shutdown().await.unwrap();
}

/// Each member at its bounds is served, on a store whose one written row holds the needle: a query of one term and
/// of 4,096 bytes, `max_rows` of 1 and of 8,192, `top` of 1 and of 8,192, `room` of 0 and of 2^53 - 1, and
/// `gated: false` and `before` beside them each answer the state
/// `available`, and a body whose five members are `null` answers the body of the plain read. A route that
/// answers a member at its bound, or a `null` member, with a state of its own and no error code fails here.
#[tokio::test]
async fn a_read_with_the_matching_members_at_their_bounds_is_served() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let written = daemon
        .commit(
            "written",
            vec![write("written-row", "a needle", "")],
            vec![],
        )
        .await;
    assert_state(&written, "available", None);
    let plain = daemon.read("explicit_search", None).await;
    assert_state(&plain, "available", None);
    assert!(object_ids(&plain).contains(&"written-row".to_owned()));
    let long = format!("needle {}", "é".repeat((4_096 - 7) / 2));
    assert_eq!(long.len(), 4_095);
    for members in [
        json!({"matching": "needle", "decisions_of": DOMAIN}),
        json!({"matching": format!("{long}x"), "decisions_of": DOMAIN, "max_rows": 1}),
        json!({"matching": "needle", "decisions_of": DOMAIN, "max_rows": 8_192, "gated": false}),
        json!({"matching": "needle", "decisions_of": DOMAIN, "top": 1, "room": 0}),
        json!({
            "matching": "needle",
            "decisions_of": DOMAIN,
            "top": 8_192,
            "room": 9_007_199_254_740_991_u64,
        }),
        json!({
            "matching": "needle",
            "decisions_of": DOMAIN,
            "before": {"created_commit_seq": 1, "object_id": ""},
        }),
    ] {
        let page = daemon
            .call(daemon.route, read_with(&daemon.project, &members))
            .await;
        assert_state(&page, "available", None);
    }
    let absent = json!({
        "matching": null,
        "decisions_of": null,
        "max_rows": null,
        "top": null,
        "room": null,
    });
    let page = daemon
        .call(daemon.route, read_with(&daemon.project, &absent))
        .await;
    assert_eq!(page, plain);
    daemon.handler.shutdown().await.unwrap();
}

/// A matching read of `query` on `route` at `as_of` behind `before`, asking for at most `max_rows` rows.
fn matching_request(
    project: &Path,
    query: &str,
    as_of: i64,
    before: Option<&Value>,
    max_rows: Option<usize>,
) -> Value {
    let mut request = read_request(project, SESSION, "explicit_search", Some(as_of));
    request["matching"] = json!(query);
    request["decisions_of"] = json!(DOMAIN);
    if let Some(before) = before {
        request["before"] = before.clone();
    }
    if let Some(max_rows) = max_rows {
        request["max_rows"] = json!(max_rows);
    }
    request
}

/// A row's position in serving order, as `before` takes it.
fn position(row: &Value) -> (i64, String) {
    (
        row["object"]["created_commit_seq"].as_i64().unwrap(),
        row["object"]["object_id"].as_str().unwrap().to_owned(),
    )
}

/// Whether the position `later` stands behind `earlier` in serving order.
fn behind(later: &(i64, String), earlier: &(i64, String)) -> bool {
    later.0 < earlier.0 || (later.0 == earlier.0 && later.1 > earlier.1)
}

/// Every plain page of the project's surface at `as_of`, read to the one that says no row follows: the pages'
/// rows and the first page's `tip`.
async fn plain_rows(daemon: &Daemon, as_of: i64) -> (Vec<Value>, i64) {
    let mut rows: Vec<Value> = Vec::new();
    let mut tip = None;
    loop {
        let mut request = read_request(&daemon.project, SESSION, "explicit_search", Some(as_of));
        if let Some(last) = rows.last() {
            let (created_commit_seq, object_id) = position(last);
            request["before"] =
                json!({"created_commit_seq": created_commit_seq, "object_id": object_id});
        }
        let page = daemon.call(daemon.route, request).await;
        assert_state(&page, "available", None);
        tip.get_or_insert(page["tip"].as_i64().unwrap());
        assert!(
            page.get("next").is_none(),
            "a plain page carries no next: {}",
            page["next"]
        );
        rows.extend(page["rows"].as_array().unwrap().iter().cloned());
        if page["truncated"] == false {
            return (rows, tip.unwrap());
        }
    }
}

/// The text a page serves for a decision row: its summary, a line feed and its rationale.
fn served_text(row: &Value) -> String {
    let payload = &row["decision"]["payload"];
    format!(
        "{}\n{}",
        payload["summary"].as_str().unwrap(),
        payload["rationale"].as_str().unwrap()
    )
}

/// The rows of `plain` a matching page of `query` serves: the decision objects of the domain whose text holds a
/// term of the query, as the contract crate's reference function counts the terms.
fn holding_a_term(plain: &[Value], query: &str) -> Vec<Value> {
    let terms = portable_contract::query_terms(query);
    plain
        .iter()
        .filter(|row| {
            row["object"]["object_kind"] == "decision"
                && row["object"]["domain_id"] == DOMAIN
                && portable_contract::matched_terms(&terms, &served_text(row)) > 0
        })
        .cloned()
        .collect()
}

/// How a pager asks for the matching pages of one read: the first page's most rows, or none for the member's
/// absence, and whether each later page asks twice the rows of the page before it, up to a plain page's 8,192.
#[derive(Debug, Clone, Copy)]
struct Asking {
    first: Option<usize>,
    doubling: bool,
}

/// The three ways the pages are asked for: 512 rows doubling, 8,192 rows, and 300 rows.
const ASKINGS: [Asking; 3] = [
    Asking {
        first: Some(512),
        doubling: true,
    },
    Asking {
        first: None,
        doubling: false,
    },
    Asking {
        first: Some(300),
        doubling: false,
    },
];

/// The matching pages of `query` at `as_of`, asked as `asking` says, each sending the `next` of the page before it
/// as `before`, read to the one that says no row follows. Each page holds the snapshot's `known_as_of` and `tip`,
/// carries `next` exactly where it says rows follow, and its `next` stands behind each of its rows and behind the
/// request's `before`, and names its last row or no object.
async fn matching_pages(
    daemon: &Daemon,
    query: &str,
    as_of: i64,
    tip: i64,
    asking: Asking,
) -> Vec<Value> {
    let mut pages: Vec<Value> = Vec::new();
    let mut most = asking.first;
    loop {
        let before = pages.last().map(|page: &Value| page["next"].clone());
        let request = matching_request(&daemon.project, query, as_of, before.as_ref(), most);
        let page = daemon.call(daemon.route, request).await;
        assert_state(&page, "available", None);
        assert_eq!(
            (&page["known_as_of"], &page["tip"], &page["gated"]),
            (&json!(as_of), &json!(tip), &json!(false)),
            "{asking:?}"
        );
        let rows = page["rows"].as_array().unwrap();
        if let Some(max) = most {
            assert!(rows.len() <= max, "{asking:?}");
        }
        let truncated = page["truncated"].as_bool().unwrap();
        assert_eq!(
            page.get("next").is_some(),
            truncated,
            "{asking:?}: {}",
            page["next"]
        );
        if truncated {
            let next = (
                page["next"]["created_commit_seq"].as_i64().unwrap(),
                page["next"]["object_id"].as_str().unwrap().to_owned(),
            );
            assert_eq!(page["next"].as_object().unwrap().len(), 2);
            for row in rows.iter().take(rows.len().saturating_sub(1)) {
                assert!(behind(&next, &position(row)), "{asking:?}: {next:?}");
            }
            if let Some(last) = rows.last().map(position) {
                assert!(next == last || behind(&next, &last), "{asking:?}: {next:?}");
            }
            if let Some(before) = &before {
                let before = (
                    before["created_commit_seq"].as_i64().unwrap(),
                    before["object_id"].as_str().unwrap().to_owned(),
                );
                assert!(behind(&next, &before), "{asking:?}: {next:?} {before:?}");
            }
            if !next.1.is_empty() {
                assert_eq!(
                    Some(&next),
                    rows.last().map(position).as_ref(),
                    "{asking:?}"
                );
            }
        }
        pages.push(page);
        if !truncated {
            return pages;
        }
        assert!(pages.len() < 1_000, "{asking:?}: the pages never end");
        if asking.doubling {
            most = most.map(|most| (most * 2).min(8_192));
        }
    }
}

/// The rows of `pages`, in order.
fn rows_of(pages: &[Value]) -> Vec<Value> {
    pages
        .iter()
        .flat_map(|page| page["rows"].as_array().unwrap().iter().cloned())
        .collect()
}

/// The words the generated texts are made of, not ASCII alone, in more than one case, and some with characters a
/// stored payload escapes.
const WORDS: [&str; 17] = [
    "été",
    "Été",
    "ÉTÉ",
    "über",
    "Über",
    "日本語",
    "zebra",
    "Zebra",
    "crab🦀",
    "ärger",
    "naïve",
    "straße",
    "plain",
    "ascii",
    "quo\"ted",
    "back\\slash",
    "line\nfeed",
];

/// The queries a generated store is read with: terms that few, some and many rows hold, and one no row holds.
const QUERIES: [&str; 7] = [
    "été",
    "über zebra",
    "日本語",
    "ärger naïve straße",
    "crab",
    "plain ascii über zebra",
    "qqqxx",
];

/// A text of every word, which holds each term of every query but the last.
fn every_word() -> String {
    WORDS.join(" ")
}

/// A deterministic generator of the store's shapes.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % bound
    }
}

/// A store decision `id` of `domain_id` under `scope_id`, with its summary and rationale.
fn decision(
    id: &str,
    domain_id: &str,
    scope_id: &str,
    summary: &str,
    rationale: &str,
) -> DecisionSpec {
    DecisionSpec {
        decision_id: format!("decision-{id}"),
        object_id: id.to_owned(),
        domain_id: domain_id.to_owned(),
        proposition_id: None,
        scope_id: Some(scope_id.to_owned()),
        anchor_id: None,
        evidence_id: None,
        decision_kind: "architecture".to_owned(),
        payload: DecisionPayload {
            summary: summary.to_owned(),
            rationale: rationale.to_owned(),
        },
        source_kind: "repo".to_owned(),
        source_id: format!("lineage-{id}"),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

/// A plugin's write of the decision `id` with `summary` and `rationale`.
fn write(id: &str, summary: &str, rationale: &str) -> Value {
    json!({"op": "insert_decision", "spec": {
        "decision_id": format!("decision-{id}"),
        "object_id": id,
        "domain_id": DOMAIN,
        "decision_kind": "memory",
        "payload": {"summary": summary, "rationale": rationale},
        "source_id": format!("lineage-{id}"),
        "source_revision": 1,
    }})
}

/// A generated store of `memories` decisions of the project, in commits of 1 to 97, whose texts hold up to three
/// of [`WORDS`], each in the summary or the rationale. Beside them stand rows a matching page leaves out, each
/// holding every word: decisions of another domain under the project's scope, another workspace's rows between
/// the project's commits, an observation of the domain under the project's scope, a secret row and a rejected row;
/// and one row's summary ends with the first half of a term that its rationale begins with the second half of.
async fn generated(seed: u64, memories: usize) -> Daemon {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let first = daemon
        .commit(
            "first",
            vec![write("memory-first", "the first memory", "été")],
            vec![],
        )
        .await;
    assert_state(&first, "available", None);
    let scope_id = daemon.project_scope_id().await;
    store
        .commit(intent("other-domain"), |envelope| {
            envelope.insert_domain(kernel::DomainSpec {
                domain_id: "other-domain".to_owned(),
                object_id: "other-domain-object".to_owned(),
                name: "other".to_owned(),
                source_kind: "fixture".to_owned(),
                source_id: "other-domain".to_owned(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    let words = every_word();
    let other_domain = (0..5)
        .map(|index| {
            let id = format!("other-domain-{index}");
            decision(&id, "other-domain", &scope_id, &words, &words)
        })
        .collect();
    commit_admitted(&store, "other-domain-rows", other_domain);
    let (route_b, root_b) = daemon.bind_project("other-workspace").await;
    let mut rng = Lcg(seed);
    let (mut written, mut commit) = (0, 0);
    while written < memories {
        let size = (1 + rng.below(97) as usize).min(memories - written);
        let specs = (written..written + size)
            .map(|index| {
                let mut summary = format!("memory {index:05}");
                let mut rationale = String::from("because");
                for _ in 0..rng.below(4) {
                    let word = WORDS[rng.below(WORDS.len() as u64) as usize];
                    let into = if rng.below(2) == 0 {
                        &mut summary
                    } else {
                        &mut rationale
                    };
                    into.push(' ');
                    into.push_str(word);
                }
                let id = format!("memory-{index:05}");
                decision(&id, DOMAIN, &scope_id, &summary, &rationale)
            })
            .collect();
        commit_admitted(&store, &format!("memories-{commit}"), specs);
        written += size;
        commit += 1;
        if commit % 5 == 0 {
            let id = format!("other-workspace-{commit}");
            let key = format!("other-{commit}");
            let request = commit_request(
                &root_b,
                "session-b",
                &key,
                vec![write(&id, &words, &words)],
                vec![],
            );
            assert_state(&daemon.call(route_b, request).await, "available", None);
        }
    }
    store
        .commit(intent("observation"), |envelope| {
            let mut observation = code_observation(1, "observed-lineage");
            observation.scope_id = Some(scope_id.clone());
            observation.payload.summary = every_word();
            envelope.insert_observation(observation)?;
            Ok(String::new())
        })
        .unwrap();
    let edge = daemon
        .commit(
            "edge",
            vec![write("edge-row", "a summary ending cr", "ab begins this")],
            vec![],
        )
        .await;
    assert_state(&edge, "available", None);
    let mut secret = decision("secret-row", DOMAIN, &scope_id, &words, &words);
    secret.sensitivity = Sensitivity::Secret;
    commit_admitted(&store, "secret-row", vec![secret]);
    let rejected = daemon
        .commit(
            "rejected",
            vec![write("rejected-row", &words, &words)],
            vec![],
        )
        .await;
    assert_state(&rejected, "available", None);
    let reject = daemon
        .commit(
            "reject",
            vec![disposition("rejected-row", "explicit_reject")],
            vec![],
        )
        .await;
    assert_state(&reject, "available", None);
    daemon
}

/// The matching pages of each query, asked three ways, equal the plain pages' rows of the domain whose summary, a
/// line feed and rationale hold a term, as the contract crate's reference function counts the terms: the same
/// values in the same order, at the snapshot's `known_as_of` and `tip`. They stay so, at the snapshot, behind a
/// later write that holds every word and a later rejection of a row of the snapshot that holds a term.
#[tokio::test]
async fn matching_pages_asked_three_ways_equal_the_plain_pages_rows_that_hold_a_term() {
    let daemon = generated(1482, 3_000).await;
    let as_of = daemon.tip();
    let (plain, tip) = plain_rows(&daemon, as_of).await;
    assert!(
        plain
            .iter()
            .any(|row| row["object"]["domain_id"] == "other-domain")
    );
    let mut held = Vec::new();
    for query in QUERIES {
        let expected = holding_a_term(&plain, query);
        for asking in ASKINGS {
            let pages = matching_pages(&daemon, query, as_of, tip, asking).await;
            assert_eq!(rows_of(&pages), expected, "{query} {asking:?}");
        }
        held.push((query, expected));
    }
    assert!(
        held.iter().any(|(_, rows)| rows.len() > 1_024),
        "a doubling pager asks a third page"
    );
    assert!(held.iter().any(|(_, rows)| rows.is_empty()));
    let terms = portable_contract::query_terms(QUERIES[1]);
    assert!(
        held[1].1.iter().any(|row| portable_contract::matched_terms(
            &terms,
            row["decision"]["payload"]["summary"].as_str().unwrap()
        ) == 0),
        "a row holds its term in its rationale alone"
    );
    let rejected = held[0].1[0]["object"]["object_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let later = daemon
        .commit("later", vec![write("later-row", &every_word(), "")], vec![])
        .await;
    assert_state(&later, "available", None);
    // The generated rows rest on the user's own statement, so the rejection is filed under the user's source kind.
    let mut reject = commit_request(
        &daemon.project,
        SESSION,
        "reject-later",
        vec![disposition(&rejected, "explicit_reject")],
        vec![],
    );
    reject["source_kind"] = json!("user");
    let reject = daemon.call(daemon.route, reject).await;
    assert_state(&reject, "available", None);
    let tip = daemon.tip();
    assert_eq!(plain_rows(&daemon, as_of).await, (plain, tip));
    for (query, expected) in held {
        for asking in ASKINGS {
            let pages = matching_pages(&daemon, query, as_of, tip, asking).await;
            assert_eq!(
                rows_of(&pages),
                expected,
                "{query} {asking:?} behind the writes"
            );
        }
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A store whose first route write made the project's scope, the project's term value, and its scope id.
async fn project_store() -> (Daemon, String, String) {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let first = daemon
        .commit(
            "first",
            vec![write("memory-first", "the first memory", "")],
            vec![],
        )
        .await;
    assert_state(&first, "available", None);
    let scope_id = daemon.project_scope_id().await;
    let value = daemon.store().scope_terms(&scope_id).unwrap()[0]
        .exact_value
        .clone()
        .unwrap();
    (daemon, value, scope_id)
}

/// Commits `count` admitted decisions of the scope `scope_id` in one commit, their ids `{prefix}-{index}`, every
/// second one holding the needle.
fn commit_rows(daemon: &Daemon, scope_id: &str, prefix: &str, count: usize) {
    let specs = (0..count)
        .map(|index| {
            let summary = if index % 2 == 0 {
                "a needle"
            } else {
                "a thread"
            };
            decision(
                &format!("{prefix}-{index:05}"),
                DOMAIN,
                scope_id,
                summary,
                "",
            )
        })
        .collect();
    commit_admitted(&daemon.store(), prefix, specs);
}

/// Commits `count` decisions of the project's scope `scope_id` with no admission, which the surface hides, beside
/// as many of the scope `scope-elsewhere`, every one holding the needle.
fn commit_hidden(daemon: &Daemon, scope_id: &str, prefix: &str, count: usize) {
    daemon
        .store()
        .commit(intent(prefix), |envelope| {
            for index in 0..count {
                let id = format!("{prefix}-{index:05}");
                envelope.insert_decision(decision(&id, DOMAIN, scope_id, "a needle", ""))?;
                let id = format!("{prefix}-elsewhere-{index:05}");
                envelope.insert_decision(decision(
                    &id,
                    DOMAIN,
                    "scope-elsewhere",
                    "a needle",
                    "",
                ))?;
            }
            Ok(String::new())
        })
        .unwrap();
}

/// A walk past its bound ends between two commits, and its page answers the newest commit it did not test with
/// an empty object id, also where it holds no row and where its last decision tested is one the project may not
/// see. Two writes of rows the surface hides stand between the project's served rows, each beside as many rows of
/// another writer's scope, which the scope terms' statement keeps and the project's scope filter refuses, so the
/// walk does not test them: the first page tests the newer write alone and holds no row, and the second tests the
/// project's newer rows and the older write, 8,192 decisions, its bound exactly, and is cut before a commit of one
/// decision, so a bound of one decision more or fewer moves that cut. The pages together list each served row that
/// holds the needle once.
#[tokio::test]
async fn a_walk_cut_at_its_bound_answers_the_commit_it_did_not_test_and_no_id() {
    use daemon::kernel_routes::read::MAX_READ_ROWS;

    let (daemon, value, scope_id) = project_store().await;
    let store = daemon.store();
    commit_range_scope(&store, &value);
    commit_rows(&daemon, &scope_id, "project-older", 100);
    let single = decision("single-row", DOMAIN, &scope_id, "a thread", "");
    commit_admitted(&store, "single", vec![single]);
    let single = daemon.tip();
    commit_hidden(&daemon, &scope_id, "hidden-older", MAX_READ_ROWS - 100);
    commit_rows(&daemon, &scope_id, "project-newer", 100);
    let newer = daemon.tip();
    commit_hidden(&daemon, &scope_id, "hidden-newer", MAX_READ_ROWS);
    let as_of = daemon.tip();
    let (plain, tip) = plain_rows(&daemon, as_of).await;
    let expected = holding_a_term(&plain, "needle");
    assert_eq!(expected.len(), 100);
    // Asked 50 rows a page, the second page holds its cap and its walk's cut ends it.
    let fifty = Asking {
        first: Some(50),
        doubling: false,
    };
    for asking in [ASKINGS[1], fifty] {
        let pages = matching_pages(&daemon, "needle", as_of, tip, asking).await;
        assert_eq!(rows_of(&pages), expected, "{asking:?}");
        let nexts: Vec<&Value> = pages.iter().map(|page| &page["next"]).collect();
        assert_eq!(
            nexts,
            [
                &json!({"created_commit_seq": newer, "object_id": ""}),
                &json!({"created_commit_seq": single, "object_id": ""}),
                &Value::Null,
            ],
            "{asking:?}"
        );
        assert_eq!(pages[0]["rows"], json!([]));
    }
    daemon.handler.shutdown().await.unwrap();
}

/// More decisions than a walk tests, each holding the word and each quarantined, stand between two served rows that hold it
/// and the newest one. The one page of the snapshot holds all three rows and is whole. Asked for its best row it answers the
/// number of decisions that its walk kept: the three, and one that the surface hides for want of an admission. By hand, from
/// the wire document. Rejects a walk that such decisions end, whose first page here would hold the newest row alone, and a
/// count that they are in.
#[tokio::test]
async fn decisions_hidden_on_every_surface_end_no_page() {
    use daemon::kernel_routes::read::MAX_READ_ROWS;

    let (daemon, _, scope_id) = project_store().await;
    commit_rows(&daemon, &scope_id, "older", 3);
    let hidden = daemon.store().commit(intent("hidden"), |envelope| {
        let classes = (SourceClass::TrustedLocalCode, TaintClass::CurrentCode);
        for index in 0..=MAX_READ_ROWS {
            let id = format!("hidden-{index:05}");
            envelope.insert_decision(decision(&id, DOMAIN, &scope_id, "a needle", ""))?;
            envelope.record_admission(admission(&id, EventKind::Quarantine, None, classes))?;
        }
        let unjudged = decision("unjudged", DOMAIN, &scope_id, "a needle", "");
        envelope.insert_decision(unjudged)?;
        Ok(String::new())
    });
    hidden.unwrap();
    commit_rows(&daemon, &scope_id, "newer", 1);
    let as_of = daemon.tip();
    let served = ["newer-00000", "older-00000", "older-00002"];
    let whole = asked(&daemon, "needle", as_of, &json!({})).await;
    assert_eq!(object_ids(&whole), served);
    assert_eq!(
        (&whole["truncated"], whole.get("next")),
        (&json!(false), None)
    );
    for (members, count) in [
        (json!({"top": 1, "room": 9}), json!({"ranked_at_most": 4})),
        (json!({"top": 1}), json!({"ranked": 3})),
    ] {
        let best = asked(&daemon, "needle", as_of, &members).await;
        assert_eq!(object_ids(&best), served[..1]);
        for (member, count) in count.as_object().unwrap() {
            assert_eq!(best[member], *count, "{members}");
        }
        assert_eq!(
            (&best["truncated"], best.get("next")),
            (&json!(false), None)
        );
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A walk whose tested payloads pass 64 MiB ends before the next commit, and its page answers that commit; payloads
/// that meet the 64 MiB exactly do not end it. Decisions in commits of their own, newest first: 64 that store
/// 1,048,576 bytes each, 67,108,864 together, then a short one, then 64 that store 67,108,865 bytes together, then
/// the one row that holds the needle. The first page tests the 64, which meet the bound, and so the short one,
/// holds no row and answers the commit behind the short one: a bound one byte lower answers the short one's. The
/// second tests the next 64, which pass the bound by one byte, holds no row and answers the oldest row's commit: a
/// bound one byte higher tests that row too and serves it. The third page serves that row.
#[tokio::test]
async fn a_walk_cut_at_its_payload_bytes_answers_the_commit_it_did_not_test() {
    const MIB: usize = 1024 * 1024;
    let (daemon, _, scope_id) = project_store().await;
    let store = daemon.store();
    let needle = decision("the-oldest", DOMAIN, &scope_id, "a needle", "");
    commit_admitted(&store, "the-oldest", vec![needle]);
    let oldest = daemon.tip();
    // A decision whose stored payload is `bytes` bytes: two texts and the 29 bytes of JSON around them.
    let sized = |id: &str, bytes: usize| {
        let summary = "z".repeat(bytes / 2);
        let rationale = "z".repeat(bytes - bytes / 2 - 29);
        let large = decision(id, DOMAIN, &scope_id, &summary, &rationale);
        assert_eq!(serde_json::to_vec(&large.payload).unwrap().len(), bytes);
        commit_admitted(&store, id, vec![large]);
    };
    sized("older-00", MIB + 1);
    for index in 1..64 {
        sized(&format!("older-{index:02}"), MIB);
    }
    let behind_the_short_one = daemon.tip();
    let short = decision("the-short-one", DOMAIN, &scope_id, "a thread", "");
    commit_admitted(&store, "the-short-one", vec![short]);
    for index in 0..64 {
        sized(&format!("newer-{index:02}"), MIB);
    }
    let as_of = daemon.tip();
    let mut before = None;
    for cut in [behind_the_short_one, oldest] {
        let request = matching_request(&daemon.project, "needle", as_of, before.as_ref(), None);
        let page = daemon.call(daemon.route, request).await;
        let cut = json!({"created_commit_seq": cut, "object_id": ""});
        assert_eq!(
            (&page["rows"], &page["truncated"], &page["next"]),
            (&json!([]), &json!(true), &cut)
        );
        before = Some(cut);
    }
    let last = matching_request(&daemon.project, "needle", as_of, before.as_ref(), None);
    let last = daemon.call(daemon.route, last).await;
    assert_eq!(last["truncated"], false);
    assert_eq!(served_order(&last), ["the-oldest"]);
    daemon.handler.shutdown().await.unwrap();
}

/// A page at its cap says rows follow where a served row does, and where only rows the surface hides hold the term
/// it says none does: 300 served rows that hold the needle, read 300 to a page, behind an older row with no
/// admission and an older rejected row, both holding it; and with one more served row, read 301 and 300 to a page.
#[tokio::test]
async fn a_page_at_its_cap_says_rows_follow_only_where_a_served_row_does() {
    let (daemon, _, scope_id) = project_store().await;
    let hidden = decision("hidden-row", DOMAIN, &scope_id, "a needle", "");
    daemon
        .store()
        .commit(intent("hidden"), |envelope| {
            envelope.insert_decision(hidden)?;
            Ok(String::new())
        })
        .unwrap();
    let rejected = daemon
        .commit(
            "rejected",
            vec![write("rejected-row", "a needle", "")],
            vec![],
        )
        .await;
    assert_state(&rejected, "available", None);
    let reject = daemon
        .commit(
            "reject",
            vec![disposition("rejected-row", "explicit_reject")],
            vec![],
        )
        .await;
    assert_state(&reject, "available", None);
    let served = (0..300)
        .map(|index| {
            decision(
                &format!("served-{index:03}"),
                DOMAIN,
                &scope_id,
                "a needle",
                "",
            )
        })
        .collect();
    commit_admitted(&daemon.store(), "served", served);
    let as_of = daemon.tip();
    let (plain, tip) = plain_rows(&daemon, as_of).await;
    assert!(
        plain
            .iter()
            .all(|row| row["object"]["object_id"] != "hidden-row"
                && row["object"]["object_id"] != "rejected-row")
    );
    let asking = Asking {
        first: Some(300),
        doubling: false,
    };
    let pages = matching_pages(&daemon, "needle", as_of, tip, asking).await;
    assert_eq!(pages.len(), 1, "{}", pages[0]["next"]);
    assert_eq!(rows_of(&pages), holding_a_term(&plain, "needle"));
    let later = daemon
        .commit("later", vec![write("later-served", "a needle", "")], vec![])
        .await;
    assert_state(&later, "available", None);
    let asking = Asking {
        first: Some(301),
        doubling: false,
    };
    let tip = daemon.tip();
    let (plain, _) = plain_rows(&daemon, tip).await;
    let pages = matching_pages(&daemon, "needle", tip, tip, asking).await;
    assert_eq!(pages.len(), 1);
    assert_eq!(rows_of(&pages), holding_a_term(&plain, "needle"));
    let asking = Asking {
        first: Some(300),
        doubling: false,
    };
    let pages = matching_pages(&daemon, "needle", tip, tip, asking).await;
    assert_eq!(pages.len(), 2, "a served row follows the cap");
    assert_eq!(rows_of(&pages), holding_a_term(&plain, "needle"));
    daemon.handler.shutdown().await.unwrap();
}

/// A page at its cap reads the candidates behind it by id, in as many reads as it takes, until one is served: 300
/// served rows ahead of 300 rows the surface hides, which take two reads, ahead of one more served row, read 300
/// to a page. A read with no `as_of` serves the page of the tip.
#[tokio::test]
async fn a_page_at_its_cap_reads_past_hidden_candidates_to_a_served_row() {
    let (daemon, value, scope_id) = project_store().await;
    commit_range_scope(&daemon.store(), &value);
    let older = decision("older-served", DOMAIN, &scope_id, "a needle", "");
    commit_admitted(&daemon.store(), "older", vec![older]);
    commit_hidden(&daemon, &scope_id, "hidden", 300);
    let served = (0..300)
        .map(|index| {
            decision(
                &format!("served-{index:03}"),
                DOMAIN,
                &scope_id,
                "a needle",
                "",
            )
        })
        .collect();
    commit_admitted(&daemon.store(), "served", served);
    let tip = daemon.tip();
    let (plain, _) = plain_rows(&daemon, tip).await;
    let expected = holding_a_term(&plain, "needle");
    assert_eq!(expected.len(), 301);
    let asking = Asking {
        first: Some(300),
        doubling: false,
    };
    let pages = matching_pages(&daemon, "needle", tip, tip, asking).await;
    assert_eq!(pages.len(), 2);
    assert_eq!(rows_of(&pages), expected);
    let mut at_the_tip = matching_request(&daemon.project, "needle", tip, None, Some(300));
    at_the_tip["as_of"] = Value::Null;
    let page = daemon.call(daemon.route, at_the_tip).await;
    assert_eq!(page, pages[0]);
    daemon.handler.shutdown().await.unwrap();
}

/// A scope whose terms do not load fails every matching page whose walk meets a decision of it, whatever the query
/// and whatever that decision's text holds, as it fails the plain page; a page whose walk reaches no decision of it
/// is served.
#[tokio::test]
async fn a_scope_whose_terms_do_not_load_fails_each_matching_page_that_tests_its_decision() {
    let (daemon, value, scope_id) = project_store().await;
    let store = daemon.store();
    commit_range_scope(&store, &value);
    commit_rows(&daemon, &scope_id, "project-older", 10);
    let older = daemon.tip();
    let elsewhere = decision("elsewhere-row", DOMAIN, "scope-elsewhere", "no term", "");
    commit_admitted(&store, "elsewhere", vec![elsewhere]);
    commit_rows(&daemon, &scope_id, "project-newer", 10);
    add_undecodable_branch_term(&daemon, "scope-elsewhere");
    let plain = daemon.read("explicit_search", None).await;
    assert_ne!(plain["state"]["kind"], "available", "{plain}");
    let as_of = daemon.tip();
    let behind = json!({"created_commit_seq": older, "object_id": ""});
    for query in ["needle", "thread", "qqqxx"] {
        let request = matching_request(&daemon.project, query, as_of, None, None);
        let page = daemon.call(daemon.route, request).await;
        assert_eq!(page["state"], plain["state"], "{query}");
        assert!(page.get("rows").is_none(), "{page}");
        let request = matching_request(&daemon.project, query, as_of, Some(&behind), None);
        let page = daemon.call(daemon.route, request).await;
        assert_state(&page, "available", None);
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A kept scope whose terms do not load fails the matching page whose walk meets its decision also where the
/// surface hides that decision, which the plain page passes over: a decision with no admission under another
/// writer's range scope, behind the project's served rows.
#[tokio::test]
async fn a_kept_scope_that_does_not_load_fails_a_matching_page_on_a_hidden_decision() {
    let (daemon, value, scope_id) = project_store().await;
    let store = daemon.store();
    commit_range_scope(&store, &value);
    store
        .commit(intent("hidden-elsewhere"), |envelope| {
            envelope.insert_decision(decision(
                "hidden-elsewhere",
                DOMAIN,
                "scope-elsewhere",
                "no term",
                "",
            ))?;
            Ok(String::new())
        })
        .unwrap();
    commit_rows(&daemon, &scope_id, "rows", 4);
    add_undecodable_branch_term(&daemon, "scope-elsewhere");
    let plain = daemon.read("explicit_search", None).await;
    assert_state(&plain, "available", None);
    let request = matching_request(&daemon.project, "needle", daemon.tip(), None, None);
    let page = daemon.call(daemon.route, request).await;
    assert_state(&page, "unavailable", Some("store_unsupported"));
    assert!(page.get("rows").is_none(), "{page}");
    daemon.handler.shutdown().await.unwrap();
}

/// With `max_rows` absent a page holds 8,192 rows: one commit of 8,193 served rows that hold the needle is read in
/// two pages, the first of 8,192.
#[tokio::test]
async fn an_absent_max_rows_asks_for_8192_rows() {
    let (daemon, _, scope_id) = project_store().await;
    let rows = (0..8_193)
        .map(|index| {
            decision(
                &format!("row-{index:05}"),
                DOMAIN,
                &scope_id,
                "a needle",
                "",
            )
        })
        .collect();
    commit_admitted(&daemon.store(), "rows", rows);
    let tip = daemon.tip();
    let (plain, _) = plain_rows(&daemon, tip).await;
    let pages = matching_pages(&daemon, "needle", tip, tip, ASKINGS[1]).await;
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0]["rows"].as_array().unwrap().len(), 8_192);
    assert_eq!(rows_of(&pages), holding_a_term(&plain, "needle"));
    daemon.handler.shutdown().await.unwrap();
}

/// The project's own scope is checked by every matching page, as by every plain page, also where the page's walk
/// meets no decision: behind the first commit, a page of a project whose own scope does not load fails.
#[tokio::test]
async fn a_project_whose_own_scope_does_not_load_fails_its_matching_pages() {
    let (daemon, _, scope_id) = project_store().await;
    commit_rows(&daemon, &scope_id, "rows", 4);
    add_undecodable_branch_term(&daemon, &scope_id);
    let plain = daemon.read("explicit_search", None).await;
    assert_ne!(plain["state"]["kind"], "available", "{plain}");
    let behind = json!({"created_commit_seq": 1, "object_id": ""});
    for before in [None, Some(&behind)] {
        let request = matching_request(&daemon.project, "needle", daemon.tip(), before, None);
        let page = daemon.call(daemon.route, request).await;
        assert_eq!(page["state"], plain["state"], "{before:?}");
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A stored payload that is no decision payload fails the plain page that reaches its row and, whatever the
/// query, though it holds no term, the matching page that reaches its row: the walk keeps it for the read by id.
/// One row to a page, the page ahead of it is served and the page that reaches it fails.
#[tokio::test]
async fn a_payload_that_does_not_decode_fails_the_matching_page_that_reaches_its_row() {
    let (daemon, _, scope_id) = project_store().await;
    commit_rows(&daemon, &scope_id, "rows", 4);
    let changed = core_connection(&daemon)
        .execute(
            "UPDATE decisions SET decision_payload=CAST('no payload' AS BLOB) WHERE object_id='rows-00001'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    let plain = daemon.read("explicit_search", None).await;
    assert_ne!(plain["state"]["kind"], "available", "{plain}");
    for query in ["needle", "qqqxx"] {
        let request = matching_request(&daemon.project, query, daemon.tip(), None, None);
        let page = daemon.call(daemon.route, request).await;
        assert_eq!(page["state"], plain["state"], "{query}");
    }
    let tip = daemon.tip();
    let first = matching_request(&daemon.project, "needle", tip, None, Some(1));
    let first = daemon.call(daemon.route, first).await;
    assert_state(&first, "available", None);
    assert_eq!(served_order(&first), ["rows-00000"]);
    let second = matching_request(
        &daemon.project,
        "needle",
        tip,
        Some(&first["next"]),
        Some(1),
    );
    let second = daemon.call(daemon.route, second).await;
    assert_eq!(second["state"], plain["state"]);
    daemon.handler.shutdown().await.unwrap();
}

/// A stored payload one byte past the wire's frame, which no commit writes, is not read by the walk and is kept for
/// the read by id: on a row the surface serves, the matching page fails as the plain page does, though the payload
/// decodes and holds no term, and on a row the surface hides it fails neither. A payload of the frame's length
/// exactly is read and tested: on the served row, which then holds no term, the matching page serves the one other
/// row that holds the needle.
#[tokio::test]
async fn a_payload_past_the_frame_fails_the_matching_page_of_a_served_row_alone() {
    let (daemon, value, scope_id) = project_store().await;
    commit_range_scope(&daemon.store(), &value);
    commit_hidden(&daemon, &scope_id, "hidden", 1);
    commit_rows(&daemon, &scope_id, "rows", 4);
    // A payload of `bytes` bytes: its summary and the 29 bytes of JSON around its two texts.
    let stored = |bytes: usize| {
        let payload = serde_json::to_vec(&DecisionPayload {
            summary: "z".repeat(bytes - 29),
            rationale: String::new(),
        });
        let payload = payload.unwrap();
        assert_eq!(payload.len(), bytes);
        payload
    };
    let frame = daemon::dispatch::MAX_WIRE_BODY_BYTES;
    let connection = core_connection(&daemon);
    let longer = "UPDATE decisions SET decision_payload=?1 WHERE object_id=?2";
    for (object_id, bytes, fails) in [
        ("hidden-00000", frame + 1, false),
        ("rows-00000", frame, false),
        ("rows-00000", frame + 1, true),
    ] {
        let changed = connection.execute(longer, rusqlite::params![stored(bytes), object_id]);
        assert_eq!(changed.unwrap(), 1, "{object_id}");
        let tip = daemon.tip();
        if bytes == frame {
            // The payload still counts toward the walk's 64 MiB, so the walk ends behind its commit and further
            // pages follow.
            let pages = matching_pages(&daemon, "needle", tip, tip, ASKINGS[1]).await;
            let served: Vec<(i64, String)> = rows_of(&pages).iter().map(position).collect();
            assert_eq!(served.len(), 1);
            assert_eq!(served[0].1, "rows-00002");
            continue;
        }
        let plain = daemon.read("explicit_search", None).await;
        assert_eq!(plain["state"]["kind"] != "available", fails, "{object_id}");
        if fails {
            let request = matching_request(&daemon.project, "needle", tip, None, None);
            let page = daemon.call(daemon.route, request).await;
            assert_eq!(page["state"], plain["state"], "{object_id}");
        } else {
            let (rows, _) = plain_rows(&daemon, tip).await;
            let pages = matching_pages(&daemon, "needle", tip, tip, ASKINGS[1]).await;
            assert_eq!(rows_of(&pages), holding_a_term(&rows, "needle"));
            assert_eq!(rows_of(&pages).len(), 2);
        }
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A decision object without its decision row fails the plain page, and is on no matching page and fails none:
/// the decision row ends at the snapshot while its registry row stays live, as a damaged store could hold it.
#[tokio::test]
async fn a_decision_object_without_its_decision_row_fails_the_plain_page_and_no_matching_page() {
    let (daemon, _, _) = project_store().await;
    let rows = (0..10)
        .map(|index| {
            let summary = if index % 2 == 0 {
                "a needle"
            } else {
                "a thread"
            };
            write(&format!("rows-{index:05}"), summary, "")
        })
        .collect();
    assert_state(
        &daemon.commit("rows", rows, vec![]).await,
        "available",
        None,
    );
    let later = daemon
        .commit("later", vec![write("later-row", "plain", "")], vec![])
        .await;
    assert_state(&later, "available", None);
    let tip = daemon.tip();
    let changed = core_connection(&daemon)
        .execute(
            "UPDATE decisions SET invalidated_commit_seq=?1 WHERE object_id='rows-00000'",
            [tip],
        )
        .unwrap();
    assert_eq!(changed, 1);
    let plain = daemon.read("explicit_search", None).await;
    assert_state(&plain, "unavailable", Some("store_unsupported"));
    for (query, held) in [
        ("needle", [2, 4, 6, 8].as_slice()),
        ("thread", &[1, 3, 5, 7, 9]),
    ] {
        let request = matching_request(&daemon.project, query, tip, None, None);
        let page = daemon.call(daemon.route, request).await;
        assert_state(&page, "available", None);
        let ids: Vec<String> = held
            .iter()
            .map(|index| format!("rows-{index:05}"))
            .collect();
        assert_eq!(served_order(&page), ids, "{query}");
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A matching page ends where the read by id cuts it on the decisions' payload sizes, with its first row kept
/// whatever it weighs, and then where the encoder cuts it at its serialized bytes: the newest row, whose payload
/// passes the byte budget alone, stands alone on the first page, and the 7,000 rows behind it, whose payloads fit
/// the budget and whose encodings do not, are cut by the encoder, whose page names its last row as `next`. The
/// pages together equal the plain pages' rows that hold the term.
#[tokio::test]
async fn a_matching_page_is_cut_at_the_payload_sizes_with_its_first_row_kept_and_at_its_bytes() {
    use daemon::kernel_routes::read::MAX_READ_ROW_BYTES;

    let (daemon, _, scope_id) = project_store().await;
    let filler = "x".repeat(990);
    for commit in 0..7 {
        let specs = (commit * 1_000..(commit + 1) * 1_000)
            .map(|index| {
                let id = format!("filled-{index:05}");
                decision(&id, DOMAIN, &scope_id, &format!("needle {filler}"), "")
            })
            .collect();
        commit_admitted(&daemon.store(), &format!("filled-{commit}"), specs);
    }
    let heavy = decision("heavy-row", DOMAIN, &scope_id, "needle", "");
    commit_admitted(&daemon.store(), "heavy", vec![heavy]);
    let payload = serde_json::to_vec(&DecisionPayload {
        summary: format!("needle {}", "y".repeat(MAX_READ_ROW_BYTES)),
        rationale: String::new(),
    })
    .unwrap();
    let changed = core_connection(&daemon)
        .execute(
            "UPDATE decisions SET decision_payload=?1 WHERE object_id='heavy-row'",
            [payload],
        )
        .unwrap();
    assert_eq!(changed, 1);
    let as_of = daemon.tip();
    let (plain, tip) = plain_rows(&daemon, as_of).await;
    let expected = holding_a_term(&plain, "needle");
    assert_eq!(expected.len(), 7_001);
    let pages = matching_pages(&daemon, "needle", as_of, tip, ASKINGS[1]).await;
    assert_eq!(rows_of(&pages), expected);
    assert_eq!(served_order(&pages[0]), ["heavy-row"]);
    assert_eq!(pages[0]["next"]["object_id"], "heavy-row");
    assert_eq!(pages.len(), 3);
    let encoded = pages[1]["rows"].as_array().unwrap();
    assert!(encoded.len() < 7_000, "{}", encoded.len());
    assert!(encoded.len() > 4_096, "an absent max_rows asks 8,192 rows");
    assert_eq!(
        pages[1]["next"]["object_id"],
        encoded.last().unwrap()["object"]["object_id"]
    );
    // Pages that ask for one row more than the encoder keeps carry a next of their own, which the encoder's
    // last row stands before.
    let asking = Asking {
        first: Some(encoded.len() + 1),
        doubling: false,
    };
    assert_eq!(
        rows_of(&matching_pages(&daemon, "needle", as_of, tip, asking).await),
        expected
    );
    daemon.handler.shutdown().await.unwrap();
}

/// A continuation passes over the decisions at or before its position before it judges their scopes, as the plain
/// continuation passes them: a kept scope whose terms do not load, met only at a decision of the position's commit
/// at or before its id, fails no page behind that position, and such a page serves the commit's rows behind the
/// position. One commit holds a hidden decision of the damaged scope ahead of two rows of the project. A page
/// with no position, or behind a position ahead of that decision in its commit, meets the decision and fails. A
/// wrong walk that judges the scope first fails the pages behind the decision, and one that passes over a scope
/// that does not load wherever its decision stands in the position's commit serves the page ahead of it.
#[tokio::test]
async fn a_continuation_judges_no_scope_of_a_decision_at_or_before_its_position() {
    let (daemon, value, scope_id) = project_store().await;
    let store = daemon.store();
    commit_range_scope(&store, &value);
    commit_rows(&daemon, &scope_id, "older", 4);
    store
        .commit(intent("hidden-elsewhere"), |envelope| {
            envelope.insert_decision(decision(
                "hidden-elsewhere",
                DOMAIN,
                "scope-elsewhere",
                "a needle",
                "",
            ))?;
            for id in ["suffix-0", "suffix-1"] {
                envelope.insert_decision(decision(id, DOMAIN, &scope_id, "a needle", ""))?;
                let explicit = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
                envelope.record_admission(admission(id, EventKind::Other, None, explicit))?;
            }
            Ok(String::new())
        })
        .unwrap();
    let position = daemon.tip();
    commit_rows(&daemon, &scope_id, "newer", 4);
    add_undecodable_branch_term(&daemon, "scope-elsewhere");
    let tip = daemon.tip();
    for (object_id, served) in [
        (
            "hidden-elsewhere",
            Some(vec!["suffix-0", "suffix-1", "older-00000", "older-00002"]),
        ),
        (
            "suffix-0",
            Some(vec!["suffix-1", "older-00000", "older-00002"]),
        ),
        ("", None),
    ] {
        let behind = json!({"created_commit_seq": position, "object_id": object_id});
        let request = matching_request(&daemon.project, "needle", tip, Some(&behind), None);
        let page = daemon.call(daemon.route, request).await;
        match served {
            Some(served) => {
                assert_state(&page, "available", None);
                assert_eq!(served_order(&page), served, "behind {object_id}");
            }
            None => assert_state(&page, "unavailable", Some("store_unsupported")),
        }
    }
    let request = matching_request(&daemon.project, "needle", tip, None, None);
    let page = daemon.call(daemon.route, request).await;
    assert_state(&page, "unavailable", Some("store_unsupported"));
    daemon.handler.shutdown().await.unwrap();
}

/// Where the scope a binding's term keeps is the only one, and its terms do not load, a continuation behind every
/// decision of the scope passes over them, judges no scope and is served with no row, as the plain continuation
/// is; a page with no position, or behind a position ahead of one of the scope's decisions, meets a decision and
/// fails. The store holds one scope, which names the project under an id that is not the project's own, so the
/// walk reads that scope's rows by the scope index. A wrong walk that judges the scope before it passes over a
/// decision fails the continuation behind them all.
#[tokio::test]
async fn a_continuation_behind_a_lone_kept_scopes_decisions_judges_no_scope() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let root = daemon.project.canonicalize().unwrap();
    let project = sha256_hex(root.to_string_lossy().as_bytes());
    store
        .commit(intent("alias-scope"), |envelope| {
            envelope.insert_scope(project_scope_spec("scope-alias", &project))?;
            Ok(String::new())
        })
        .unwrap();
    commit_rows(&daemon, "scope-alias", "alias", 4);
    let scopes: i64 = core_connection(&daemon)
        .query_row("SELECT COUNT(*) FROM scopes", [], |row| row.get(0))
        .unwrap();
    assert_eq!(scopes, 1, "a second scope sends the walk by the commits");
    let tip = daemon.tip();
    let behind = |object_id: &str| json!({"created_commit_seq": tip, "object_id": object_id});
    let page = |before: Option<Value>| {
        let request = matching_request(&daemon.project, "needle", tip, before.as_ref(), None);
        daemon.call(daemon.route, request)
    };
    assert_eq!(
        served_order(&page(None).await),
        ["alias-00000", "alias-00002"]
    );
    let suffix = page(Some(behind("alias-00000"))).await;
    assert_eq!(served_order(&suffix), ["alias-00002"]);
    add_undecodable_branch_term(&daemon, "scope-alias");
    let mut plain = read_request(&daemon.project, SESSION, "explicit_search", Some(tip));
    plain["before"] = behind("alias-00003");
    let plain = daemon.call(daemon.route, plain).await;
    assert_state(&plain, "available", None);
    let past = page(Some(behind("alias-00003"))).await;
    assert_state(&past, "available", None);
    assert_eq!(
        (&past["rows"], &past["truncated"]),
        (&plain["rows"], &json!(false))
    );
    assert_eq!(past["rows"], json!([]));
    for before in [None, Some(behind("alias-00002"))] {
        let failed = page(before).await;
        assert_state(&failed, "unavailable", Some("store_unsupported"));
    }
    daemon.handler.shutdown().await.unwrap();
}

/// The text that ends a page is its served rows' alone: two short rows the surface serves stand ahead of twenty hidden
/// ones whose kinds of 500,000 bytes pass the page's budget together and which hold the needle. The page serves the
/// two and says no row follows; one that counts the hidden candidates' texts says one does.
#[tokio::test]
async fn hidden_candidates_of_long_kinds_end_no_page() {
    let (daemon, _, scope_id) = project_store().await;
    daemon
        .store()
        .commit(intent("hidden-kinds"), |envelope| {
            for index in 0..20 {
                let id = format!("hidden-kind-{index:02}");
                let mut hidden = decision(&id, DOMAIN, &scope_id, "a needle", "");
                hidden.decision_kind = "k".repeat(500_000);
                envelope.insert_decision(hidden)?;
            }
            Ok(String::new())
        })
        .unwrap();
    let served = ["served-0", "served-1"].map(|id| decision(id, DOMAIN, &scope_id, "needle", ""));
    commit_admitted(&daemon.store(), "served", served.to_vec());
    let request = matching_request(&daemon.project, "needle", daemon.tip(), None, None);
    let page = daemon.call(daemon.route, request).await;
    assert_state(&page, "available", None);
    assert_eq!(served_order(&page), ["served-0", "served-1"]);
    assert_eq!(page["truncated"], false);
    assert!(page.get("next").is_none(), "{}", page["next"]);
    daemon.handler.shutdown().await.unwrap();
}

/// Once a page's first row passes the payload budget alone, a later batch of candidates reads with no room, as one
/// read of them all would cut there: the heavy newest row, which its text makes a batch alone, 255 hidden candidates and a
/// served row behind them whose empty payload does not decode. The first page holds the heavy row and names it as
/// `next`; the page behind it fails, as the plain page does. A wrong page that reads the later batch with the
/// room its cap leaves keeps and decodes the empty payload and fails the first page.
#[tokio::test]
async fn a_page_past_its_payload_budget_reads_later_batches_with_no_room() {
    use daemon::kernel_routes::read::MAX_READ_ROW_BYTES;

    let (daemon, value, scope_id) = project_store().await;
    commit_range_scope(&daemon.store(), &value);
    commit_rows(&daemon, &scope_id, "empty", 1);
    commit_hidden(&daemon, &scope_id, "hidden", 255);
    let heavy = decision("heavy-row", DOMAIN, &scope_id, "needle", "");
    commit_admitted(&daemon.store(), "heavy", vec![heavy]);
    let heavy_commit = daemon.tip();
    let payload = serde_json::to_vec(&DecisionPayload {
        summary: format!("needle {}", "y".repeat(MAX_READ_ROW_BYTES)),
        rationale: String::new(),
    })
    .unwrap();
    let connection = core_connection(&daemon);
    let heavy = "UPDATE decisions SET decision_payload=?1 WHERE object_id='heavy-row'";
    assert_eq!(connection.execute(heavy, [payload]).unwrap(), 1);
    let empty =
        "UPDATE decisions SET decision_payload=CAST('' AS BLOB) WHERE object_id='empty-00000'";
    assert_eq!(connection.execute(empty, []).unwrap(), 1);
    let tip = daemon.tip();
    let first = matching_request(&daemon.project, "needle", tip, None, Some(2));
    let first = daemon.call(daemon.route, first).await;
    assert_state(&first, "available", None);
    assert_eq!(served_order(&first), ["heavy-row"]);
    assert_eq!(first["next"]["object_id"], "heavy-row");
    assert_eq!(first["next"]["created_commit_seq"], heavy_commit);
    let second = matching_request(
        &daemon.project,
        "needle",
        tip,
        Some(&first["next"]),
        Some(2),
    );
    let second = daemon.call(daemon.route, second).await;
    assert_state(&second, "unavailable", Some("store_unsupported"));
    daemon.handler.shutdown().await.unwrap();
}

/// A served row whose registry commit is not its decision's commit fails the matching page, so no page names a
/// position the walk did not reach: a newer row's decision commit is set to an older commit, where a page built
/// on its registry commit would name a `next` behind which the walk lists that row again. A wrong page that trusts the
/// served row's commit serves the row and names it as `next`. A page asked with `top` fails too: it gives way to that
/// page ahead of its reads, also where the row would stand behind its best rows by the older commit and ahead of them
/// by the newer, and past its first read. A wrong page that asks the commits of the rows it reads alone answers
/// `middle-00000` as its best.
#[tokio::test]
async fn a_row_served_at_another_commit_than_its_decisions_fails_the_matching_page() {
    let (daemon, _, scope_id) = project_store().await;
    commit_rows(&daemon, &scope_id, "older", 2);
    let older = daemon.tip();
    commit_rows(&daemon, &scope_id, "middle", 40);
    commit_rows(&daemon, &scope_id, "newer", 2);
    let changed = core_connection(&daemon)
        .execute(
            "UPDATE decisions SET created_commit_seq=?1 WHERE object_id='newer-00000'",
            [older],
        )
        .unwrap();
    assert_eq!(changed, 1);
    for members in [
        json!({"max_rows": 1}),
        json!({"top": 1}),
        json!({"top": 1, "room": 22}),
    ] {
        let page = daemon.call(
            daemon.route,
            asking(&daemon, "needle", daemon.tip(), &members),
        );
        let page = page.await;
        assert_state(&page, "unavailable", Some("store_unsupported"));
        assert!(page.get("rows").is_none(), "{page}");
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A matching page serves the rows of the surface it is asked on. Of two decisions that hold the needle, one is
/// verified by a code observation, which every surface serves, and one is a plugin's write, which
/// `explicit_search` alone serves: each surface's matching page holds the rows of that surface's plain page that
/// hold the term, and a page asked with `top` counts them, or reads them best first. A wrong page that reads its rows
/// on the widest surface serves the plugin's write on the automatic surfaces, and one that counts them there counts
/// it.
#[tokio::test]
async fn a_matching_page_serves_the_rows_of_the_surface_it_is_asked_on() {
    let (daemon, _, scope_id) = project_store().await;
    daemon
        .store()
        .commit(intent("verified"), |envelope| {
            envelope.insert_observation(code_observation(1, "lineage-verified-row"))?;
            let verified = decision("verified-row", DOMAIN, &scope_id, "a needle", "");
            envelope.insert_decision(verified)?;
            envelope.record_admission(admission(
                "verified-row",
                EventKind::CodeObserved,
                Some("observation-object-1"),
                (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    let recorded = daemon
        .commit(
            "recorded",
            vec![write("recorded-row", "a needle", "")],
            vec![],
        )
        .await;
    assert_state(&recorded, "available", None);
    let tip = daemon.tip();
    for (surface, served) in [
        (
            "explicit_search",
            ["recorded-row", "verified-row"].as_slice(),
        ),
        ("auto_search", &["verified-row"]),
        ("auto_inject", &["verified-row"]),
    ] {
        let plain = daemon.read(surface, Some(tip)).await;
        assert_state(&plain, "available", None);
        let mut request = matching_request(&daemon.project, "needle", tip, None, None);
        request["surface"] = json!(surface);
        let page = daemon.call(daemon.route, request.clone()).await;
        assert_state(&page, "available", None);
        let held = holding_a_term(plain["rows"].as_array().unwrap(), "needle");
        assert_eq!(page["rows"].as_array().unwrap(), &held, "{surface}");
        assert_eq!(served_order(&page), served, "{surface}");
        request["top"] = json!(1);
        let ranked = daemon.call(daemon.route, request.clone()).await;
        assert_state(&ranked, "available", None);
        assert_eq!(ranked["ranked"], served.len(), "{surface}");
        assert_eq!(served_order(&ranked), served[..1], "{surface}");
        request["room"] = json!(2);
        let ranked = daemon.call(daemon.route, request).await;
        assert_state(&ranked, "available", None);
        assert_eq!(ranked["ranked_at_most"], 2, "{surface}");
        assert_eq!(served_order(&ranked), served[..1], "{surface}");
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A matching read of `query` at `as_of` with `members` beside `matching` and `decisions_of`.
fn asking(daemon: &Daemon, query: &str, as_of: i64, members: &Value) -> Value {
    let mut request = matching_request(&daemon.project, query, as_of, None, None);
    for (key, value) in members.as_object().unwrap() {
        request[key] = value.clone();
    }
    request
}

/// The page that [`asking`]'s read answers.
async fn asked(daemon: &Daemon, query: &str, as_of: i64, members: &Value) -> Value {
    let request = asking(daemon, query, as_of, members);
    let page = daemon.call(daemon.route, request).await;
    assert_state(&page, "available", None);
    page
}

/// A page asked with `top` holds the best `top` of the rows a scan of the portable gateway counts, in serving order
/// and with the plain page's values, and answers how many a scan counts. The counts and the ids are worked by hand
/// from the wire document's clauses: one commit holds a row at each bound a stored row can meet, and the newest ones
/// a row of both terms outside each clause a stored row can stand outside of. The plain page serves four of those, so
/// a page that counted what its surface serves would count and lead with them. A row of one term in each text counts
/// two, a repeated term counts once, and of one commit's rows the lower id is the better. The best row of all is an
/// expired rejected approach: a scan counts one, so a page with a clause of its own for a decision's kind or its
/// expiry would hold another row in its place. A row outside a clause is
/// left out though its two long texts, together past a text's bound, do not tell whether each is within it. With a
/// `room` of the
/// decisions the walk kept, the one the surface hides for want of an admission and one of another domain among them and
/// not the secret one, whose own admission hides it, the page holds the same
/// rows and answers that number; with one less, or none, it answers the count. A page read behind a later commit
/// counts and holds what its own snapshot serves. Three of the rows outside hold a word of their own, of which the walk
/// keeps two: the page asked
/// for it ranks decisions of which a scan counts none, holds no row, and still answers its count, `ranked` 0 or the
/// number its walk kept. A page that left a count of zero out would read as a page asked without `top`.
#[tokio::test]
async fn a_page_asked_with_top_holds_the_best_rows_a_scan_counts_and_their_count() {
    let (daemon, _, scope_id) = project_store().await;
    let store = daemon.store();
    let both = |id: &str| decision(id, DOMAIN, &scope_id, "a needle", "a thread");
    let one = |id: &str| decision(id, DOMAIN, &scope_id, "a needle", "a needle");
    commit_admitted(&store, "oldest", vec![both("old-b"), both("old-a")]);
    commit_admitted(
        &store,
        "ones",
        vec![one("one-b"), one("one-a"), one("one-c")],
    );
    let mut within = [
        both("in-class"),
        both("in-highest"),
        both("in-kind"),
        both("in-lineage"),
        both("in-lowest"),
    ];
    within[0].sensitivity = Sensitivity::Sensitive;
    let rejected =
        "Trigger: a needle\nRejected strategy: a thread\nRejection reason: none\nExpires at: 1";
    let kind = portable_contract::REJECTED_APPROACH;
    assert!(portable_contract::expired(kind, rejected, 1));
    within[0].decision_kind = kind.to_owned();
    within[0].payload.summary = rejected.to_owned();
    within[0].payload.rationale = String::new();
    within[1].source_revision = 9_007_199_254_740_991;
    within[2].source_kind = "k".repeat(4_096);
    within[3].source_id = "l".repeat(4_096);
    within[4].source_revision = 0;
    commit_admitted(&store, "within", within.into());
    let mut outside = [
        both("out-highest"),
        both("out-kind"),
        both("out-lineage"),
        both("out-secret"),
    ];
    outside[0].source_revision = 9_007_199_254_740_992;
    outside[0].payload.summary = format!("a needle {}", "z".repeat(300 * 1_024));
    outside[0].payload.rationale = format!("a thread {}", "z".repeat(300 * 1_024));
    outside[1].source_kind = "k".repeat(4_097);
    outside[2].source_id = "l".repeat(4_097);
    outside[3].sensitivity = Sensitivity::Secret;
    for alone in &mut outside[1..] {
        alone.payload.rationale = "a thread apart".to_owned();
    }
    commit_admitted(&store, "outside", outside.into());
    let mut elsewhere = both("out-domain");
    elsewhere.domain_id = "other-domain".to_owned();
    store
        .commit(intent("unadmitted"), |envelope| {
            envelope.insert_domain(kernel::DomainSpec {
                domain_id: "other-domain".to_owned(),
                object_id: "other-domain-object".to_owned(),
                name: "other".to_owned(),
                source_kind: "fixture".to_owned(),
                source_id: "other-domain".to_owned(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            envelope.insert_decision(both("out-unadmitted"))?;
            Ok(String::new())
        })
        .unwrap();
    commit_admitted(&store, "elsewhere", vec![elsewhere]);

    let tip = daemon.tip();
    let (plain, _) = plain_rows(&daemon, tip).await;
    let plain: std::collections::HashMap<String, Value> = (plain.into_iter())
        .map(|row| (position(&row).1, row))
        .collect();
    for served in ["out-highest", "out-kind", "out-lineage", "out-domain"] {
        assert!(plain.contains_key(served), "the surface serves {served}");
    }
    let within = [
        "in-class",
        "in-highest",
        "in-kind",
        "in-lineage",
        "in-lowest",
    ];
    let (ranked, kept) = (("ranked", 10), ("ranked_at_most", 15));
    for (top, best) in [
        (3, within[..3].to_vec()),
        (6, [&within[..], &["old-a"]].concat()),
        (
            9,
            [&within[..], &["one-a", "one-b", "old-a", "old-b"]].concat(),
        ),
        (
            14,
            [&within[..], &["one-a", "one-b", "one-c", "old-a", "old-b"]].concat(),
        ),
    ] {
        let best: Vec<&Value> = best.iter().map(|id| &plain[*id]).collect();
        for (members, (count, number)) in [
            (json!({"top": top}), ranked),
            (json!({"top": top, "max_rows": 1}), ranked),
            (json!({"top": top, "room": 0}), ranked),
            (json!({"top": top, "room": 14}), ranked),
            (json!({"top": top, "room": 15}), kept),
            (json!({"top": top, "room": 9_007_199_254_740_991_u64}), kept),
        ] {
            let page = asked(&daemon, "needle thread", tip, &members).await;
            let mut expected = json!({
                "gated": false,
                "known_as_of": tip,
                "rows": best,
                "state": {"kind": "available"},
                "tip": tip,
                "truncated": false,
            });
            expected[count] = json!(number);
            assert_eq!(page, expected, "{members}");
        }
    }

    // A later commit has the surface serve one of the rows outside; the pages at the snapshot stay as they were.
    store
        .commit(intent("admitted-later"), |envelope| {
            envelope.record_admission(admission(
                "out-unadmitted",
                EventKind::Other,
                None,
                (SourceClass::ExplicitUser, TaintClass::UserExplicit),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    let later = daemon.tip();
    for (as_of, counted, best) in [
        (tip, 10, &within[..3]),
        (later, 11, &["out-unadmitted", "in-class", "in-highest"][..]),
    ] {
        for (room, count, number) in [(0, "ranked", counted), (15, "ranked_at_most", 15)] {
            let members = json!({"top": 3, "room": room});
            let page = asked(&daemon, "needle thread", as_of, &members).await;
            assert_eq!(
                (&page["known_as_of"], &page["tip"], &page[count]),
                (&json!(as_of), &json!(later), &json!(number)),
                "{members}"
            );
            assert_eq!(served_order(&page), best, "{members} at {as_of}");
        }
    }

    // Of the three decisions that hold `apart`, the surface serves two, each outside a clause. The third is secret, so
    // the walk does not test its text and keeps two.
    for (members, count, number) in [
        (json!({"top": 1}), "ranked", 0),
        (json!({"top": 1, "room": 1}), "ranked", 0),
        (json!({"top": 1, "room": 2}), "ranked_at_most", 2),
    ] {
        let page = asked(&daemon, "apart", tip, &members).await;
        let mut expected = json!({
            "gated": false,
            "known_as_of": tip,
            "rows": [],
            "state": {"kind": "available"},
            "tip": later,
            "truncated": false,
        });
        expected[count] = json!(number);
        assert_eq!(page, expected, "{members}");
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A row that holds a term in the words of its capture's record alone, and none in what was said in it, is counted by
/// a scan and is no result, so a page asked with `top` counts it and orders it behind each row that holds a term. Two
/// such rows stand here, one of them the newest of all, beside two that say `needle`, one of these a record too: the
/// page of one row or two holds the rows that say it, the page of three the newest row beside them, and each counts
/// four rows, with `room` and without. A page of four has nothing to choose and holds all four, as one asked without
/// `top` does. A page that ordered the four by commit, or by their stored texts, would lead with the newest row or
/// the older record; one that left the two out would count two, and a page of three would hold two.
#[tokio::test]
async fn a_row_of_its_records_own_words_is_counted_and_stands_behind_each_row_that_holds_a_term() {
    let (daemon, _, scope_id) = project_store().await;
    let store = daemon.store();
    let record = |quote: &str| format!(r#"{{"source": "memory_capture", "quote": "{quote}"}}"#);
    for (id, rationale) in [
        ("oldest-says", record("a needle")),
        ("older-word", record("a thread")),
        ("newer-says", "a needle".to_owned()),
        ("newest-word", record("a thread")),
    ] {
        let spec = decision(id, DOMAIN, &scope_id, "a note", &rationale);
        commit_admitted(&store, id, vec![spec]);
    }
    let tip = daemon.tip();
    let served = ["newest-word", "newer-says", "older-word", "oldest-says"];
    for (top, best) in [
        (1, &served[1..2]),
        (2, &["newer-says", "oldest-says"]),
        (3, &["newest-word", "newer-says", "oldest-says"]),
    ] {
        for (room, count) in [(0, "ranked"), (4, "ranked_at_most")] {
            let members = json!({"top": top, "room": room});
            let page = asked(&daemon, "needle source", tip, &members).await;
            assert_eq!(served_order(&page), best, "{members}");
            assert_eq!(page[count], 4, "{members}");
        }
    }
    for members in [json!({"top": 4}), json!({})] {
        let page = asked(&daemon, "needle source", tip, &members).await;
        assert_eq!(served_order(&page), served, "{members}");
        assert!(page.get("ranked").is_none(), "{members}");
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A page that answers a count ends where its walk ends and not at its rows, and the page behind it goes on there:
/// 100 newer rows of which 50 hold the needle, behind 8,092 newer decisions of the project that the surface hides and
/// that hold it, and 100 older rows past the walk's bound of 8,192. The first page holds the ten best of the
/// newer 50 and answers the older commit; the second holds the ten best of the older 50 and says that nothing
/// follows, though it ranked 40 more. The hidden decisions stand in no `ranked`; `ranked_at_most` counts them, and
/// the page that answers it reads past them to the same rows. A `before` ahead of every row of the snapshot asks for
/// the first page.
#[tokio::test]
async fn a_page_that_answers_a_count_ends_where_its_walk_ends() {
    use daemon::kernel_routes::read::MAX_READ_ROWS;

    let (daemon, value, scope_id) = project_store().await;
    commit_range_scope(&daemon.store(), &value);
    commit_rows(&daemon, &scope_id, "older", 100);
    let older = daemon.tip();
    commit_rows(&daemon, &scope_id, "newer", 100);
    commit_hidden(&daemon, &scope_id, "hidden", MAX_READ_ROWS - 100);
    let as_of = daemon.tip();
    let (plain, _) = plain_rows(&daemon, as_of).await;
    let holding = holding_a_term(&plain, "needle");
    assert_eq!(holding.len(), 100);
    let cut = json!({"created_commit_seq": older, "object_id": ""});
    let ahead = json!({"created_commit_seq": as_of + 7, "object_id": ""});
    for (members, count, number, best, next) in [
        (json!({}), "ranked", 50, &holding[..10], &cut),
        (json!({"room": 8_141}), "ranked", 50, &holding[..10], &cut),
        (
            json!({"room": 8_142}),
            "ranked_at_most",
            8_142,
            &holding[..10],
            &cut,
        ),
        (json!({"before": ahead}), "ranked", 50, &holding[..10], &cut),
        (
            json!({"before": cut}),
            "ranked",
            50,
            &holding[50..60],
            &Value::Null,
        ),
        (
            json!({"before": cut, "room": 50}),
            "ranked_at_most",
            50,
            &holding[50..60],
            &Value::Null,
        ),
    ] {
        let mut asking = members.clone();
        asking["top"] = json!(10);
        let page = asked(&daemon, "needle", as_of, &asking).await;
        assert_eq!(page["rows"].as_array().unwrap(), best, "{members}");
        assert_eq!(
            (&page[count], &page["next"], &page["truncated"]),
            (&json!(number), next, &json!(!next.is_null())),
            "{members}"
        );
        let counts = ["ranked", "ranked_at_most"].map(|count| page.get(count).is_some());
        assert_ne!(counts[0], counts[1], "{members}");
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A page that cannot rank its rows ahead of its reads by id is the page asked without `top`: here, where each walk
/// reaches the oldest decision, its rows whole behind one another, to `max_rows`, a position its last row holds, and
/// neither count. Each case is a store of its own: no
/// more candidates than `top`; a hidden candidate whose payload does not decode; a served row of two texts within the
/// contract's bound whose payload is longer than it; a served row whose kind, longer than a commit takes one, passes
/// that bound; and 17 rows whose payloads fit the byte budget and whose encodings do not. In the last three those rows
/// are the oldest and hold both terms, so a page that gathered its rows and kept the best of them would hold them,
/// and a position none of its rows holds. Two hidden rows rank ahead of the 17, so a page that reads best first reads
/// 15 of them, within the budget, and then the two that pass it.
#[tokio::test]
async fn a_page_that_cannot_rank_ahead_of_its_reads_is_the_page_asked_without_top() {
    for (case, top) in [
        ("few", 5),
        ("undecoded", 2),
        ("long", 2),
        ("kind", 2),
        ("heavy", 17),
    ] {
        let (daemon, value, scope_id) = project_store().await;
        let store = daemon.store();
        commit_range_scope(&store, &value);
        let of = |id: &str, summary: &str, rationale: &str| {
            vec![decision(id, DOMAIN, &scope_id, summary, rationale)]
        };
        let edit = |statement: &str| {
            assert_eq!(core_connection(&daemon).execute(statement, []).unwrap(), 1);
        };
        match case {
            "undecoded" => {
                commit_hidden(&daemon, &scope_id, "hidden", 1);
                edit(
                    "UPDATE decisions SET decision_payload=CAST('' AS BLOB)
                     WHERE object_id='hidden-00000'",
                );
            }
            "long" => {
                let filler = "z".repeat(300 * 1_024);
                let long = of("long", &format!("needle thread {filler}"), &filler);
                commit_admitted(&store, "long", long);
            }
            "kind" => {
                commit_admitted(&store, "kind", of("kind", "needle thread", ""));
                edit(
                    "UPDATE decisions SET decision_kind=printf('%.*c', 524289, 'k')
                     WHERE object_id='kind'",
                );
            }
            "heavy" => {
                let summary = format!("needle thread {}", "z".repeat(480 * 1_024));
                for index in 0..17 {
                    let id = format!("heavy-{index:02}");
                    let mut heavy = of(&id, &summary, "");
                    heavy[0].source_id = "l".repeat(4_096);
                    commit_admitted(&store, &id, heavy);
                }
                let hidden = ["hidden-a", "hidden-b"].map(|id| of(id, "needle thread", ""));
                store
                    .commit(intent("hidden"), |envelope| {
                        for row in hidden.into_iter().flatten() {
                            envelope.insert_decision(row)?;
                        }
                        Ok(String::new())
                    })
                    .unwrap();
            }
            _ => {}
        }
        for index in 0..5 {
            let id = format!("light-{index}");
            commit_admitted(&store, &id, of(&id, "a needle", ""));
        }
        let tip = daemon.tip();
        for max_rows in [3, 8_192] {
            let mut members = json!({"max_rows": max_rows});
            let plain = asked(&daemon, "needle thread", tip, &members).await;
            assert!(plain.get("ranked").is_none() && plain.get("ranked_at_most").is_none());
            if max_rows == 3 {
                assert_eq!(served_order(&plain), ["light-4", "light-3", "light-2"]);
                assert_eq!(plain["next"]["object_id"], "light-2", "{case}");
            }
            members["top"] = json!(top);
            assert_eq!(
                asked(&daemon, "needle thread", tip, &members).await,
                plain,
                "{case}"
            );
            members["room"] = json!(100);
            assert_eq!(
                asked(&daemon, "needle thread", tip, &members).await,
                plain,
                "{case}"
            );
        }
        daemon.handler.shutdown().await.unwrap();
    }
}

/// A page whose best rows' body would pass the byte budget by their object ids, which the body writes twice, is the
/// page asked without `top`, to `max_rows`, both where the page would hold every row it counts and where it would hold
/// fewer. The ids are 508 bytes of a control byte, each written as six, and a number, so 1,300 rows fit the budget by
/// their stored text, six times over, and pass it in the body: a page that weighed an id once would be cut by the
/// encoder, and answer an error or more rows than `max_rows`.
#[tokio::test]
async fn a_page_whose_ids_pass_the_byte_budget_in_the_body_is_the_page_asked_without_top() {
    let (daemon, value, scope_id) = project_store().await;
    let store = daemon.store();
    commit_range_scope(&store, &value);
    let ids = |rows: std::ops::Range<usize>| rows.map(|n| format!("{}{n:04}", "\u{1}".repeat(508)));
    let rows = |range| {
        ids(range)
            .map(|id| {
                let mut row = decision(&id, DOMAIN, &scope_id, "needle", "");
                row.decision_id = format!("decision-{}", &id[508..]);
                row.source_id = "lineage".to_owned();
                row
            })
            .collect()
    };
    commit_admitted(&store, "rows", rows(0..1_300));
    commit_hidden(&daemon, &scope_id, "hidden", 1);
    for (more, room) in [(1_300..1_300, 1_301), (1_300..1_301, 1_302)] {
        commit_admitted(&store, &format!("more-{room}"), rows(more));
        let tip = daemon.tip();
        for max_rows in [1, 8_192] {
            let mut members = json!({"max_rows": max_rows});
            let plain = asked(&daemon, "needle", tip, &members).await;
            assert_eq!(plain["truncated"], true, "{members}");
            members["top"] = json!(1_300);
            assert_eq!(
                asked(&daemon, "needle", tip, &members).await,
                plain,
                "{members}"
            );
            members["room"] = json!(room);
            assert_eq!(
                asked(&daemon, "needle", tip, &members).await,
                plain,
                "{members}"
            );
        }
    }
    let few = asked(&daemon, "needle", daemon.tip(), &json!({"top": 100})).await;
    assert_eq!(
        (few["ranked"].as_u64(), served_order(&few).len()),
        (Some(1_301), 100)
    );
    daemon.handler.shutdown().await.unwrap();
}

/// Binds a route of the daemon's project that names `principal`, and gives it with its session.
async fn bound_for(daemon: &Daemon, channel: u16, principal: &str) -> (RouteHandle, String) {
    let route = RouteHandle { channel, epoch: 1 };
    let session = format!("session-{principal}");
    let mut identity = route_identity(&daemon.project, "test", &session);
    identity.principal = Some(principal.to_owned());
    let bound = daemon.handler.bind(route, identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
    (route, session)
}

/// Commits on `bound`, the route of `principal`, `count` records that the daemon keeps for that principal alone,
/// `{principal}-00` and on, each holding the needle.
async fn commit_own(daemon: &Daemon, bound: &(RouteHandle, String), principal: &str, count: usize) {
    let own = (0..count).map(|index| {
        let id = format!("{principal}-{index:02}");
        let mut own = write(&id, "a needle of one's own", "");
        own["spec"]["principal_only"] = json!(true);
        own
    });
    let request = commit_request(&daemon.project, &bound.1, principal, own.collect(), vec![]);
    assert_state(&daemon.call(bound.0, request).await, "available", None);
}

/// What `bound` is answered for `needle` at the tip: its two matching pages of eight rows, the second behind the
/// `next` of the first, which must stand, and with no `next` of its own, so a pager that repeats a page ends here;
/// and what a page asked for its best row with `top` counts and holds, alone and with a `room` of 64. Of each page
/// its rows, without the token that names the page's snapshot, whether it says rows follow, and its `next`. Or the
/// state of the first answer that is not served.
async fn pages_and_counts(
    daemon: &Daemon,
    bound: &(RouteHandle, String),
) -> Result<Vec<Value>, (String, Option<String>)> {
    let tip = daemon.tip();
    let first = matching_request(&daemon.project, "needle", tip, None, Some(8));
    let first = answered(daemon, bound, first).await?;
    assert!(first["next"].is_object(), "no second page: {first}");
    let second = matching_request(
        &daemon.project,
        "needle",
        tip,
        Some(&first["next"]),
        Some(8),
    );
    let second = answered(daemon, bound, second).await?;
    assert!(second.get("next").is_none(), "a third page: {second}");
    let mut counted = matching_request(&daemon.project, "needle", tip, None, None);
    counted["top"] = json!(1);
    let ranked = answered(daemon, bound, counted.clone()).await?;
    counted["room"] = json!(64);
    let at_most = answered(daemon, bound, counted).await?;
    let page = |page: &Value| json!({"rows": page["rows"], "truncated": page["truncated"], "next": page.get("next")});
    let counts = json!({"ranked": ranked["ranked"], "ranked_at_most": at_most["ranked_at_most"]});
    let best = json!([ranked["rows"], at_most["rows"]]);
    Ok(vec![page(&first), page(&second), counts, best])
}

/// The answer to `request` on `bound`, its rows without their tokens, or its state where it is not served.
async fn answered(
    daemon: &Daemon,
    bound: &(RouteHandle, String),
    mut request: Value,
) -> Result<Value, (String, Option<String>)> {
    request["session_id"] = json!(bound.1);
    let mut answer = daemon.call(bound.0, request).await;
    if answer["state"]["kind"] != "available" {
        return Err(state_of(&answer));
    }
    for row in answer["rows"].as_array_mut().unwrap() {
        row.as_object_mut().unwrap().remove("token");
    }
    Ok(answer)
}

/// The matching pages of a principal with records of her own stand unchanged beside entries that she may not see,
/// under a budget of rows that a walk of the whole store spends. On a route that names `alice`, one shared record of
/// the workspace and twelve records that the daemon keeps for her alone hold the needle: a page of eight serves her
/// eight lowest ids, and the page behind it her other four and the shared record, by hand from the writes; a page
/// asked for its best row with `top` counts her thirteen, and as many at most with a `room`, and holds `alice-00`
/// either way. Then three records of another principal's own and 2,000 entries of another workspace are written
/// behind hers, every one holding the needle, the entries three times over. Each walk of hers is then held to 15
/// rows (`set_matching_walk_rows_for_test`), her thirteen and two of them once more, where each of her scopes is
/// judged: the two pages are the pages of before, row for row, and the counts and best rows those of before. A walk
/// that stepped to one row of another's would spend that budget. Held to twelve rows, her first page is answered
/// `unavailable` with no row, as at a deadline, so the budget does count on the route. A walk by the commits steps
/// to the 2,000 entries ahead of her first row and spends either budget.
#[tokio::test]
async fn a_principals_matching_pages_stand_unchanged_beside_hidden_entries_at_a_budget_of_rows() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let shared = write("shared-record", "a needle for the workspace", "");
    let written = daemon.commit("shared", vec![shared], vec![]).await;
    assert_state(&written, "available", None);
    let hers = bound_for(&daemon, 21, "alice").await;
    commit_own(&daemon, &hers, "alice", 12).await;
    let before = pages_and_counts(&daemon, &hers).await.unwrap();
    assert_eq!(before[2], json!({"ranked": 13, "ranked_at_most": 13}));
    let listed: Vec<Vec<&str>> = (before[..2].iter())
        .map(|page| {
            let rows = page["rows"].as_array().unwrap().iter();
            rows.map(|row| row["object"]["object_id"].as_str().unwrap())
                .collect()
        })
        .collect();
    let by_hand = [
        vec![
            "alice-00", "alice-01", "alice-02", "alice-03", "alice-04", "alice-05", "alice-06",
            "alice-07",
        ],
        vec![
            "alice-08",
            "alice-09",
            "alice-10",
            "alice-11",
            "shared-record",
        ],
    ];
    assert_eq!(listed, by_hand);
    // Each record holds the needle once, so the best is of the newer commit, hers, and there of the lowest id.
    for best in before[3].as_array().unwrap() {
        let ids = best.as_array().unwrap().iter();
        let ids: Vec<&str> = ids
            .map(|row| row["object"]["object_id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["alice-00"]);
    }

    let his = bound_for(&daemon, 22, "bob").await;
    commit_own(&daemon, &his, "bob", 3).await;
    let elsewhere = "e".repeat(64);
    let laid = daemon.store().commit(intent("elsewhere"), |envelope| {
        envelope.insert_scope(project_scope_spec("scope-elsewhere", &elsewhere))?;
        Ok(String::new())
    });
    laid.unwrap();
    let hidden = (0..2_000).map(|index| {
        let id = format!("hidden-{index:04}");
        decision(&id, DOMAIN, "scope-elsewhere", "needle needle needle", "")
    });
    commit_admitted(&daemon.store(), "hidden", hidden.collect());

    daemon.store().set_matching_walk_rows_for_test(15);
    assert_eq!(pages_and_counts(&daemon, &hers).await.unwrap(), before);
    daemon.store().set_matching_walk_rows_for_test(12);
    let spent = ("unavailable".to_owned(), Some("store_busy".to_owned()));
    assert_eq!(pages_and_counts(&daemon, &hers).await.unwrap_err(), spent);
    daemon.handler.shutdown().await.unwrap();
}
