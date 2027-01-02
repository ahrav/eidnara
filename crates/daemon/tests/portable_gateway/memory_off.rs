//! A mapped Bind beside the memory switch. The contract maps a workspace to "the memory that the product's explicit
//! memory tools use for a session started in that directory". Where the user's configuration or the project's own
//! sets `memory.enabled` to `false`, those tools use none: the plugins' kernel client answers `disabled` before any
//! call, and the daemon's memory tool answers "memory is off for this project". These tests hold the gateway
//! to the same: a Bind that maps such a project finds no record of it and reads none.

use std::path::{Path, PathBuf};

use portable_contract::{BindRequest, FindRequest, ReadRequest};
use portable_gateway::{Daemon as Seam, Gateway, MemoryAct};
use serde_json::json;

use super::find::find_request;
use super::write_effects::{Writer, named, order_for, pair_of, put, retire, said, writing};
use super::{ALPHA_ROOT, Daemon, bind_request, decoded, handle_of, mapped, start};
use crate::support::direct_host::request_json;
use crate::support::log_time::text_of;

/// The id of the memory a plugin wrote while memory was on.
pub(super) const KEPT: &str = "kept-before-the-switch";

/// The id of the memory a plugin wrote in the workspace that no statement maps.
pub(super) const UNMAPPED: &str = "kept-in-the-unmapped-workspace";

/// The query of every Find, a word of the kept memories.
const QUERY: &str = "plugin";

/// The memory tool's answers on a route whose memory is on and on one whose memory is off.
const TOOL_ON: &str = "memory reads are served";
pub(super) const TOOL_OFF: &str = "Error: memory is off for this project: a configuration file turns it off, or the daemon could not read one whole (its log names the file), or the operator archived it.";

/// The configuration files of these tests: memory on, memory off, and four more that the daemon reads as off. One
/// holds the switch as a string, the daemon refuses the second for its key of `compaction` that no reader knows, and
/// the last two write the product's own switch and the memory switch in another spelling.
pub(super) const ON: &str = r#"{"memory": {"enabled": true}}"#;
pub(super) const OFF: &str = r#"{"memory": {"enabled": false}}"#;
const OFF_AS_A_STRING: &str = r#"{"memory": {"enabled": "false"}}"#;
const OFF_IN_A_REFUSED_FILE: &str = r#"{"memory": {"enabled": false}, "compaction": {"modle": 1}}"#;
const PRODUCT_OFF: &str = r#"{"enabled": false}"#;
const OFF_IN_OTHER_LETTERS: &str = r#"{"memory": {"Enabled": false}}"#;
/// A user's file that turns memory off beside two values that no line of the log may hold: the daemon warns of the
/// second, whose file is absent.
const OFF_BESIDE_A_VALUE: &str = r#"{"memory": {"enabled": false}, "history_summarizer": {"model": "planted/quincezq"},
    "prompt_surface": {"guidance_override_path": "/quincezq/absent.md"}}"#;

/// The daemon's memory tool, as a plugin's session started at `root` reaches it behind a new route.
pub(super) async fn memory_tool(daemon: &Daemon, root: &Path) -> String {
    let route = daemon.route(root, "opencode", "tool-session").await;
    let call = json!({"name": "eidnara_memory", "arguments": {"action": "get"}});
    let answer = request_json(&daemon.client, route, call).await.to_string();
    daemon
        .client
        .close_route(route)
        .await
        .expect("route closes");
    answer
}

/// The report of a Find on a source of which the binding reached no memory: the word that both releases of the contract
/// state, and beside it that nothing was searched.
pub(super) fn off(source: &str) -> serde_json::Value {
    json!({"source": source, "outcome": "complete", "freshness": "current", "reaches_no_memory": true})
}

