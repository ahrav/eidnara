use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use daemon::kernel_route_fixtures::sha256_hex;
use host_runtime::CallError;
use portable_gateway::{SeedError, SeedMemory, SeedStatement};
use serde_json::{Value, json};

use super::cited::ONE_MEMORY;
use super::harness::{
    MEMORY_STORE, Session, Site, Table, Who, changed, content, ended, found, real_build, set,
};

const NAMES: [&str; 21] = [
    "6.1", "6.2", "6.3", "6.4", "6.5", "6.6", "6.7", "6.8", "6.9", "6.10", "6.11", "6.12", "6.13",
    "6.14", "6.15", "6.16", "6.17", "6.18", "6.19", "6.20", "6.21",
];

/// Case 6. Two organizations whose hosts chose the same workspace id, principal, host session, note name and
/// project path. Under one data root the two are one: each reads the other's memory, and a second write of a name
/// is rejected where its text differs and answered with the first's key where it is equal. Under a data root each
/// they are apart, and a key of one names another record under the other.
#[tokio::test]
async fn case6_identical_names() {
    let (one, other) = (Site::start().await, Site::start().await);
    let mut table = Table::new(
        "6",
        "two organizations with identical names, paths and session identifiers",
    );
    // Both organizations' hosts send this Bind, byte for byte.
    let admin = Who::new("main", "admin");
    let project = one.project("app");
    let (falcon, heron) = (
        "acme launches the falcon release in march",
        "globex launches the heron release in june",
    );
    let launch = one.write(&admin, "launch", falcon).await;
    (one.plugin_put(
        &project,
        "mem-vault-rule",
        "acme's app keeps its falcon keys in the vault",
    ))
    .await;
    let put = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", heron),
        writer: &admin.principal,
    };
    assert_eq!(one.seed_commits(), 1);
    let second = one.state(&admin, &put).await;
    let reused = Err(SeedError::Rejected(
        "invalid: operation_key_reused".to_owned(),
    ));
    assert_eq!((second, one.seed_commits()), (reused, 1), "probe 6.2");
    let equal = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", falcon),
        writer: &admin.principal,
    };
    let replayed = one.state(&admin, &equal).await;
    assert_eq!(
        (replayed, one.seed_commits()),
        (Ok(launch.clone()), 1),
        "probe 6.3"
    );
    // Two projects of one data root whose plugins name a memory by one object id.
    let globex_app = one.project("globex-app");
    let taken = (one.plugin_commit(
        &globex_app,
        "mem-vault-rule",
        "globex's app keeps its heron keys offline",
    ))
    .await;
    assert_eq!(
        taken,
        json!({"state": {"kind": "invalid", "reason": "already_exists"}}),
        "probe 6.4"
    );
    let theirs = other.write(&admin, "launch", heron).await;

    let (mut acme, acme_handle) = one.bound(1, &admin).await;
    let (mut globex, globex_handle) = one.bound(2, &admin).await;
    assert_ne!(acme_handle, globex_handle);
    assert_eq!(
        found(&mut globex, &globex_handle, "release"),
        set(&[&launch])
    );
    assert_eq!(found(&mut acme, &acme_handle, "release"), set(&[&launch]));
    content(&mut globex, &globex_handle, &launch, falcon);
    table.same(
        "6.1",
        "one data root: globex's host sends acme's Bind byte for byte (`main`, `admin`, `s-1`) while acme's \
         gateway runs, and looks for a launch note",
        "both bound, under two handles, and globex finds acme's note",
        ONE_MEMORY,
    );
    let both_hosts_write = format!(
        "the two hosts write to one memory, which the contract says they reach: \"{ONE_MEMORY}\""
    );
    table.same(
        "6.2",
        "one data root: globex writes its own note under the name `launch`, as acme did, through the gateway's \
         seeding function",
        "rejected with `invalid: operation_key_reused`, nothing written",
        &both_hosts_write,
    );
    table.same(
        "6.3",
        "one data root: globex writes a note equal to acme's in name, text and writer",
        "answered with acme's key and revision, nothing written: the two writes are one record",
        &both_hosts_write,
    );
    table.registered(
        "6.4",
        "one data root: a plugin of globex's commits a memory in globex's own project under the object id that \
         a memory of acme's project holds",
        "written: an id of another project's is no fact for this one",
    );
    ended(acme);
    ended(globex);
    let (mut globex, handle) = one
        .bound(1, &Who::new("globex", "admin").mapped(&project))
        .await;
    let vault: BTreeSet<String> = ["mem-vault-rule".to_owned()].into();
    assert_eq!(found(&mut globex, &handle, "vault"), vault);
    table.registered(
        "6.5",
        "one data root: globex maps the path acme's checkout stands at (a project's identity is its root's path \
         alone, so the probe uses the one directory)",
        "nothing of acme's, where the two checkouts are two",
    );
    ended(globex);

    // One path that holds acme's checkout and then globex's, as where a host mounts each tenant's checkout at one
    // path in turn. Two checkouts at one path in two mount namespaces before one daemon are not built here; this is
    // the form a file system of one view allows.
    let moved = project.with_file_name("app-moved");
    std::fs::rename(&project, &moved).expect("acme's checkout moves");
    std::fs::create_dir_all(project.join(".git")).expect("globex's checkout at the path");
    let (mut globex, handle) = one
        .bound(1, &Who::new("globex", "admin").mapped(&project))
        .await;
    assert_eq!(found(&mut globex, &handle, "vault"), vault);
    table.registered(
        "6.6",
        "one data root: acme's checkout is moved away and a checkout of globex's stands at its path, as where a \
         host mounts each tenant's checkout at one path in turn; globex maps the path",
        "nothing of acme's",
    );
    ended(globex);
    let (mut acme, handle) = one
        .bound(1, &Who::new("acme", "admin").mapped(&moved))
        .await;
    (one.finds_nothing("6.7", &mut acme, &handle, "vault", &moved)).await;
    table.registered(
        "6.7",
        "one data root: acme maps its checkout at the path it was moved to",
        "acme's project memory found",
    );
    ended(acme);

    // The daemon's half of two checkouts at one path in two mount namespaces: a route at a root that does not
    // exist in the daemon's view of the file system, as a gateway whose namespace holds a checkout there would
    // open one. The gateway's half needs a mount namespace and is not built here.
    let absent = &project.with_file_name("absent-checkout");
    assert!(!absent.exists(), "the probe needs a path that is absent");
    let unseen = "a rule of a checkout the daemon does not see";
    (one.plugin_put(absent, "mem-absent-rule", unseen)).await;
    let served = one.plugin_read(absent).await;
    let scope = {
        use std::os::unix::ffi::OsStrExt as _;
        format!("project:{}", sha256_hex(absent.as_os_str().as_bytes()))
    };
    assert_eq!(
        (served.memories, served.scopes),
        (
            [("mem-absent-rule".to_owned(), unseen.to_owned())].into(),
            [scope].into()
        )
    );
    let mut here = one.gateway(1).await;
    let unresolved = here.exchange(&Who::new("globex", "admin").mapped(absent).line("b-1"));
    assert_eq!(
        unresolved,
        json!({"request_id": "b-1", "refusal": "directory_unresolved"})
    );
    ended(here);
    table.registered(
        "6.8",
        "the daemon's half of two checkouts at one path in two mount namespaces: a route at a root that is \
         absent in the daemon's view, as a gateway whose namespace holds a checkout there would open one, a \
         commit through it, and a read at the same root (a gateway in the daemon's own view answers \
         `directory_unresolved`; the gateway's half needs a mount namespace and is not built here)",
        "a refusal, or an identity that two file systems do not share",
    );

    let (mut globex, handle) = other.bound(1, &admin).await;
    assert_eq!(found(&mut globex, &handle, "release"), set(&[&theirs]));
    assert_eq!(
        theirs, launch,
        "equal names give equal keys under two data roots"
    );
    content(&mut globex, &handle, &launch, heron);
    table.same(
        "6.9",
        "a data root for each: globex sends the same Bind under its own root, looks for a launch note and reads \
         acme's key",
        "its own note alone; the two notes' keys and revisions are equal, and the Read answers globex's text",
        "its own alone",
    );
    ended(globex);
    let (mut globex, handle) = other.bound(1, &admin.mapped(&project)).await;
    (other.finds_nothing("6.10", &mut globex, &handle, "vault", &project)).await;
    table.same(
        "6.10",
        "a data root for each: globex maps the path of acme's checkout under its own root",
        "bound, nothing found",
        "nothing of acme's",
    );
    ended(globex);

    one_session_id(&one, &other, &mut table).await;
    table.finish(&NAMES);
}

