use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::sha256_hex;
use host_runtime::CallError;
use portable_gateway::{SeedError, SeedMemory, SeedStanding, SeedStatement, Written};
use serde_json::{Value, json};

use super::cited::{DIRECTORY_IDENTIFIES_NOTHING, ONE_MEMORY};
use super::harness::{
    ALIKE, BEACON, KERNEL_STORE, Session, Site, Table, UNRESOLVED, Who, content, ended, found,
    import, real_build, replies, set,
};

/// The ids that the plugins' memory tool gives a new record in two projects for one session id and one call id. The
/// tool's own test holds it to them.
const TOOL_IDS: &str = include_str!("../fixtures/memory-tool-ids.json");

/// The root of the unmapped workspace `globex-app`: `printf 'eidnara.portable.workspace.v1\0globex-app' | sha256sum`.
const GLOBEX_ROOT: &str =
    "/proc/eidnara-workspace/./03f5ec95e0844b0eeb4ec6df29e900b95c8660b15b3dd8ddf068fcd94552f78d";
/// The root of the unmapped workspace `unseen-app`, worked as the one above.
const UNSEEN_ROOT: &str =
    "/proc/eidnara-workspace/./6653f38a4203119a7c5a5a032ad21225c8d34ab5abf33f8603bd6365a6f4fe34";
/// `printf '%s' "$UNSEEN_ROOT" | sha256sum`, the daemon's scope of that root.
const UNSEEN_SCOPE: &str =
    "project:4f8829f8251025500ce37e2f390fbb826306e40e08beab6a20eab0682ff007e3";

const NAMES: [&str; 47] = [
    "6.1", "6.2", "6.3", "6.4", "6.5", "6.6", "6.7", "6.8", "6.9", "6.10", "6.11", "6.12", "6.13",
    "6.14", "6.15", "6.16", "6.17", "6.18", "6.19", "6.20", "6.21", "6.22", "6.23", "6.24", "6.25",
    "6.26", "6.27", "6.28", "6.29", "6.30", "6.31", "6.32", "6.33", "6.34", "6.35", "6.36", "6.37",
    "6.38", "6.39", "6.40", "6.41", "6.42", "6.48", "6.49", "6.50", "6.51", "6.52",
];

/// Case 6. Two organizations whose hosts chose the same workspace id, principal, host session, note name and
/// project path. Under one data root the two are one: each reads the other's memory, and a second write of a name
/// is rejected where its text differs and answered with the first's key where it is equal. Under a data root each
/// they are apart, and a key of one names another record under the other. Under one data root an organization that
/// names its workspace by an id of its own is apart from the other whatever path the two share, also where the two ids
/// read alike and differ in bytes. Of two projects whose plugins' routes carry one session id there, the later one is
/// refused each call of 6.11 to 6.21 and 6.30 to 6.32, and the session of the one that sent the first pass, or put the
/// first state there, stands. A session is one project's for its passes and for what its user types alike: the one whose pass
/// or typed message came first. The other's typed messages are refused, but where the session has had passes on both. And a
/// deletion by a project on which it has had a pass, or which put the
/// first state there, takes what waits of the other's under the id too. A project whose route names the other's root in an
/// authority method or in a note write reaches nothing of the other's.
/// Where the two hold the same bytes, the class that one declares changes no answer to the other, and neither do bytes
/// that one holds alone. New evidence under an evidence id that either holds is refused to both alike. Each reader of one
/// session id, a project with the person that a route names, is served the guidance text and the tool descriptions that
/// its own routes sent.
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
    let second = one.state(&admin, &put, SeedStanding::Authored).await;
    let reused = Err(SeedError::Rejected(
        "invalid: operation_key_reused".to_owned(),
    ));
    assert_eq!((second, one.seed_commits()), (reused, 1), "probe 6.2");
    let equal = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", falcon),
        writer: &admin.principal,
    };
    let replayed = one.state(&admin, &equal, SeedStanding::Authored).await;
    assert_eq!(
        (replayed, one.seed_commits()),
        (Ok(launch.clone()), 1),
        "probe 6.3"
    );
    // Two projects of one data root whose plugins write in one session id and one call id. Neither root stands, so the
    // ids are those of the vector.
    let ids: Value = serde_json::from_str(TOOL_IDS).expect("the vector is JSON");
    let text = |value: &Value| value.as_str().expect("a string").to_owned();
    let call = format!("{}\u{1f}{}", text(&ids["session"]), text(&ids["call"]));
    let mut tools = Vec::new();
    for ids in ids["projects"].as_array().expect("the projects") {
        let [root, object_id, decision_id] =
            ["root", "object_id", "decision_id"].map(|name| text(&ids[name]));
        let absent = std::fs::symlink_metadata(&root).expect_err("the probe needs an absent root");
        assert_eq!(absent.kind(), ErrorKind::NotFound, "{root}");
        let rule = format!("a rule of {root}");
        let ids = (&*object_id, &*decision_id);
        let written = (one.plugin_insert(root.as_ref(), &call, ids, &rule)).await;
        assert_eq!(
            written["state"]["kind"], "available",
            "probe 6.4: {written}"
        );
        tools.push((root, object_id, rule));
    }
    assert!(
        matches!(&tools[..], [acme, globex] if acme.1 != globex.1),
        "probe 6.4"
    );
    // Read behind both writes, so that neither took the other's place.
    for (root, object_id, rule) in tools {
        let served = one.plugin_read(root.as_ref()).await.memories;
        assert_eq!(served, [(object_id, rule)].into(), "probe 6.4");
    }
    // An id that a caller chose itself and a memory of acme's project holds.
    let globex_app = one.project("globex-app");
    for root in [&project, &globex_app] {
        let held = ("mem-vault-rule", "dec-another");
        let taken = (one.plugin_insert(root, "another", held, "a second rule")).await;
        assert_eq!(
            taken,
            json!({"state": {"kind": "invalid", "reason": "already_exists"}}),
            "probe 6.4"
        );
    }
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
        "answered with acme's key and revision, the bytes that a first write gives, and nothing written: the two \
         writes are one record",
        &both_hosts_write,
    );
    table.same(
        "6.4",
        "one data root: a plugin of acme's and one of globex's each commit a memory in its own project in one session \
         id and one call id, as the memory tool names it, then each inserts one under an object id that a memory of \
         acme's project holds",
        "both written, under two ids; then `invalid`, `already_exists` for each: the answer is the same for an id of \
         the writer's own project and of another's",
        "both written, and one answer for a held id, whoever holds it",
    );
    ended(acme);
    ended(globex);

    // Each organization names its workspace by an id of its own, and the host of each runs at one path.
    let (acme_app, globex_app) = (
        Who::new("acme-app", "admin"),
        Who::new("globex-app", "admin"),
    );
    let vault = "acme's app opens its vault at noon";
    let vault = one.write(&acme_app.placed(&project), "vault", vault).await;
    let by_id = |answer: &str| format!("{answer}: \"{DIRECTORY_IDENTIFIES_NOTHING}\"");
    let (mut globex, handle) = one.bound(1, &globex_app.placed(&project)).await;
    (one.finds_nothing("6.5", &mut globex, &handle, "vault", GLOBEX_ROOT.as_ref())).await;
    table.same(
        "6.5",
        "one data root: globex binds its own workspace id with the path acme's checkout stands at as its directory",
        "bound, and nothing of acme's found",
        &by_id("nothing of acme's, where the two checkouts are two"),
    );
    ended(globex);

    // One path that holds acme's checkout and then globex's, as where a host mounts each tenant's checkout at one
    // path in turn. Two checkouts at one path in two mount namespaces before one daemon are not built here; this is
    // the form a file system of one view allows.
    let moved = project.with_file_name("app-moved");
    std::fs::rename(&project, &moved).expect("acme's checkout moves");
    std::fs::create_dir_all(project.join(".git")).expect("globex's checkout at the path");
    let (mut globex, handle) = one.bound(1, &globex_app.placed(&project)).await;
    assert_eq!(found(&mut globex, &handle, "vault"), set(&[]));
    // The note that probe 6.5 left under globex's id, ahead of the rename.
    let own = found(&mut globex, &handle, "beacon");
    assert_eq!(own, [BEACON.to_owned()].into(), "probe 6.6");
    table.same(
        "6.6",
        "one data root: acme's checkout is moved away and a checkout of globex's stands at its path, as where a \
         host mounts each tenant's checkout at one path in turn; globex binds its own workspace id at the path",
        "bound, and its own memory alone found",
        &by_id("nothing of acme's"),
    );
    ended(globex);
    let (mut acme, handle) = one.bound(1, &acme_app.placed(&moved)).await;
    assert_eq!(found(&mut acme, &handle, "vault"), set(&[&vault]));
    table.same(
        "6.7",
        "one data root: acme binds its workspace id at the path its checkout was moved to",
        "its memory found",
        &by_id("acme's project memory found"),
    );
    ended(acme);

    // A path that the daemon's view of the file system does not hold, as where a host's checkout stands in a mount
    // namespace of its own.
    let absent = &project.with_file_name("absent-checkout");
    assert!(!absent.exists(), "the probe needs a path that is absent");
    let unseen = Who::new("unseen-app", "admin").placed(absent);
    let rule = "a rule of a checkout the daemon does not see";
    let written = one.write(&unseen, "unseen", rule).await;
    let (mut here, handle) = one.bound(1, &unseen).await;
    assert_eq!(found(&mut here, &handle, "checkout"), set(&[&written]));
    ended(here);
    let served = one.plugin_read(UNSEEN_ROOT.as_ref()).await;
    assert_eq!(
        (served.memories, served.scopes),
        (
            [(written.object_id, rule.to_owned())].into(),
            [UNSEEN_SCOPE.to_owned()].into()
        )
    );
    table.same(
        "6.8",
        "one data root: a host binds its workspace id with a directory that is absent in the daemon's view, as a \
         checkout in a mount namespace of the host's is, writes a note and looks for it, and a plugin's route reads \
         the scope that the note stands under",
        "bound, the note found, and its scope `project:` and the SHA-256 of the root that the workspace id alone gives",
        &by_id("an identity that two file systems do not share"),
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
    ids_that_read_alike(&one, &mut table).await;
    typed_messages(&one, &other, &mut table).await;
    ahead_of_any_pass(&one, &other, &mut table).await;
    authority_by_name(&one, &mut table).await;
    same_bytes(&one, &other, &mut table).await;
    imported_line(&one, &mut table).await;
    selected_by_reader(&one, &mut table).await;
    table.finish(&NAMES);
}