/// The bytes a gateway bound as `handle` answers to a Find for a word of the kept memories and to a Read of `key`,
/// both received at [`start`], where the gateway's clock stands. A Find with no term reports the source as the first one
/// does, so no caller here is told that nothing matched in a memory that is off.
pub(super) async fn answers<D: Seam>(gateway: &Gateway<D>, handle: &str, key: &str) -> [String; 2] {
    let find = FindRequest {
        request_id: "f".to_owned(),
        handle: handle.to_owned(),
        query: QUERY.to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 32,
        deadline_ms: 5_000,
        candidates: None,
    };
    let read = ReadRequest {
        request_id: "r".to_owned(),
        handle: handle.to_owned(),
        source: "memory".to_owned(),
        key: key.to_owned(),
        revision: 1,
        deadline_ms: 5_000,
    };
    let found = super::find(gateway, &find).await;
    let without_term = FindRequest {
        query: "?".to_owned(),
        ..find
    };
    let without_term = decoded(&super::find(gateway, &without_term).await);
    assert_eq!(without_term["results"], json!([]), "{without_term}");
    assert_eq!(without_term["sources"], decoded(&found)["sources"]);
    [
        String::from_utf8(found).unwrap(),
        serde_json::to_string(&gateway.read(&read, start()).await).unwrap(),
    ]
}

/// What a gateway newly bound with `request` answers; its binding ends behind the answers.
pub(super) async fn served(daemon: &Daemon, request: &BindRequest, key: &str) -> [String; 2] {
    let mut gateway = daemon.unhurried().with_clock(start);
    let handle = handle_of(&gateway.bind(request).await);
    let answers = answers(&gateway, &handle, key).await;
    end(daemon, gateway).await;
    answers
}

/// Ends the binding of `gateway` and waits until the daemon has released its connection.
pub(super) async fn end<D: Seam>(daemon: &Daemon, gateway: Gateway<D>) {
    let ended = daemon.ended_connections().await;
    drop(gateway);
    daemon.await_ended_connections(ended + 1).await;
}

/// Checks that the answers hold the kept memory of `key`.
pub(super) fn assert_served([found, content]: &[String; 2], key: &str) {
    let (found, content) = (decoded(found.as_bytes()), decoded(content.as_bytes()));
    assert_eq!(found["results"][0]["key"], key, "{found}");
    assert_eq!(content["outcome"], "content", "{content}");
}

/// Checks that the answers are those of a memory that is off: the Find has no result and says that the binding reached no
/// memory, where that of a project that holds none says nothing beside its `complete`. The release of 29 December, and the
/// default branch behind it, answer the second for the first.
pub(super) fn assert_none([found, content]: &[String; 2]) {
    let (found, content) = (decoded(found.as_bytes()), decoded(content.as_bytes()));
    assert_eq!(
        (&found["results"], &found["sources"]),
        (&json!([]), &json!([off("memory")])),
        "found with memory off: {found}"
    );
    assert_eq!(
        content["outcome"], "missing",
        "read with memory off: {content}"
    );
}

/// A checkout `name` in the daemon's scratch directory.
pub(super) fn checkout(daemon: &Daemon, name: &str) -> PathBuf {
    checkout_in(daemon.scratch.path(), name)
}

/// A checkout `name` in `directory`.
pub(super) fn checkout_in(directory: &Path, name: &str) -> PathBuf {
    let checkout = std::fs::canonicalize(directory).unwrap().join(name);
    std::fs::create_dir_all(checkout.join(".git")).unwrap();
    checkout
}

/// The project's own tier under its root, which may turn memory off for the project.
pub(super) fn project_tier(_: &Daemon, checkout: &Path) -> PathBuf {
    checkout.join(".eidnara/eidnara.jsonc")
}

/// The user's tier under the configuration home, which may turn memory off for every project.
pub(super) fn user_tier(daemon: &Daemon, _: &Path) -> PathBuf {
    let config_home = daemon.scratch.path().join("config-home");
    config_home.join("eidnara/eidnara.jsonc")
}

/// Writes `config` as the tier at `file`, and checks that the daemon reads its switch for a new route at
/// `checkout`: the memory tool answers there by the configuration the route was opened with.
pub(super) async fn switch_memory(daemon: &Daemon, checkout: &Path, file: &Path, config: &str) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, config).unwrap();
    let tool = memory_tool(daemon, checkout).await;
    let expected = if config == ON { TOOL_ON } else { TOOL_OFF };
    assert!(tool.contains(expected), "{tool}");
}

