//! The case format and the provider interface's request line, without a provider: which files load, which are
//! refused and why, where the crate's own cases stand, and what the crate links.

use std::path::{Path, PathBuf};

use portable_conformance::{BindExpect, Case, CaseError, Sent, Step, fixtures_dir, load_cases};
use portable_contract::{
    BindRequest, FindRequest, Malformed, ReadRequest, Refusal, Request, decode_request,
};
use serde_json::{Map, Value, json};

fn cases(dir: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cases")
        .join(dir)
}

#[test]
fn the_sample_cases_load_in_the_order_of_their_file_names() {
    let loaded = load_cases(&cases("sample")).expect("the sample cases load");
    let names: Vec<&str> = loaded.iter().map(|case| case.name.as_str()).collect();
    // The files are changed, derived-stale, find-and-read, isolation, refusals, restart, scan-bound and
    // unmet-count; the case names sort differently.
    assert_eq!(
        names,
        [
            "a corrected memory reads changed at its first pair and content at its latest",
            "a source served from derived state answers stale while it is behind",
            "find returns a seeded memory and read returns its text",
            "another workspace's memory changes no answer of a binding",
            "requests outside the binding or the contract are denied or refused, and a lost store is unavailable",
            "a pair stored before a restart of the gateway still reads",
            "the scan bound leaves a handful of memories partly read",
            "an expectation the answer does not meet fails the case",
        ]
    );
}

#[test]
fn a_file_with_an_unknown_statement_field_or_word_or_an_unmeetable_expectation_is_refused() {
    let refused = [
        ("unknown-statement", "unknown variant `label`"),
        ("unknown-field", "unknown field `label`"),
        ("unknown-word", "is no value the contract defines"),
        ("unmeetable", "step 2: the expected results cannot fit"),
        ("no-accepted-bind", "expects no Bind to be accepted"),
    ];
    for (dir, reason) in refused {
        let error = load_cases(&cases(dir)).expect_err(dir);
        assert!(error.file.ends_with("b-refused.json"), "{dir}: {error}");
        assert!(error.reason.contains(reason), "{dir}: {error}");
    }
}

/// A fresh directory under the target's scratch space for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_directory_with_no_case_another_entry_or_two_cases_of_one_name_is_refused() {
    let empty = scratch("cases-empty");
    assert!(
        load_cases(&empty)
            .unwrap_err()
            .reason
            .contains("no case file")
    );
    let missing = empty.join("missing");
    assert_eq!(load_cases(&missing).unwrap_err().file, missing);
    let valid = std::fs::read(cases("unknown-field").join("a-valid.json")).unwrap();
    let other = scratch("cases-other-entry");
    std::fs::write(other.join("a.json"), &valid).unwrap();
    std::fs::write(other.join("notes.txt"), "").unwrap();
    assert!(
        load_cases(&other)
            .unwrap_err()
            .reason
            .contains("`.json` files alone")
    );
    let twice = scratch("cases-twice");
    std::fs::write(twice.join("a.json"), &valid).unwrap();
    std::fs::write(twice.join("b.json"), &valid).unwrap();
    let error = load_cases(&twice).unwrap_err();
    assert!(
        error.file.ends_with("b.json") && error.reason.contains("a second case"),
        "{error}"
    );
}

#[test]
fn a_store_behind_on_a_source_comes_after_the_bind_that_classes_the_case() {
    let case = |order: &str| {
        let text = format!(
            r#"{{"name": "t", "capability": {{"source": "derived", "operation": "find"}}, "steps": [
              {{"workspace": {{"name": "a"}}}}, {order}]}}"#
        );
        serde_json::from_str::<Case>(&text).unwrap().check()
    };
    let bind = r#"{"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
        "versions": [1], "sources": ["derived"], "operations": ["find"], "expect": {"bound": {}}}}"#;
    let store = r#"{"store": {"behind": {"source": "derived"}}}"#;
    assert_eq!(case(&format!("{bind}, {store}")), Ok(()));
    let error = case(&format!("{store}, {bind}")).unwrap_err();
    assert!(
        error.contains("follow the Bind that classes the case"),
        "{error}"
    );
    let text = format!(
        r#"{{"name": "t", "scan_bound": 0, "steps": [{{"workspace": {{"name": "a"}}}}, {bind}]}}"#
    );
    let error = serde_json::from_str::<Case>(&text)
        .unwrap()
        .check()
        .unwrap_err();
    assert!(error.contains("scan bound of 0"), "{error}");
}