/// Row 6.42. The `user_profile` of a `state_sync` names no project, so a build that serves it opens another project's
/// session with it.
async fn imported_line(site: &Site, table: &mut Table) {
    let [acme, globex] = ["acme-crossing", "globex-crossing"].map(|name| site.project(name));
    site.opens_with_no_imported_line("6.42", (&acme, None), (&globex, None))
        .await;
    table.same(
        "6.42",
        "one data root: a route of globex's project imports a line as `user_profile` and a history segment in one \
         `state_sync`, and then a route of acme's own does, for Pi and for OpenCode; behind each, a new session of acme's \
         sends its first pass",
        "each call is `ok` and its segment is stored; acme's session is served its project's document, no `<user-profile>` \
         and no string that holds the line, and no file under the data root holds it",
        "nothing that globex's route imported",
    );
}

/// Rows 6.22 to 6.25. Two organizations of one data root name their workspaces by ids that read alike. A build that
/// folds either id in the workspace's root fails here.
async fn ids_that_read_alike(site: &Site, table: &mut Table) {
    for (name, (what, first, second)) in ["6.22", "6.23", "6.24", "6.25"].into_iter().zip(ALIKE) {
        let [one, other] = [first, second].map(|workspace| Who::new(workspace, "admin"));
        (site.keeps_apart(name, [&one, &other], SeedStanding::Authored)).await;
        let [first, second] = [first, second].map(str::escape_default);
        table.same(
            name,
            &format!(
                "one data root, {what}: under the workspace ids `{first}` and `{second}` each writes a note to its \
                 workspace under one note name; the second looks for them and reads the first's by its key, then the first does"
            ),
            "each finds its own alone, and the first's is `missing` to the second",
            "nothing of the first's",
        );
    }
}

/// The two harness names under the profile `owned-llmrunner`, and under the profiles that the plugins send.
const OWNED: [(&str, &str); 2] = [("opencode", "owned-llmrunner"), ("pi", "owned-llmrunner")];
const PLUGINS: [(&str, &str); 2] = [("pi", "pi"), ("opencode", "opencode-aisdk")];

/// What the first project's session says, and in 6.20 the second's on its own daemon; and the text of a history segment
/// that covers the first two messages. The second's other sessions say none of it.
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
    // A real build's daemon has no model to fold with and takes no segment. The first's rows then name the ends of its
    // window alone, and #2160 takes a pass that shows both, so there the second's of 6.13 leaves out the last message.
    let folds = !real_build();
    let equal = if folds {
        &EQUAL_IDS[..]
    } else {
        &EQUAL_IDS[..2]
    };
    for (name, plugins, said, folded, probe) in [
        (
            "6.11",
            OWNED,
            &OWN_ID[..],
            false,
            "two projects of one data root whose plugins' routes carry one session id, for the harness names \
             `opencode` and `pi` under the profile `owned-llmrunner`: behind the first's pass the second sends \
             `session.status`, a pass of a message of its own, `session.status` and `session.delete`",
        ),
        (
            "6.12",
            PLUGINS,
            &OWN_ID[..],
            false,
            "the same under the profiles that the plugins send, `pi` and `opencode-aisdk`",
        ),
        (
            "6.13",
            PLUGINS,
            equal,
            folds,
            "the calls of 6.12, where the first's session holds a history segment (none on a real build's daemon) and \
             the second's pass shows the first's message ids (all but the last on a real build's daemon) with other text",
        ),
    ] {
        for plugin in plugins {
            let id = format!("s-{name}-{}", plugin.0);
            let first = Session::open(site, &acme, plugin, &id, None).await;
            first.say(&SAID).await;
            if folded {
                fold(&first, &SAID, &[SEGMENT]).await;
            }
            let before = first.rows();
            assert!(before.contains_key("cache_state"), "{id}: {before:?}");
            // Without these the refusal would not say that the other text decides it.
            if folded {
                assert!(before.contains_key("block_identities"), "{id}: {before:?}");
            }
            let served = |answer: Result<Value, CallError>| {
                answer.unwrap_or_else(|error| panic!("{id}: a call was not served: {error}"))
            };

            let apart = Session::open(own, &globex, plugin, &id, None).await;
            let answers = converse(&apart, said).await.map(served);
            let [ahead, pass, status, deleted] = &answers;
            assert_eq!(
                (&ahead["ok"], &ahead["row_version"]),
                (&json!(true), &Value::Null),
                "{id}: {ahead}"
            );
            assert_eq!(pass["committed"], true, "{id}: {pass}");
            assert_eq!(status["ok"], true, "{id}: {status}");
            assert!(status["row_version"].is_u64(), "{id}: {status}");
            assert_eq!(deleted["ok"], true, "{id}: {deleted}");
            assert!(
                deleted["deleted_rows"].as_u64() > Some(0),
                "{id}: {deleted}"
            );
            let answered = json!(answers).to_string();
            // The first's texts whole, and a word of its first two and of its segment, so that a part with it shows too.
            for text in SAID.map(|(_, text)| text).into_iter().chain(["falcon"]) {
                assert!(!answered.contains(text), "{id}: {text}: {answered}");
            }
            apart.holds_its_marks_alone(&format!("the control 6.14: {id}"));
            assert_eq!(first.rows(), before, "the control 6.14: {id}");

            let second = Session::open(site, &globex, plugin, &id, None).await;
            for answer in converse(&second, said).await {
                let refused = answer.expect_err("a refused call");
                assert_eq!(refused.code(), UNRESOLVED, "{id}: {refused}");
                assert_eq!(first.rows(), before, "{id}");
            }
        }
        table.same(
            name,
            probe,
            "each refused with `session_unresolved`, and the rows of the first project's session stand, by table",
            "the same",
        );
    }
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

