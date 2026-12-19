//! The case format and the provider interface's request line, without a provider: which files load, which are
//! refused and why, where the crate's own cases stand, and what the crate links.

use std::path::{Path, PathBuf};

use portable_conformance::{Case, Sent, fixtures_dir, load_cases};
use portable_contract::{
    BindRequest, FindRequest, Malformed, ReadRequest, Request, decode_request,
};
use serde_json::{Map, Value};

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
        existing_project: Some(true),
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
    // The release's case files come with a later change; until then the directory may be absent.
    if dir.exists() {
        load_cases(&dir).expect("every case file under fixtures/ loads");
    }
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
fn the_suite_links_the_contract_crate_and_serde_alone() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
    assert_eq!(
        locked_dependencies(&lock, "portable-conformance"),
        ["portable-contract", "serde", "serde_json"]
    );
    assert_eq!(
        locked_dependencies(&lock, "portable-contract"),
        ["serde", "serde_json"]
    );
    // The lock file holds every edge of the package, so no table of the manifest adds one beyond these.
    let manifest =
        std::fs::read_to_string(root.join("crates/portable-conformance/Cargo.toml")).unwrap();
    let tables: Vec<&str> = manifest
        .lines()
        .filter(|line| line.starts_with('['))
        .collect();
    assert_eq!(tables, ["[package]", "[dependencies]"]);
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
    let with_project = Sent { request, extra };
    let line: Value = serde_json::from_slice(&with_project.line()).unwrap();
    assert_eq!(line["find"]["project"], "/srv/other");
    assert_eq!(
        decode_request(&with_project.line()),
        Err(Malformed {
            request_id: Some("r-1".into())
        })
    );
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

#[test]
fn check_refuses_each_case_no_answer_can_meet() {
    assert_eq!(refusal(""), None, "the base case loads");
    let read_latest = format!(
        r#", {{"read": {{{READ}, "key": {{"latest": "kept"}}, "expect": {{"outcome": "content", "memory": "kept"}}}}}}"#
    );
    assert_eq!(
        refusal(&read_latest),
        None,
        "a Read of the latest pair for content loads"
    );
    let refused = [
        (
            r#", {"put": {"memory": "m", "workspace": "z", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#,
            "\"z\" is not declared",
        ),
        (
            r#", {"retire": {"memory": "kept"}}, {"correct": {"memory": "kept", "summary": "s", "rationale": "r"}}"#,
            "is retired",
        ),
        (
            r#", {"workspace": {"name": "b", "existing_project": true}}"#,
            "needs a directory",
        ),
        (
            r#", {"workspace": {"name": "b", "directory": "x/y"}}"#,
            "not one path component",
        ),
        (
            r#", {"store": {"behind": {"source": "derived"}}}"#,
            "needs the case to name Find",
        ),
        (
            r#", {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1], "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}}"#,
            "holds a binding already",
        ),
        (
            r#", {"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1], "sources": ["memory"], "operations": ["find"], "expect": {"bound": {"version": 2}}}}"#,
            "one of the request's",
        ),
        (
            r#", {"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1], "sources": ["memory"], "operations": ["find"], "expect": {"refused": "too_busy"}}}"#,
            "is no value the contract defines",
        ),
        (
            r#", {"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1], "sources": ["memory"], "operations": ["find"], "extra": {"workspace": "b"}, "expect": {"bound": {}}}}"#,
            "is a field of the request",
        ),
    ];
    for (steps, reason) in refused {
        let got = refusal(steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(reason), "{steps}: {got}");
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
    let refused = [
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
            "no value the contract defines".into(),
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
            "corrected memory read at its first pair".into(),
        ),
        (
            read(first, r#"{"outcome": "changed", "memory": "kept"}"#),
            "corrected memory read at its first pair".into(),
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
            format!(r#", {{"workspace": {{"name": "b", "directory": "{}"}}}}"#, "d".repeat(300)),
            "at most 255 bytes".into(),
        ),
        (
            r#", {"workspace": {"name": "b", "directory": "d"}}, {"workspace": {"name": "c", "directory": "d", "unresolved": true}}"#.to_owned(),
            "both resolves and does not".into(),
        ),
        (
            r#", {"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [], "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}}"#.to_owned(),
            "exactly when its request is malformed".into(),
        ),
        (
            r#", {"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1], "sources": ["memory"], "operations": ["find"], "expect": {"refused": "malformed_request"}}}"#.to_owned(),
            "exactly when its request is malformed".into(),
        ),
    ];
    for (steps, reason) in refused {
        let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(&reason), "{steps}: {got}");
    }
}