#[test]
fn an_extra_member_that_names_any_field_of_its_request_is_refused() {
    // The names come from the contract's own encoding of each request with every optional field present.
    let find = FindRequest {
        request_id: "r".into(),
        handle: "h".into(),
        query: "q".into(),
        sources: vec!["memory".into()],
        limit: 1,
        deadline_ms: 1,
        candidates: Some(vec![]),
    };
    let read = ReadRequest {
        request_id: "r".into(),
        handle: "h".into(),
        source: "memory".into(),
        key: "k".into(),
        revision: 0,
        deadline_ms: 1,
    };
    let bind = BindRequest {
        request_id: "r".into(),
        versions: vec![1],
        workspace: "w".into(),
        principal: "p".into(),
        host_session: "s".into(),
        sources: vec!["memory".into()],
        operations: vec!["find".into()],
        directory: Some("/d".into()),
        existing_project: true,
    };
    let names = |request: Value| {
        request
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>()
    };
    let calls = [
        (names(serde_json::to_value(find).unwrap()), format!(r#""find": {{{FIND}, "name": "n", "expect": {{}}"#)),
        (names(serde_json::to_value(read).unwrap()), format!(r#""read": {{{READ}, "key": "unwritten", "name": "n", "expect": {{}}"#)),
        (names(serde_json::to_value(bind).unwrap()), r#""bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1], "sources": ["memory"], "operations": ["find"], "expect": {"refused": "malformed_request"}"#.to_owned()),
    ];
    for (fields, call) in calls {
        assert!(fields.len() >= 6, "{fields:?}");
        for field in fields {
            let steps = format!(r#", {{{call}, "extra": {{"{field}": 0}}}}}}"#);
            let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
            assert!(got.contains("is a field of the request"), "{steps}: {got}");
        }
    }
}

#[test]
fn the_fixtures_path_is_the_crates_own_and_every_case_file_there_loads() {
    let dir = fixtures_dir();
    assert_eq!(dir, Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures"));
    load_cases(&dir).expect("every case file under fixtures/ loads");
}

/// The packages a package depends on, as the workspace's lock file lists them, development ones among them.
fn locked_dependencies(lock: &str, package: &str) -> Vec<String> {
    let entry = lock
        .split("[[package]]\n")
        .find(|entry| entry.starts_with(&format!("name = \"{package}\"\n")))
        .expect("the lock file lists the package");
    entry
        .lines()
        .skip_while(|line| *line != "dependencies = [")
        .skip(1)
        .take_while(|line| *line != "]")
        .map(|line| line.trim().trim_matches(['"', ',']).to_owned())
        .collect()
}

#[test]
fn the_suite_links_the_contract_crate_serde_and_getrandom_alone() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
    assert_eq!(
        locked_dependencies(&lock, "portable-conformance"),
        [
            "getrandom 0.2.17",
            "portable-contract",
            "serde",
            "serde_json"
        ]
    );
}

#[test]
fn a_sent_request_carries_its_extra_members_on_the_line() {
    let request = FindRequest {
        request_id: "r-1".into(),
        handle: "h".into(),
        query: "alpha".into(),
        sources: vec!["memory".into()],
        limit: 5,
        deadline_ms: 1000,
        candidates: None,
    };
    let plain = Sent {
        request: request.clone(),
        extra: Map::new(),
    };
    assert_eq!(
        decode_request(&plain.line()),
        Ok(Request::Find(request.clone()))
    );
    let mut extra = Map::new();
    extra.insert("project".into(), Value::from("/srv/other"));
    let with_project = Sent {
        request: request.clone(),
        extra,
    };
    assert_eq!(
        decode_request(&with_project.line()),
        Err(Malformed {
            request_id: Some("r-1".into())
        })
    );

    let bind = BindRequest {
        request_id: "b-1".into(),
        versions: vec![1],
        workspace: "w".into(),
        principal: "p".into(),
        host_session: "s".into(),
        sources: vec!["memory".into()],
        operations: vec!["find".into()],
        directory: None,
        existing_project: false,
    };
    let read = ReadRequest {
        request_id: "d-1".into(),
        handle: "h".into(),
        source: "memory".into(),
        key: "k".into(),
        revision: 3,
        deadline_ms: 100,
    };
    let one = |name: &str, value: &str| Map::from_iter([(name.to_owned(), Value::from(value))]);
    let lines = [
        (
            with_project.line(),
            json!({"find": {"request_id": "r-1", "handle": "h", "query": "alpha", "sources": ["memory"],
                "limit": 5, "deadline_ms": 1000, "project": "/srv/other"}}),
        ),
        (
            Sent {
                request: bind.clone(),
                extra: one("user", "u-1"),
            }
            .line(),
            json!({"bind": {"request_id": "b-1", "versions": [1], "workspace": "w", "principal": "p",
                "host_session": "s", "sources": ["memory"], "operations": ["find"], "user": "u-1"}}),
        ),
        (
            Sent {
                request: read,
                extra: one("harness", "x"),
            }
            .line(),
            json!({"read": {"request_id": "d-1", "handle": "h", "source": "memory", "key": "k",
                "revision": 3, "deadline_ms": 100, "harness": "x"}}),
        ),
    ];
    for (line, expected) in lines {
        let (body, end) = line.split_at(line.len() - 1);
        assert_eq!(end, b"\n");
        assert!(!body.contains(&b'\n'));
        assert_eq!(serde_json::from_slice::<Value>(body).unwrap(), expected);
    }

    // `Sent::line` panics when an `extra` key matches a request field, even where the encoding omits that field.
    let colliding = Sent {
        request,
        extra: one("limit", "9"),
    };
    assert!(std::panic::catch_unwind(|| colliding.line()).is_err());
    let statement = Sent {
        request: bind,
        extra: one("existing_project", "true"),
    };
    assert!(std::panic::catch_unwind(|| statement.line()).is_err());
}

/// The reason `Case::check` gives for a case of these steps after a workspace `a`, a memory `kept` in it and an
/// accepted Bind on gateway `g`; `None` when it accepts the case.
fn refusal(steps: &str) -> Option<String> {
    let text = format!(
        r#"{{"name": "t", "steps": [
          {{"workspace": {{"name": "a"}}}},
          {{"put": {{"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "s",
            "rationale": "r", "writer": "w", "lineage": "l"}}}},
          {{"bind": {{"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
            "versions": [1], "sources": ["memory"], "operations": ["find", "read"], "expect": {{"bound": {{}}}}}}}}
          {steps}]}}"#
    );
    let case: Case = match serde_json::from_str(&text) {
        Ok(case) => case,
        Err(error) => return Some(error.to_string()),
    };
    case.check().err()
}

const FIND: &str =
    r#""gateway": "g", "query": "s", "sources": ["memory"], "limit": 5, "deadline_ms": 100"#;
const READ: &str = r#""gateway": "g", "source": "memory", "deadline_ms": 100"#;

/// Callers supply `versions` as a JSON array and `rest` as comma-separated JSON object members.
fn bind(gateway: &str, versions: &str, rest: &str) -> String {
    format!(
        r#", {{"bind": {{"gateway": "{gateway}", "workspace": "a", "principal": "p", "host_session": "s",
          "versions": {versions}, "sources": ["memory"], "operations": ["find", "read"], {rest}}}}}"#
    )
}