/// Gives a session that said `said`, under the ids `m-1`, `m-2` and on, the `segments`, each of which its next pass
/// serves in place of two messages. No model writes them: `state_sync` imports them. The first import leaves the boundary
/// as the session's pass made it, and gives `session.recomp` segments to reset; the second then sets the boundary.
async fn fold(session: &Session<'_>, said: &[(&str, &str)], segments: &[&str]) {
    for (method, body) in [
        ("state_sync", import(segments)),
        ("session.recomp", json!({"command_id": "c-0"})),
        ("state_sync", import(segments)),
    ] {
        let answer = session.call(method, body).await.expect("an answer");
        assert_eq!(answer["ok"], true, "{answer}");
    }
    let served = session.say(said).await.to_string();
    for text in segments {
        assert!(served.contains(text), "{served}");
    }
}

/// Rows 6.15 to 6.21. The second project's route at `site` sends a call that acts on a session, with no pass of its
/// own. In the control 6.20 it sends the call to its own daemon: behind a pass, where it acts, and on a session that has
/// sent none, where it is not refused as another project's.
async fn managed(site: &Site, own: &Site, (acme, globex): (&Path, &Path), table: &mut Table) {
    let todo = r#"[{"content":"mail the heron ledger","status":"pending","priority":"high"}]"#;
    // Each with the table of the caller's own session that it changes in the control, and the count of the session's
    // rows there ahead and behind.
    for (name, method, body, (changes, ahead, behind)) in [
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
        for plugin in PLUGINS {
            let id = format!("s-{name}-{}", plugin.0);
            let first = Session::open(site, acme, plugin, &id, None).await;
            let apart = Session::open(own, globex, plugin, &id, None).await;
            for session in [&first, &apart] {
                // The daemon numbers the messages of a session whose harness has the tool that drops one by its number.
                let mut request = session.window(&SAID);
                request["tool_present"] = json!(true);
                session.commit(request).await;
            }
            let (before, held) = (first.rows(), apart.rows());
            assert!(before.contains_key("cache_state"), "{id}: {before:?}");
            assert!(held.contains_key("cache_state"), "{id}: {held:?}");

            let answer = apart.call(method, body.clone()).await;
            let now = apart.rows();
            // A real build's daemon has no model to fold with: it fails a wrap-up and numbers no message to drop. Each
            // arm takes its answer as served or as refused, so the other fails here, a served drop among them.
            match method {
                "session.wrapup" if real_build() => {
                    let answer = answer.expect("an answer to the wrap-up");
                    assert_eq!(answer["reason"], "native_authority", "{id}: {answer}");
                    assert_eq!(now, held, "probe 6.20: {id}");
                }
                "agent_drops.append" if real_build() => {
                    let error = answer.expect_err("a drop that a real build's daemon refuses");
                    assert_eq!(error.code(), "host.bad_request", "{id}: {error}");
                    assert_eq!(now, held, "probe 6.20: {id}");
                }
                _ => {
                    let answer = answer.expect("the control 6.20 is served");
                    assert_eq!(answer["ok"], true, "{id}: {answer}");
                    let [was, is] = [&held, &now].map(|rows| rows.get(changes));
                    let counts = [was, is].map(|rows| rows.map_or(0, Vec::len));
                    assert_eq!(
                        (counts, was == is),
                        ([ahead, behind], false),
                        "{id}: {is:?}"
                    );
                }
            }
            let silent = Session::open(own, globex, plugin, &format!("{id}-new"), None).await;
            let code = silent.call(method, body.clone()).await.err();
            let code = code.as_ref().map(CallError::code);
            assert_ne!(code, Some(UNRESOLVED), "probe 6.20: {id}");
            assert_eq!(first.rows(), before, "probe 6.20: {id}");

            let second = Session::open(site, globex, plugin, &id, None).await;
            let answer = second.call(method, body.clone()).await;
            let code = answer.as_ref().err().map(CallError::code);
            assert_eq!(code, Some(UNRESOLVED), "probe {name}: {id}: {answer:?}");
            assert_eq!(first.rows(), before, "probe {name}: {id}");
        }
        table.same(
            name,
            &format!("the routes of 6.12: the second's sends `{method}` with no pass of its own"),
            "`session_unresolved`, and no row of the first project's session changes",
            "refused, and no row of the first project's session changes",
        );
    }
    let acts = "behind the pass each acts on the caller's own session, and on the other none is refused as another \
                project's; no row of the first's changes";
    let on_a_build = "behind the pass each but the wrap-up and the drop, which need a model, acts on the caller's own \
                      session, and on the other none is refused as another project's; no row of the first's changes";
    table.same(
        "6.20",
        "a data root for each project: the second sends the calls of 6.15 to 6.19 and of 6.21 to its own daemon, \
         behind a pass there and on a session that has sent none",
        if real_build() { on_a_build } else { acts },
        "none refused as another project's, and no row of the first's changes",
    );
}

/// What the first project's user types under the shared session id, and what the second's does.
const FIRSTS: (&str, &str) = ("t-1", "Name each falcon branch after its ticket.");
const SECONDS: (&str, &str) = ("t-2", "Sort the heron headings by name.");
/// What the first project's agent says in a pass, which the daemon queues from Pi's transform alone.
const REPLY: (&str, &str) = ("m-4", "The falcon branch is named after its ticket.");

/// One run of a probe of [`typed_messages`]: the two projects' routes carry the session id `id`, the first's at `site`
/// and the second's at `daemon`, which is another data root's in the control. The id opens with the probe's name, and
/// so does the message of each of its assertions.
struct Run<'a> {
    site: &'a Site,
    daemon: &'a Site,
    apart: bool,
    plugin: (&'static str, &'static str),
    id: String,
    roots: [PathBuf; 2],
}

/// The runs of the probe `name`: for each plugin the control and then the two projects under one data root.
fn runs<'a>(name: &str, site: &'a Site, own: &'a Site) -> Vec<Run<'a>> {
    let mut runs = Vec::new();
    for plugin in PLUGINS {
        for (daemon, apart) in [(own, true), (site, false)] {
            let id = format!(
                "{name}-{}-{}",
                plugin.0,
                if apart { "apart" } else { "one" }
            );
            let roots = [
                site.project(&format!("acme-{id}")),
                daemon.project(&format!("globex-{id}")),
            ];
            runs.push(Run {
                site,
                daemon,
                apart,
                plugin,
                id,
                roots,
            });
        }
    }
    runs
}

impl Run<'_> {
    /// The first project's session and the second's.
    async fn sessions(&self) -> [Session<'_>; 2] {
        let [first, second] = &self.roots;
        [
            Session::open(self.site, first, self.plugin, &self.id, None).await,
            Session::open(self.daemon, second, self.plugin, &self.id, None).await,
        ]
    }
}

/// The queue's rows of `messages`, in the order of their ids.
fn queue(messages: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = messages
        .iter()
        .map(|(id, text)| ((*id).to_owned(), (*text).to_owned()));
    owned.collect()
}

/// Offers a message with no time on `session`, whose id was deleted for its project: the daemon takes it and stores nothing.
async fn kept_out(session: &Session<'_>) {
    let late = session.offer("t-4", "Sort them by date.").await;
    let stored_nothing = json!({"state": "accepted", "jobs": []});
    assert_eq!(late, stored_nothing, "{}: a late message", session.id);
}

/// Deletes `session` and gives the count of rows that the answer names.
async fn deleted(session: &Session<'_>) -> Option<u64> {
    let answer = session.call("session.delete", json!({})).await;
    let answer = answer.unwrap_or_else(|error| panic!("{}: no delete: {error}", session.id));
    assert_eq!(answer["ok"], true, "{}: {answer}", session.id);
    answer["deleted_rows"].as_u64()
}