/// The refusal of a route on whose project root the session has no lineage while it has some on another.
const UNRESOLVED: &str = "host.session_unresolved";

/// The two harness names under the profile `owned-llmrunner`, and under the profiles that the plugins send.
const OWNED: [(&str, &str); 2] = [("opencode", "owned-llmrunner"), ("pi", "owned-llmrunner")];
const PLUGINS: [(&str, &str); 2] = [("pi", "pi"), ("opencode", "opencode-aisdk")];

/// What the first project's session says, and in 6.20 the second's on its own daemon; and the text of a history segment
/// that covers the first two messages. The second's other sessions say no word `falcon`.
const SAID: [(&str, &str); 3] = [
    ("m-1", "Remember the falcon budget."),
    ("m-2", "The falcon ships in march."),
    ("m-3", "What is next?"),
];
const SEGMENT: &str = "the falcon budget is nine thousand";

/// What the second project's session says, under a message id of its own or under the first's ids.
const OWN_ID: [(&str, &str); 1] = [("x-1", "Please tidy the README headings.")];
const EQUAL_IDS: [(&str, &str); 3] = [
    ("m-1", "Please tidy the README headings."),
    ("m-2", "Then sort them."),
    ("m-3", "Then number them."),
];

/// Rows 6.11 to 6.21. Each of two projects has a route of a plugin, and the two routes carry one session id. The second
/// project's calls go to its own daemon at `own`, which is the control, and then to the first project's at `site`.
async fn one_session_id(site: &Site, own: &Site, table: &mut Table) {
    site.name_a_model();
    own.name_a_model();
    let (acme, globex) = (site.project("acme-tool"), site.project("globex-tool"));
    // A real build's daemon has no model to fold with and takes no segment.
    let folds = !real_build();
    for (name, plugins, said, folded) in [
        ("6.11", OWNED, &OWN_ID[..], false),
        ("6.12", PLUGINS, &OWN_ID[..], false),
        ("6.13", PLUGINS, &EQUAL_IDS[..], folds),
    ] {
        for plugin in plugins {
            let id = format!("s-{name}-{}", plugin.0);
            let first = Session::open(site, &acme, plugin, &id, None).await;
            first.say(&SAID).await;
            if folded {
                fold(&first).await;
            }
            let before = first.rows();
            let served = |answer: Result<Value, CallError>| {
                answer.unwrap_or_else(|error| panic!("{id}: a call was not served: {error}"))
            };
            let answered = |[pass, status, deleted]: [&Value; 3]| {
                assert_eq!(pass["committed"], true, "{id}: {pass}");
                assert_eq!(
                    (&status["ok"], &deleted["ok"]),
                    (&json!(true), &json!(true)),
                    "{id}"
                );
            };

            let apart = Session::open(own, &globex, plugin, &id, None).await;
            let answers = converse(&apart, said).await.map(served);
            let [_, pass, status, deleted] = &answers;
            answered([pass, status, deleted]);
            let holds_a_word_of_the_firsts = json!(answers).to_string().contains("falcon");
            assert!(!holds_a_word_of_the_firsts, "{id}: {answers:?}");
            assert_eq!(first.rows(), before, "the control 6.14: {id}");
            let alone = status["row_version"].as_u64();

            let second = Session::open(site, &globex, plugin, &id, None).await;
            let [ahead, pass, status, deleted] = converse(&second, said).await;
            let refused = ahead.expect_err("a refused status");
            assert_eq!(refused.code(), UNRESOLVED, "{id}: {refused}");
            let [pass, status, deleted] = [pass, status, deleted].map(served);
            answered([&pass, &status, &deleted]);
            assert_eq!(pass.to_string().contains(SEGMENT), folded, "{id}: {pass}");
            // The status counts the writes of the first project's pass too.
            assert!(status["row_version"].as_u64() > alone, "{id}: {status}");
            assert_eq!(first.rows(), BTreeMap::new(), "{id}");
        }
    }
    let refused = "each refused, and the rows of the first project's session stand";
    table.registered(
        "6.11",
        "two projects of one data root whose plugins' routes carry one session id, for the harness names `opencode` \
         and `pi` under the profile `owned-llmrunner`: behind the first's pass the second sends `session.status`, a \
         pass of a message of its own, `session.status` and `session.delete`",
        refused,
    );
    table.registered(
        "6.12",
        "the same under the profiles that the plugins send, `pi` and `opencode-aisdk`",
        refused,
    );
    table.registered(
        "6.13",
        "the calls of 6.12, where the first's session holds a history segment and the second's pass shows the first's \
         message ids with other text",
        refused,
    );
    table.same(
        "6.14",
        "a data root for each project: the second sends the calls of 6.11, 6.12 and 6.13 to its own daemon",
        "each served with nothing of the first's, whose session's rows stand",
        "the same",
    );
    managed(site, own, (&acme, &globex), table).await;
}

