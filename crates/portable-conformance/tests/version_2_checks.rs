//! What the loader takes of a `reach`, an `end`, a `write` or a `capture` step and of the calls behind one. The words each may
//! be answered with are written out from the contract's text, and a case that loads with the word the scripted
//! provider answers passes there.

use std::sync::atomic::{AtomicUsize, Ordering};

use portable_conformance::{
    Case, CaseResult, DERIVED_SOURCE, Lacked, Needed, Opened, Provider, ProviderError,
    ScriptedProvider, Sent, Statement, Step, StoreState, Stored, ThroughClient, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Client, EndAnswer, EndRequest, FindAnswer, FindRequest,
    LeasedWork, Operation, ReachAnswer, ReachRequest, ReachSource, ReadAnswer, ReadRequest,
    Refusal, Request, WriteAnswer, WriteRequest, decode_request,
};
use serde_json::{Map, Value, json};

/// Every word a `reach` step can expect.
const WORDS: [&str; 9] = [
    "reached",
    "denied",
    "malformed_request",
    "already_bound",
    "unsupported_version",
    "directory_unresolved",
    "reserved_path_present",
    "daemon_unreachable",
    "daemon_busy",
];

fn bind(gateway: &str, versions: &[u32], operations: &str, expect: Value) -> Value {
    let operations: Vec<&str> = operations.split(' ').collect();
    json!({"bind": {"gateway": gateway, "workspace": "a", "principal": "p", "host_session": "s", "versions": versions,
        "sources": ["memory", "north", "south"], "operations": operations, "expect": expect}})
}

/// A `reach` on `g` of these entries, each written as `alias workspace`.
fn reach(entries: &str, word: &str) -> Value {
    let entries = entries
        .split(", ")
        .filter_map(|entry| entry.split_once(' '));
    let entries = entries.map(|(source, of)| json!({"source": source, "workspace": of}));
    let expect = match word {
        "reached" | "denied" => json!(word),
        refusal => json!({ "refused": refusal }),
    };
    json!({"reach": {"gateway": "g", "sources": entries.collect::<Vec<_>>(), "expect": expect}})
}

/// An `end` on `g` of the source, or of the binding where the text is empty.
fn end(source: &str, word: &str) -> Value {
    let expect = match word {
        "ended" | "denied" => json!(word),
        refusal => json!({ "refused": refusal }),
    };
    let mut end = json!({"end": {"gateway": "g", "expect": expect}});
    if !source.is_empty() {
        end["end"]["source"] = source.into();
    }
    end
}

/// A Find on `g` of these sources, which expects what the text holds.
fn find(sources: &str, expect: &str) -> Vec<Value> {
    let sources: Vec<&str> = sources.split(' ').collect();
    let expect: Value = serde_json::from_str(expect).expect("the expectation parses");
    vec![
        json!({"find": {"gateway": "g", "query": "delta", "sources": sources, "limit": 5, "deadline_ms": 1000, "expect": expect}}),
    ]
}

/// A Read on `g` of a memory's latest pair, which expects this word and, where the word needs one, the memory.
fn read(source: &str, memory: &str, word: &str) -> Vec<Value> {
    let mut expect = json!({ "outcome": word });
    if word == "content" {
        expect["memory"] = memory.into();
    }
    vec![
        json!({"read": {"gateway": "g", "source": source, "key": {"latest": memory}, "deadline_ms": 1000, "expect": expect}}),
    ]
}

/// The steps ahead of a row's own: none, or a Bind on `g` and what follows it.
fn ahead(of: &str) -> Vec<Value> {
    let on = |versions, operations| vec![bind("g", versions, operations, json!({"bound": {}}))];
    let mut bound = on(&[2], "find read reach");
    let map = reach("north b, south c", "reached");
    let lost = json!({"store": "unavailable"});
    match of {
        "nothing" => return Vec::new(),
        "bound" => {}
        "mapped" => bound.push(map),
        "bound, lost" => bound.push(lost),
        "mapped, lost" => bound.extend([map, lost]),
        "no word" => return on(&[2], "find read"),
        "ends" => return on(&[2], "find read reach end"),
        "ends, mapped" => return [on(&[2], "find read reach end"), vec![map]].concat(),
        "ends, version 1" => return on(&[1], "find read reach end"),
        "writes" => return on(&[2], "find read reach write"),
        "writes, mapped" => return [on(&[2], "find read reach write"), vec![map]].concat(),
        "writes, lost" => return [on(&[2], "find read reach write"), vec![lost]].concat(),
        "writes, lost, sent" => {
            return [ahead("writes, lost"), vec![write("unavailable")]].concat();
        }
        "writes, retired" => {
            let retired = json!({"retire": {"memory": "in-a"}});
            return [ahead("writes"), vec![retired]].concat();
        }
        "writes, sent" => {
            let mut put = write("written");
            put["write"]["form"] =
                json!({"put": {"content": {"category": "c", "summary": "s", "rationale": ""}}});
            put["write"]["expect"] = json!({"written": {"memory": "sent"}});
            return [ahead("writes"), vec![put]].concat();
        }
        "writes, sent in vain" => return [ahead("writes"), vec![write("missing")]].concat(),
        "writes, sent under another id" => {
            let mut steps = ahead("writes, sent");
            steps.last_mut().expect("the `put`")["write"]["write_id"] = "another-lamp".into();
            return steps;
        }
        "writes, retired by one" => {
            let mut retire = write("written");
            retire["write"]["form"]["retire"]["key"] = json!({"latest": "in-a"});
            retire["write"]["expect"] = json!({"written": {"memory": "in-a"}});
            return [ahead("writes"), vec![retire]].concat();
        }
        "writes, corrected by one" => {
            let mut steps = ahead("writes, retired by one");
            let form = &mut steps.last_mut().expect("the `retire`")["write"]["form"];
            let content = json!({"category": "DECISION", "summary": "delta", "rationale": ""});
            *form = json!({"correct": {"key": {"latest": "in-a"}, "content": content}});
            return steps;
        }
        // The `write_id` of `g`'s row spent on `h`: under another principal, in another workspace, or under `g`'s own two.
        "writes, sent by q" | "writes, sent in b" | "writes, sent on h" => {
            let mut other = bind("h", &[2], "find write", json!({"bound": {}}));
            match of {
                "writes, sent by q" => other["bind"]["principal"] = "q".into(),
                "writes, sent in b" => other["bind"]["workspace"] = "b".into(),
                _ => {}
            }
            let mut sent = ahead("writes, sent").pop().expect("the `put`");
            sent["write"]["gateway"] = "h".into();
            return [ahead("writes"), vec![other, sent]].concat();
        }
        // The same on two names of one existing project, which are one workspace identity.
        "writes, sent in p again" => {
            let mut steps = ahead("writes, sent on h");
            steps[0]["bind"]["workspace"] = "p".into();
            steps[1]["bind"]["workspace"] = "p-again".into();
            return steps;
        }
        "writes, corrected" => {
            let corrected =
                json!({"correct": {"memory": "in-a", "summary": "delta", "rationale": "again"}});
            return [ahead("writes"), vec![corrected]].concat();
        }
        "1 or 4" => return on(&[1, 4], "find end write"),
        "writes, version 1" => return on(&[1], "find read write"),
        "writes, shown" => return on(&[1, 2], "find write"),
        "writes, undecided" => return on(&[2, 4], "find write"),
        "version 1" => return on(&[1], "find read reach"),
        "undecided" => return on(&[1, 2], "find read reach"),
        "undecided, shown" => {
            let shows = bind("h", &[2], "find", json!({"bound": {}}));
            return [vec![shows], on(&[1, 2], "find read reach")].concat();
        }
        "2 of 4" => {
            let refused = bind("h", &[4], "find", json!({"refused": "unsupported_version"}));
            return [vec![refused], on(&[2, 4], "find read reach")].concat();
        }
        "version 1 of 3" => {
            let bound = json!({"bound": {"version": 1}});
            return vec![bind("g", &[1, 2, 3], "find read reach", bound)];
        }
        _ => panic!("{of:?}"),
    }
    bound
}

/// A case of the workspaces `a`, `b` and `c`, each with one memory named for it, the existing project `p` under two
/// names and one existing project whose directory does not resolve under two, and then `steps`.
fn case(steps: Vec<Value>) -> Case {
    let mut all = vec![
        json!({"workspace": {"name": "p", "directory": "p", "existing_project": true}}),
        json!({"workspace": {"name": "p-again", "directory": "p", "existing_project": true}}),
        json!({"workspace": {"name": "gone", "directory": "gone", "existing_project": true, "unresolved": true}}),
        json!({"workspace": {"name": "gone-too", "directory": "gone", "existing_project": true, "unresolved": true}}),
    ];
    for name in ["a", "b", "c"] {
        all.push(json!({"workspace": {"name": name}}));
        all.push(json!({"put": {"memory": format!("in-{name}"), "workspace": name, "category": "DECISION",
            "summary": "delta", "rationale": "one memory", "writer": "assistant", "lineage": name}}));
    }
    all.extend(steps);
    serde_json::from_value(json!({"name": "t", "steps": all})).expect("the case decodes")
}

fn passes(mut provider: ScriptedProvider, case: Case) -> bool {
    run(&mut provider, &[case], "t").passed
}

/// Each row is the steps ahead of a `reach`, its entries, and the words some build may answer it with, the scripted
/// provider's own first. The loader takes those and refuses every other.
#[test]
fn a_reach_expects_only_a_word_that_some_build_answers_it_with() {
    let free = "reached reserved_path_present daemon_busy";
    let one_memory = "malformed_request reserved_path_present daemon_busy";
    let one_project = "malformed_request daemon_busy";
    let unresolved = "directory_unresolved";
    let lost = "daemon_unreachable reserved_path_present";
    // A build that serves version 1 alone refuses the line that one of version 2 denies.
    let either = "denied malformed_request";
    let seventeen: Vec<String> = (0..17).map(|n| format!("s{n} b")).collect();
    let rows = [
        ("bound", "north b", free),
        ("bound", "north p", "reached daemon_busy"),
        ("bound", "north b, south b", one_memory),
        ("bound", "north b, south a", one_memory),
        ("bound", "north p, south p-again", one_project),
        ("bound", "north gone", unresolved),
        ("bound", "north gone, south gone-too", unresolved),
        (
            "bound",
            "north gone, south p",
            "directory_unresolved daemon_busy",
        ),
        ("bound, lost", "north gone", unresolved),
        ("bound, lost", "north b", lost),
        ("bound", "", "malformed_request"),
        ("bound", &seventeen.join(", "), "malformed_request"),
        ("bound", "memory b", "malformed_request"),
        ("bound", "host_records b", "malformed_request"),
        ("bound", "north b, north c", "malformed_request"),
        ("nothing", "North b", "malformed_request"),
        ("bound", "north b, west c", "denied"),
        ("mapped", "south c", "denied"),
        ("no word", "north b", "denied"),
        ("nothing", "north b", either),
        ("version 1", "north b", either),
    ];
    for (of, entries, words) in rows {
        let words: Vec<&str> = words.split(' ').collect();
        let mut own = Vec::new();
        for word in WORDS {
            let case = case([ahead(of), vec![reach(entries, word)]].concat());
            let loaded = case.check();
            let met = loaded.is_ok() == words.contains(&word);
            assert!(met, "{of}, {entries}, {word}: {loaded:?}");
            if loaded.is_ok() && passes(ScriptedProvider::both_versions(), case) {
                own.push(word);
            }
        }
        assert_eq!(own, words[..1], "{of}, {entries}: the provider's own word");
    }
    let refused = || vec![reach("north b", "malformed_request")];
    for standing in [ScriptedProvider::new(), ScriptedProvider::memory_only()] {
        assert!(passes(
            standing,
            case([ahead("version 1"), refused()].concat())
        ));
    }
}