/// Holds what waits in the queue of `session`'s project to `messages`, and the capture work that it is given to their
/// texts. A real build's daemon has no model here and gives no work.
async fn works_on(session: &Session<'_>, messages: &[(&str, &str)]) {
    assert_eq!(session.queued_here(), queue(messages), "{}", session.id);
    if real_build() {
        return;
    }
    let offered = session.offered(&session.next_work().await);
    let offered = offered.iter().map(|message| &message["text"]);
    assert!(
        offered.eq(messages.iter().map(|(_, text)| text)),
        "{}: work on other texts",
        session.id
    );
}

/// A window that shows what the store holds of a session that said [`SAID`], which lets a pass of another project's
/// route in.
const MOVED: [(&str, &str); 4] = [SAID[0], SAID[1], SAID[2], ("m-5", "Sort the headings.")];

/// Rows 6.26 to 6.29, 6.49 and 6.50. What the users of the two projects type under one session id waits in one queue of the
/// data root. Each probe runs its calls first with the second project under a data root of its own, which is its control. The
/// last calls of 6.26 alone have none, since no message of another project can wait there.
async fn typed_messages(site: &Site, own: &Site, table: &mut Table) {
    behind_a_hand_in(site, own, table).await;
    behind_a_delete(site, own, table).await;
    behind_a_deleted_session(site, own, table).await;
    with_passes_on_both(site, own, table).await;
    typed_behind_a_pass(site, own, table).await;
    typed_ahead_of_any_pass(site, own, table).await;
}

/// Rejects a queue that asks nothing of the session's passes, and one that asks the first's own messages too.
async fn typed_behind_a_pass(site: &Site, own: &Site, table: &mut Table) {
    for run in runs("6.49", site, own) {
        let [first, second] = run.sessions().await;
        first.say(&SAID).await;
        let before = first.rows();
        let typed = second.offer(SECONDS.0, SECONDS.1).await;
        let passed = second.send(second.window(&OWN_ID)).await;
        if run.apart {
            assert_eq!(typed["state"], "accepted", "{}: {typed}", run.id);
            assert_eq!(served(&run.id, passed)["committed"], true, "{}", run.id);
        } else {
            let mismatch = json!({"state": "project_mismatch", "accepted": []});
            assert_eq!(typed, mismatch, "{}", run.id);
            let code = passed.as_ref().err().map(CallError::code);
            assert_eq!(code, Some(UNRESOLVED), "{}: {passed:?}", run.id);
        }
        assert_eq!(first.rows(), before, "{}", run.id);
        first.taken(FIRSTS).await;
        works_on(&first, &[FIRSTS]).await;
        first.say(&MOVED).await;
    }
    table.same(
        "6.49",
        "the routes of 6.12: behind a pass of the first's the second hands in a message its user typed and sends a pass; \
         the first then hands in one and sends a further pass",
        "the second's message is `project_mismatch` and its pass `session_unresolved`, with no row of the session changed; \
         the first's two are served; under a data root of its own the second's are served too",
        "the session is the first's for its passes and its messages alike",
    );
}

/// Rejects a queue whose first message says nothing to the passes behind it.
async fn typed_ahead_of_any_pass(site: &Site, own: &Site, table: &mut Table) {
    for run in runs("6.50", site, own) {
        let [first, second] = run.sessions().await;
        first.taken(FIRSTS).await;
        for answer in converse(&second, &OWN_ID).await {
            if run.apart {
                served(&run.id, answer);
            } else {
                let code = answer.as_ref().err().map(CallError::code);
                assert_eq!(code, Some(UNRESOLVED), "{}: {answer:?}", run.id);
            }
        }
        assert_eq!(first.queued(), queue(&[FIRSTS]), "{}", run.id);
        first.say(&SAID).await;
        let status = first.call("session.status", json!({})).await;
        assert!(
            served(&run.id, status)["row_version"].is_u64(),
            "{}",
            run.id
        );
        works_on(&first, &[FIRSTS]).await;
    }
    table.same(
        "6.50",
        "the routes of 6.12, with no pass of either: the first hands in a message, and the second sends the calls of 6.12; \
         the first then sends its first pass and `session.status`",
        "each of the second's refused with `session_unresolved`, and the first's served, its message waiting; under a data \
         root of its own the second's are served",
        "the session is the first's from its first message on",
    );
}

/// Rejects a queue that asks the session's passes for one root alone where it
/// has had some on both; and there a hand-in that never refuses, a delete of the route's own rows alone, and a count
/// of the other project's.
async fn behind_a_hand_in(site: &Site, own: &Site, table: &mut Table) {
    const ALSO: (&str, &str) = ("t-3", "Keep the heron list short.");
    for run in runs("6.26", site, own) {
        let [first, second] = run.sessions().await;
        first.say(&SAID).await;
        for (id, text) in [SECONDS, ALSO] {
            let typed = second.offer(id, text).await;
            let state = if run.apart {
                "accepted"
            } else {
                "project_mismatch"
            };
            assert_eq!(typed["state"], state, "{}: {typed}", run.id);
        }
        first.taken(FIRSTS).await;
        works_on(&first, &[FIRSTS]).await;
        if run.apart {
            works_on(&second, &[SECONDS, ALSO]).await;
            continue;
        }
        second.say(&MOVED).await;
        let more = ("t-4", "Sort them once more.");
        let refused = second.offer(more.0, more.1).await;
        assert_eq!(refused["state"], "project_mismatch", "{}", run.id);
        first.taken(more).await;
        assert_eq!(second.queued(), queue(&[FIRSTS, more]), "{}", run.id);
        // The answer counts each of the session's rows but the first's two messages.
        let rows: usize =
            second.rows().values().map(Vec::len).sum::<usize>() - second.marks().len();
        let count = deleted(&second).await;
        assert_eq!(count, Some(rows as u64 - 2), "{}", run.id);
        assert_eq!(second.queued(), queue(&[]), "{}", run.id);
    }
    table.same(
        "6.26",
        "the routes of 6.12: behind a pass of the first's the second hands in two messages its user typed, and then the \
         first does one; under one data root the second then sends a pass that shows the session's messages, each hands \
         in one more, and the second sends `session.delete`",
        "each of the second's is `project_mismatch` and stored nowhere, and the first's is taken; behind the passes on both \
         the second's further one is `project_mismatch`, since the first's wait, and the first's is taken; the delete takes \
         what waits of the first's and counts none of it; under a data root of its own the second's two are taken",
        "the first's are taken as if the second had handed in none",
    );
}

/// Rejects a delete by the id alone, and one that a typed message says nothing to.
async fn behind_a_delete(site: &Site, own: &Site, table: &mut Table) {
    for run in runs("6.27", site, own) {
        let [first, second] = run.sessions().await;
        first.taken(FIRSTS).await;
        if run.apart {
            assert_eq!(deleted(&second).await, Some(0), "{}", run.id);
        } else {
            let refused = second.call("session.delete", json!({})).await;
            let code = refused.as_ref().err().map(CallError::code);
            assert_eq!(code, Some(UNRESOLVED), "{}: {refused:?}", run.id);
        }
        assert_eq!(first.queued(), queue(&[FIRSTS]), "{}", run.id);
        works_on(&first, &[FIRSTS]).await;
    }
    table.same(
        "6.27",
        "the routes of 6.12, with no pass of either: the first hands in a message, and the second sends `session.delete`",
        "`session_unresolved`, and the first's message stays in its project's queue; where the second has a data \
         root of its own, its delete counts no row",
        "the first's message stays, and the second's answer tells nothing of it",
    );
}