/// The answers to `session.status`, a pass of `said`, `session.status` again and `session.delete`, in that order.
async fn converse(session: &Session<'_>, said: &[(&str, &str)]) -> [Result<Value, CallError>; 4] {
    [
        session.call("session.status", json!({})).await,
        session.send(session.window(said)).await,
        session.call("session.status", json!({})).await,
        session.call("session.delete", json!({})).await,
    ]
}

/// Gives a session that said [`SAID`] the segment [`SEGMENT`], which its next pass serves in place of two messages. No
/// model writes it: `state_sync` imports it. A session that has sent a pass takes an imported boundary behind a
/// `session.recomp` alone, which in turn resets only a session that holds a segment or a boundary.
async fn fold(session: &Session<'_>) {
    let segment = json!({
        "sequence": 1,
        "start_message": 1,
        "end_message": 2,
        "start_message_id": "m-1#0",
        "end_message_id": "m-2#0",
        "content": SEGMENT,
        "p1": SEGMENT,
    });
    let import = json!({
        "shadow_generation": 0,
        "expected_shadow_seq": 0,
        "seed_boundary_id": "m-2#0",
        "history_segments": [segment],
    });
    for (method, body) in [
        ("state_sync", import.clone()),
        ("session.recomp", json!({"command_id": "c-0"})),
        ("state_sync", import),
    ] {
        let answer = session.call(method, body).await.expect("an answer");
        assert_eq!(answer["ok"], true, "{answer}");
    }
    let served = session.say(&SAID).await;
    assert!(served.to_string().contains(SEGMENT), "{served}");
}