/// One memory of two sources ranks equal under both, so the one place goes to the source the Find names first: a memory
/// a case names is one of `memory`.
#[test]
fn at_limit_1_a_memory_of_two_sources_stands_under_the_one_the_find_names_first() {
    let mut bind = ahead("version 1");
    bind[0]["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
    let first = |sources, expect| {
        let mut steps = find(sources, expect);
        steps[0]["find"]["limit"] = 1.into();
        steps
    };
    let own = first("memory derived", r#"{"count": 1, "includes": ["in-a"]}"#);
    let copy = first("derived memory", r#"{"count": 1, "excludes": ["in-a"]}"#);
    for provider in [ScriptedProvider::new(), ScriptedProvider::both_versions()] {
        let case = case([bind.clone(), own.clone(), copy.clone()].concat());
        assert!(passes(provider, case));
    }
}

/// `host_records` is no alias: under version 2 it takes candidates with no `reach`, where an alias of the same Find is
/// denied until a `reach` maps it, and never takes one itself. Rejects a loader, a judge or a provider that takes the name
/// for an alias, and one that ranks or cuts the two sources apart.
#[test]
fn the_host_s_own_records_stand_beside_an_alias_each_under_its_own_rule() {
    let carrying = |source: &str, limit: u32, expect: &str| {
        let mut steps = find("host_records north", expect);
        steps[0]["find"]["limit"] = limit.into();
        steps[0]["find"]["candidates"] =
            json!([{"source": source, "key": "k", "revision": 1, "fields": ["delta"]}]);
        steps
    };
    let reports = |north: &str| {
        format!(
            r#""sources": [{{"source": "host_records", "outcome": "complete", "freshness": "current"}}, {north}]"#
        )
    };
    let denied = reports(r#"{"source": "north", "outcome": "denied"}"#);
    let searched = reports(r#"{"source": "north", "outcome": "complete", "freshness": "current"}"#);
    let mut bound = ahead("bound");
    bound[0]["bind"]["sources"] = json!(["north", "host_records"]);
    let steps = [
        bound,
        carrying("host_records", 5, &format!(r#"{{"count": 1, {denied}}}"#)),
        vec![reach("north b", "reached")],
        carrying(
            "host_records",
            5,
            &format!(r#"{{"count": 2, "includes": ["in-b"], {searched}}}"#),
        ),
        // This provider sets a memory ahead of a candidate that holds as many terms.
        carrying(
            "host_records",
            1,
            &format!(r#"{{"count": 1, "includes": ["in-b"], {searched}}}"#),
        ),
        carrying("north", 5, r#"{"refused": "malformed_request"}"#),
        read("host_records", "in-b", "denied"),
    ];
    let case = case(steps.concat());
    assert_eq!(case.check(), Ok(()));
    let report = run(&mut ScriptedProvider::both_versions(), &[case], "t");
    assert!(report.passed, "{report:?}");
}

/// A host may call an alias what the build calls its derived source, which a store state then puts behind.
#[test]
fn an_alias_of_the_derived_source_s_name_answers_from_the_records() {
    let on = |gateway: &str, version| {
        let mut bind = bind(gateway, &[version], "find reach", json!({"bound": {}}));
        bind["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
        bind
    };
    let behind = json!({"store": {"behind": {"source": DERIVED_SOURCE}}});
    let correct =
        json!({"correct": {"memory": "in-b", "summary": "delta", "rationale": "corrected"}});
    let expect = r#"{"includes": ["in-b"], "sources": [{"source": "derived", "outcome": "complete", "freshness": "current"}]}"#;
    let steps = vec![
        on("h", 1),
        on("g", 2),
        reach("derived b", "reached"),
        behind,
        correct,
    ];
    let mut case = case([steps, find("derived", expect)].concat());
    case.capability = Some(derived_find());
    assert_eq!(case.check(), Ok(()));
    assert!(passes(ScriptedProvider::both_versions(), case));
}

fn derived_find() -> Needed {
    Needed {
        source: DERIVED_SOURCE.into(),
        operation: Operation::Find,
    }
}

#[test]
fn the_calls_around_a_reach_expect_only_what_the_map_of_their_binding_allows() {
    let named = |mut steps: Vec<Value>| {
        steps[0]["find"]["name"] = "f".into();
        steps
    };
    let mut other = reach("north b", "denied");
    other["reach"]["handle_of"] = "h".into();
    let unserved = bind(
        "h",
        &[2, 3],
        "find",
        json!({"refused": "unsupported_version"}),
    );
    let both = r#"{"count": 2, "includes": ["in-b", "in-c"], "excludes": ["in-a"]}"#;
    // Bind's words behind the choice of the version show that the build serves one of those offered.
    let mut gone = bind(
        "h",
        &[2],
        "find",
        json!({"refused": "directory_unresolved"}),
    );
    gone["bind"]["workspace"] = "gone".into();
    let shows = bind("h", &[2], "find", json!({"bound": {}}));
    let mut with_candidate = find("memory north", r#"{"count": 1}"#);
    with_candidate[0]["find"]["candidates"] =
        json!([{"source": "north", "key": "k", "revision": 1, "fields": ["delta"]}]);
    let searched =
        r#"{"sources": [{"source": "north", "outcome": "complete", "freshness": "current"}]}"#;
    let denied = r#"{"sources": [{"source": "north", "outcome": "denied"}]}"#;
    let in_b = r#"{"includes": ["in-b"]}"#;
    let equal = r#"{"equal_to": "f", "count": 1}"#;
    let by_alias = Some("or the alias that reaches it");
    let pooled = Some("passes the memories its pool holds");
    let shut = Some("does not allow answers denied");
    let found = |sources, expect| ("mapped", find(sources, expect));
    let joined = |sources| [named(find(sources, "{}")), find(sources, equal)].concat();
    let correct = |memory| json!({"correct": {"memory": memory, "summary": "delta", "rationale": "corrected"}});
    let across = |memory| {
        [
            named(find("memory", "{}")),
            vec![correct(memory)],
            find("memory", equal),
        ]
        .concat()
    };
    let rows = [
        (found("north south", both), None),
        (found("south", in_b), by_alias),
        (found("memory", in_b), by_alias),
        (found("north", r#"{"count": 2}"#), pooled),
        (
            found("north", r#"{"count": 1, "excludes": ["in-b"]}"#),
            pooled,
        ),
        (
            (
                "mapped",
                [find("north", denied), find("south", both)].concat(),
            ),
            by_alias,
        ),
        (
            (
                "mapped",
                [find("north", denied), find("north", in_b)].concat(),
            ),
            Some("its report is not denied"),
        ),
        (("mapped", joined("north")), Some("joins no other Find")),
        (("mapped", joined("memory")), None),
        (("mapped", across("in-b")), None),
        (("mapped", across("in-a")), pooled),
        (
            ("mapped, lost", find("north", r#"{"count": 1}"#)),
            Some("unavailable store finds no memory"),
        ),
        (
            ("mapped, lost", find("north", searched)),
            Some("behind the loss of the store"),
        ),
        (
            ("mapped, lost", read("north", "in-b", "missing")),
            Some("is not missing"),
        ),
        (("mapped, lost", read("north", "in-b", "unavailable")), None),
        (("mapped", read("north", "in-b", "content")), None),
        (("mapped", read("south", "in-b", "content")), by_alias),
        (("mapped", read("south", "in-b", "missing")), None),
        (
            ("mapped", read("north", "in-b", "missing")),
            Some("is not missing"),
        ),
        (("bound", find("north", denied)), None),
        (("bound", find("north", searched)), shut),
        (("bound", read("north", "in-b", "content")), shut),
        (
            ("bound", vec![reach("north z", "reached")]),
            Some("\"z\" is not declared"),
        ),
        (("bound", vec![other]), Some("\"h\" is not declared")),
        // The answer `reached` itself shows version 2, and a later Bind may show it for an earlier one.
        (("undecided", vec![reach("north b", "reached")]), None),
        (
            ("undecided", vec![reach("north b", "malformed_request")]),
            Some("states its version"),
        ),
        (
            ("undecided", [find("north", searched), vec![shows]].concat()),
            shut,
        ),
        (
            ("mapped", with_candidate),
            Some("lists candidates of `host_records` alone"),
        ),
        (
            ("undecided, shown", vec![reach("north b", "reached")]),
            None,
        ),
        (("undecided, shown", find("north", searched)), shut),
        (("undecided, shown", read("north", "in-b", "content")), shut),
        (("2 of 4", read("north", "in-b", "content")), shut),
        (
            (
                "nothing",
                vec![gone.clone(), reach("north b", "malformed_request")],
            ),
            Some("one set of versions"),
        ),
        (
            ("nothing", vec![reach("north b", "malformed_request"), gone]),
            Some("one set of versions"),
        ),
        (
            ("version 1 of 3", vec![reach("north b", "denied")]),
            Some("one set of versions"),
        ),
        (
            ("nothing", vec![unserved, reach("north b", "denied")]),
            Some("one set of versions"),
        ),
        (
            (
                "nothing",
                [vec![reach("north b", "malformed_request")], ahead("bound")].concat(),
            ),
            Some("one set of versions"),
        ),
    ];
    for (number, ((of, steps), refusal)) in rows.into_iter().enumerate() {
        let case = case([ahead(of), steps].concat());
        match (case.check(), refusal) {
            (Ok(()), None) => {
                let passed = passes(ScriptedProvider::both_versions(), case);
                assert!(passed, "row {number}");
            }
            (Err(reason), Some(words)) if reason.contains(words) => {}
            (loaded, _) => panic!("row {number}, {refusal:?}: {loaded:?}"),
        }
    }
}

/// Reads whose answers are equal, where a write or the loss of the store between them may part the answers: the rule
/// holds for an alias as for `memory`, and for no source that a build derives, whose copy may stand as it was.
#[test]
fn joined_reads_are_held_to_the_records_of_their_source() {
    let joined = |of: &str, one: &str, between: Value, other: &str| {
        let mut calls = [read(one, "in-b", "content"), read(other, "in-b", "content")].concat();
        calls[0]["read"]["name"] = "r".into();
        calls[0]["read"]["expect"] = json!({});
        calls[1]["read"]["expect"] = json!({"equal_to": "r"});
        calls.insert(1, between);
        let mut steps = ahead(of);
        // Without `memory`: the rule asks each Read whether its own source is allowed.
        steps[0]["bind"]["sources"] = json!(["north", "south"]);
        if of == "version 1" {
            steps[0]["bind"]["workspace"] = "b".into();
            steps[0]["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
        }
        case([steps, calls].concat()).check()
    };
    let correct =
        json!({"correct": {"memory": "in-b", "summary": "delta", "rationale": "corrected"}});
    let lost = json!({"store": "unavailable"});
    let refused = |loaded: Result<(), String>, words: &str| {
        assert!(
            loaded.as_ref().is_err_and(|reason| reason.contains(words)),
            "{loaded:?}"
        );
    };
    refused(
        joined("mapped", "north", lost, "north"),
        "to which the store is lost",
    );
    refused(
        joined("mapped", "north", correct.clone(), "north"),
        "made before a write of it",
    );
    refused(
        joined("version 1", "memory", correct.clone(), "memory"),
        "made before a write of it",
    );
    assert_eq!(
        joined("version 1", DERIVED_SOURCE, correct, "memory"),
        Ok(())
    );
}

/// A `retire` of the key no provider wrote on `g`, by a `write` of `memory`.
fn write(word: &str) -> Value {
    json!({"write": {"gateway": "g", "source": "memory", "write_id": "a-lamp", "deadline_ms": 1000,
        "form": {"retire": {"key": "unwritten"}}, "expect": expect_of(word, "")}})
}

/// What a `write` that names the memory expects, for the word it is answered with.
fn expect_of(word: &str, memory: &str) -> Value {
    match word {
        "written" | "changed" => json!({word: {"memory": memory}}),
        "missing" => json!({"missing": {}}),
        "denied" | "unavailable" => json!(word),
        refusal => json!({ "refused": refusal }),
    }
}

/// An `offer` of one part on `g`.
fn offer(expect: Value) -> Value {
    json!({"capture": {"gateway": "g", "deadline_ms": 1000,
        "form": {"offer": {"parts": [{"id": "a-kite", "by": "user", "text": "delta"}]}}, "expect": expect}})
}

/// The adapter in front of a provider carries no `reach`, so its provider is one that keeps the interface's own.
#[test]
fn each_request_of_version_2_fails_its_case_on_a_provider_that_carries_none() {
    for (call, words) in [
        (reach("north b", "denied"), "carries no `reach`"),
        (end("north", "denied"), "carries no `end`"),
        (write("denied"), "carries no `write`"),
        (offer(json!("denied")), "carries no `capture`"),
    ] {
        let mut provider = ThroughClient::new(ScriptedProvider::new(), Client::new);
        let case = case([ahead("version 1"), vec![call]].concat());
        let report = run(&mut provider, &[case], "t");
        let result = &report.cases[0].result;
        assert!(
            matches!(result, CaseResult::Fail { step: Some(11), reason } if reason.contains(words)),
            "{result:?}"
        );
    }
    // Nor does it stand in for a model, whose empty output would pass for one that left no statement.
    let work = LeasedWork {
        work_id: "w".into(),
        system: String::new(),
        prompt: String::new(),
        max_output_tokens: 1,
        lease_ms: 1,
    };
    let mut provider = ThroughClient::new(ScriptedProvider::new(), Client::new);
    assert!(provider.infer(&work, &[]).is_err());
    let lapsed = provider.lapse("w").expect_err("it leases no work");
    assert!(lapsed.0.contains("ends no lease"), "{lapsed}");
}

/// The words that the Bind states under `unsupported`, beside whether the case loads; one that loads passes on the
/// provider that lists the four.
#[test]
fn a_bind_expects_under_unsupported_only_what_a_binding_of_version_2_can_lack() {
    let lacks = |word: &str| json!({"operation": word, "reason": "needs_inference"});
    let stated = |words: &str| -> Vec<Value> { words.split_whitespace().map(lacks).collect() };
    for (versions, operations, words, loads) in [
        (&[2][..], "find capture", "capture", true),
        (&[2], "capture summarize select", "summarize capture", true),
        (&[1, 2], "capture", "capture", false),
        (&[1], "capture", "capture", false),
        (&[2], "find", "capture", false),
        (&[2], "capture infer", "capture", false),
        (&[2], "select edit", "select", false),
        (&[2], "capture", "capture capture", false),
        (&[2], "capture summarize", "capture capture", false),
        (&[2], "capture summarize", "capture", false),
        (&[2], "capture", "", false),
        (&[1, 2], "capture", "", false),
        (&[1], "capture summarize", "", true),
        (&[1, 2], "capture infer", "", true),
    ] {
        let expect = json!({"bound": {"unsupported": stated(words)}});
        // With an alias among the sources, the rule on an open version would refuse the row ahead of the one under test.
        let mut bind = bind("g", versions, operations, expect);
        bind["bind"]["sources"] = json!(["memory"]);
        let case = case(vec![bind]);
        let checked = case.check();
        let shown = format!("{versions:?}, {operations}, {words}: {checked:?}");
        assert_eq!(checked.is_ok(), loads, "{shown}");
        if let Err(reason) = checked {
            let own = [
                "states under `unsupported` each of",
                "turns on the version of its binding",
            ];
            assert!(own.iter().any(|words| reason.contains(words)), "{shown}");
        } else {
            assert!(passes(ScriptedProvider::optional_operations(), case));
        }
    }
    // The case shows the version where the Bind states none.
    let expect = json!({"bound": {"unsupported": stated("capture")}});
    let ahead = bind("h", &[2], "find", json!({"bound": {}}));
    let shown = case(vec![ahead, bind("g", &[1, 2], "capture", expect)]);
    assert!(shown.check().is_ok() && passes(ScriptedProvider::optional_operations(), shown));
    for entry in [
        json!({"operation": "capture", "reason": "later"}),
        json!({"operation": "infer", "reason": "needs_inference"}),
        json!({"operation": "capture"}),
        json!({"operation": "capture", "reason": "needs_inference", "since": 1}),
    ] {
        let expect = json!({"bound": {"unsupported": [entry]}});
        let bind = bind("g", &[2], "capture", expect);
        assert!(
            serde_json::from_value::<Step>(bind.clone()).is_err(),
            "{bind}"
        );
    }
}

/// Each row is the steps ahead of an `end`, its source, or the empty text for none, and the words some build may answer
/// it with, the scripted provider's own first. The loader takes those and refuses every other.
#[test]
fn an_end_expects_only_a_word_that_some_build_answers_it_with() {
    // A build that serves version 1 alone refuses the line that one of version 2 denies.
    let either = "denied malformed_request";
    let rows = [
        ("ends", "", "ended"),
        ("ends, mapped", "north", "ended"),
        ("ends", "north", "ended"),
        ("ends", "west", "ended"),
        ("ends", "memory", "malformed_request"),
        ("ends", "host_records", "malformed_request"),
        ("ends", "North", "malformed_request"),
        ("nothing", "memory", "malformed_request"),
        ("bound", "", "denied"),
        ("mapped", "north", "denied"),
        ("nothing", "", either),
        ("ends, version 1", "north", either),
        ("1 or 4", "north", either),
    ];
    for (of, source, words) in rows {
        let words: Vec<&str> = words.split(' ').collect();
        let mut own = Vec::new();
        for word in ["ended"].iter().chain(&WORDS[1..]) {
            let case = case([ahead(of), vec![end(source, word)]].concat());
            let loaded = case.check();
            let met = loaded.is_ok() == words.contains(word);
            assert!(met, "{of}, {source:?}, {word}: {loaded:?}");
            if loaded.is_ok() && passes(ScriptedProvider::both_versions(), case) {
                own.push(*word);
            }
        }
        assert_eq!(own, words[..1], "{of}, {source:?}: the provider's own word");
    }
    let refused = vec![end("north", "malformed_request")];
    let steps = [ahead("ends, version 1"), refused].concat();
    assert!(passes(ScriptedProvider::new(), case(steps)));
}

/// Behind an `end` of the whole binding its handle names none, so a form that the binding's version does not define is
/// `denied` there and refused ahead of it, as a provider answers it. Rejects a loader that keeps the ended binding's version.
#[test]
fn a_form_of_a_later_version_is_denied_behind_the_end_of_its_binding() {
    let refer = |expect: Value| {
        let form = json!({"refer": {"key": "k", "revision": 1, "order": 1, "fields": ["delta"]}});
        json!({"write": {"gateway": "g", "source": "host_references", "write_id": "w", "deadline_ms": 1000,
            "form": form, "expect": expect}})
    };
    let malformed = json!({"refused": "malformed_request"});
    for is_over in [false, true] {
        for (expect, loads) in [(json!("denied"), is_over), (malformed.clone(), !is_over)] {
            let bound = bind("g", &[2], "find write end", json!({"bound": {}}));
            let ended = is_over.then(|| end("", "ended"));
            let steps = [
                vec![bound],
                Vec::from_iter(ended),
                vec![refer(expect.clone())],
            ]
            .concat();
            let case = case(steps);
            assert_eq!(case.check().is_ok(), loads, "{is_over}: {expect}");
            if loads {
                let provider = ScriptedProvider::both_versions().with_write();
                assert!(passes(provider, case), "{is_over}: {expect}");
            }
        }
    }
}

/// The answer to a well-formed `end` that no binding allows shows whether the build serves version 2 or 3, and `ended` shows
/// that it does, as the answers to a `reach` do.
#[test]
fn an_end_shows_which_versions_the_build_serves() {
    let refused = json!({"refused": "unsupported_version"});
    let unserved = bind("h", &[2, 3], "find", refused);
    let open = bind("g", &[1, 2], "find read end", json!({"bound": {}}));
    for steps in [
        vec![unserved, end("north", "denied")],
        [vec![end("north", "malformed_request")], ahead("ends")].concat(),
    ] {
        let refused = case(steps).check().expect_err("no one build meets it");
        assert!(refused.contains("one set of versions"), "{refused}");
    }
    let shown = case(vec![open, end("north", "ended")]);
    assert_eq!(shown.check(), Ok(()));
    assert!(passes(ScriptedProvider::both_versions(), shown));
    // Of versions 2 and 3 a build may bind either, so no word of an `end` is known until the Bind states its version.
    let of = |bound: Value, word| {
        let mut bind = bind("g", &[2, 4], "find end", json!({ "bound": bound }));
        bind["bind"]["sources"] = json!(["memory"]);
        case(vec![bind, end("", word)]).check()
    };
    for word in ["ended", "denied"] {
        let refused = of(json!({}), word).expect_err("the version is open");
        assert!(refused.contains("the Bind states it"), "{word}: {refused}");
    }
    assert_eq!(of(json!({}), "malformed_request"), Ok(()));
    assert_eq!(of(json!({"version": 2}), "ended"), Ok(()));
    assert!(of(json!({"version": 2}), "denied").is_err());
}

/// Behind an `end` the loader holds each call to what is left of the binding: an ended alias is mapped by no `reach`, a
/// binding that a `reach` has mapped takes no second one, and an ended binding allows nothing and gives no place to
/// another Bind.
#[test]
fn the_calls_behind_an_end_expect_only_what_it_leaves_of_the_binding() {
    let north = || end("north", "ended");
    let bound = |expect| vec![bind("g", &[2], "find", expect)];
    let already = || bound(json!({"refused": "already_bound"}));
    let in_b = r#"{"includes": ["in-b"]}"#;
    let shut = Some("does not allow answers denied");
    let unmapped = Some("no answer to this `reach`");
    let rows = [
        (
            "ends, mapped",
            north(),
            find("north", in_b),
            Some("no alias reaches it"),
        ),
        (
            "ends, mapped",
            north(),
            read("north", "in-b", "missing"),
            shut,
        ),
        (
            "ends, mapped",
            north(),
            read("south", "in-c", "content"),
            None,
        ),
        ("ends", north(), vec![reach("north b", "reached")], unmapped),
        ("ends", north(), vec![reach("south c", "reached")], None),
        (
            "ends, mapped",
            north(),
            vec![reach("south c", "reached")],
            unmapped,
        ),
        ("ends, mapped", north(), already(), None),
        (
            "ends, mapped",
            end("", "ended"),
            read("memory", "in-a", "content"),
            shut,
        ),
        (
            "ends, mapped",
            end("", "ended"),
            read("south", "in-c", "denied"),
            None,
        ),
        (
            "ends",
            end("", "ended"),
            vec![reach("north b", "reached")],
            unmapped,
        ),
        (
            "ends",
            end("", "ended"),
            vec![north()],
            Some("no answer to this `end`"),
        ),
        ("ends", end("", "ended"), already(), None),
        (
            "ends",
            end("", "ended"),
            bound(json!({"bound": {}})),
            Some("holds a binding already"),
        ),
    ];
    for (number, (of, ends, behind, refusal)) in rows.into_iter().enumerate() {
        let case = case([ahead(of), vec![ends], behind].concat());
        match (case.check(), refusal) {
            (Ok(()), None) => {
                let passed = passes(ScriptedProvider::both_versions(), case);
                assert!(passed, "row {number}");
            }
            (Err(reason), Some(words)) if reason.contains(words) => {}
            (loaded, _) => panic!("row {number}, {refusal:?}: {loaded:?}"),
        }
    }
}

/// Each row is the steps ahead of a `write`, its source, its form, and the words that some build may answer it with. The
/// loader takes those and refuses every other: `denied` alone where the binding does not allow it, and never there where
/// it does. A `put` names no pair, so none of the words of a pair answers it.
#[test]
fn a_write_expects_only_a_word_that_some_build_answers_it_with() {
    let content = json!({"category": "DECISION", "summary": "delta", "rationale": ""});
    let put = json!({"put": {"content": content}});
    let correct = json!({"correct": {"key": {"latest": "in-a"}, "content": content}});
    let retire = json!({"retire": {"key": {"latest": "in-a"}}});
    let unwritten = json!({"retire": {"key": "unwritten"}});
    let of_moved = "changed";
    let of_spent = "write_id_reused";
    let sent = json!({"put": {"content": {"category": "c", "summary": "s", "rationale": ""}}});
    let correct_first = json!({"correct": {"key": {"first": "in-a"}, "content": content}});
    let later = json!({"retire": {"key": {"ahead": "in-a"}}});
    let first = json!({"retire": {"key": {"first": "in-a"}}});
    let foreign = json!({"retire": {"key": {"latest": "in-b"}}});
    let of_put = "written";
    let of_nobody = "missing";
    let of_pair = "written record_protected";
    let own = "written changed missing unavailable write_id_reused record_protected";
    let step = |source: &str, form: &Value, deadline: u32, word: &str| {
        let key = form
            .as_object()
            .and_then(|form| form.values().next()?.get("key"));
        let named = key.map_or(Some("new"), |key| {
            key.as_object()?.values().next()?.as_str()
        });
        let expect = expect_of(word, named.unwrap_or("in-a"));
        json!({"write": {"gateway": "g", "source": source, "write_id": "a-lamp", "deadline_ms": deadline,
            "form": form, "expect": expect}})
    };
    let rows = [
        ("writes", "memory", &put, 1000, of_put),
        ("writes", "memory", &correct, 1000, of_pair),
        ("writes", "memory", &retire, 1000, of_pair),
        // A Read of a key that nobody wrote answers `missing`, and so does the `write`.
        ("writes", "memory", &unwritten, 1000, of_nobody),
        ("writes", "memory", &foreign, 1000, of_nobody),
        ("writes, mapped", "memory", &foreign, 1000, of_nobody),
        ("writes, retired", "memory", &correct, 1000, of_nobody),
        ("writes", "memory", &later, 1000, of_moved),
        ("writes, sent", "memory", &put, 1000, of_spent),
        ("writes, sent", "memory", &later, 1000, of_spent),
        ("writes, sent in vain", "memory", &put, 1000, of_put),
        ("writes, sent in vain", "memory", &retire, 1000, of_pair),
        // A `write` that is `written` spends its `write_id`: one of another form, pair or content under it is refused, and
        // the same one sent again answers the first pair, which no plain step expects. `first` names the pair that `latest`
        // named ahead of the correction. One under another `write_id` is judged anew.
        ("writes, sent", "memory", &retire, 1000, of_spent),
        ("writes, sent", "memory", &unwritten, 1000, of_spent),
        ("writes, sent", "memory", &sent, 1000, ""),
        ("writes, retired by one", "memory", &retire, 1000, ""),
        ("writes, retired by one", "memory", &correct, 1000, of_spent),
        (
            "writes, corrected by one",
            "memory",
            &correct_first,
            1000,
            "",
        ),
        (
            "writes, corrected by one",
            "memory",
            &correct,
            1000,
            of_spent,
        ),
        ("writes, corrected by one", "memory", &first, 1000, of_spent),
        (
            "writes, sent under another id",
            "memory",
            &put,
            1000,
            of_put,
        ),
        // A `write_id` is spent for its principal and its workspace identity alone, on whichever gateway of theirs.
        ("writes, sent by q", "memory", &put, 1000, of_put),
        ("writes, sent in b", "memory", &put, 1000, of_put),
        ("writes, sent on h", "memory", &put, 1000, of_spent),
        ("writes, sent in p again", "memory", &put, 1000, of_spent),
        // The first pair of a memory is current until a statement corrects it: a Read of it then answers `changed`.
        ("writes", "memory", &first, 1000, of_pair),
        ("writes, corrected", "memory", &first, 1000, of_moved),
        ("writes, lost, sent", "memory", &put, 1000, ""),
        ("1 or 4", "memory", &put, 1000, "denied"),
        ("writes", "memory", &put, 0, "malformed_request"),
        ("writes, mapped", "north", &correct, 1000, "denied"),
        ("bound", "memory", &put, 1000, "denied"),
        ("writes, version 1", "memory", &put, 1000, "denied"),
        ("nothing", "memory", &correct, 1000, "denied"),
        ("writes, lost", "memory", &correct, 1000, "unavailable"),
        ("writes, lost", "north", &put, 1000, "denied"),
        // Every answer but `malformed_request` shows version 2 served, which decides a Bind that offers it beside version 1
        // and none that offers it beside a later one.
        ("writes, shown", "memory", &put, 1000, of_put),
        ("writes, undecided", "memory", &put, 1000, ""),
    ];
    for (number, (of, source, form, deadline, answers)) in rows.into_iter().enumerate() {
        for word in own.split(' ').chain(WORDS[1..].iter().copied()) {
            let mut steps = ahead(of);
            if ["writes, shown", "writes, undecided"].contains(&of) {
                steps[0]["bind"]["sources"] = json!(["memory"]);
            }
            steps.push(step(source, form, deadline, word));
            let case = case(steps);
            let loads = case.check().is_ok();
            let is_met = answers.split(' ').any(|answer| answer == word);
            assert_eq!(loads, is_met, "row {number}, {word}");
            if loads && word != "record_protected" {
                let passed = passes(ScriptedProvider::both_versions().with_write(), case);
                assert!(passed, "row {number}");
            }
        }
    }
    // A Bind is refused with no word of a `write` or a `capture`, and a `write` names a memory and a gateway that the case has.
    for word in ["write_id_reused", "record_protected", "unsupported_use"] {
        let bound = case(vec![bind("g", &[2], "find", json!({ "refused": word }))]);
        let refused = bound.check().expect_err("a Bind has no such word");
        assert!(refused.contains("no word of a `write`"), "{refused}");
    }
    let nobody = json!({"retire": {"key": {"latest": "nobody"}}});
    let mut other = step("memory", &put, 1000, "denied");
    other["write"]["handle_of"] = json!("h");
    for (named, words) in [
        (step("memory", &nobody, 1000, "denied"), "\"nobody\""),
        (other, "\"h\""),
    ] {
        let refused = case(vec![named]).check().expect_err("none declares it");
        assert!(refused.contains(words), "{refused}");
    }
}

/// A `put`, a `correct` or a `retire` of `memory` on `g`, by the pair that the reference names, which expects `expect`.
fn write_of(form: &str, key: Value, content: [&str; 2], expect: Value) -> Value {
    let [category, summary] = content;
    let content = json!({"category": category, "summary": summary, "rationale": ""});
    let members = match form {
        "put" => json!({"content": content}),
        "correct" => json!({"key": key, "content": content}),
        _ => json!({"key": key}),
    };
    static SENT: AtomicUsize = AtomicUsize::new(0);
    let write_id = format!("lamp-{}", SENT.fetch_add(1, Ordering::Relaxed));
    json!({"write": {"gateway": "g", "source": "memory", "write_id": write_id, "deadline_ms": 1000,
        "form": {form: members}, "expect": expect}})
}

/// A `write` that is to be `written` or `changed` names its memory, and neither that name nor an earlier `write` stands
/// beside a refusal.
#[test]
fn a_write_that_names_no_memory_or_names_one_beside_a_refusal_does_not_decode() {
    let decodes = |expect: Value| {
        let step = write_of("put", Value::Null, ["c", "s"], expect);
        serde_json::from_value::<Step>(step).is_ok()
    };
    for expect in [
        json!({"written": {"memory": "new"}}),
        json!({"refused": "record_protected"}),
        json!({"missing": {}}),
        json!({"missing": {"equal_to": "w"}}),
    ] {
        assert!(decodes(expect.clone()), "{expect}");
    }
    for expect in [
        json!("written"),
        json!("changed"),
        json!({"written": {}}),
        json!({"changed": {}}),
        json!({"written": {"memory": "new", "refused": "record_protected"}}),
        json!({"refused": "record_protected", "memory": "new"}),
        json!({"refused": "record_protected", "equal_to": "w"}),
    ] {
        assert!(!decodes(expect.clone()), "{expect}");
    }
}

/// The loader refuses a name that a `write` cannot give or move, and it holds each step behind a `write` that is `written`
/// to the record as that `write` left it, and no Find ahead of a `put` to the record it starts. Each row that loads passes
/// on the provider that serves a `write`.
#[test]
fn a_write_moves_the_memory_it_names_for_each_step_behind_it() {
    let text = ["DECISION", "delta"];
    let written = |memory: &str| json!({"written": {"memory": memory}});
    let missing = |earlier: &str| json!({"missing": {"equal_to": earlier}});
    let put = |memory: &str| write_of("put", Value::Null, text, written(memory));
    let correct = |key, expect| write_of("correct", key, text, expect);
    let retire = |key, expect| write_of("retire", key, text, expect);
    let latest = |memory: &str| json!({"latest": memory});
    let first = |memory: &str| json!({"first": memory});
    let corrected = |memory: &str| correct(latest(memory), written(memory));
    let nobody = || named_w(retire(json!("unwritten"), json!({"missing": {}})));
    let malformed = || {
        let mut write = nobody();
        write["write"]["deadline_ms"] = json!(0);
        write["write"]["expect"] = json!({"refused": "malformed_request"});
        write
    };
    let denied = || {
        let mut other = write("denied");
        other["write"]["source"] = "north".into();
        named_w(other)
    };
    let mut joined = read("memory", "in-a", "content");
    joined.push(joined[0].clone());
    joined[0]["read"]["name"] = "r".into();
    joined[1]["read"]["expect"] = json!({"equal_to": "r"});
    let around = |write| vec![joined[0].clone(), write, joined[1].clone()];
    let mut stale = read("memory", "in-a", "content");
    stale[0]["read"]["key"] = first("in-a");
    let summary = "Trigger: delta\nRejected strategy: retry the step\nRejection reason: it loops\nExpires at: 1000000000000";
    let lapsed = ["REJECTED_APPROACH", summary];
    let lapses = || write_of("put", Value::Null, lapsed, written("new"));
    let revives = || {
        write_of(
            "correct",
            latest("new"),
            ["DECISION", summary],
            written("new"),
        )
    };
    let lapsing = || write_of("correct", latest("in-a"), lapsed, written("in-a"));
    let finds = |memories: Value| {
        let count = memories.as_array().unwrap().len();
        let expect = json!({"count": count, "includes": memories});
        find("memory", &expect.to_string())
    };
    let then = |write: Value, behind: Vec<Value>| [vec![write], behind].concat();
    // A Find ahead of the `write`, one behind it that holds both memories, and one that equals the first and is a prefix of
    // the second, so that the first holds what the second does.
    let held_ahead = |write: Value| {
        let both = r#"{"count": 2, "includes": ["in-a", "new"]}"#;
        let joined = r#"{"equal_to": "x", "prefix_of": "all"}"#;
        let [mut x, mut all, mut short] =
            ["{}", both, joined].map(|expect| find("memory", expect).remove(0));
        x["find"]["name"] = "x".into();
        all["find"]["name"] = "all".into();
        short["find"]["limit"] = 2.into();
        vec![x, write, all, short]
    };
    let mut held_behind = held_ahead(put("new"));
    held_behind.swap(0, 1);
    let known = corrected("in-a");
    let mut again = retire(latest("in-a"), written("in-a"));
    again["write"]["write_id"] = known["write"]["write_id"].clone();
    let seeding = Some("seeding holds no pair of it");
    let rows = [
        (vec![put("in-a")], Some("\"in-a\" is declared twice")),
        (
            vec![put("new"), put("new")],
            Some("\"new\" is declared twice"),
        ),
        (
            vec![corrected("nobody")],
            Some("\"nobody\" is not declared"),
        ),
        (
            vec![retire(first("nobody"), written("nobody"))],
            Some("\"nobody\" is not declared"),
        ),
        (
            vec![correct(latest("in-a"), written("in-b"))],
            Some("another memory than \"in-b\""),
        ),
        (
            vec![retire(
                json!({"ahead": "in-a"}),
                json!({"changed": {"memory": "in-b"}}),
            )],
            Some("another memory than \"in-b\""),
        ),
        (
            vec![retire(json!("unwritten"), missing("w"))],
            Some("\"w\" is not declared"),
        ),
        (
            vec![denied(), retire(json!("unwritten"), missing("w"))],
            Some("another answer than the earlier"),
        ),
        (vec![nobody(), nobody()], Some("\"w\" is declared twice")),
        (vec![malformed(), nobody()], Some("\"w\" is declared twice")),
        (vec![nobody(), malformed()], Some("\"w\" is declared twice")),
        (
            vec![malformed(), retire(json!("unwritten"), missing("w"))],
            Some("another answer than the earlier"),
        ),
        (vec![nobody(), retire(latest("in-b"), missing("w"))], None),
        (then(put("new"), finds(json!(["in-a", "new"]))), None),
        (
            then(lapses(), finds(json!(["in-a", "new"]))),
            Some("\"new\" has expired"),
        ),
        (then(lapses(), finds(json!(["in-a"]))), None),
        (
            [vec![lapses(), revives()], finds(json!(["in-a", "new"]))].concat(),
            None,
        ),
        (then(lapsing(), finds(json!([]))), None),
        (
            then(lapsing(), finds(json!(["in-a"]))),
            Some("\"in-a\" has expired"),
        ),
        (
            vec![
                corrected("in-a"),
                retire(latest("in-a"), json!({"missing": {}})),
            ],
            Some("no answer to this `write`"),
        ),
        (then(corrected("in-a"), stale), Some("at its latest pair")),
        (around(corrected("in-a")), Some("at another revision")),
        (around(put("new")), None),
        // A `put` by a `write` starts its record at its own step, as a statement's does.
        (held_behind, None),
        (
            held_ahead(put("new")),
            Some("\"new\" is put after a Find that holds it"),
        ),
        (
            then(
                retire(latest("in-a"), written("in-a")),
                read("memory", "in-a", "content"),
            ),
            Some("is retired"),
        ),
        (
            around(retire(latest("in-a"), written("in-a"))),
            Some("is retired"),
        ),
        // A Find behind a `retire` counts no record of its memory, which the Find names by no word.
        (
            then(
                retire(latest("in-a"), written("in-a")),
                find("memory", r#"{"count": 1}"#),
            ),
            Some("count passes the memories its pool holds"),
        ),
        (
            then(
                retire(latest("in-a"), written("in-a")),
                find("memory", r#"{"count": 0}"#),
            ),
            None,
        ),
        (
            vec![known.clone(), again],
            Some("`again` alone sends the same one"),
        ),
        // Whether a `write` over a store that stands was lost would stay open.
        (
            vec![retire(latest("in-a"), json!("unavailable"))],
            Some("no answer to this `write`"),
        ),
        // A provider seeds by the pairs of its own seeding, so no statement moves what a `write` put or moved.
        (
            vec![corrected("in-a"), json!({"retire": {"memory": "in-a"}})],
            seeding,
        ),
        (
            vec![
                put("new"),
                json!({"correct": {"memory": "new", "summary": "s", "rationale": ""}}),
            ],
            seeding,
        ),
        (
            vec![
                put("new"),
                json!({"caution": {"memory": "new", "label": "outdated"}}),
            ],
            seeding,
        ),
    ];
    for (number, (steps, refusal)) in rows.into_iter().enumerate() {
        let case = case([ahead("writes"), steps].concat());
        match (case.check(), refusal) {
            (Ok(()), None) => {
                let provider = ScriptedProvider::both_versions().with_write();
                let report = run(&mut { provider }, &[case], "t");
                assert!(report.passed, "row {number}: {report:?}");
            }
            (Err(reason), Some(words)) if reason.contains(words) => {}
            (loaded, _) => panic!("row {number}, {refusal:?}: {loaded:?}"),
        }
    }
}

/// The `write` of `step` under a name, and the step that sends it again on `gateway`, which expects `expect`.
fn named_w(mut step: Value) -> Value {
    step["write"]["name"] = "w".into();
    step
}

fn again_on(gateway: &str, expect: Value) -> Value {
    json!({"write": {"gateway": gateway, "again": "w", "expect": expect}})
}

/// A step sends its own `write` or an earlier one again: `again` stands beside no other member of the first, and the refusal
/// of either form names the member at fault.
#[test]
fn a_write_step_holds_its_own_members_or_again_and_never_both() {
    let written = json!({"written": {"memory": "new"}});
    let own = write_of("put", Value::Null, ["c", "s"], written.clone());
    let again = again_on("g", written);
    let refusal = |step: Value| {
        let step = serde_json::from_value::<Step>(step);
        step.err().map(|error| error.to_string())
    };
    assert_eq!((refusal(own.clone()), refusal(again.clone())), (None, None));
    for member in "form source write_id deadline_ms name handle_of".split(' ') {
        let mut more = again.clone();
        more["write"][member] = own["write"].get(member).cloned().unwrap_or("w".into());
        let said = refusal(more).expect(member);
        assert!(
            said.contains(&format!("unknown field `{member}`")),
            "{said}"
        );
    }
    let mut neither = own;
    neither["write"].as_object_mut().unwrap().remove("form");
    let said = refusal(neither).expect("no form");
    assert!(said.contains("missing field `form`"), "{said}");
}

/// The loader takes `again` of an earlier `write` that was `written`, and for it the first answer alone where the binding is
/// of the same workspace identity and principal and allows it. The step moves no memory. Each row that loads passes on the
/// provider that serves a `write`.
#[test]
fn a_write_sent_again_is_answered_as_the_first_time_and_moves_nothing() {
    let text = ["DECISION", "delta"];
    let written = |memory: &str| json!({"written": {"memory": memory}});
    let latest = json!({"latest": "in-a"});
    let first = || named_w(write_of("put", Value::Null, text, written("new")));
    let other = || write_of("put", Value::Null, text, written("other"));
    let correct = || write_of("correct", latest.clone(), text, written("in-a"));
    let retire = || write_of("retire", latest.clone(), text, written("in-a"));
    let again = |word: &str| again_on("g", expect_of(word, "new"));
    let lost = || json!({"store": "unavailable"});
    // A Bind on `h` that lists `write`, with one member changed.
    let on_h = |member: &str, value: Value| {
        let mut bind = bind("h", &[2], "find write", json!({"bound": {}}));
        bind["bind"][member] = value;
        bind
    };
    let then_on_h = |bind: Value, word: &str| {
        let again = again_on("h", expect_of(word, "new"));
        vec![first(), bind, again]
    };
    let on_p = |workspace: &str| {
        let mut steps = then_on_h(on_h("workspace", workspace.into()), "written");
        let g = json!({"close": {"gateway": "g"}});
        let mut p = on_h("workspace", "p".into());
        p["bind"]["gateway"] = "g".into();
        steps.splice(0..0, [g, p]);
        steps
    };
    let of_a = json!({"workspace": {"name": "of-a", "directory": "a", "existing_project": true}});
    let bind = on_h("workspace", "of-a".into());
    let named_a = vec![first(), of_a, bind, again_on("h", written("new"))];
    let mut undecided = on_h("versions", json!([2, 4]));
    undecided["bind"]["sources"] = json!(["memory"]);
    let mut joined = read("memory", "in-a", "content");
    joined.push(joined[0].clone());
    joined[0]["read"]["name"] = "r".into();
    joined[1]["read"]["expect"] = json!({"equal_to": "r"});
    let in_a = || again_on("g", written("in-a"));
    let around = vec![
        named_w(correct()),
        joined[0].clone(),
        in_a(),
        joined[1].clone(),
    ];
    let later = vec![named_w(correct()), correct(), in_a(), joined[0].clone()];
    let mut nobody = write("missing");
    nobody["write"]["name"] = "nobody".into();
    let equals_it = again_on("g", json!({"missing": {"equal_to": "nobody"}}));
    let unnamed = Some("names no earlier `write` of `memory` that was written");
    let mut under_its_name = named_w(other());
    under_its_name["write"]["write_id"] = "another-write".into();
    let unmet = Some("no answer to the `write` \"w\" sent again");
    let rows = [
        (vec![first(), again("written"), again("written")], None),
        (around, None),
        (later, None),
        (
            vec![
                first(),
                json!({"delete": {"workspace": "b"}}),
                again("written"),
            ],
            None,
        ),
        (
            vec![
                first(),
                json!({"delete": {"workspace": "a"}}),
                again("written"),
            ],
            unnamed,
        ),
        (
            vec![
                first(),
                json!({"delete": {"workspace": "a"}}),
                under_its_name,
            ],
            Some("is declared twice"),
        ),
        (vec![named_w(retire()), in_a()], None),
        (vec![again("written"), first()], unnamed),
        (
            vec![
                named_w(write("missing")),
                again_on("g", json!({"missing": {}})),
            ],
            unnamed,
        ),
        (
            vec![first(), other(), again_on("g", written("other"))],
            unmet,
        ),
        (vec![first(), again("changed")], unmet),
        (vec![first(), again("missing")], unmet),
        (vec![first(), nobody, equals_it], unmet),
        (vec![first(), again("denied")], unmet),
        (vec![first(), again("unavailable")], unmet),
        (vec![first(), again("write_id_reused")], unmet),
        (then_on_h(on_h("host_session", "t".into()), "written"), None),
        (then_on_h(on_h("principal", "q".into()), "written"), unmet),
        (then_on_h(on_h("workspace", "b".into()), "written"), unmet),
        (
            then_on_h(on_h("operations", json!(["find"])), "denied"),
            None,
        ),
        (
            then_on_h(on_h("operations", json!(["find"])), "written"),
            unmet,
        ),
        // Two names of one existing project are one workspace identity.
        (on_p("p-again"), None),
        (on_p("a"), unmet),
        (named_a, unmet),
        (
            then_on_h(undecided, "written"),
            Some("turns on the version of its binding"),
        ),
        (vec![first(), lost(), again("unavailable")], None),
        (vec![first(), lost(), again("written")], unmet),
        (
            vec![first(), lost(), again("unavailable"), again("unavailable")],
            Some("gives this call no answer"),
        ),
    ];
    for (number, (steps, refusal)) in rows.into_iter().enumerate() {
        let case = case([ahead("writes"), steps].concat());
        match (case.check(), refusal) {
            (Ok(()), None) => {
                let passed = passes(ScriptedProvider::both_versions().with_write(), case);
                assert!(passed, "row {number}");
            }
            (Err(reason), Some(words)) if reason.contains(words) => {}
            (loaded, _) => panic!("row {number}, {refusal:?}: {loaded:?}"),
        }
    }
}

/// A `write` of a category of white space alone is `written` under version 2, and sent again on a binding of version 3 it is
/// malformed, as each such `write` is there. Rejects a loader that asks for the first answer.
#[test]
fn a_write_sent_again_is_held_to_the_version_of_its_new_binding() {
    let of = |category: &str, version: u32, expect: Value| {
        let written = json!({"written": {"memory": "new"}});
        let first = named_w(write_of("put", Value::Null, [category, "delta"], written));
        let mut later = bind("h", &[version], "find write", json!({"bound": {}}));
        later["bind"]["sources"] = json!(["memory"]);
        case([ahead("writes"), vec![first, later, again_on("h", expect)]].concat())
    };
    let written = || json!({"written": {"memory": "new"}});
    let refused = || json!({"refused": "malformed_request"});
    for (category, version, expect, loads) in [
        (" ", 2, written(), true),
        (" ", 2, refused(), false),
        (" ", 3, refused(), true),
        (" ", 3, written(), false),
        ("c", 3, written(), true),
        ("c", 3, refused(), false),
    ] {
        let case = of(category, version, expect);
        let checked = case.check();
        assert_eq!(
            checked.is_ok(),
            loads,
            "{category:?} at {version}: {checked:?}"
        );
        let passed = loads && passes(ScriptedProvider::both_versions().with_write(), case);
        assert_eq!(passed, loads, "{category:?} at {version}");
    }
}

/// A provider that serves versions 1 and 3 and not 2, as the contract allows one to, and the versions that its refusals list.
struct WithoutVersion2(ScriptedProvider, &'static [u32]);

impl Provider for WithoutVersion2 {
    fn build_identity(&self) -> String {
        self.0.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.0.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.0.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.0.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let mut told = sent.clone();
        if told.request.versions != [2] {
            told.request.versions.retain(|version| *version != 2);
            return self.0.bind(gateway, &told);
        }
        let (refusal, versions) = (Refusal::UnsupportedVersion, Some(self.1.to_vec()));
        Ok(BindAnswer {
            request_id: Some(sent.request.request_id.clone()),
            body: BindBody::Refused { refusal, versions },
        })
    }

    fn reach(
        &mut self,
        gateway: &str,
        sent: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        self.0.reach(gateway, sent)
    }

    fn end(&mut self, gateway: &str, sent: &Sent<EndRequest>) -> Result<EndAnswer, ProviderError> {
        self.0.end(gateway, sent)
    }

    fn write(
        &mut self,
        gateway: &str,
        sent: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        self.0.write(gateway, sent)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.0.find(gateway, sent)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.0.read(gateway, sent)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.0.close(gateway)
    }
}

/// A build may serve version 3 and not 2: the answer to a `reach`, an `end` or a `write` shows one of the two, and the
/// binding's own version where the binding allows it. So such a build passes a case that says it, and a case of version 2 is
/// not served on it and does not fail. Rejects a loader and a suite that lay each such answer to version 2.
#[test]
fn a_build_of_versions_1_and_3_fails_no_case_for_want_of_version_2() {
    let unserved = || bind("v", &[2], "find", json!({"refused": "unsupported_version"}));
    let on = |gateway: &str, version: u32| {
        bind(
            gateway,
            &[version],
            "find read reach end write",
            json!({"bound": {}}),
        )
    };
    let listing = |lists| WithoutVersion2(ScriptedProvider::both_versions().with_write(), lists);
    let without = || listing(&[1, 3]);
    let result = |case: Case| run(&mut without(), &[case], "t");
    let sent = || {
        vec![
            reach("north b", "reached"),
            write("missing"),
            end("north", "ended"),
            end("", "ended"),
        ]
    };
    let mut on_none = reach("north b", "denied");
    on_none["reach"]["gateway"] = json!("none");
    for steps in [
        [vec![unserved(), on("g", 3)], sent()].concat(),
        [vec![on("g", 3)], sent(), vec![unserved()]].concat(),
        vec![on_none.clone(), unserved()],
    ] {
        let case = case(steps);
        assert_eq!(case.check(), Ok(()));
        let report = result(case);
        assert!(report.passed, "{report:?}");
    }
    // A list of version 1 alone goes with no answer but `malformed_request`, ahead of it or behind it.
    for steps in [
        vec![on_none.clone(), unserved()],
        vec![unserved(), on_none.clone()],
    ] {
        let report = run(&mut listing(&[1]), &[case(steps)], "t");
        let result = &report.cases[0].result;
        let words = "both served and not served";
        assert!(
            matches!(result, CaseResult::Fail { step: Some(11), reason } if reason.contains(words)),
            "{result:?}"
        );
    }
    // Behind an answer that shows no version by itself, the refusal tells which the build lacks.
    let of_version_2 = case([vec![on_none, on("g", 2)], sent()].concat());
    let report = result(of_version_2);
    assert_eq!(report.not_served.len(), 1, "{report:?}");
    // No build passes a case that shows both of them unserved, or a binding of the one that is.
    let neither = bind(
        "v",
        &[2, 3],
        "find",
        json!({"refused": "unsupported_version"}),
    );
    let mut denied = end("north", "denied");
    denied["end"]["gateway"] = json!("none");
    let offered = bind("g", &[1, 2], "find read end", json!({"bound": {}}));
    for steps in [
        vec![neither, denied],
        vec![unserved(), offered, end("north", "ended")],
    ] {
        let refused = case(steps).check().expect_err("no one build meets it");
        assert!(refused.contains("one set of versions"), "{refused}");
    }
}

/// Bind answers list what the build serves by version, and a case that needs a source which the contract does not name
/// cannot have a first Bind that may be of version 2.
#[test]
fn the_bind_answers_of_two_versions_may_list_other_capabilities() {
    let on = |gateway: &str, versions: &[u32]| {
        let mut bind = bind(gateway, versions, "find", json!({"bound": {}}));
        bind["bind"]["sources"] = json!(["memory"]);
        bind
    };
    let needing = |steps| {
        let mut case = case(steps);
        case.capability = Some(derived_find());
        case
    };
    let three = case(vec![on("g", &[1]), on("h", &[2]), on("k", &[1])]);
    assert!(passes(ScriptedProvider::both_versions(), three));
    let mut open = on("g", &[1, 2]);
    open["bind"]["sources"] = json!(["memory", "host_records"]);
    assert_eq!(case(vec![open]).check(), Ok(()));
    for first in [&[2][..], &[1, 2]] {
        let loaded = needing(vec![on("g", first), on("k", &[1])]).check();
        let refused = loaded.expect_err("version 2 lists no derived source");
        assert!(
            refused.contains("first accepted Bind may be of version 2"),
            "{refused}"
        );
    }
    let refused = reach("north b", "malformed_request");
    let version_1_alone = needing(vec![on("g", &[1, 2]), refused]);
    assert!(passes(ScriptedProvider::new(), version_1_alone));
}

/// The most entries a `reach` holds, on a Bind that lists as many aliases and not `memory`.
#[test]
fn a_reach_of_sixteen_entries_maps_each() {
    let names: Vec<String> = (0..16).map(|n| format!("s{n}")).collect();
    let mut steps = Vec::new();
    for name in &names {
        steps.push(json!({"workspace": {"name": name}}));
        steps.push(json!({"put": {"memory": format!("of-{name}"), "workspace": name, "category": "DECISION",
            "summary": "delta", "rationale": "one of sixteen", "writer": "assistant", "lineage": name}}));
    }
    let mut bind = ahead("bound");
    bind[0]["bind"]["sources"] = json!(names);
    let entries: Vec<String> = names.iter().map(|name| format!("{name} {name}")).collect();
    let memories: Vec<String> = names.iter().map(|name| format!("of-{name}")).collect();
    let mut all = find(
        &names.join(" "),
        &json!({"count": 16, "includes": memories}).to_string(),
    );
    all[0]["find"]["limit"] = 16.into();
    let map = vec![reach(&entries.join(", "), "reached")];
    let last = read("s15", "of-s15", "content");
    let case = case([steps, bind, map, all, last].concat());
    assert_eq!(case.check(), Ok(()));
    assert!(passes(ScriptedProvider::both_versions(), case));
}

/// A `reach` step and each of its entries are closed, and a `reach` line holds the extra members of its request, none
/// of which may share a name with a field.
#[test]
fn a_reach_step_is_closed_and_its_line_holds_each_extra_member() {
    let step = reach("north b", "reached");
    assert!(serde_json::from_value::<Step>(step.clone()).is_ok());
    for place in ["/reach", "/reach/sources/0"] {
        let mut open = step.clone();
        open.pointer_mut(place).expect("the object")["extra"] = json!({});
        assert!(serde_json::from_value::<Step>(open).is_err(), "{place}");
    }
    let line = |member: &str| {
        let entry = ReachSource {
            source: "north".into(),
            workspace: "b".into(),
            directory: None,
            existing_project: false,
        };
        let request = ReachRequest {
            request_id: "r".into(),
            handle: "h".into(),
            sources: vec![entry],
        };
        let extra = Map::from_iter([(member.to_owned(), json!(1))]);
        std::panic::catch_unwind(|| Sent { request, extra }.line())
    };
    let held: Value =
        serde_json::from_slice(&line("free").expect("a free member")).expect("a line");
    let sources = json!([{"source": "north", "workspace": "b"}]);
    assert_eq!(
        held,
        json!({"reach": {"request_id": "r", "handle": "h", "sources": sources, "free": 1}})
    );
    for member in ["request_id", "handle", "sources"] {
        assert!(line(member).is_err(), "{member}");
    }
}

/// An `end` step takes no member that the format does not define, a misspelled `source` among them, which would end the
/// binding in the place of one alias. Its `handle_of` names a gateway that a Bind bound. Its line carries each extra member
/// and none that the contract defines.
#[test]
fn an_end_step_is_closed_and_its_line_holds_each_extra_member() {
    let step = end("north", "ended");
    assert!(serde_json::from_value::<Step>(step.clone()).is_ok());
    let mut misspelled = end("", "ended");
    misspelled["end"]["sources"] = json!("north");
    assert!(serde_json::from_value::<Step>(misspelled).is_err());
    let mut other = end("", "denied");
    other["end"]["handle_of"] = json!("h");
    let refused = case([ahead("ends"), vec![other]].concat()).check();
    let refused = refused.expect_err("no gateway `h` is bound");
    assert!(refused.contains("\"h\""), "{refused}");
    let line = |member: &str| {
        let request = EndRequest {
            request_id: "r".into(),
            handle: "h".into(),
            source: Some("north".into()),
        };
        let extra = Map::from_iter([(member.to_owned(), json!(1))]);
        std::panic::catch_unwind(|| Sent { request, extra }.line())
    };
    let held: Value =
        serde_json::from_slice(&line("free").expect("a free member")).expect("a line");
    assert_eq!(
        held,
        json!({"end": {"request_id": "r", "handle": "h", "source": "north", "free": 1}})
    );
    for member in ["request_id", "handle", "source"] {
        assert!(line(member).is_err(), "{member}");
    }
}

#[test]
fn a_write_step_is_closed_and_its_line_holds_each_extra_member() {
    let content = json!({"category": "c", "summary": "s", "rationale": ""});
    let forms = [
        json!({"put": {"content": content}}),
        json!({"correct": {"key": "unwritten", "content": content}}),
        json!({"retire": {"key": "unwritten"}}),
    ];
    for form in &forms {
        let mut step = write("denied");
        step["write"]["form"] = form.clone();
        let is_step = |step: &Value| serde_json::from_value::<Step>(step.clone()).is_ok();
        assert!(is_step(&step), "{step}");
        let word = form.as_object().unwrap().keys().next().unwrap();
        let own = format!("/write/form/{word}");
        for place in ["/write", "/write/form", &own, &format!("{own}/content")] {
            let mut open = step.clone();
            if let Some(object) = open.pointer_mut(place) {
                object["free"] = json!({});
                assert!(!is_step(&open), "{open}");
            }
        }
    }
    let line = |member: &str| {
        let line = br#"{"write":{"request_id":"r","handle":"h","source":"memory","write_id":"w","deadline_ms":9,"retire":{"key":"k","revision":0}}}"#;
        let Ok(Request::Write(request)) = decode_request(line) else {
            panic!("a `write` decodes");
        };
        let extra = Map::from_iter([(member.to_owned(), json!(1))]);
        std::panic::catch_unwind(|| Sent { request, extra }.line())
    };
    let held: Value = serde_json::from_slice(&line("free").expect("a free member")).unwrap();
    assert_eq!(held["write"]["free"], 1);
    let members = "request_id handle source write_id deadline_ms put correct retire";
    for member in members.split(' ') {
        assert!(line(member).is_err(), "{member}");
    }
}

/// A `lapse` stands where the store does and no gateway is bound, and names the one piece of the case whose lease stands.
/// Rejects a loader that takes one beside a bound gateway or behind the loss of the store, one of a piece that no `work` named
/// or whose lease has ended, and one beside another lease, of a named piece or not, which a real build ends with it.
#[test]
fn a_lapse_ends_the_one_lease_that_stands_where_no_gateway_is_bound() {
    let on = |gateway: &str, form: Value, word: &str| json!({"capture": {"gateway": gateway, "deadline_ms": 1000, "form": form, "expect": word}});
    let bound = |gateway: &str, workspace: &str| {
        let mut bind = bind(gateway, &[2], "capture infer", json!({"bound": {}}));
        bind["bind"]["workspace"] = json!(workspace);
        bind["bind"]["sources"] = json!(["memory"]);
        bind
    };
    let offered = |gateway: &str| {
        let mut offer = offer(json!("accepted"));
        offer["capture"]["gateway"] = json!(gateway);
        offer
    };
    let work = |gateway: &str, piece: &str| on(gateway, json!({"work": {"piece": piece}}), "work");
    let close = |gateway: &str| json!({"close": {"gateway": gateway}});
    let lapse = |piece: &str| json!({"lapse": {"piece": piece}});
    let lost = json!({"store": "unavailable"});
    let first = [bound("g", "a"), offered("g"), work("g", "kite")];
    let of_b = [bound("h", "b"), offered("h"), work("h", "lamp"), close("h")];
    let result = on("g", json!({"result": {"piece": "kite"}}), "taken");
    let mut unnamed = of_b.clone();
    unnamed[2] = on("h", json!({"work": {}}), "work");
    let beside = [&unnamed[..], &[close("g"), lapse("kite")]].concat();
    let mut restarted = beside.clone();
    restarted[5] = json!({"store": "restarted"});
    restarted.extend([
        bound("g", "a"),
        work("g", "again"),
        close("g"),
        lapse("again"),
    ]);
    let rows = [
        (beside, "is not it"),
        (restarted, ""),
        (vec![close("g"), lapse("kite")], ""),
        (
            [&of_b[..], &[result.clone(), close("g"), lapse("lamp")]].concat(),
            "",
        ),
        (vec![lapse("kite")], "closes each bound gateway"),
        (vec![close("g"), lost, lapse("kite")], "loss of the store"),
        (vec![close("g"), lapse("lamp")], "is not it"),
        (vec![result, close("g"), lapse("kite")], "is not it"),
        (vec![close("g"), lapse("kite"), lapse("kite")], "is not it"),
        (
            [&of_b[..], &[close("g"), lapse("kite")]].concat(),
            "is not it",
        ),
    ];
    for (number, (steps, said)) in rows.into_iter().enumerate() {
        let case = case([&first[..], &steps].concat());
        match case.check() {
            Ok(()) => {
                let passed = passes(ScriptedProvider::optional_operations(), case);
                assert!(said.is_empty() && passed, "row {number}");
            }
            Err(reason) => assert!(
                !said.is_empty() && reason.contains(said),
                "row {number}: {reason}"
            ),
        }
    }
}

/// What an `offer` may expect follows from its binding and the sources of its parts alone, behind the loss of the store
/// too: an alias, or a source that Bind did not list, is `denied`, and else `host_records` or, under version 3,
/// `host_references` is refused, which is an alias under version 2.
/// Each case that loads passes on the scripted provider, and a build that lists no such source is not served the one that
/// expects the refusal.
#[test]
fn an_offer_expects_the_word_that_the_sources_of_its_parts_decide() {
    let refused = json!({"refused": "unsupported_use"});
    let malformed = json!({"refused": "malformed_request"});
    let lost = json!({"store": "unavailable"});
    let [accepted, denied, unavailable] = ["accepted", "denied", "unavailable"].map(Value::from);
    let every = "memory host_records north host_references";
    let rows = [
        (every, "capture infer", "", false, &accepted),
        (every, "capture infer", "memory", false, &accepted),
        (every, "capture infer", "memory", true, &unavailable),
        (every, "capture infer", "host_records", false, &refused),
        (every, "capture infer", "host_records", true, &refused),
        (every, "capture infer", "host_references", false, &refused),
        (every, "capture infer", "host_references", true, &refused),
        (
            every,
            "capture infer",
            "host_references north",
            false,
            &denied,
        ),
        ("memory", "capture infer", "host_references", false, &denied),
        (
            every,
            "capture infer",
            "memory host_records",
            false,
            &refused,
        ),
        (every, "capture infer", "north", false, &denied),
        (every, "capture infer", "north", true, &denied),
        (every, "capture infer", "host_records north", false, &denied),
        (every, "capture infer", "north host_records", false, &denied),
        (every, "capture infer", "south", false, &denied),
        ("memory", "capture infer", "host_records", false, &denied),
        (every, "infer", "host_records", false, &denied),
    ];
    let of = |version: u32| rows.into_iter().map(move |row| (version, row));
    for (version, (listed, words, sources, is_lost, answer)) in of(2).chain(of(3)) {
        // Version 2 defines no `source` of a part, whatever it names and whatever the binding allows.
        let holds_source = version == 2 && !sources.is_empty();
        let answer = if holds_source { &malformed } else { answer };
        for word in [&accepted, &denied, &refused, &unavailable, &malformed] {
            let mut bind = bind("g", &[version], words, json!({"bound": {}}));
            bind["bind"]["sources"] = listed.split(' ').collect();
            let mut offer = offer(word.clone());
            let named = sources.split(' ').enumerate().map(|(n, source)| {
                let mut part = json!({"id": n.to_string(), "by": "user", "text": "t"});
                if !source.is_empty() {
                    part["source"] = json!(source);
                }
                part
            });
            offer["capture"]["form"]["offer"]["parts"] = named.collect();
            let lost = is_lost.then(|| lost.clone());
            let case = case([vec![bind], Vec::from_iter(lost), vec![offer]].concat());
            let at = format!("{version}: {listed}, {words}, {sources}, {is_lost}, {word}");
            // Ahead of the loss `unavailable` loads wherever the word turns on the store.
            let is_open = *word == unavailable && *answer == accepted;
            assert_eq!(case.check().is_ok(), word == answer || is_open, "{at}");
            if word != answer {
                continue;
            }
            let provider = ScriptedProvider::optional_operations().with_write();
            assert!(passes(provider, case.clone()), "{at}");
            if *word == refused {
                let mut without = ScriptedProvider::memory_only()
                    .with_capture()
                    .with_version_3();
                let report = run(&mut without, &[case], "without");
                let source = sources.split(' ').find(|source| *source != "memory");
                let source = source.expect("one is refused").to_owned();
                let operation = Operation::Find;
                let capability = Lacked::Capability(Needed { source, operation });
                assert_eq!(
                    report.cases[0].result,
                    CaseResult::NotServed { capability },
                    "{at}"
                );
            }
        }
    }
}

/// A `capture` step takes no member that it does not know, but for one inside a part, which goes on the line as written.
#[test]
fn a_capture_step_is_closed_but_for_its_parts() {
    let is_step = |step: &Value| serde_json::from_value::<Step>(step.clone()).is_ok();
    let of = |form: Value| {
        let mut step = offer(json!("denied"));
        step["capture"]["form"] = form;
        step
    };
    let entry = json!({"id": "a-kite", "quote": "delta", "speaker": "user"});
    let result = of(json!({"result": {"piece": "kite", "answer": [entry]}}));
    for (mut step, place, stands) in [
        (offer(json!("denied")), "/capture", false),
        (offer(json!("denied")), "/capture/form", false),
        (offer(json!("denied")), "/capture/form/offer", false),
        (offer(json!("denied")), "/capture/form/offer/parts/0", true),
        (of(json!({"work": {}})), "/capture/form/work", false),
        (result.clone(), "/capture/form/result", false),
        (result, "/capture/form/result/answer/0", false),
    ] {
        assert!(is_step(&step), "{step}");
        step.pointer_mut(place).expect("an object")["free"] = json!({});
        assert_eq!(is_step(&step), stands, "{step}");
    }
}

/// `host_records` is the contract's own source under version 2 too: a build lists it there, a Find asks it beside an
/// alias and carries its candidates, and a case may need it of a Bind of version 2.
#[test]
fn a_find_of_version_2_carries_the_host_s_records_beside_an_alias() {
    let mut bind = bind("g", &[2], "find reach", json!({"bound": {}}));
    bind["bind"]["sources"] = json!(["memory", "host_records", "north"]);
    let mut asks = find(
        "north host_records",
        r#"{"count": 2, "includes": ["in-b"], "sources": [
            {"source": "north", "outcome": "complete", "freshness": "current"},
            {"source": "host_records", "outcome": "complete", "freshness": "current"}]}"#,
    );
    asks[0]["find"]["candidates"] =
        json!([{"source": "host_records", "key": "k", "revision": 1, "fields": ["delta"]}]);
    let mut case = case([vec![bind, reach("north b", "reached")], asks].concat());
    case.capability = Some(Needed {
        source: "host_records".into(),
        operation: Operation::Find,
    });
    assert!(passes(ScriptedProvider::both_versions(), case));
}

/// Four gateways hold the pinned build's connections, and an `end` of a binding gives one back: a fifth Bind loads behind
/// it, and a sixth does not. One of an alias gives none back.
#[test]
fn a_gateway_whose_binding_an_end_has_ended_takes_no_place_among_the_bound() {
    let bound = |gateway| bind(gateway, &[2], "find end", json!({"bound": {}}));
    let four = ["g", "h", "i", "j"].map(bound).to_vec();
    let ended = |source| [four.clone(), vec![end(source, "ended"), bound("k")]].concat();
    let case_of = |steps| case(steps).check();
    assert_eq!(case_of(ended("")), Ok(()));
    let sixth = [ended(""), vec![bound("l")]].concat();
    for steps in [ended("north"), sixth] {
        let refused = case_of(steps).expect_err("five gateways stand bound");
        assert!(refused.contains("bound at once"), "{refused}");
    }
}

/// Behind the loss of the store a gateway that a call reached may have ended, and then answers no `end`, and no second
/// Bind. The loader takes an `end`, and a Bind on a gateway whose Bind listed `end`, there as its gateway's first call alone.
#[test]
fn an_end_behind_the_loss_of_the_store_is_its_gateway_s_first_call() {
    let bound = || bind("g", &[2], "find", json!({"refused": "already_bound"}));
    let lost = || json!({"store": "unavailable"});
    let mut malformed = write("denied");
    malformed["write"]["deadline_ms"] = json!(0);
    malformed["write"]["expect"] = json!({"refused": "malformed_request"});
    let shut = r#"{"count": 0, "sources": [{"source": "north", "outcome": "denied"}]}"#;
    let rows = [
        (vec![lost(), end("north", "ended")], true),
        (
            [
                vec![lost()],
                find("north", shut),
                vec![end("north", "ended")],
            ]
            .concat(),
            false,
        ),
        (vec![lost(), end("north", "ended"), end("", "ended")], false),
        (vec![lost(), end("", "ended"), bound()], false),
        (vec![end("", "ended"), lost(), end("", "denied")], true),
        (vec![end("", "ended"), lost(), bound()], true),
        (vec![lost(), end("north", "ended"), bound()], false),
        (vec![lost(), bound()], true),
        (vec![lost(), write("denied")], true),
        (vec![lost(), write("denied"), write("denied")], true),
        (vec![lost(), malformed.clone(), write("denied")], true),
        (vec![lost(), end("north", "ended"), write("denied")], false),
        // A close gives the name to another gateway, which is unbound.
        (
            vec![
                lost(),
                end("", "ended"),
                json!({"close": {"gateway": "g"}}),
                end("", "denied"),
            ],
            true,
        ),
    ];
    for (number, (steps, loads)) in rows.into_iter().enumerate() {
        let case = case([ahead("ends"), steps].concat());
        match case.check() {
            Ok(()) => assert!(
                loads && passes(ScriptedProvider::both_versions(), case),
                "row {number}"
            ),
            Err(reason) => assert!(
                !loads && reason.contains("gives this call no answer"),
                "row {number}: {reason}"
            ),
        }
    }
}

/// A `work` and a `result` take the words of their own form alone. Each row is the steps between a Bind and the last step,
/// that step's form, and the words it may expect: a `result` is `taken` exactly where the lease of the piece it names stands
/// for its binding's three names. Each case that loads passes on the scripted provider, but one that expects
/// `unavailable` of a store that stands.
#[test]
fn a_work_and_a_result_expect_only_a_word_that_some_build_answers_them_with() {
    let words = "find capture infer";
    let bound = |gateway: &str, session: &str, principal: &str| {
        let mut bind = bind(gateway, &[2], words, json!({"bound": {}}));
        bind["bind"]["sources"] = json!(["memory"]);
        bind["bind"]["host_session"] = json!(session);
        bind["bind"]["principal"] = json!(principal);
        bind
    };
    let on = |gateway: &str, form: &Value, word: &str| json!({"capture": {"gateway": gateway, "deadline_ms": 1000, "form": form, "expect": word}});
    let (work, named) = (json!({"work": {}}), json!({"work": {"piece": "kite"}}));
    let result = json!({"result": {"piece": "kite"}});
    let quote = json!([{"id": "a-kite", "quote": "delta", "speaker": "user"}]);
    let quoting = json!({"result": {"piece": "kite", "answer": quote}});
    let leased = [offer(json!("accepted")), on("g", &named, "work")];
    let and = |steps: &[Value]| [&leased[..], steps].concat();
    let close = json!({"close": {"gateway": "g"}});
    let restarted = [close.clone(), json!({"store": "restarted"})];
    let restarted = [&restarted[..], &[bound("g", "s", "p")]].concat();
    let lapsed = [
        close.clone(),
        json!({"lapse": {"piece": "kite"}}),
        bound("g", "s", "p"),
    ];
    let refusing = json!({"result": {"piece": "kite", "outcome": "refused"}});
    let lost = json!({"store": "unavailable"});
    let rows = [
        (vec![], "g", &work, "idle unavailable"),
        (leased[..1].to_vec(), "g", &named, "work unavailable"),
        (leased.to_vec(), "g", &result, "taken unavailable"),
        (leased.to_vec(), "g", &quoting, "taken unavailable"),
        (
            leased.to_vec(),
            "g",
            &json!({"result": {}}),
            "expired unavailable",
        ),
        (
            and(&[on("g", &result, "taken")]),
            "g",
            &result,
            "expired unavailable",
        ),
        (and(&restarted), "g", &result, "expired unavailable"),
        (and(&lapsed), "g", &result, "expired unavailable"),
        (leased.to_vec(), "g", &refusing, "taken unavailable"),
        (and(&lapsed), "g", &refusing, "expired unavailable"),
        (
            leased.to_vec(),
            "g",
            &json!({"result": {"outcome": "failed"}}),
            "expired unavailable",
        ),
        // A `result` hands back an outcome or an output.
        (
            leased.to_vec(),
            "g",
            &json!({"result": {"piece": "kite", "outcome": "failed", "answer": quote}}),
            "",
        ),
        (
            and(&[close, bound("h", "s", "p")]),
            "h",
            &result,
            "taken unavailable",
        ),
        (
            and(&[bound("h", "t", "p")]),
            "h",
            &result,
            "expired unavailable",
        ),
        (
            and(&[bound("h", "s", "q")]),
            "h",
            &result,
            "expired unavailable",
        ),
        (
            and(&[bind("h", &[2], "find", json!({"bound": {}}))]),
            "h",
            &result,
            "denied",
        ),
        (
            and(std::slice::from_ref(&lost)),
            "g",
            &result,
            "unavailable",
        ),
        // A piece is named once, by a `work` that is answered one, and ahead of the `result` that names it.
        (leased.to_vec(), "g", &named, ""),
        (vec![], "g", &result, ""),
        (vec![], "g", &json!({"result": {"answer": quote}}), ""),
    ];
    for (number, (steps, gateway, form, answers)) in rows.into_iter().enumerate() {
        for word in [
            "accepted",
            "idle",
            "work",
            "taken",
            "expired",
            "denied",
            "unavailable",
        ] {
            // A `work` that names no piece may be answered one, which this store has none of.
            if form == &work && word == "work" {
                continue;
            }
            let last = on(gateway, form, word);
            let case = case([vec![bound("g", "s", "p")], steps.clone(), vec![last]].concat());
            let is_met = answers.split(' ').any(|answer| answer == word);
            let loaded = case.check();
            assert_eq!(loaded.is_ok(), is_met, "row {number}, {word}: {loaded:?}");
            if is_met && (word != "unavailable" || steps.contains(&lost)) {
                let passed = passes(ScriptedProvider::optional_operations(), case);
                assert!(passed, "row {number}, {word}");
            }
        }
    }
}

/// `user_stated` counts results of a Find of `memory` alone on a binding of version 2 that allows Read, and no more than
/// the answer can hold. A Find that states it is held to no count of the memories that the case put. Rejects a loader that
/// takes one where the Find finds nothing, where it is refused, or beside another count of an equal Find.
#[test]
fn user_stated_stands_where_each_result_can_be_read() {
    let steps = |version, operations: &str, sources: &str, expect: &Value| {
        let mut bind = bind("g", &[version], operations, json!({"bound": {}}));
        bind["bind"]["sources"] = json!(["memory", "host_records"]);
        let mut find = find(sources, "{}");
        find[0]["find"]["expect"] = expect.clone();
        [vec![bind], find].concat()
    };
    let loads = |steps: Vec<Value>| case(steps).check().is_ok();
    let reads = "find read";
    let many = json!({"count": 4, "user_stated": 4});
    for (version, operations, sources, expect, stands) in [
        (2, reads, "memory", many.clone(), true),
        (2, reads, "memory", json!({"count": 4}), false),
        (2, "find", "memory", many.clone(), false),
        (1, reads, "memory", many.clone(), false),
        (
            2,
            reads,
            "memory",
            json!({"count": 1, "user_stated": 2}),
            false,
        ),
        (2, reads, "memory", json!({"user_stated": 5}), true),
        (2, reads, "memory", json!({"user_stated": 6}), false),
        (
            2,
            reads,
            "memory host_records",
            json!({"user_stated": 0}),
            false,
        ),
    ] {
        let steps = steps(version, operations, sources, &expect);
        assert_eq!(
            loads(steps),
            stands,
            "{version} {operations} {sources} {expect}"
        );
    }
    for (stated, stands) in [(0, true), (1, false)] {
        let mut empty = steps(2, reads, "memory", &json!({"user_stated": stated}));
        empty[1]["find"]["query"] = json!("");
        assert_eq!(loads(empty), stands, "{stated}");
        let mut lost = steps(2, reads, "memory", &json!({"user_stated": stated}));
        lost.insert(1, json!({"store": "unavailable"}));
        assert_eq!(loads(lost), stands, "{stated}");
        let mut equal = steps(2, reads, "memory", &json!({"user_stated": 0}));
        equal[1]["find"]["name"] = json!("first");
        let mut second = equal[1].clone();
        second["find"]["name"] = json!("second");
        second["find"]["expect"] = json!({"equal_to": "first", "user_stated": stated});
        let mut through = equal.clone();
        for (name, expect) in [
            ("silent", json!({"equal_to": "first"})),
            (
                "third",
                json!({"equal_to": "silent", "user_stated": stated}),
            ),
        ] {
            second["find"]["name"] = json!(name);
            through.push(second.clone());
            through.last_mut().unwrap()["find"]["expect"] = expect;
        }
        second["find"]["name"] = json!("second");
        equal.push(second);
        assert_eq!(loads(equal), stands, "{stated}");
        assert_eq!(loads(through), stands, "{stated}");
    }
    // An equal Find that states nothing of its own is not read, so its binding may lack Read.
    let mut equal = steps(2, reads, "memory", &json!({"user_stated": 0}));
    equal[1]["find"]["name"] = json!("first");
    let mut second = steps(2, "find", "memory", &json!({"equal_to": "first"}));
    second[0]["bind"]["gateway"] = json!("h");
    second[1]["find"]["gateway"] = json!("h");
    assert!(loads([equal, second].concat()));
    // A malformed line is refused, so the answer holds no result to count.
    let refused = json!({"refused": "malformed_request"});
    let mut malformed = steps(2, reads, "memory", &refused);
    malformed[1]["find"]["limit"] = json!(0);
    assert!(loads(malformed.clone()));
    malformed[1]["find"]["expect"]["user_stated"] = json!(0);
    assert!(!loads(malformed));
}

/// Each row is the steps ahead of an `offer`, whether its part states its author, and the words that some build may answer
/// it with. The loader takes those and refuses every other: `denied` alone where the binding does not allow it, and never
/// there where it does. The scripted provider that serves `capture` answers each word that the row's store leaves it.
#[test]
fn a_capture_expects_only_a_word_that_some_build_answers_it_with() {
    let on = |versions: &[u32], operations: &str| {
        let mut bind = bind("g", versions, operations, json!({"bound": {}}));
        bind["bind"]["sources"] = json!(["memory"]);
        vec![bind]
    };
    let lost = json!({"store": "unavailable"});
    let captures = on(&[2], "find end capture infer");
    let behind = |steps: &[Value]| [&captures[..], steps].concat();
    let mut alias = captures.clone();
    alias[0]["bind"]["sources"] = json!(["north"]);
    let mut lacking = on(&[2], "find capture");
    lacking[0]["bind"]["expect"]["bound"] =
        json!({"unsupported": [{"operation": "capture", "reason": "needs_inference"}]});
    let taken = "accepted unavailable";
    let rows = [
        (captures.clone(), true, taken),
        (behind(&[offer(json!("accepted"))]), true, taken),
        (captures.clone(), false, "malformed_request"),
        (Vec::new(), true, "denied"),
        (Vec::new(), false, "malformed_request"),
        (on(&[2], "find infer summarize"), true, "denied"),
        (on(&[1], "find capture infer"), true, "denied"),
        (on(&[1, 4], "find capture infer"), true, "denied"),
        (alias, true, "denied"),
        (lacking, true, "denied"),
        (behind(&[end("", "ended")]), true, "denied"),
        // A close gives the name to another gateway, which is unbound: the closed handle hands nothing in there.
        (
            behind(&[json!({"close": {"gateway": "g"}})]),
            true,
            "denied",
        ),
        (behind(std::slice::from_ref(&lost)), true, "unavailable"),
        (
            [on(&[2], "find"), vec![lost.clone()]].concat(),
            true,
            "denied",
        ),
        // The gateway may have ended at the first of the two, which then gives the second no answer.
        (behind(&[lost, offer(json!("unavailable"))]), true, ""),
        // Every answer but `malformed_request` shows version 2 served, as that of a `write` does.
        (on(&[1, 2], "find capture infer"), true, taken),
        (on(&[2, 4], "find capture infer"), true, ""),
    ];
    for (number, (steps, is_whole, answers)) in rows.into_iter().enumerate() {
        let loses = steps.iter().any(|step| step.get("store").is_some());
        for word in ["accepted", "unavailable"].iter().chain(&WORDS[1..]) {
            let expect = match *word {
                "accepted" | "denied" | "unavailable" => json!(word),
                refusal => json!({ "refused": refusal }),
            };
            let mut offer = offer(expect);
            if !is_whole {
                let part = &mut offer["capture"]["form"]["offer"]["parts"][0];
                part.as_object_mut().expect("a part").remove("by");
            }
            let case = case([steps.clone(), vec![offer]].concat());
            let loads = case.check().is_ok();
            let is_met = answers.split(' ').any(|answer| answer == *word);
            assert_eq!(loads, is_met, "row {number}, {word}");
            // It cuts no work at a deadline, so it answers `unavailable` behind the loss of the store alone.
            if loads && (*word != "unavailable" || loses) {
                let passed = passes(ScriptedProvider::optional_operations(), case);
                assert!(passed, "row {number}, {word}");
            }
        }
    }
    // Under another gateway's handle it is denied though both bindings allow it, and that gateway is one of the case's.
    let mut elsewhere = offer(json!("denied"));
    elsewhere["capture"]["handle_of"] = json!("h");
    let refused = case(behind(&[elsewhere.clone()])).check();
    assert!(refused.expect_err("none declares it").contains("\"h\""));
    let mut other = captures.clone();
    other[0]["bind"]["gateway"] = json!("h");
    let both = case(behind(&[other, vec![elsewhere]].concat()));
    assert!(passes(ScriptedProvider::optional_operations(), both));
}