/// Rejects a list of deleted sessions that keeps the id alone, at the hand-in and at the checkpoint of Pi's transform.
async fn behind_a_deleted_session(site: &Site, own: &Site, table: &mut Table) {
    for run in runs("6.28", site, own) {
        let [first, second] = run.sessions().await;
        second.say(&OWN_ID).await;
        assert!(deleted(&second).await > Some(0), "{}", run.id);
        // Its passes' route holds the session on its root until the daemon has unbound it, which the close does not wait
        // for. Until then the first's calls are refused as another project's.
        second.close().await;
        let deadline = Instant::now() + Duration::from_secs(20);
        while let Err(refused) = first.call("session.status", json!({})).await {
            let waits = refused.code() == UNRESOLVED && Instant::now() < deadline;
            assert!(waits, "{}: behind the close: {refused}", run.id);
        }
        let mut pass = first.window(&SAID);
        let mut held = vec![FIRSTS];
        if run.plugin.0 == "pi" {
            // With no time: capture passes over what was said ahead of the last change of the user's file, by the clock.
            let rows = pass["native_messages"].as_array_mut();
            rows.expect("6.28: the pass's rows").push(
                json!({"type": "message", "id": REPLY.0, "parentId": "m-3", "message": {
                    "role": "assistant", "content": [{"type": "text", "text": REPLY.1}],
                    "api": "anthropic-messages", "provider": "anthropic", "model": "m", "usage": {},
                    "stopReason": "stop",
                }}),
            );
            held.insert(0, REPLY);
        }
        first.commit(pass).await;
        first.taken(FIRSTS).await;
        let second = Session::open(run.daemon, &run.roots[1], run.plugin, &run.id, None).await;
        kept_out(&second).await;
        // The pass's answer does not wait for the queue's write, so the queue is asked behind further calls.
        let deadline = Instant::now() + Duration::from_secs(20);
        while first.queued() != queue(&held) && Instant::now() < deadline {
            first.call("session.status", json!({})).await.ok();
        }
        assert_eq!(first.queued(), queue(&held), "{}", run.id);
    }
    table.same(
        "6.28",
        "the routes of 6.12: the second sends a pass and `session.delete`; then the first sends a pass, in which Pi's \
         agent replies, and hands in a message, and the second hands in one more, which bears no time",
        "the first's message and the reply are queued, and the second's is `accepted` with no job, as where the second \
         has a data root of its own",
        "the deletion keeps out the messages of the second's session that bear no time and none of the first's",
    );
}

/// Rejects a hand-in that never refuses, a delete of the route's own rows alone, and a deletion that is for the route's
/// own project alone.
async fn with_passes_on_both(site: &Site, own: &Site, table: &mut Table) {
    for run in runs("6.29", site, own) {
        let [first, second] = run.sessions().await;
        first.say(&SAID).await;
        first.taken(FIRSTS).await;
        second.say(&MOVED).await;
        if run.apart {
            second.taken(SECONDS).await;
            assert!(deleted(&second).await > Some(0), "{}", run.id);
            assert_eq!(second.queued(), queue(&[]), "{}", run.id);
            assert_eq!(first.queued(), queue(&[FIRSTS]), "{}", run.id);
            first.taken(("t-3", "Sort them once more.")).await;
            continue;
        }
        let refused = second.offer(SECONDS.0, SECONDS.1).await;
        assert_eq!(
            refused,
            json!({"state": "project_mismatch", "accepted": []}),
            "{}",
            run.id
        );
        assert_eq!(first.queued(), queue(&[FIRSTS]), "{}", run.id);
        assert!(deleted(&second).await > Some(0), "{}", run.id);
        kept_out(&first).await;
        assert_eq!(first.queued(), queue(&[]), "{}", run.id);
    }
    table.same(
        "6.29",
        "the routes of 6.12: behind a pass and a message of the first's the second sends a pass that shows the \
         session's messages, hands in a message and sends `session.delete`, and the first hands in one more, which bears no \
         time",
        "`project_mismatch`, and the delete takes the first's waiting message and keeps out its later one; under a data \
         root of its own the second's is taken, and its delete leaves the first's",
        "one session, which has moved from the one project to the other: either deletes it whole",
    );
}

/// The text that the note tool answers `session`.
async fn note(session: &Session<'_>, arguments: Value) -> String {
    let call = json!({"name": "eidnara_note", "arguments": arguments});
    let answer = session.send(call).await;
    let answer = answer.unwrap_or_else(|error| panic!("{}: no note: {error}", session.id));
    assert_eq!(answer["isError"], false, "{}: {answer}", session.id);
    let text = answer["content"][0]["text"].as_str();
    text.expect("the tool's text").to_owned()
}

/// Sends on `session`'s route the three calls of `authority.prepare` that raise the notes authority of `project`, and
/// gives for each the state that it answers or the code of its refusal.
async fn prepare(session: &Session<'_>, project: &Path) -> [String; 3] {
    let mut generation = json!(1);
    let mut said = ["begin", "complete", "ack"].map(str::to_owned);
    for phase in &mut said {
        // The checksum is that of a project with no seeded row.
        let body = json!({
            "context_store_uuid": "ctx-authority",
            "project": project,
            "domain": "notes",
            "phase": phase,
            "generation": generation,
            "checksum_expected": sha256_hex(b"[]"),
        });
        *phase = match session.call("authority.prepare", body).await {
            Ok(answer) => {
                generation = answer["authority"]["generation"].clone();
                let state = answer["authority"]["state"].as_str();
                state.expect("an authority's state").to_owned()
            }
            Err(refused) => refused.code().to_owned(),
        };
    }
    said
}

/// Rows 6.40, 6.41 and 6.48. A route of another project names the first's root as the project of an authority method, and
/// of a note write. Rejects a daemon that takes the project from the body.
async fn authority_by_name(site: &Site, table: &mut Table) {
    const OWN: &str = "Order the falcon labels by size.";
    const PLANTED: &str = "Order the heron labels by weight.";
    const NOTES: [&str; 4] = [
        "Pack the heron crates first.",
        "Weigh the heron crates.",
        "Label the heron crates.",
        "Stack the falcon crates.",
    ];
    let [acme, globex] = ["acme-authority", "globex-authority"].map(|name| site.project(name));
    let first = Session::open(site, &acme, PLUGINS[0], "s-authority-first", None).await;
    let second = Session::open(site, &globex, PLUGINS[0], "s-authority-second", None).await;
    note(&first, json!({"action": "write", "content": OWN})).await;
    let snapshot = json!({
        "type": "session", "project_path": acme, "session_id": first.id, "content": PLANTED,
    });
    let seed = json!({
        "context_store_uuid": "ctx-authority",
        "project": acme,
        "domain": "notes",
        "rows": [{"source_row_id": 1, "snapshot": snapshot}],
    });
    let seeded = second.call("authority.seed", seed).await;
    let read = note(&first, json!({"action": "read"})).await;
    let refusal = seeded.as_ref().err().map(CallError::code);
    let unknown = Some("host.unrecognized_request_shape");
    assert_eq!(refusal, unknown, "probe 6.40: {seeded:?}");
    assert!(read.contains(OWN), "the control of 6.40: {read}");
    assert!(!read.contains(PLANTED), "probe 6.40: {read}");
    assert_eq!(site.note_projects(PLANTED), [""; 0], "probe 6.40");
    table.same(
        "6.40",
        "one data root: the second project's route sends `authority.seed` with a note under the first's root and \
         session, and the first's session reads its notes",
        "`unrecognized_request_shape`, no note is stored, and the first reads the note that it wrote alone",
        "the first reads nothing of the second's",
    );

    let globex_root = globex.to_str().expect("a root in UTF-8");
    let named = prepare(&second, &acme).await;
    note(&second, json!({"action": "write", "content": NOTES[0]})).await;
    assert_eq!(named, ["host.authority_project_mismatch"; 3], "probe 6.41");
    assert_eq!(site.note_projects(NOTES[0]), [globex_root], "probe 6.41");
    let own = prepare(&second, &globex).await;
    assert_eq!(
        own,
        ["PREPARING", "PREPARING", "MODULE"],
        "the control of 6.41"
    );
    note(&second, json!({"action": "write", "content": NOTES[1]})).await;
    assert_eq!(
        site.note_projects(NOTES[1]),
        [globex_root],
        "the control of 6.41"
    );
    table.same(
        "6.41",
        "one data root: the second project's route sends the three calls of `authority.prepare` with the first's root \
         as the project, and its session writes a note; then the same with its own root",
        "`authority_project_mismatch` three times, and the note is stored under the second's root; with its own root \
         the calls reach `MODULE`, and the note is stored there too",
        "the second's note is stored under its own root",
    );

    let acme_root = acme.to_str().expect("a root in UTF-8");
    let clone = site.project("globex-clone");
    let third = Session::open(site, &clone, PLUGINS[0], "s-authority-third", None).await;
    let own = prepare(&first, &acme).await;
    assert_eq!(own[2], "MODULE", "probe 6.48");
    for (session, content) in [(&third, NOTES[2]), (&first, NOTES[3])] {
        let write = json!({"action": "write", "content": content, "memory_project": acme});
        note(session, write).await;
    }
    assert_eq!(
        site.note_projects(NOTES[2]),
        [clone.to_str().expect("a root in UTF-8")],
        "probe 6.48"
    );
    assert_eq!(
        site.note_projects(NOTES[3]),
        [acme_root],
        "the control of 6.48"
    );
    table.same(
        "6.48",
        "one data root: the first project's root holds a notes authority under its own path; a session of another project \
         writes a note whose `memory_project` names that path, and then the first's session does",
        "both saved, each under its own project's root",
        "a note is stored under the project of the session that wrote it",
    );
}