/// A project a plugin wrote one memory in, served through a mapped Bind before `tier` holds `off` and not
/// after. The first Bind is the control that the memory is there to find, and the memory tool's answer the control
/// that the daemon read the switch for a route at this root.
async fn a_project_that_turns_memory_off_is_served_no_more(
    tier: fn(&Daemon, &Path) -> PathBuf,
    off: &str,
) {
    let daemon = Daemon::start().await;
    let checkout = checkout(&daemon, "checkout");
    daemon.plugin_put(&checkout, KEPT).await;
    assert_served(
        &served(&daemon, &mapped("b-on", "ws-switch", &checkout), KEPT).await,
        KEPT,
    );
    let tool = memory_tool(&daemon, &checkout).await;
    assert!(tool.contains(TOOL_ON), "{tool}");

    switch_memory(&daemon, &checkout, &tier(&daemon, &checkout), off).await;
    assert_none(&served(&daemon, &mapped("b-off", "ws-switch", &checkout), KEPT).await);
}

#[tokio::test]
async fn a_mapped_bind_serves_nothing_of_a_project_whose_own_config_turns_memory_off() {
    a_project_that_turns_memory_off_is_served_no_more(project_tier, OFF).await;
}

#[tokio::test]
async fn a_mapped_bind_serves_nothing_of_a_project_once_the_user_turns_memory_off() {
    a_project_that_turns_memory_off_is_served_no_more(user_tier, OFF).await;
}

#[tokio::test]
async fn a_mapped_bind_serves_nothing_of_a_project_whose_own_config_holds_the_switch_as_a_string() {
    a_project_that_turns_memory_off_is_served_no_more(project_tier, OFF_AS_A_STRING).await;
}

#[tokio::test]
async fn a_mapped_bind_serves_nothing_of_a_project_once_a_refused_user_file_turns_memory_off() {
    a_project_that_turns_memory_off_is_served_no_more(user_tier, OFF_IN_A_REFUSED_FILE).await;
}

/// The product's own switch, which the plugins follow in the user's file. A daemon that leaves it to them serves the
/// memory here, and one that refuses the Bind tells the host of it.
#[tokio::test]
async fn a_mapped_bind_serves_nothing_of_a_project_once_the_user_turns_the_product_off() {
    a_project_that_turns_memory_off_is_served_no_more(user_tier, PRODUCT_OFF).await;
}

#[tokio::test]
async fn a_mapped_bind_serves_nothing_of_a_project_whose_own_config_turns_the_product_off() {
    a_project_that_turns_memory_off_is_served_no_more(project_tier, PRODUCT_OFF).await;
}

#[tokio::test]
async fn a_mapped_bind_serves_nothing_of_a_project_once_the_user_writes_the_switch_as_enabled_in_other_letters()
 {
    a_project_that_turns_memory_off_is_served_no_more(user_tier, OFF_IN_OTHER_LETTERS).await;
}

