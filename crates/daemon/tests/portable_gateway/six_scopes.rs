//! One Find over the six scopes that a host names, for three people, over the gateway library and over the real build
//! alike.

use portable_conformance::{Case, CaseResult, Provider, Step, run};
use serde_json::{Value, json};

/// The made-up word that each record holds and each Find asks for.
const WORD: &str = "quorvane";

/// Each record with its workspace, its author and whether it is the author's own.
const RECORDS: [(&str, &str, Option<&str>, bool); 7] = [
    ("P", "project", Some("aun"), true),
    ("J", "project", Some("bex"), false),
    ("K", "task", Some("aun"), false),
    ("T", "team", Some("cyl"), false),
    ("U", "second_team", None, false),
    ("S", "shared_pool", Some("bex"), false),
    ("O", "organization", None, false),
];

/// Each person with the workspaces that her host grants her beside the project, and the records that her Find answers. An
/// alias is its workspace's name here.
const PEOPLE: [(&str, &[&str], &[&str]); 3] = [
    (
        "aun",
        &["task", "team", "shared_pool", "organization"],
        &["P", "J", "K", "T", "S", "O"],
    ),
    (
        "bex",
        &["second_team", "shared_pool", "organization"],
        &["J", "U", "S", "O"],
    ),
    (
        "cyl",
        &["task", "team", "second_team", "organization"],
        &["J", "K", "T", "U", "O"],
    ),
];

/// A binding of `principal` at the project, its one `reach` of what it is granted, and one Find over all of its sources,
/// which reports each of them searched whole.
fn one_find(gateway: &str, principal: &str, granted: &[&str], found: &[&str]) -> [Value; 3] {
    let sources = [&["memory"], granted].concat();
    let reached: Vec<Value> = (granted.iter())
        .map(|name| json!({"source": name, "workspace": name}))
        .collect();
    let whole: Vec<Value> = (sources.iter())
        .map(|source| json!({"source": source, "outcome": "complete", "freshness": "current"}))
        .collect();
    [
        json!({"bind": {"gateway": gateway, "workspace": "project", "principal": principal, "host_session": "s",
            "versions": [2], "sources": sources, "operations": ["find", "read", "reach"], "expect": {"bound": {}}}}),
        json!({"reach": {"gateway": gateway, "sources": reached, "expect": "reached"}}),
        json!({"find": {"gateway": gateway, "query": WORD, "sources": sources, "limit": 8, "deadline_ms": 5000,
            "expect": {"count": found.len(), "includes": found, "sources": whole}}}),
    ]
}

/// The six scopes of a memory as a host names them: a person's own records inside a project, and a task, a project, a team,
/// a shared pool and an organization, each a workspace. The build holds no membership: a workspace is an id that a host
/// binds or reaches, so a binding of a person at a workspace is answered that workspace's records, whoever the person is.
/// `provenance.scope` says `workspace` for five of the six and `principal` for a person's own.
fn six_scopes() -> Case {
    let workspaces = [
        "project",
        "task",
        "team",
        "second_team",
        "shared_pool",
        "organization",
    ];
    let mut steps = Vec::from(workspaces.map(|name| json!({"workspace": {"name": name}})));
    steps.extend(RECORDS.map(|(record, workspace, author, own)| {
        json!({"put": {"memory": record, "workspace": workspace, "category": "DECISION", "summary": WORD,
            "rationale": "", "writer": "assistant", "lineage": record, "author": author, "own": own}})
    }));
    // Each person's binding stands and has reached ahead of the first Find, so each Find and each Read is answered beside
    // the bindings of the other two.
    let mut asked = Vec::new();
    for (person, granted, found) in PEOPLE {
        let [bind, reach, find] = one_find(person, person, granted, found);
        steps.extend([bind, reach]);
        asked.push(find);
        // P is aun's own, so another person's Read of its key has the outcome of a key never written.
        if person != "aun" {
            let unwritten = format!("unwritten-{person}");
            asked.push(
                json!({"read": {"gateway": person, "source": "memory", "key": "unwritten",
                "deadline_ms": 5000, "name": unwritten, "expect": {"outcome": "missing"}}}),
            );
            asked.push(
                json!({"read": {"gateway": person, "source": "memory", "key": {"latest": "P"},
                "deadline_ms": 5000, "expect": {"outcome": "missing", "equal_to": unwritten}}}),
            );
        }
    }
    steps.extend(asked);
    steps.extend(one_find("no-member", "bex", &["team"], &["J", "T"]));
    let name = "one Find over the six scopes a host names";
    serde_json::from_value(json!({"name": name, "steps": steps})).expect("a case")
}

/// Runs the case, in which the gateway named for each person has one `bind`, one `reach` and one Find, and holds that it
/// passes. The suite holds each result to its source's workspace and to the provenance that its put gives it.
pub fn passes_one_find_over_the_six_scopes(provider: &mut dyn Provider, host_revision: &str) {
    let case = six_scopes();
    for (person, ..) in PEOPLE {
        let calls: Vec<&str> = (case.steps.iter())
            .filter_map(|step| match step {
                Step::Bind(bind) if bind.gateway == person => Some("bind"),
                Step::Reach(reach) if reach.gateway == person => Some("reach"),
                Step::Find(find) if find.gateway == person => Some("find"),
                _ => None,
            })
            .collect();
        assert_eq!(calls, ["bind", "reach", "find"], "{person}");
    }
    let report = run(provider, &[case], host_revision);
    assert_eq!(report.cases[0].result, CaseResult::Pass);
}