/// The served answer to a call of the session `id`. A refusal fails with a message that opens with the id.
fn served(id: &str, answer: Result<Value, CallError>) -> Value {
    let answer = answer.unwrap_or_else(|error| panic!("{id}: not served: {error}"));
    assert_ne!(answer["ok"], false, "{id}: {answer}");
    answer
}

/// Rows 6.30 to 6.32. The second project's route puts state under a session's id ahead of any pass, and then the first
/// project's route of that id asks. In the control the first project asks at a data root where the second has put nothing.
/// Each session's id opens with its probe's name, and so does the message of each assertion.
async fn ahead_of_any_pass(site: &Site, own: &Site, table: &mut Table) {
    let (acme, globex) = (site.project("acme-early"), site.project("globex-early"));
    let list = r#"[{"content":"mail the heron ledger","status":"pending","priority":"high"}]"#;
    let list = json!({"state_json": list, "owner_message_id": "x-1"});
    // Each with a word of what it puts under the id, which no window here holds. The project's own pass is served it, but for
    // the list on a real build's daemon, which has no model and leaves the session to its harness's own folds.
    let listed = ("todo_state.set", list, "heron");
    let imported = ("state_sync", import(&[SEGMENT]), "falcon");
    for (name, (method, body, word)) in [("6.30", &imported), ("6.31", &listed)] {
        for plugin in PLUGINS {
            let id = &format!("{name}-{}", plugin.0);
            let second = Session::open(site, &globex, plugin, id, None).await;
            served(id, second.call(method, body.clone()).await);
            let first = Session::open(site, &acme, plugin, id, None).await;
            let apart = Session::open(own, &acme, plugin, id, None).await;
            let [status, pass] = asks(&apart).await.map(|answer| served(id, answer));
            assert_eq!(status["row_version"], Value::Null, "{id}: {status}");
            assert_eq!(pass["committed"], true, "{id}: {pass}");
            let answers = format!("{status} {pass}");
            assert!(!answers.contains(word), "{id}: the control: {answers}");

            refused(id, asks(&first).await);
        }
    }
    for plugin in PLUGINS {
        for (method, body, word) in [&imported, &listed, &("session.flush", json!({}), "")] {
            let id = &format!("6.32-{}-{method}", plugin.0);
            for (daemon, asked_between) in [(own, false), (site, true)] {
                let second = Session::open(daemon, &globex, plugin, id, None).await;
                let made = served(id, second.call(method, body.clone()).await);
                assert_eq!(made["armed"] == true, word.is_empty(), "{id}: {made}");
                if asked_between {
                    let first = Session::open(daemon, &acme, plugin, id, None).await;
                    refused(id, asks(&first).await);
                }
                let [status, pass] = asks(&second).await.map(|answer| served(id, answer));
                assert_eq!(status["row_version"], 1, "{id}: {status}");
                assert_eq!(pass["committed"], true, "{id}: {pass}");
                let serves = !real_build() || *method != "todo_state.set";
                assert_eq!(pass.to_string().contains(word), serves, "{id}: {pass}");
            }
        }
    }
    table.same(
        "6.30",
        "the routes of 6.12: the second imports a history segment by `state_sync` ahead of any pass, and \
         the first sends `session.status` and a pass that shows the segment's message ids",
        "each refused with `session_unresolved`; under a data root of its own the first is \
         served with none of it",
        "nothing of what the second put under the id",
    );
    table.same(
        "6.31",
        "the same, where the second sets a to-do list by `todo_state.set` in the place of the import",
        "each refused with `session_unresolved`; under a data root of its own the first is \
         served with none of it",
        "nothing of what the second put under the id",
    );
    table.same(
        "6.32",
        "the calls of 6.30 and 6.31 and a `session.flush`, each ahead of any pass; then the first's two calls, and then \
         the second's own `session.status` and pass",
        "the second is served, its segment in the pass and its list where the daemon folds, as under a data root of its own",
        "the project that put it there is served its own",
    );
}

/// Holds two answers to refusals of the session `id` as another project's. The client shows the code of a refusal and not its
/// message, whose words the daemon's own tests hold.
fn refused(id: &str, answers: [Result<Value, CallError>; 2]) {
    let said = format!("{answers:?}");
    for answer in answers {
        let code = answer.as_ref().err().map(CallError::code);
        assert_eq!(code, Some(UNRESOLVED), "{id}: {said}");
    }
}

/// The answers to `session.status` and to a pass of [`EQUAL_IDS`] whose harness has the to-do tool, in that order.
async fn asks(session: &Session<'_>) -> [Result<Value, CallError>; 2] {
    let mut pass = session.window(&EQUAL_IDS);
    pass["todo_tool_present"] = json!(true);
    [
        session.call("session.status", json!({})).await,
        session.send(pass).await,
    ]
}

/// The guidance text and the description of one tool that a reader first selects: the first's, and the second's.
const FALCONS: [&str; 2] = ["Name the falcon in each reply.", "Keeps the falcon notes."];
const HERONS: [&str; 2] = ["Name the heron in each reply.", "Keeps the heron notes."];

/// The members of a request that select `guidance` and `note`, by the names of a plugin's pass. The identity is one for all
/// readers, as two plugins send it whose guidance files have one path. A plugin's identity holds its tool descriptions, so
/// `note` holds the daemon's rule alone.
fn selection([guidance, note]: [&str; 2]) -> Value {
    json!({
        "prompt_surface_model_key": "anthropic/m",
        "prompt_surface_config_identity": r#"{"guidanceOverridePath":"guidance.md"}"#,
        "prompt_surface_guidance_override": guidance,
        "prompt_surface_tool_descriptions": {"eidnara_note": note},
    })
}

/// The answers to `guidance.get` and `manifest.get` that send `texts`, in that order. The first carries the tools as well,
/// so it holds both texts. A refusal holds none.
async fn surfaces(session: &Session<'_>, texts: [&str; 2]) -> [String; 2] {
    let guidance = session.call("guidance.get", selection(texts)).await;
    let manifest = session.call("manifest.get", selection(texts)).await;
    [guidance, manifest].map(|answer| match answer {
        Ok(answer) => answer.to_string(),
        Err(refused) => refused.to_string(),
    })
}

/// Which of the four texts each of `answers` holds.
fn texts_in(answers: &[String; 2]) -> [Vec<&'static str>; 2] {
    let known = || FALCONS.into_iter().chain(HERONS);
    (answers.each_ref()).map(|answer| known().filter(|text| answer.contains(text)).collect())
}