#[test]
fn check_refuses_each_case_no_answer_can_meet() {
    assert_eq!(refusal(""), None, "the base case loads");
    let read_latest = format!(
        r#", {{"read": {{{READ}, "key": {{"latest": "kept"}}, "expect": {{"outcome": "content", "memory": "kept"}}}}}}"#
    );
    let close = r#", {"close": {"gateway": "g"}}"#;
    let accepted = [
        read_latest,
        bind("g", "[1]", r#""expect": {"refused": "already_bound"}"#),
        format!("{close}{}", bind("g", "[1]", r#""expect": {"bound": {}}"#)),
        bind(
            "h",
            "[1]",
            r#""expect": {"refused": "reserved_path_present"}"#,
        ),
        format!(
            r#", {{"find": {{{FIND}, "name": "x", "expect": {{}}}}}}, {{"find": {{{FIND}, "expect": {{"equal_to": "x"}}}}}}"#
        ),
    ];
    for steps in accepted {
        assert_eq!(refusal(&steps), None, "{steps}");
    }
    let unresolved = r#", {"workspace": {"name": "m", "directory": "d", "existing_project": true, "unresolved": true}}"#;
    let bind_of = |workspace: &str, expect: &str| {
        bind("h", "[1]", &format!(r#""expect": {expect}"#))
            .replace(r#""workspace": "a""#, workspace)
    };
    let refused = [
        (
            r#", {"put": {"memory": "m", "workspace": "z", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#.to_owned(),
            "\"z\" is not declared",
        ),
        (
            r#", {"retire": {"memory": "kept"}}, {"correct": {"memory": "kept", "summary": "s", "rationale": "r"}}"#.to_owned(),
            "is retired",
        ),
        (
            r#", {"workspace": {"name": "b", "existing_project": true}}"#.to_owned(),
            "needs a directory",
        ),
        (
            r#", {"workspace": {"name": "b", "directory": "x/y"}}"#.to_owned(),
            "not one path component",
        ),
        (
            r#", {"store": {"behind": {"source": "derived"}}}"#.to_owned(),
            "needs the case to name Find",
        ),
        (bind("g", "[1]", r#""expect": {"bound": {}}"#), "holds a binding already"),
        (bind("h", "[1]", r#""expect": {"bound": {"version": 2}}"#), "one of the request's"),
        (bind("h", "[1]", r#""expect": {"refused": "too_busy"}"#), "is no value the contract defines"),
        (
            bind("h", "[1]", r#""extra": {"workspace": "b"}, "expect": {"bound": {}}"#),
            "is a field of the request",
        ),
        (bind("h", "[1]", r#""expect": {"refused": "already_bound"}"#), "holds no binding"),
        (format!("{unresolved}{}", bind_of(r#""workspace": "m""#, r#"{"bound": {}}"#)), "never bound"),
        (bind("h", "[1]", r#""expect": {"refused": "directory_unresolved"}"#), "refuses an unresolved mapped workspace"),
        (
            format!("{}{}", r#", {"workspace": {"name": "m", "directory": "d", "existing_project": true}}"#, bind_of(r#""workspace": "m""#, r#"{"refused": "directory_unresolved"}"#)),
            "refuses an unresolved mapped workspace",
        ),
        (format!("{unresolved}{}", bind_of(r#""workspace": "m""#, r#"{"refused": "reserved_path_present"}"#)), "an unmapped workspace alone"),
        (bind_of(r#""workspace": "z""#, r#"{"bound": {}}"#), "\"z\" is not declared"),
        (r#", {"close": {"gateway": "z"}}"#.to_owned(), "is no gateway that a call started"),
        (format!("{close}{close}"), "is no gateway that a call started"),
        (r#", {"workspace": {"name": "a"}}"#.to_owned(), "declared twice"),
        (
            r#", {"put": {"memory": "kept", "workspace": "a", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#.to_owned(),
            "declared twice",
        ),
        (r#", {"retire": {"memory": "lost"}}"#.to_owned(), "\"lost\" is not declared"),
        (r#", {"retire": {"memory": "kept"}}, {"retire": {"memory": "kept"}}"#.to_owned(), "is retired"),
        (r#", {"workspace": {"name": "b", "unresolved": true}}"#.to_owned(), "needs a directory"),
        (r#", {"workspace": {"name": "b", "directory": "x\u0000y"}}"#.to_owned(), "not one path component"),
    ];
    for (steps, reason) in refused {
        let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(reason), "{steps}: {got}");
    }
    for directory in ["", ".", ".."] {
        let steps = format!(r#", {{"workspace": {{"name": "b", "directory": "{directory}"}}}}"#);
        assert!(
            refusal(&steps).unwrap().contains("a directory is a name"),
            "{directory}"
        );
    }
}

#[test]
fn check_refuses_each_find_and_read_expectation_no_answer_can_meet() {
    let find = |expect: &str| format!(r#", {{"find": {{{FIND}, "expect": {expect}}}}}"#);
    let read = |key: &str, expect: &str| {
        format!(r#", {{"read": {{{READ}, "key": {key}, "expect": {expect}}}}}"#)
    };
    let latest = r#"{"latest": "kept"}"#;
    let first = r#"{"first": "kept"}"#;
    let retire = r#", {"retire": {"memory": "kept"}}"#;
    let on = |gateway: &str, steps: String| {
        steps.replace(r#""gateway": "g""#, &format!(r#""gateway": "{gateway}""#))
    };
    let reports = |coverage: &str, before: &str| {
        format!(r#"{{{before}"sources": [{{"source": "memory", {coverage}}}]}}"#)
    };
    let put = |memory: &str, summary: &str, lineage: &str| {
        format!(
            r#", {{"put": {{"memory": "{memory}", "workspace": "a", "category": "c", "summary": "{summary}", "rationale": "r", "writer": "w", "lineage": "{lineage}"}}}}"#
        )
    };
    let (other, third) = (put("other", "s", "l"), put("third", "s", "l"));
    let read_only = bind("h", "[1]", r#""expect": {"bound": {}}"#)
        .replace(r#"["find", "read"]"#, r#"["read"]"#);
    let derived = bind("h", "[1]", r#""expect": {"bound": {}}"#)
        .replace(r#"["memory"]"#, r#"["memory", "derived"]"#);
    let big = put("big", &"x".repeat(512 * 1024 + 1), "l");
    let long_lineage = put("big", "s", &"l".repeat(4097));
    // One byte over the bound: the field's value gains this many bytes in front of its one.
    let over = |field: &str, most: usize| {
        let (name, long) = (format!(r#""{field}": ""#), "x".repeat(most));
        put("big", "s", "l").replace(&name, &format!("{name}{long}"))
    };
    let includes_big = find(r#"{"includes": ["big"]}"#);
    let denied = find(&reports(r#""outcome": "denied""#, ""));
    let correct = r#", {"correct": {"memory": "kept", "summary": "s2", "rationale": "r2"}}"#;
    let correct_big = r#", {"correct": {"memory": "big", "summary": "s2", "rationale": "r2"}}"#;
    let refused = [
        (
            format!(
                r#", {{"find": {{{FIND}, "name": "one", "expect": {{"count": 1}}}}}}, {{"find": {{{FIND}, "expect": {{"count": 0, "equal_to": "one"}}}}}}"#
            ),
            "another answer than the earlier one it equals".into(),
        ),
        (
            format!(
                r#", {{"read": {{{READ}, "key": "unwritten", "name": "one", "expect": {{"outcome": "missing"}}}}}}, {{"read": {{{READ}, "key": "unwritten", "expect": {{"outcome": "unavailable", "equal_to": "one"}}}}}}"#
            ),
            "another answer than the earlier one it equals".into(),
        ),
        (
            find(r#"{"includes": ["lost"]}"#),
            "\"lost\" is not declared".to_owned(),
        ),
        (
            find(r#"{"includes": ["kept"], "excludes": ["kept"]}"#),
            "both expected and excluded".into(),
        ),
        (
            find(r#"{"before": [["kept", "kept"]]}"#),
            "ahead of itself".into(),
        ),
        (
            find(r#"{"count": 6}"#),
            "cannot fit the count and the limit".into(),
        ),
        (
            find(r#"{"sources": [{"source": "other", "outcome": "denied"}]}"#),
            "requested sources in order".into(),
        ),
        (
            find(r#"{"sources": [{"source": "memory", "outcome": "complete"}]}"#),
            "missing field `freshness`".into(),
        ),
        (
            find(r#"{"refused": "already_bound"}"#),
            "malformed_request alone".into(),
        ),
        (
            find(r#"{"refused": "malformed_request"}"#),
            "well formed".into(),
        ),
        (
            find(r#"{"include": ["kept"]}"#),
            "unknown field `include`".into(),
        ),
        (find("{}"), "expects nothing of its answer".into()),
        (
            find(r#"{"equal_to": "later"}"#),
            "\"later\" is not declared".into(),
        ),
        (
            format!("{retire}{}", find(r#"{"includes": ["kept"]}"#)),
            "is retired".into(),
        ),
        (
            read(latest, r#"{"outcome": "content"}"#),
            "name a memory".into(),
        ),
        (
            read(latest, r#"{"outcome": "missing", "memory": "kept"}"#),
            "name a memory".into(),
        ),
        (
            read(latest, r#"{"outcome": "changed", "memory": "kept"}"#),
            "a corrected one at its first pair".into(),
        ),
        (
            read(first, r#"{"outcome": "changed", "memory": "kept"}"#),
            "a corrected one at its first pair".into(),
        ),
        (
            format!(
                "{retire}{}",
                read(latest, r#"{"outcome": "content", "memory": "kept"}"#)
            ),
            "is retired".into(),
        ),
        (
            read(r#"{"literal": "k-1"}"#, r#"{"outcome": "missing"}"#),
            "unknown variant `literal`".into(),
        ),
        (
            read(latest, r#"{"refused": "malformed_request"}"#),
            "well formed".into(),
        ),
        (
            format!(r#", {{"find": {{{FIND}, "name": "x", "expect": {{}}}}}}, {{"find": {{{FIND}, "name": "x", "expect": {{}}}}}}"#),
            "declared twice".into(),
        ),
        (
            r#", {"find": {"gateway": "g", "query": "s", "sources": ["memory"], "limit": 33, "deadline_ms": 100, "expect": {"count": 0}}}"#.to_owned(),
            "the call's request is malformed".into(),
        ),
        (
            r#", {"find": {"gateway": "g", "query": "s", "sources": ["memory", "derived"], "limit": 5, "deadline_ms": 100, "expect": {"sources": [{"source": "derived", "outcome": "denied"}, {"source": "memory", "outcome": "denied"}]}}}"#.to_owned(),
            "requested sources in order".into(),
        ),
        (
            format!(r#"{}, {{"find": {{{FIND}, "name": "later", "expect": {{}}}}}}"#, find(r#"{"equal_to": "later"}"#)),
            "\"later\" is not declared".into(),
        ),
        (
            format!(r#", {{"read": {{{READ}, "key": {latest}, "revision": 4, "expect": {{"outcome": "missing"}}}}}}"#),
            "unknown field `revision`".into(),
        ),
        (
            r#", {"workspace": {"name": ""}}"#.to_owned(),
            "1 to 200 bytes".into(),
        ),
        (
            format!(r#", {{"workspace": {{"name": "{}"}}}}"#, "w".repeat(201)),
            "1 to 200 bytes".into(),
        ),
        (
            format!(r#", {{"workspace": {{"name": "b", "directory": "{}"}}}}"#, "d".repeat(256)),
            "at most 255 bytes".into(),
        ),
        (format!("{}{includes_big}", over("rationale", 512 * 1024)), "passes a bound".into()),
        (format!("{}{includes_big}", over("category", 512 * 1024)), "passes a bound".into()),
        (format!("{}{includes_big}", over("writer", 4096)), "passes a bound".into()),
        (find(r#"{"excludes": ["lost"]}"#), "\"lost\" is not declared".into()),
        // A Find of the case needs the source, before this one or after it, so no answer reports it denied.
        (format!("{}{denied}", find(r#"{"includes": ["kept"]}"#)), "its report is not denied".into()),
        (format!("{denied}{}", find(r#"{"includes": ["kept"]}"#)), "its report is not denied".into()),
        (
            r#", {"workspace": {"name": "b", "directory": "d"}}, {"workspace": {"name": "c", "directory": "d", "unresolved": true}}"#.to_owned(),
            "both resolves and does not".into(),
        ),
        (
            bind("h", "[]", r#""expect": {"bound": {}}"#),
            "exactly when its request is malformed".into(),
        ),
        (
            bind("h", "[1]", r#""expect": {"refused": "malformed_request"}"#),
            "exactly when its request is malformed".into(),
        ),
        (on("z", find(r#"{"includes": ["kept"]}"#)), "searches no source".into()),
        (on("z", find(&reports(r#""outcome": "complete", "freshness": "current""#, ""))), "does not allow answers denied".into()),
        (
            find(r#"{"sources": [{"source": "memory", "outcome": "denied"}, {"source": "derived", "outcome": "unavailable"}]}"#)
                .replace(r#""sources": ["memory"]"#, r#""sources": ["memory", "derived"]"#),
            "does not allow answers denied".into(),
        ),
        (format!("{read_only}{}", on("h", find(r#"{"includes": ["kept"]}"#))), "searches no source".into()),
        (
            format!("{derived}{}", on("h", find(r#"{"includes": ["kept"]}"#)).replace(r#""sources": ["memory"]"#, r#""sources": ["derived"]"#)),
            "finds no memory".into(),
        ),
        (format!("{read_only}{}", on("h", read(latest, r#"{"outcome": "missing"}"#)).replace(r#""source": "memory""#, r#""source": "derived""#)), "answers denied".into()),
        (
            format!("{derived}{}", on("h", read(latest, r#"{"outcome": "content", "memory": "kept"}"#)).replace(r#""source": "memory""#, r#""source": "derived""#)),
            "asks the memory source".into(),
        ),
        (
            format!("{}{}", bind("h", "[1]", r#""expect": {"bound": {}}"#), find(r#"{"count": 1}"#).replace(r#""gateway": "g""#, r#""gateway": "g", "handle_of": "h""#)),
            "searches no source".into(),
        ),
        (on("z", read(latest, r#"{"outcome": "missing"}"#)), "answers denied".into()),
        (find(&reports(r#""outcome": "unavailable""#, r#""includes": ["kept"], "#)), "searches no source".into()),
        (format!("{other}{}", find(r#"{"before": [["kept", "other"], ["other", "kept"]]}"#)), "holds a cycle".into()),
        (
            format!("{other}{third}{}", find(r#"{"before": [["kept", "other"], ["other", "third"], ["third", "kept"]]}"#)),
            "holds a cycle".into(),
        ),
        (format!("{big}{}", find(r#"{"includes": ["big"]}"#)), "passes a bound".into()),
        (
            format!("{long_lineage}{}", read(r#"{"latest": "big"}"#, r#"{"outcome": "content", "memory": "big"}"#)),
            "passes a bound".into(),
        ),
        (find(r#"{"includes": ["z1", "z2", "z3", "z4", "z5", "z6", "z7", "z8"]}"#), "\"z1\" is not declared".into()),
        (find(r#"{"refused": "malformed_request", "count": 0}"#), "holds no results".into()),
        (find(r#"{"count": 0, "includes": ["kept"]}"#), "cannot fit the count".into()),
        (read(latest, r#"{"refused": "already_bound"}"#), "malformed_request alone".into()),
        (read(latest, r#"{"refused": "malformed_request", "outcome": "missing"}"#), "holds no outcome".into()),
        (read(r#"{"latest": "lost"}"#, r#"{"outcome": "missing"}"#), "\"lost\" is not declared".into()),
        (read(latest, r#"{"equal_to": "y"}"#), "\"y\" is not declared".into()),
        (format!("{correct}{}", read(first, r#"{"outcome": "content", "memory": "kept"}"#)), "latest pair".into()),
        (
            find(r#"{"count": 0}"#).replace(r#""gateway": "g""#, r#""gateway": "g", "handle_of": "z""#),
            "\"z\" is not declared".into(),
        ),
        (
            read(latest, r#"{"outcome": "denied"}"#).replace(r#""gateway": "g""#, r#""gateway": "g", "handle_of": "z""#),
            "\"z\" is not declared".into(),
        ),
    ];
    for (steps, reason) in refused {
        let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(&reason), "{steps}: {got}");
    }
    let candidates =
        r#""candidates": [{"source": "memory", "key": "k", "revision": 0, "fields": ["f"]}], "#;
    let accepted = [
        format!("{big}{correct_big}{}", find(r#"{"includes": ["big"]}"#)),
        format!(
            r#", {{"workspace": {{"name": "{}", "directory": "{}"}}}}"#,
            "w".repeat(200),
            "d".repeat(255)
        ),
        denied,
        find(r#"{"count": 5}"#),
        find(r#"{"refused": "malformed_request"}"#)
            .replace(r#""expect""#, &format!("{candidates}\"expect\"")),
    ];
    for steps in accepted {
        assert_eq!(refusal(&steps), None, "{steps}");
    }
}

#[test]
fn check_refuses_calls_whose_equal_answers_meet_conflicting_expectations() {
    let find = |name: &str, expect: &str| {
        format!(r#", {{"find": {{{FIND}, "name": "{name}", "expect": {expect}}}}}"#)
    };
    let read = |name: &str, key: &str, expect: &str| {
        format!(r#", {{"read": {{{READ}, "key": {key}, "name": "{name}", "expect": {expect}}}}}"#)
    };
    let other = r#", {"put": {"memory": "other", "workspace": "a", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#;
    let correct = r#", {"correct": {"memory": "kept", "summary": "s2", "rationale": "r2"}}"#;
    let (latest, unwritten) = (r#"{"latest": "kept"}"#, r#""unwritten""#);
    let content = r#"{"outcome": "content", "memory": "kept"}"#;
    let open = find("x", "{}");
    #[rustfmt::skip]
    let refused = [
        (format!("{open}{}{}", find("y", r#"{"count": 1, "equal_to": "x"}"#), find("z", r#"{"count": 0, "equal_to": "x"}"#)), "another answer than the earlier one it equals"),
        (format!("{open}{}{}", find("y", r#"{"count": 1, "equal_to": "x"}"#), find("z", r#"{"count": 0, "equal_to": "y"}"#)), "another answer than the earlier one it equals"),
        (format!("{}{}", find("x", r#"{"includes": ["kept"]}"#), find("y", r#"{"excludes": ["kept"], "equal_to": "x"}"#)), "both expected and excluded"),
        (format!("{other}{}{}", find("x", r#"{"before": [["kept", "other"]]}"#), find("y", r#"{"before": [["other", "kept"]], "equal_to": "x"}"#)), "holds a cycle"),
        (format!("{other}{}{}", open.replace(r#""limit": 5"#, r#""limit": 1"#), find("y", r#"{"includes": ["kept", "other"], "equal_to": "x"}"#)), "cannot fit the count and the limit"),
        (format!("{}{}{}", read("x", unwritten, "{}"), read("y", unwritten, r#"{"outcome": "missing", "equal_to": "x"}"#), read("z", unwritten, r#"{"outcome": "unavailable", "equal_to": "x"}"#)), "another answer than the earlier one it equals"),
        (format!("{other}{}{}", read("x", latest, content), read("y", r#"{"latest": "other"}"#, r#"{"outcome": "content", "memory": "other", "equal_to": "x"}"#)), "another answer than the earlier one it equals"),
        (format!("{}{correct}{}", read("x", latest, content), read("y", latest, r#"{"equal_to": "x"}"#)), "at another revision"),
        (format!("{}{}", read("x", latest, content), read("y", unwritten, r#"{"equal_to": "x"}"#)), "content names the memory read at its latest pair"),
        (format!("{}{}", read("x", unwritten, "{}"), read("y", latest, r#"{"outcome": "content", "memory": "kept", "equal_to": "x"}"#)), "an earlier call it equals: content names the memory"),
        (format!("{}{}", read("x", latest, content), read("y", latest, r#"{"outcome": "content", "equal_to": "x"}"#)), "name a memory"),
        (format!("{}{}", find("x", "{}").replace(r#""gateway": "g""#, r#""gateway": "z""#), find("y", r#"{"count": 1, "equal_to": "x"}"#)), "an earlier call it equals: a Find that searches no source"),
        (format!("{open}{other}{}", find("y", r#"{"includes": ["other"], "equal_to": "x"}"#)), "an earlier call it equals: \"other\" is not declared"),
        (format!("{}{correct}{}", read("x", latest, "{}"), read("y", latest, r#"{"outcome": "content", "memory": "kept", "equal_to": "x"}"#)), "at another revision"),
        (format!("{}{correct}{}", find("x", r#"{"includes": ["kept"]}"#), find("y", r#"{"equal_to": "x"}"#)), "found its memory at another revision"),
        (format!("{}{}", find("x", "{}").replace(r#""name""#, r#""extra": {"u": 1}, "name""#), find("y", r#"{"equal_to": "x"}"#)), "form or sources rule out"),
        (format!("{open}{}", find("y", r#"{"equal_to": "x"}"#).replace(r#"["memory"]"#, r#"["memory", "derived"]"#)), "form or sources rule out"),
        (format!("{}{}", read("x", latest, "{}").replace(r#""name""#, r#""extra": {"u": 1}, "name""#), read("y", latest, r#"{"equal_to": "x"}"#)), "form rules out"),
        (format!("{}{}", find("x", r#"{"includes": ["kept"]}"#), find("y", r#"{"equal_to": "x"}"#).replace(r#""gateway": "g""#, r#""gateway": "z""#)), "searches no source"),
    ];
    for (steps, reason) in refused {
        let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(reason), "{steps}: {got}");
    }
    #[rustfmt::skip]
    let accepted = [
        format!("{open}{}{}", find("y", r#"{"count": 1, "equal_to": "x"}"#), find("z", r#"{"count": 1, "equal_to": "y"}"#)),
        format!("{}{}", read("x", latest, content), read("y", latest, r#"{"equal_to": "x"}"#)),
        format!("{open}{other}{}", find("y", r#"{"excludes": ["other"], "equal_to": "x"}"#)),
        // The class expects the source denied, whichever of its calls says so, and the case does not need it.
        format!("{open}{}", find("y", r#"{"sources": [{"source": "memory", "outcome": "denied"}], "equal_to": "x"}"#)),
    ];
    for steps in accepted {
        assert_eq!(refusal(&steps), None, "{steps}");
    }
}

#[test]
fn check_refuses_a_prefix_or_a_read_ahead_that_no_answer_can_meet() {
    let find = |name: &str, limit: u32, expect: &str| {
        let call = FIND.replace(r#""limit": 5"#, &format!(r#""limit": {limit}"#));
        format!(r#", {{"find": {{{call}, "name": "{name}", "expect": {expect}}}}}"#)
    };
    let ahead = |expect: &str| {
        format!(r#", {{"read": {{{READ}, "key": {{"ahead": "kept"}}, "expect": {expect}}}}}"#)
    };
    let all = find("all", 5, r#"{"count": 3}"#);
    const CLASH: &str = "another answer than the Find it is a prefix of";
    let other = r#", {"put": {"memory": "other", "workspace": "a", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#;
    let denied = r#"{"count": 0, "sources": [{"source": "memory", "outcome": "denied"}]}"#;
    let complete = r#"{"count": 3, "sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}]}"#;
    #[rustfmt::skip]
    let refused = [
        (find("x", 2, r#"{"prefix_of": "all"}"#), "\"all\" is not declared"),
        (format!("{all}{}", find("x", 5, r#"{"prefix_of": "all"}"#).replace(r#""name": "x", "#, "")), "a larger limit"),
        (format!("{all}{}", find("x", 2, r#"{"prefix_of": "all"}"#).replace(r#"["memory"]"#, r#"["memory", "derived"]"#)), "the same sources"),
        (format!("{}{}", find("refused", 5, r#"{"refused": "malformed_request"}"#).replace(r#""expect""#, r#""candidates": [], "expect""#), find("x", 2, r#"{"prefix_of": "refused"}"#)), "a found answer"),
        (format!("{all}{}", find("x", 2, r#"{"count": 1, "prefix_of": "all"}"#)), "another answer than the Find it is a prefix of"),
        (format!("{all}{}", find("x", 2, r#"{"refused": "malformed_request", "prefix_of": "all"}"#)), "holds no results"),
        (format!("{}{}", find("all", 5, complete), find("x", 2, r#"{"prefix_of": "all", "sources": [{"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"}]}"#)), CLASH),
        // The prefix equals a Find of limit 1 and so holds one result, where the longer answer's count gives it two.
        (format!("{all}{}{}", find("s", 1, "{}"), find("x", 2, r#"{"equal_to": "s", "prefix_of": "all"}"#)), CLASH),
        // A later call joins the class of the longer Find, or of the prefix, with a count the prefix cannot meet.
        (format!("{}{}{}", find("all", 5, "{}"), find("x", 2, r#"{"count": 2, "prefix_of": "all"}"#), find("y", 5, r#"{"count": 1, "equal_to": "all"}"#)), CLASH),
        (format!("{all}{}{}", find("x", 2, r#"{"prefix_of": "all"}"#), find("z", 2, r#"{"count": 1, "equal_to": "x"}"#)), CLASH),
        // The longer answer holds the memory it includes, so its prefix holds a result.
        (format!("{}{}", find("all", 5, r#"{"includes": ["kept"]}"#), find("x", 2, r#"{"count": 0, "prefix_of": "all"}"#)), CLASH),
        (format!("{other}{}{}", find("all", 5, r#"{"before": [["kept", "other"]]}"#), find("x", 2, r#"{"count": 1, "prefix_of": "all"}"#)), CLASH),
        // The longer answer equals one of limit 1, so it holds one result and its prefix cannot hold two.
        (format!("{}{}{}", find("all", 5, "{}"), find("y", 1, r#"{"equal_to": "all"}"#), find("x", 2, r#"{"count": 2, "prefix_of": "all"}"#)), CLASH),
        (format!("{}{}", find("all", 5, "{}").replace(r#""name""#, r#""extra": {"u": 1}, "name""#), find("x", 2, r#"{"prefix_of": "all"}"#)), "a found answer"),
        (ahead(r#"{"outcome": "content", "memory": "kept"}"#), "latest pair"),
        (ahead(r#"{"outcome": "missing"}"#).replace("kept", "lost"), "\"lost\" is not declared"),
    ];
    for (steps, reason) in refused {
        let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(reason), "{steps}: {got}");
    }
    let accepted = [
        format!(
            "{all}{}",
            find("x", 2, r#"{"count": 2, "prefix_of": "all"}"#)
        ),
        ahead(r#"{"outcome": "changed", "memory": "kept"}"#),
        // A prefix holds the longer Find's reports, so a source that Find expects denied is no need of the case.
        format!(
            "{}{}",
            find("all", 5, denied),
            find("x", 2, r#"{"prefix_of": "all"}"#)
        ),
        format!(
            "{}{}",
            find("all", 5, r#"{"includes": ["kept"]}"#),
            find("x", 2, r#"{"count": 1, "prefix_of": "all"}"#)
        ),
        format!(
            "{all}{}{}",
            find("short", 3, r#"{"equal_to": "all"}"#),
            find("x", 4, r#"{"prefix_of": "all"}"#)
        ),
    ];
    for steps in accepted {
        assert_eq!(refusal(&steps), None, "{steps}");
    }
}

#[test]
fn check_refuses_what_the_workspace_the_store_or_the_capability_rules_out() {
    let find = |expect: &str| format!(r#", {{"find": {{{FIND}, "expect": {expect}}}}}"#);
    let read = |expect: &str| {
        format!(r#", {{"read": {{{READ}, "key": {{"latest": "kept"}}, "expect": {expect}}}}}"#)
    };
    let far = r#", {"workspace": {"name": "b"}}, {"put": {"memory": "far", "workspace": "b", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#;
    let lost = r#", {"store": "unavailable"}"#;
    let unresolved = r#", {"workspace": {"name": "m", "directory": "d", "existing_project": true, "unresolved": true}}"#;
    let unreachable = bind("h", "[1]", r#""expect": {"refused": "daemon_unreachable"}"#)
        .replace(r#""workspace": "a""#, r#""workspace": "m""#);
    let both = bind("h", "[1]", r#""expect": {"bound": {}}"#)
        .replace(r#"["memory"]"#, r#"["memory", "derived"]"#);
    #[rustfmt::skip]
    let refused = [
        (format!("{far}{}", find(r#"{"includes": ["far"]}"#)), "another workspace than the binding's"),
        (format!("{far}{}", read(r#"{"outcome": "content", "memory": "far"}"#).replace(r#""latest": "kept""#, r#""latest": "far""#)), "another workspace than the binding's"),
        (format!("{lost}{}", find(r#"{"includes": ["kept"]}"#)), "unavailable store finds no memory"),
        (format!("{lost}{}", read(r#"{"outcome": "content", "memory": "kept"}"#)), "neither content nor changed"),
        // A lost store gives the memory source no result, and a Read of a key of memory answers `unavailable`.
        (format!("{lost}{}", find(r#"{"count": 1}"#)), "unavailable store finds no memory"),
        (format!("{lost}{}", read(r#"{"outcome": "missing"}"#)), "unavailable store is not missing"),
        (format!("{lost}{}", read(r#"{"outcome": "missing"}"#).replace(r#"{"latest": "kept"}"#, r#""unwritten""#)), "unavailable store is not missing"),
        (format!("{unresolved}{unreachable}"), "comes before daemon_unreachable"),
        (format!("{unresolved}{}", unreachable.replace("daemon_unreachable", "daemon_busy")), "comes before daemon_unreachable and daemon_busy"),
        (format!("{lost}{}", bind("h", "[1]", r#""expect": {"refused": "daemon_busy"}"#)), "refused with daemon_unreachable"),
        (format!("{lost}{}", bind("h", "[1]", r#""expect": {"bound": {}}"#)), "refused with daemon_unreachable"),
    ];
    for (steps, reason) in refused {
        let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(reason), "{steps}: {got}");
    }
    assert_eq!(
        refusal(&format!(
            "{lost}{}",
            bind("h", "[1]", r#""expect": {"refused": "daemon_unreachable"}"#)
        )),
        None
    );
    assert_eq!(
        refusal(&format!("{far}{}", find(r#"{"excludes": ["far"]}"#))),
        None
    );
    // Another source the Find asks, or a candidate, may hold the result, and a Read of another source may not
    // read the store, so these stand.
    let on_both = |call: String| {
        let call = call.replace(r#""gateway": "g""#, r#""gateway": "h""#);
        format!("{both}{lost}{call}")
    };
    let of_both = find(r#"{"count": 1}"#).replace(r#"["memory"]"#, r#"["memory", "derived"]"#);
    let candidate = r#""candidates": [{"source": "memory", "key": "k", "revision": 0, "fields": ["s"]}], "expect""#;
    let with_candidate = find(r#"{"count": 1}"#).replace(r#""expect""#, candidate);
    let elsewhere = read(r#"{"outcome": "missing"}"#)
        .replace(r#""source": "memory""#, r#""source": "derived""#);
    for accepted in [
        on_both(of_both),
        on_both(with_candidate),
        on_both(elsewhere),
    ] {
        assert_eq!(refusal(&accepted), None, "{accepted}");
    }
    let gated = |expect: &str| {
        format!(
            r#"{{"name": "t", "capability": {{"source": "memory", "operation": "read"}}, "steps": [
              {{"workspace": {{"name": "a"}}}}{}{}{}]}}"#,
            r#", {"put": {"memory": "kept", "workspace": "a", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#,
            bind("g", "[1]", r#""expect": {"bound": {}}"#),
            read(expect)
        )
    };
    let denied =
        case_refusal(&gated(r#"{"outcome": "denied"}"#)).expect("a served Read is not denied");
    assert!(denied.contains("is not denied"), "{denied}");
    assert_eq!(case_refusal(&gated(r#"{"outcome": "missing"}"#)), None);
}

fn case_refusal(text: &str) -> Option<String> {
    match serde_json::from_str::<Case>(text) {
        Ok(case) => case.check().err(),
        Err(error) => Some(error.to_string()),
    }
}

#[test]
fn a_case_with_no_call_an_uncompared_empty_call_or_a_capability_of_no_source_name_is_refused() {
    let workspace = r#"{"workspace": {"name": "a"}}"#;
    let bound = bind("g", "[1]", r#""expect": {"bound": {}}"#);
    let no_call = format!(
        r#"{{"name": "t", "steps": [{workspace}, {{"put": {{"memory": "m", "workspace": "a", "category": "c",
          "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}}}]}}"#
    );
    assert!(case_refusal(&no_call).unwrap().contains("makes no call"));
    for text in [no_call.as_str(), r#"{"name": "t", "steps": []}"#] {
        let error = load_text("no-call", text).unwrap_err();
        assert!(error.reason.contains("makes no call"), "{text}: {error}");
    }
    let unnamed = format!(r#"{{"name": "", "steps": [{workspace}{bound}]}}"#);
    assert!(case_refusal(&unnamed).unwrap().contains("has no name"));
    for call in [
        format!(r#", {{"find": {{{FIND}, "name": "x", "expect": {{}}}}}}"#),
        format!(r#", {{"read": {{{READ}, "key": "unwritten", "name": "x", "expect": {{}}}}}}"#),
    ] {
        let got = refusal(&call).unwrap_or_else(|| panic!("{call} is refused"));
        assert!(got.contains("no later call compares with it"), "{got}");
    }
    let capability = |source: &str| {
        let text = format!(
            r#"{{"name": "t", "capability": {{"source": "{source}", "operation": "find"}}, "steps": [{workspace}{bound}]}}"#
        );
        case_refusal(&text)
    };
    for source in ["Memory", "", &"m".repeat(65), "de-rived"] {
        assert!(
            capability(source).unwrap().contains("is no source name"),
            "{source}"
        );
    }
    for source in ["derived", &"m".repeat(64)] {
        assert_eq!(capability(source), None, "{source}");
    }
}

#[test]
fn check_refuses_a_case_that_expects_a_word_the_contract_never_sends() {
    let bound = bind(
        "g",
        "[1]",
        r#""expect": {"refused": "unsupported_version"}"#,
    );
    let text = format!(r#"{{"name": "t", "steps": [{{"workspace": {{"name": "a"}}}}{bound}]}}"#);
    let mut case: Case = serde_json::from_str(&text).unwrap();
    assert_eq!(case.check(), Ok(()));
    let Step::Bind(call) = &mut case.steps[1] else {
        panic!("the second step is the Bind")
    };
    call.expect = BindExpect::Refused(Refusal::Unrecognized);
    assert!(case.check().unwrap_err().contains("never sends"));
}

fn load_text(name: &str, text: &str) -> Result<Vec<Case>, CaseError> {
    let dir = scratch(name);
    std::fs::write(dir.join("a.json"), text).unwrap();
    load_cases(&dir)
}

/// Each `%` marks where the test inserts an unknown member.
const EVERY_OBJECT: &str = r#"{%"name": "t", "capability": {%"source": "derived", "operation": "find"}, "steps": [
  {"workspace": {%"name": "a"}},
  {"put": {%"memory": "kept", "workspace": "a", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}},
  {"correct": {%"memory": "kept", "summary": "s2", "rationale": "r2"}},
  {"bind": {%"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
    "sources": ["memory", "derived"], "operations": ["find", "read"], "expect": {"bound": {%"version": 1}}}},
  {"store": {"behind": {%"source": "derived"}}},
  {"find": {%"gateway": "g", "query": "s", "sources": ["memory"], "limit": 5, "deadline_ms": 100,
    "expect": {%"includes": ["kept"]}}},
  {"read": {%"gateway": "g", "source": "memory", "key": {"latest": "kept"}, "deadline_ms": 100,
    "expect": {%"outcome": "content", "memory": "kept"}}},
  {"retire": {%"memory": "kept"}},
  {"close": {%"gateway": "g"}}]}"#;

#[test]
fn an_unknown_member_in_any_object_of_a_case_file_is_refused() {
    let parts: Vec<&str> = EVERY_OBJECT.split('%').collect();
    assert_eq!(parts.len(), 15, "fourteen objects");
    load_text("every-object", &parts.concat()).expect("the case loads");
    for at in 1..parts.len() {
        let mut text = parts[..at].concat();
        text.push_str(r#""zz": 0, "#);
        text.push_str(&parts[at..].concat());
        let error = load_text("every-object", &text).unwrap_err();
        assert!(error.reason.contains("unknown field `zz`"), "{at}: {error}");
    }
}

const STEPS: &str = r#"[{"workspace": {"name": "a"}},
  {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
    "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}},
  {"find": {"gateway": "g", "query": "s", "sources": ["memory"], "limit": 5, "deadline_ms": 100,
    "expect": {"sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}]}}},
  {"read": {"gateway": "g", "source": "memory", "key": "unwritten", "deadline_ms": 100,
    "expect": {"outcome": "missing"}}},
  {"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
    "sources": ["memory"], "operations": ["find"], "extra": {"user": "u"}, "expect": {"refused": "malformed_request"}}}]"#;

#[test]
fn a_case_file_in_another_form_than_its_own_or_with_a_member_twice_is_refused() {
    let base = format!(r#"{{"name": "t", "steps": {STEPS}}}"#);
    load_text("form-base", &base).expect("the case loads");
    let other_forms = [
        format!(r#"["t", null, null, {STEPS}]"#),
        base.replacen(r#""steps""#, r#""capability": null, "steps""#, 1),
        base.replacen(
            r#"{"name": "a"}"#,
            r#"{"name": "a", "existing_project": false}"#,
            1,
        ),
        base.replacen(r#"{"name": "a"}"#, r#"["a"]"#, 1),
        base.replacen(r#"{"bound": {}}"#, r#"{"bound": []}"#, 1),
        base.replacen(r#""unwritten""#, r#"{"unwritten": null}"#, 1),
        base.replacen(r#""missing""#, r#"{"missing": null}"#, 1),
    ];
    for text in other_forms {
        let error = load_text("form-other", &text).unwrap_err();
        assert!(
            error.reason.contains("by position, as an explicit default"),
            "{text}: {error}"
        );
    }
    let twice = [
        base.replacen(r#"{"user": "u"}"#, r#"{"user": "u", "user": "v"}"#, 1),
        base.replacen(
            r#""outcome": "complete""#,
            r#""outcome": "bogus", "outcome": "complete""#,
            1,
        ),
    ];
    for text in twice {
        let error = load_text("form-twice", &text).unwrap_err();
        assert!(error.reason.contains("twice"), "{text}: {error}");
    }
    let reversed = base.replacen(
        r#""outcome": "complete""#,
        r#""outcome": "complete", "outcome": "bogus""#,
        1,
    );
    assert!(load_text("form-twice", &reversed).is_err());
}