/// The daemon's log names the file and the key that turned a route's memory off at its open: a switch in other
/// letters by the path of the user's file, and a project's `"enabled": false` by its file's name alone. The same text
/// in the user's file is written as it should be and gets no line; the two lines beside it are the control that one
/// would be found. A daemon that reads the rule and writes no such line leaves a person with memory off and nothing
/// that says why, and fails here.
#[tokio::test]
async fn the_daemons_log_names_the_key_that_turned_a_routes_memory_off() {
    let daemon = Daemon::start().await;
    let checkout = checkout(&daemon, "checkout");
    let user = user_tier(&daemon, &checkout);
    let project = project_tier(&daemon, &checkout);
    switch_memory(&daemon, &checkout, &user, OFF_IN_OTHER_LETTERS).await;
    switch_memory(&daemon, &checkout, &user, PRODUCT_OFF).await;
    switch_memory(&daemon, &checkout, &user, ON).await;
    switch_memory(&daemon, &checkout, &project, PRODUCT_OFF).await;

    let Daemon {
        fixture, client, ..
    } = daemon;
    client.close().await.expect("client closes");
    let log = fixture.shutdown().stderr;
    let user = user.display();
    let of_the_user = format!(
        r#"daemon: config warning: config file {user}: "Enabled" in "memory" counts as false (the switch is /memory/enabled)"#
    );
    let of_the_project = r#"daemon: config warning: config file .eidnara/eidnara.jsonc of the bound project: "enabled" counts as false (the switch is /memory/enabled)"#;
    for line in [of_the_user.as_str(), of_the_project] {
        let logged = |own: &str| text_of(own) == Some(line);
        assert!(log.lines().any(logged), "{line}: {log}");
    }
    let own = format!(r#"config file {user}: "enabled""#);
    assert!(!log.contains(&own), "{log}");
}

/// No answer tells whether a project whose memory is off holds memory: once the user turned memory off, a project
/// that holds one, an unmapped workspace that holds one and a project that holds none answer the same bytes, and not those
/// that the last answered while its memory was on, whose Find was a search with no match. The daemon's output names
/// none of them: it holds no memory's id, no root of a binding and not the query, where it holds the lines of the
/// configuration files that the last Binds found malformed. It names the user's file, and holds no value of one:
/// neither the model nor the guidance file that stand beside the switch, in the whole file and in the one cut short
/// behind it.
#[tokio::test]
async fn with_memory_off_no_answer_tells_whether_a_project_holds_memory() {
    let daemon = Daemon::start().await;
    let [holding, empty] = ["holding", "empty"].map(|name| checkout(&daemon, name));
    daemon.plugin_put(&holding, KEPT).await;
    daemon.plugin_put(Path::new(ALPHA_ROOT), UNMAPPED).await;
    let tier = user_tier(&daemon, &empty);
    let holding = mapped("b-1", "ws-holding", &holding);
    let unmapped = bind_request("b-2", &[1], "ws-alpha", "p-1");
    let none = mapped("b-3", "ws-empty", &empty);
    assert_served(&served(&daemon, &holding, KEPT).await, KEPT);
    assert_served(&served(&daemon, &unmapped, UNMAPPED).await, UNMAPPED);
    let [of_empty, read_of_empty] = served(&daemon, &none, KEPT).await;
    let of_empty = decoded(of_empty.as_bytes());
    let complete = json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    assert_eq!(of_empty["sources"], complete);
    assert_eq!(of_empty["results"], json!([]));

    switch_memory(&daemon, &empty, &tier, OFF_BESIDE_A_VALUE).await;
    let of_none = served(&daemon, &none, KEPT).await;
    assert_none(&of_none);
    assert_eq!(
        read_of_empty, of_none[1],
        "a Read tells no memory that is off from an empty one"
    );
    for (request, key) in [(&holding, KEPT), (&unmapped, UNMAPPED), (&none, KEPT)] {
        let answers = served(&daemon, request, key).await;
        assert_eq!(answers, of_none, "{}", request.workspace);
    }

    let malformed = project_tier(&daemon, &empty);
    std::fs::create_dir_all(malformed.parent().unwrap()).unwrap();
    std::fs::write(&malformed, "{ memory: 1 }").unwrap();
    assert_eq!(served(&daemon, &none, KEPT).await, of_none);
    let cut = OFF_BESIDE_A_VALUE.strip_suffix('}').unwrap();
    std::fs::write(&tier, cut).unwrap();
    assert_eq!(served(&daemon, &none, KEPT).await, of_none);
    let roots = [&holding, &none].map(|request| request.directory.clone().unwrap());
    let Daemon {
        fixture, client, ..
    } = daemon;
    client.close().await.expect("client closes");
    let output = fixture.shutdown();
    let written = format!("{}{}", output.stdout, output.stderr);
    for shown in [
        "bound project is not valid JSONC".to_owned(),
        format!("{} is not valid JSONC", tier.display()),
        format!("{} was read whole and turns memory off", tier.display()),
        "prompt_surface.guidance_override_path could not be read".to_owned(),
    ] {
        assert!(written.contains(&shown), "{shown}: {written}");
    }
    // The path of the user's file may stand in the log, and its directory's name can hold a word of the scan.
    let written = written.replace(tier.to_str().unwrap(), "");
    let [holding, empty] = &roots;
    for named in [
        KEPT, UNMAPPED, QUERY, ALPHA_ROOT, holding, empty, "quincezq",
    ] {
        assert!(!written.contains(named), "{named}: {written}");
    }
}

/// A binding keeps the switch it was made under until it ends: one made while memory is on serves the memory behind
/// a change to `false`, and one made while it is off serves none behind a change to `true`. In each direction the
/// older binding is first asked once a newer one, made by the same request, holds the other setting. So a gate that
/// loads the configuration at a request, also at the first alone, and one keyed on the newest binding fail here.
#[tokio::test]
async fn a_binding_keeps_the_switch_it_was_made_under_until_it_ends() {
    let daemon = Daemon::start().await;
    let checkout = checkout(&daemon, "checkout");
    let tier = project_tier(&daemon, &checkout);
    daemon.plugin_put(&checkout, KEPT).await;
    let request = mapped("b-1", "ws-switch", &checkout);

    let mut made_on = daemon.unhurried().with_clock(start);
    let on = handle_of(&made_on.bind(&request).await);
    switch_memory(&daemon, &checkout, &tier, OFF).await;
    let mut made_off = daemon.unhurried().with_clock(start);
    let off = handle_of(&made_off.bind(&request).await);
    assert_served(&answers(&made_on, &on, KEPT).await, KEPT);
    end(&daemon, made_on).await;

    switch_memory(&daemon, &checkout, &tier, ON).await;
    let mut made_on = daemon.unhurried().with_clock(start);
    let on = handle_of(&made_on.bind(&request).await);
    assert_none(&answers(&made_off, &off, KEPT).await);
    assert_served(&answers(&made_on, &on, KEPT).await, KEPT);
    end(&daemon, made_off).await;
    end(&daemon, made_on).await;
}

/// A project's checkout, its own tier, which may turn its memory off, and the Bind of a writing binding that maps it.
fn switched(daemon: &Daemon) -> (PathBuf, PathBuf, BindRequest) {
    let directory = checkout(daemon, "checkout");
    let tier = project_tier(daemon, &directory);
    let mut request = writing("ws-switch", "p-1", "s-1");
    let of_project = mapped("b-1", "ws-switch", &directory);
    (request.directory, request.existing_project) = (of_project.directory, true);
    (directory, tier, request)
}

/// Checks that a Find of the writer's binding says that nothing was searched.
async fn assert_finds_off(writer: &Writer) {
    let request = find_request(&writer.handle, "velvet", 32);
    let found = decoded(&super::find(&writer.gateway, &request).await);
    assert_eq!(found["results"], json!([]), "{found}");
    assert_eq!(found["sources"], json!([off("memory")]), "{found}");
}

/// O1.3: an operator's archive reaches a binding that stands, of either version and with its first Find behind the archive
/// or ahead of it. Each then says that nothing was searched, in the same bytes for a workspace that holds the record and
/// for one that never held any, and behind the restore each finds the record again. Rejects the release of 29 December,
/// whose answer under the archive is that of a search with no match.
#[tokio::test]
async fn an_archived_workspace_says_that_nothing_was_searched_until_its_restore() {
    let daemon = Daemon::start().await;
    daemon.plugin_put(Path::new(ALPHA_ROOT), UNMAPPED).await;
    let mut bindings = Vec::new();
    for (workspace, version) in [("ws-alpha", 1), ("ws-alpha", 2), ("ws-never", 1)] {
        for asks_ahead in [true, false] {
            let mut gateway = daemon.unhurried().with_clock(start);
            let request = bind_request("b-1", &[version], workspace, "p-1");
            let handle = handle_of(&gateway.bind(&request).await);
            if asks_ahead && workspace == "ws-alpha" {
                assert_served(&answers(&gateway, &handle, UNMAPPED).await, UNMAPPED);
            }
            bindings.push((workspace, gateway, handle));
        }
    }
    for workspace in ["ws-alpha", "ws-never"] {
        order_for(&daemon, workspace, MemoryAct::Archive).await;
    }
    let mut told = Vec::new();
    for (_, gateway, handle) in &bindings {
        let answers = answers(gateway, handle, UNMAPPED).await;
        assert_none(&answers);
        told.push(answers);
    }
    assert!(told.iter().all(|answers| *answers == told[0]), "{told:?}");
    order_for(&daemon, "ws-alpha", MemoryAct::Restore).await;
    for (workspace, gateway, handle) in &bindings {
        let answers = answers(gateway, handle, UNMAPPED).await;
        if *workspace == "ws-alpha" {
            assert_served(&answers, UNMAPPED);
        } else {
            assert_none(&answers);
        }
    }
}

/// A store with no commit gives a Find a page at the state 0, as a route whose memory is off gets one. The daemon tells
/// the two apart, and so does the answer: a Find of the store is a whole search with no match while memory is on, on a
/// binding of either version, and says that nothing was searched while it is off. Rejects a gateway that takes each page
/// at 0 for a memory that is off, and the release of 29 December, which takes each for a store with no commit.
#[tokio::test]
async fn a_store_with_no_commit_is_told_from_a_memory_that_is_off() {
    let daemon = Daemon::start().await;
    let tier = user_tier(&daemon, daemon.scratch.path());
    let complete = json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    for version in [1, 2] {
        let request = bind_request("b-1", &[version], "ws-alpha", "p-1");
        switch_memory(&daemon, Path::new(ALPHA_ROOT), &tier, ON).await;
        let [found, _] = served(&daemon, &request, UNMAPPED).await;
        assert_eq!(decoded(found.as_bytes())["sources"], complete);
        // Read while memory is on: a route whose memory is off is told 0 whatever the store holds.
        assert_eq!(daemon.tip().await, 0, "the store holds a commit");
        switch_memory(&daemon, Path::new(ALPHA_ROOT), &tier, OFF).await;
        assert_none(&served(&daemon, &request, UNMAPPED).await);
    }
}

/// Shared acceptance case 4, the switch: a record that is deleted while memory is off stays absent once it is on again.
/// The binding made while memory was on keeps its switch, so its `retire` takes effect behind the change to `false`: it
/// read the pair as content ahead of it, and reads it as `missing` and finds the record beside it alone behind it,
/// where a binding made since is told that nothing was searched. Behind the change back to `true` a new
/// binding finds the record beside it alone and reads the retired pair as `missing`. The record beside it is the control
/// that the new binding is served the project's memory. A daemon that serves, behind the switch, what stood when memory
/// went off answers the retired record there and fails.
#[tokio::test]
async fn a_record_retired_while_memory_is_off_stays_absent_once_it_is_on_again() {
    let daemon = Daemon::start().await;
    let (directory, tier, request) = switched(&daemon);
    let made_on = Writer::of(daemon.unhurried(), &request).await;
    let gone = pair_of(&made_on.write("gone", put("a velvet harbor")).await);
    let kept = pair_of(&made_on.write("kept", put("a velvet quay")).await);

    switch_memory(&daemon, &directory, &tier, OFF).await;
    let made_off = Writer::of(daemon.unhurried(), &request).await;
    let none = || assert_finds_off(&made_off);
    none().await;
    assert_eq!(made_on.read(&gone).await["outcome"], "content");
    let retired = made_on.write("retire", retire(&gone)).await;
    assert_eq!(retired, named("written", &gone));
    assert_eq!(made_on.read(&gone).await, said("missing"));
    assert_eq!(made_on.found("velvet").await, [&*kept.0]);
    none().await;
    assert_eq!(made_off.read(&gone).await, said("missing"));

    switch_memory(&daemon, &directory, &tier, ON).await;
    let behind = Writer::of(daemon.unhurried(), &request).await;
    assert_eq!(behind.found("velvet").await, [&*kept.0]);
    assert_eq!(behind.read(&gone).await, said("missing"));
    assert_eq!(behind.read(&kept).await["outcome"], "content");
    none().await;
    for writer in [made_on, made_off, behind] {
        end(&daemon, writer.gateway).await;
    }
}

/// Shared acceptance case 4, a deletion that was owed: a `retire` that a binding made while memory was off was answered
/// `denied` changed nothing. Sent again on a binding made once memory is on, ahead of that binding's first Find, it is
/// `written`, and the Find names nothing of the record. The tests beside this one search first and retire then. A daemon
/// that held the denial against the `write_id`, or whose Find still named the record behind the `written`, fails here.
#[tokio::test]
async fn a_retire_denied_while_memory_was_off_is_written_ahead_of_the_first_find_behind_it() {
    let daemon = Daemon::start().await;
    let (directory, tier, request) = switched(&daemon);
    let made_on = Writer::of(daemon.unhurried(), &request).await;
    let gone = pair_of(&made_on.write("gone", put("a velvet harbor")).await);
    switch_memory(&daemon, &directory, &tier, OFF).await;
    let made_off = Writer::of(daemon.unhurried(), &request).await;
    assert_eq!(made_off.write("owed", retire(&gone)).await, said("denied"));
    switch_memory(&daemon, &directory, &tier, ON).await;
    let behind = Writer::of(daemon.unhurried(), &request).await;
    let owed = behind.write("owed", retire(&gone)).await;
    assert_eq!(owed, named("written", &gone));
    assert_eq!(behind.found("velvet").await, Vec::<String>::new());
    for writer in [made_on, made_off, behind] {
        end(&daemon, writer.gateway).await;
    }
}