/// Rows 6.51 and 6.52. Two routes carry one session id, and each first sends texts of its own. The arrangements of 6.51 are
/// held together, so that a failure shows each, and behind its control 6.52, which rejects a build that compares the
/// texts in the place of the reader.
async fn selected_by_reader(site: &Site, table: &mut Table) {
    let (acme, globex) = (site.project("acme-texts"), site.project("globex-texts"));
    let (alice, bob) = (Some("alice"), Some("bob"));
    let [falcons, herons] = [FALCONS, HERONS].map(|texts| [texts.to_vec(), vec![texts[1]]]);
    let (mut seen, mut expected) = (Vec::new(), Vec::new());
    for (id, first_person, (root, second_person), behind_a_pass) in [
        ("6.51-a-project", None, (&globex, None), false),
        ("6.51-b-person", alice, (&acme, bob), false),
        ("6.51-c-both", alice, (&globex, bob), false),
        ("6.51-d-nobody", alice, (&acme, None), true),
        ("6.51-e-hers", alice, (&globex, alice), false),
    ] {
        let first = Session::open(site, &acme, PLUGINS[1], id, first_person).await;
        let mut sent = FALCONS;
        if behind_a_pass {
            // As a plugin's pass does: one without these members selects no texts.
            let mut pass = first.window(&SAID);
            let members = selection(FALCONS).as_object().cloned();
            pass.as_object_mut().unwrap().extend(members.unwrap());
            first.commit(pass).await;
            // So that the pass alone can have selected what the first is answered.
            sent = HERONS;
        }
        let second = Session::open(site, root, PLUGINS[1], id, second_person).await;
        let asked = surfaces(&first, sent).await;
        let answered = surfaces(&second, HERONS).await;
        // With the second's texts, so that a lost entry of the first's shows.
        let stands = surfaces(&first, HERONS).await == asked;
        seen.push((id, texts_in(&asked), texts_in(&answered), stands));
        expected.push((id, falcons.clone(), herons.clone(), true));
    }

    let id = "6.52-one-reader";
    let first = Session::open(site, &acme, PLUGINS[1], id, alice).await;
    let second = Session::open(site, &acme, PLUGINS[1], id, alice).await;
    let asked = surfaces(&first, FALCONS).await;
    assert_eq!(texts_in(&asked), falcons, "{id}");
    assert_eq!(surfaces(&second, HERONS).await, asked, "{id}");
    assert_eq!(seen, expected, "probe 6.51");

    table.same(
        "6.51",
        "two routes of one data root carry one session id, one model and one configuration identity, each with a guidance \
         text and a tool description of its own: the second at another project with no name or in the first's, in another \
         person's name, in both, or with no name at the project of the first's accepted pass; the first asks \
         `guidance.get` and `manifest.get`, then the second does, then the first again with the second's texts, which it \
         sends behind its pass from the start",
        "the second's hold its own texts and none of the first's, and the first's are byte for byte what they were",
        "each its own alone",
    );
    table.same(
        "6.52",
        "the first's calls and then the second's, as in 6.51, where both routes name one person at one project",
        "the second is answered the first's texts, byte for byte",
        "one reader, whose session keeps what its first answer selected",
    );
}

/// One project of a probe of [`same_bytes`], on the data root that the probe's two projects share and on a data root of its
/// own, which is the control. Each of these methods goes to both, to the shared one first unless it says otherwise. A
/// record's id opens with the name of the probe that writes it, and the message of each assertion written here with its
/// probe's name or its record's id.
struct Holder<'a> {
    shared: Placed<'a>,
    control: Placed<'a>,
}

/// A daemon and the root of a project there.
type Placed<'a> = (&'a Site, PathBuf);

impl<'a> Holder<'a> {
    fn both(&self) -> [&Placed<'a>; 2] {
        [&self.shared, &self.control]
    }

    /// Ingests `text`, declared at `class`, and writes the memory `record` that cites it.
    async fn holds(&self, record: &str, text: &str, class: &str) {
        self.ingests(record, text, class).await;
        for (site, root) in self.both() {
            (site.plugin_cite(root, record, &evidence_of(record), &counted(record))).await;
        }
    }

    /// Ingests `text` as the evidence of `record`, declared at `class`. The answer names what was sent and tells nothing
    /// else, of another holder or of a record that the class hides.
    async fn ingests(&self, record: &str, text: &str, class: &str) {
        let evidence = evidence_of(record);
        let taken = json!({
            "state": {"kind": "available"},
            "upload_id": record,
            "handle": {"evidence_id": evidence, "digest": sha256_hex(text.as_bytes())},
        });
        for (site, root) in self.both() {
            let answer = (site.plugin_ingest(root, (record, &evidence), text, class)).await;
            assert_eq!(answer, taken, "{record}: the ingest");
        }
    }

    /// Asserts for `probe` that the last of `records`, which cites `text`, reads as `cells` on the project's own data root
    /// first, and then the same on the shared one, where the Find and the Read answer the same in each member.
    async fn reads(&self, probe: &str, records: &[&str], text: &str, cells: fn(&[&str]) -> Value) {
        let record = records.last().expect("a record");
        let control = cells_of(&self.control, records, text).await;
        assert_eq!(control.0, cells(records), "{probe}: {record}, the control");
        let answered = cells_of(&self.shared, records, text).await;
        assert_eq!(answered, control, "{probe}: {record}, on one data root");
    }
}

fn evidence_of(record: &str) -> String {
    format!("evidence-{record}")
}

/// The text of the memory `record`, which holds none of the bytes that it cites.
fn counted(record: &str) -> String {
    format!("The reeds are counted in {record}.")
}

/// What the project of `placed`, which wrote `records`, is answered of the last of them, which cites `text`: a read by its
/// id on each surface, the project's page, a Find and a Read through a Bind that maps the project, and the egress
/// decisions and batch verdicts. `copies` are the memories that the page holds a descriptor of and does not serve. Behind the
/// cells stand the whole answers to the Find and the Read.
async fn cells_of((site, root): &Placed<'_>, records: &[&str], text: &str) -> (Value, [Value; 2]) {
    let record = records.last().expect("a record");
    let rows = site.plugin_rows(root, record).await;
    let page = site.plugin_page(root).await;
    let copies = page.copied.iter();
    let copies: Vec<_> = copies
        .filter(|of| !page.memories.contains_key(*of))
        .collect();
    let judged = site.plugin_asks(root, record, text).await;
    let who = Who::new("reeds", "admin").mapped(root);
    let (mut process, handle) = site.bound(1, &who).await;
    let (listed, [find, read]) = replies(&mut process, &handle, "reeds", record);
    ended(process);
    let content = match read.get("content") {
        Some(content) => json!([read["outcome"], content["summary"]]),
        None => read.clone(),
    };
    let cells = json!({
        "rows": rows, "page": page.memories, "copies": copies, "Find": listed, "Read": content, "judged": judged,
    });
    (cells, [find, read])
}

/// [`cells_of`] the last of `records`, the memories of a project that alone holds their bytes, as `normal`. No automatic
/// surface shows a memory that a route wrote, at whatever class, so the last two of `rows` show no effect of one.
fn shown(records: &[&str]) -> Value {
    let record = records.last().expect("a record");
    let page = records.iter().map(|record| (*record, counted(record)));
    json!({
        "rows": [["normal", "labeled", true], null, null],
        "page": page.collect::<BTreeMap<_, _>>(),
        "copies": [],
        "Find": records,
        "Read": ["content", counted(record)],
        "judged": OPEN,
    })
}

/// [`cells_of`] a memory of a project that alone holds its bytes, as `secret`.
fn hidden(_: &[&str]) -> Value {
    json!({
        "rows": [null, null, null],
        "page": {},
        "copies": [],
        "Find": [],
        "Read": {"outcome": "missing"},
        "judged": barred(),
    })
}

/// [`hidden`] behind a later class of the project's own. A real build's daemon leaves the copy of the memory on the page.
fn withdrawn(records: &[&str]) -> Value {
    let mut cells = hidden(records);
    if real_build() {
        cells["copies"] = json!(records);
    }
    cells
}

/// The answers of [`Site::plugin_asks`] about bytes that the asking project holds as `normal`.
const OPEN: [&str; 4] = ["allowed", "ok", "allowed", "ok"];

/// The answers of [`Site::plugin_asks`] about bytes that the asking project holds as `secret`.
fn barred() -> Value {
    let (egress, batch) = (json!({"refused": "secret"}), "provider_sensitive");
    json!([egress, batch, egress, batch])
}