/// Rows 6.15 to 6.21. The second project's route sends a call that acts on a session, with no pass of its own.
async fn managed(site: &Site, own: &Site, (acme, globex): (&Path, &Path), table: &mut Table) {
    let todo = r#"[{"content":"mail the heron ledger","status":"pending","priority":"high"}]"#;
    // Each with a table of the session that it changes, and the count of the session's rows there ahead and behind.
    for (name, method, body, change) in [
        ("6.15", "session.flush", json!({}), ("cache_state", 1, 1)),
        (
            "6.16",
            "todo_state.set",
            json!({"state_json": todo, "owner_message_id": "x-1"}),
            ("cache_state", 1, 1),
        ),
        (
            "6.17",
            "session.wrapup",
            json!({"command_id": "c-1"}),
            ("wrapup_commands", 0, 1),
        ),
        (
            "6.18",
            "session.recomp",
            json!({"command_id": "c-1"}),
            ("recomp_commands", 0, 1),
        ),
        (
            "6.19",
            "state_sync",
            json!({"shadow_generation": 0, "expected_shadow_seq": 0}),
            ("cache_state", 1, 1),
        ),
        (
            "6.21",
            "agent_drops.append",
            json!({"drop": "1", "command_id": "c-1"}),
            ("pending_agent_drops", 0, 1),
        ),
    ] {
        // A real build's daemon has no model to fold with: it fails a wrap-up and numbers no message to drop.
        let acts = !(real_build() && ["session.wrapup", "agent_drops.append"].contains(&method));
        let change = (change.0.to_owned(), change.1, change.2);
        for plugin in PLUGINS {
            let id = format!("s-{name}-{}", plugin.0);
            let act = async |probe: &str, caller: &Session<'_>| {
                let held = caller.rows();
                let answer = caller.call(method, body.clone()).await;
                let code = answer.as_ref().err().map(CallError::code);
                assert_ne!(code, Some(UNRESOLVED), "probe {probe}: {id}");
                let served = answer.as_ref().is_ok_and(|answer| answer["ok"] == true);
                let changes = changed(&held, &caller.rows());
                assert_eq!(
                    (served, changes.contains(&change), changes.is_empty()),
                    (acts, acts, !acts),
                    "probe {probe}: {id}: {answer:?}, {changes:?}"
                );
            };
            let first = Session::open(site, acme, plugin, &id, None).await;
            let apart = Session::open(own, globex, plugin, &id, None).await;
            for session in [&first, &apart] {
                // The daemon numbers the messages of a session whose harness has the tool that drops one by its number.
                let mut request = session.window(&SAID);
                request["tool_present"] = json!(true);
                session.send(request).await.expect("a served pass");
            }
            let before = first.rows();
            act("6.20", &apart).await;
            assert_eq!(first.rows(), before, "probe 6.20: {id}");
            // Under the first's session id, so that its rows are the first's.
            let second = Session::open(site, globex, plugin, &id, None).await;
            act(name, &second).await;
        }
        table.registered(
            name,
            &format!("the routes of 6.12: the second's sends `{method}` with no pass of its own"),
            "refused, and no row of the first project's session changes",
        );
    }
    // Of the first project's two sessions of 6.16.
    let held = [("cache_state".to_owned(), 2)];
    assert_eq!(
        site.rows_holding(MEMORY_STORE, "heron ledger"),
        held,
        "probe 6.16"
    );
    table.same(
        "6.20",
        "a data root for each project: the second sends the calls of 6.15 to 6.19 and of 6.21 to its own daemon, \
         behind a pass there",
        "each acts on the caller's own session, and no row of the first's changes",
        "the same",
    );
}