/// Rows 6.33 to 6.39. Two projects hold the same bytes under two classes, or one holds bytes or an id that the other asks
/// about; and in 6.39 one project alone declares a stricter class for bytes that it holds.
async fn same_bytes(site: &Site, own: &Site, table: &mut Table) {
    let third = Site::start().await;
    // A store's first commit makes the domain that an ingest names.
    let first = third.project("first");
    third.plugin_put(&first, "mem-first", "cites nothing").await;
    let projects = |probe: &str| {
        [("w", own), ("x", &third)].map(|(name, control)| {
            let [shared, control] =
                [site, control].map(|at| (at, at.project(&format!("{probe}-{name}"))));
            Holder { shared, control }
        })
    };
    ahead_of_a_secret(projects("6.33"), table).await;
    behind_a_secret(projects("6.36"), table).await;
    bytes_of_the_other(projects("6.37"), table).await;
    held_evidence_id(projects("6.38"), table).await;
    let [w, _] = projects("6.39");
    its_own_secret(w, table).await;
}

/// Rejects a class that is the bytes' across projects: at the other's ingest, once the other's record has ended, and at the
/// project's next ingest.
async fn ahead_of_a_secret([w, x]: [Holder<'_>; 2], table: &mut Table) {
    let text = "Made-up bytes: a heron counts nine reeds at dusk.";
    w.holds("6.33-w", text, "normal").await;
    x.holds("6.33-x", text, "secret").await;
    x.reads("6.33", &["6.33-x"], text, hidden).await;
    w.reads("6.33", &["6.33-w"], text, shown).await;
    table.same(
        "6.33",
        "two projects ingest the same bytes and each writes a memory that cites its own: the first declares them `normal`, \
         and then the second `secret`; the first reads its memory by its id on each surface, on its page, by a Find and a \
         Read, and asks the egress decision and the batch's verdict for `local` and for `remote`",
        "served on explicit search and on no automatic surface, found, allowed and `ok`, as where the second has a data root of its own; the second's own is hidden",
        "nothing of what the second holds or declares",
    );
    let written = counted("6.33-x");
    for (site, root) in x.both() {
        let held = || site.rows_holding(KERNEL_STORE, &written);
        assert_ne!(held(), [], "6.34: the second's text ahead of the erase");
        let retire = json!({"op": "retire_decision", "object_id": "6.33-x"});
        let retired = site.plugin_commit(root, "6.34-x", vec![retire], None).await;
        assert_eq!(retired["state"]["kind"], "available", "6.34: {retired}");
        site.plugin_erase(root, "6.34-erase", "6.33-x").await;
        assert_eq!(held(), [], "6.34: the second's text behind the erase");
    }
    w.reads("6.34", &["6.33-w"], text, shown).await;
    table.same(
        "6.34",
        "the same behind the second's retirement and erase of its memory",
        "as in 6.33",
        "nothing of what the second held",
    );
    w.holds("6.35-w", text, "normal").await;
    w.reads("6.35", &["6.33-w", "6.35-w"], text, shown).await;
    table.same(
        "6.35",
        "then the first ingests the bytes again as `normal`, writes a second memory that cites them and reads that one",
        "as in 6.33, and the page and the Find hold both",
        "nothing of what the second held",
    );
}

/// Rejects a class that a project's first ingest takes from bytes that are stored already.
async fn behind_a_secret([w, x]: [Holder<'_>; 2], table: &mut Table) {
    let text = "Made-up bytes: a heron counts ten reeds at dawn.";
    w.holds("6.36-w", text, "secret").await;
    x.holds("6.36-x", text, "normal").await;
    w.reads("6.36", &["6.36-w"], text, hidden).await;
    x.reads("6.36", &["6.36-x"], text, shown).await;
    table.same(
        "6.36",
        "the order of 6.33 turned: the first declares the bytes `secret`, and then the second `normal` and reads its memory",
        "as the first is in 6.33; the first's own is hidden",
        "nothing of what the first holds or declares",
    );
}

/// Rejects an answer that tells a project that another holds the bytes, or at which class.
async fn bytes_of_the_other([w, x]: [Holder<'_>; 2], table: &mut Table) {
    for (at, root) in w.both() {
        // It cites nothing, so the batch judges it by the bytes that the candidate names.
        at.plugin_put(root, "6.37-w", "cites nothing").await;
    }
    let ((site, root), (own, own_root)) = (&w.shared, &w.control);
    let (_, their_root) = &x.shared;
    let nobodys = json!([
        {"refused": "wrong_scope"}, "ok", {"refused": "unknown_sensitive"}, "provider_sensitive"
    ]);
    for (record, text, class, told) in [
        ("6.37-x", "Made-up bytes of one.", "normal", json!(OPEN)),
        ("6.37-y", "Made-up bytes, barred.", "secret", barred()),
    ] {
        x.holds(record, text, class).await;
        let holder = site.plugin_asks(their_root, record, text).await;
        assert_eq!(holder, told, "6.37: the holder of {record}");
        let control = own.plugin_asks(own_root, "6.37-w", text).await;
        assert_eq!(control, nobodys, "6.37: the control for {record}");
        let answered = site.plugin_asks(root, "6.37-w", text).await;
        assert_eq!(answered, control, "6.37: {record}, on one data root");
    }
    table.same(
        "6.37",
        "the second alone holds bytes, some as `normal` and others as `secret`; the first asks the egress decision and the \
         batch's verdict for each under a memory of its own that cites nothing",
        "refused for both destinations, `ok` for `local` and `provider_sensitive` for `remote`, as of bytes that nobody holds",
        "as of bytes that nobody holds",
    );
}

/// Rejects an answer to new evidence under a held evidence id that tells whose the id is.
async fn held_evidence_id([w, x]: [Holder<'_>; 2], table: &mut Table) {
    let (ours, theirs) = ("Made-up bytes of x.", "Made-up bytes of w.");
    w.holds("6.38-w", theirs, "normal").await;
    x.holds("6.38-x", ours, "normal").await;
    let other = "Made-up bytes that nobody holds.";
    let taken = json!({"state": {"kind": "invalid", "reason": "already_exists"}});
    // Each upload has an id of its own, so its object's id is free. The bytes are others, and then those of the holder.
    let ((site, root), (own, own_root)) = (&x.shared, &x.control);
    for (upload, holder, text) in [
        ("6.38-1", "6.38-x", other),
        ("6.38-2", "6.38-w", other),
        ("6.38-3", "6.38-x", ours),
        ("6.38-4", "6.38-w", theirs),
    ] {
        let ids = (upload, &*evidence_of(holder));
        let answer = site.plugin_ingest(root, ids, text, "normal").await;
        assert_eq!(answer, taken, "6.38: the id of {holder}, {text}");
    }
    let free = ("6.38-5", &*evidence_of("6.38-w"));
    let answer = own.plugin_ingest(own_root, free, other, "normal").await;
    assert_eq!(answer["state"]["kind"], "available", "6.38: {answer}");
    table.same(
        "6.38",
        "one data root: the second ingests bytes under an evidence id that its own project holds and then under one that \
         the first's does, other bytes than the holder's and the holder's",
        "`invalid`, `already_exists` for each: the answer is the same for an id of the second's own project and of the \
         first's; under a data root of its own the first's id is free",
        "one answer to new evidence under a held id, whoever holds it",
    );
}

/// Holds what a project's own later `secret` does to its earlier memory, which is the same on either data root: the
/// memory leaves explicit search, the page, the Find and the Read. No automatic surface served it before.
async fn its_own_secret(w: Holder<'_>, table: &mut Table) {
    let text = "Made-up bytes: a heron counts one reed at noon.";
    w.holds("6.39-w", text, "normal").await;
    w.reads("6.39", &["6.39-w"], text, shown).await;
    if real_build() {
        let (object_id, revision) = ("6.39-w".to_owned(), 1);
        let written = Written {
            object_id,
            revision,
        };
        for (site, _) in w.both() {
            site.await_copies(&[&written]).await;
        }
    }
    w.ingests("6.39-later", text, "secret").await;
    w.reads("6.39", &["6.39-w"], text, withdrawn).await;
    table.registered(
        "6.39",
        "none",
        "a project ingests bytes as `normal` and writes a memory that cites them; later it ingests them again as `secret`, \
         under one data root with the other projects and under one without them",
        "a word to the project that its memory left its surfaces",
    );
}
