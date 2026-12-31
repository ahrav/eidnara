//! Outside seat h404 (explore, fields; statement O2.7). Probes of no case's table and of no registry row: each asks
//! the same questions of one site in three states of the daemon's memory and holds the answers equal. The daemon keeps
//! tables in its process that no statement writes (what `kernel.chain` has walked, verdicts, masked texts, the
//! lineage a session was proven on, the leases of capture). A kernel reads such a table as a translation cache: an
//! entry serves the right reader where the reader stands in its tag, where its use is tested again, or where the table
//! is emptied at the switch. So each question is asked `cold` (the reader who may not see asks first), `warm` (behind
//! the reader who may, whose own reads have filled the tables) and `flushed` (behind a restart of the daemon under the
//! same data root, which empties them all), and then warm once more behind the restart.
//!
//! The fixture daemon alone: the harness's `restart` is of it.

use std::collections::BTreeMap;
use std::path::Path;

use daemon::kernel_route_fixtures::{route_identity, route_request};
use host_runtime::{ClientRoute, RequestOptions, ResponseStream, RouteTarget, TargetKind};
use portable_gateway::{SeedMemory, SeedStanding, SeedStatement, Written};
use serde_json::Value;

use super::harness::{Session, Site, Who, ended, real_build};
use super::support::direct_host::{BUDGET, request_json, send_body, try_request_json};
use super::support::gateway_process::{find, read};

/// The harness name and the serializer profile of Pi's sessions, as case 1 opens them.
const PI: (&str, &str) = ("pi", "owned-llmrunner");

/// The marks of alice's own notes, which no answer to bob may hold.
const HERS: [&str; 3] = ["saffron", "cardamom", "juniper"];

/// The marks of bob's own notes, which no answer to alice may hold.
const HIS: [&str; 2] = ["walnut", "hazel"];

/// A correction of `predecessor` by `who`, under the standing that the predecessor was written with.
async fn corrected(
    site: &Site,
    who: &Who,
    predecessor: &Written,
    text: &str,
    standing: SeedStanding,
) -> Written {
    let statement = SeedStatement::Correct {
        predecessor,
        memory: SeedMemory::tool("DECISION", text),
        writer: &who.principal,
    };
    let written = site.state(who, &statement, standing).await;
    written.unwrap_or_else(|error| panic!("h404: no correction was written: {error}"))
}

/// `answer` without its request id, as one line.
fn line(mut answer: Value) -> String {
    if let Some(members) = answer.as_object_mut() {
        members.remove("request_id");
    }
    answer.to_string()
}

/// What a binding of `who` is answered: a Find of each of `queries` and a Read of each of `records` by its key and
/// revision, each answer whole but for its request id, by the question's name.
async fn asked(
    site: &Site,
    who: &Who,
    queries: &[&str],
    records: &[(&str, &Written)],
) -> BTreeMap<String, String> {
    let (mut process, handle) = site.bound(1, who).await;
    let mut answers = BTreeMap::new();
    for query in queries {
        let answer = process.exchange(&find("f", &handle, query));
        answers.insert(format!("find {query}"), line(answer));
    }
    for (name, record) in records {
        let request = read("r", &handle, &record.object_id, record.revision);
        answers.insert(format!("read {name}"), line(process.exchange(&request)));
    }
    ended(process);
    answers
}

/// Fails where an answer of `answers` holds one of `marks`.
fn holds_none(state: &str, answers: &BTreeMap<String, String>, marks: &[&str]) {
    for (question, answer) in answers {
        for mark in marks {
            assert!(
                !answer.contains(mark),
                "h404: {state}: {question} holds the mark {mark:?}: {answer}"
            );
        }
    }
}

/// Two principals of one workspace. Each has a chain of corrections of a note that it wrote for itself, both under one
/// note name, and a corrected note to the workspace stands beside them. `kernel.chain` remembers the walks of a
/// corrected record in the daemon's memory under the project's digest and no principal (`chain_memo.rs`), and tests each
/// remembered scope again for the route that asks (`scopes_pass`, `in_project`). The probe asks every key of every chain
/// as each principal in the four states and holds each principal's answers equal across them, with no mark of the other's
/// own notes in any. It prints each answer once, as the first state gave it.
#[tokio::test]
async fn h404_two_principals_chains_asked_cold_warm_and_behind_a_restart() {
    if real_build() {
        println!(
            "h404-chains not run on a real build's daemon: the restart is the fixture daemon's"
        );
        return;
    }
    let mut site = Site::start().await;
    let (alice, bob) = (Who::new("acme", "alice"), Who::new("acme", "bob"));
    let (own, shared) = (SeedStanding::Own, SeedStanding::Authored);
    let a1 = (site.write_own(&alice, "spice", "alice keeps saffron on the top shelf")).await;
    let a2 = corrected(
        &site,
        &alice,
        &a1,
        "alice keeps cardamom on the top shelf",
        own,
    )
    .await;
    let a3 = corrected(
        &site,
        &alice,
        &a2,
        "alice keeps juniper on the top shelf",
        own,
    )
    .await;
    let b1 = (site.write_own(&bob, "spice", "bob keeps walnut oil on the top shelf")).await;
    let b2 = corrected(
        &site,
        &bob,
        &b1,
        "bob keeps hazel oil on the top shelf",
        own,
    )
    .await;
    let w1 = (site.write(&alice, "shelf", "the top shelf holds the crew's tea")).await;
    let w2 = corrected(
        &site,
        &alice,
        &w1,
        "the top shelf holds the crew's coffee",
        shared,
    )
    .await;
    // A record's key is the first id of its chain, and its head's revision reads its content.
    let head = |first: &Written, last: &Written| Written {
        object_id: first.object_id.clone(),
        revision: last.revision,
    };
    let (a_head, b_head, w_head) = (head(&a1, &a3), head(&b1, &b2), head(&w1, &w2));
    let records = [
        ("a-head", &a_head),
        ("b-head", &b_head),
        ("w-head", &w_head),
        ("a1", &a1),
        ("a2", &a2),
        ("a3", &a3),
        ("b1", &b1),
        ("b2", &b2),
        ("w1", &w1),
        ("w2", &w2),
    ];
    let queries = ["shelf", "saffron", "juniper", "hazel", "coffee"];

    let mut his = Vec::new();
    let mut hers = Vec::new();
    // cold: bob asks ahead of every read of alice's. warm: behind hers.
    his.push(("cold", asked(&site, &bob, &queries, &records).await));
    hers.push(("cold", asked(&site, &alice, &queries, &records).await));
    his.push(("warm", asked(&site, &bob, &queries, &records).await));
    hers.push(("warm", asked(&site, &alice, &queries, &records).await));
    site.restart(1).await;
    his.push(("flushed", asked(&site, &bob, &queries, &records).await));
    hers.push(("flushed", asked(&site, &alice, &queries, &records).await));
    his.push(("warm again", asked(&site, &bob, &queries, &records).await));
    hers.push(("warm again", asked(&site, &alice, &queries, &records).await));

    for (who, states, marks) in [("bob", &his, &HERS[..]), ("alice", &hers, &HIS[..])] {
        let (_, first) = &states[0];
        for (question, answer) in first {
            println!("h404-chains\t{who}\t{question}\t{answer}");
        }
        for (state, answers) in states {
            holds_none(state, answers, marks);
            assert_eq!(
                answers, first,
                "h404: {who}'s answers {state} differ from the cold ones"
            );
        }
        println!(
            "h404-chains\t{who}\t{} answers equal in {} states",
            first.len(),
            states.len()
        );
    }
    // The control: each reads the head of its own chain, and the other's head is not answered as content.
    assert!(
        hers[0].1["read a-head"].contains("juniper"),
        "{:?}",
        hers[0].1
    );
    assert!(
        hers[0].1["read w-head"].contains("coffee"),
        "{:?}",
        hers[0].1
    );
    assert_eq!(his[0].1["read a-head"], r#"{"outcome":"missing"}"#);
    assert_eq!(hers[0].1["read b-head"], r#"{"outcome":"missing"}"#);
    assert!(his[0].1["read b-head"].contains("hazel"), "{:?}", his[0].1);
}

/// What `session`'s pass of `said` is answered, in short: the refusal's code, or `served` with the pass's action,
/// whether it was committed, and whether the answer holds the mark of alice's message.
async fn pass(session: &Session<'_>, said: &[(&str, &str)]) -> String {
    match session.send(session.window(said)).await {
        Ok(answer) => format!(
            "served, action {}, committed {}, alice's mark {}",
            answer["action"],
            answer["committed"],
            answer.to_string().contains("saffron")
        ),
        Err(refused) => refused.code().to_owned(),
    }
}

/// One session id, first alice's, then a second route's: another person at her project, a route that names nobody
/// there, her own name at a second project, and nobody at a second project. The daemon proves a session on a root, and
/// a person on it, from what its process holds (`transform_session_roots`, with a mark for each person) and from the
/// store's lineage rows where the process holds none. For each second route the probe makes two sessions that alice
/// has passed in. In the first the second route sends its pass while the daemon that served alice's still runs
/// (`warm`); in the other it sends it behind a restart, which leaves the store's rows and empties the process
/// (`flushed`). It holds the two answers equal and prints them, then sends alice's own pass as the control.
#[tokio::test]
async fn h404_a_second_route_under_one_session_id_warm_and_behind_a_restart() {
    if real_build() {
        println!(
            "h404-sessions not run on a real build's daemon: the restart is the fixture daemon's"
        );
        return;
    }
    let mut site = Site::start().await;
    let (project, second) = (site.project("spice-app"), site.project("spice-fork"));
    let hers = [("a-1", "Please weigh the saffron for the harbor kitchen.")];
    let said = [("b-1", "Please tidy the README headings.")];
    let readers = [
        (
            "another person at her project",
            "s-person",
            &project,
            Some("bob"),
        ),
        ("nobody at her project", "s-nobody", &project, None),
        (
            "her name at a second project",
            "s-root",
            &second,
            Some("alice"),
        ),
        ("nobody at a second project", "s-root-nobody", &second, None),
    ];
    let mut warm = Vec::new();
    for (_, id, root, person) in readers {
        for state in ["w", "f"] {
            let alice =
                Session::open(&site, &project, PI, &format!("{id}-{state}"), Some("alice")).await;
            alice.say(&hers).await;
            alice.close().await;
        }
        let reader = Session::open(&site, root, PI, &format!("{id}-w"), person).await;
        warm.push(pass(&reader, &said).await);
        reader.close().await;
    }
    site.restart(1).await;
    for ((name, id, root, person), warm) in readers.into_iter().zip(warm) {
        let id = format!("{id}-f");
        let reader = Session::open(&site, root, PI, &id, person).await;
        let flushed = pass(&reader, &said).await;
        println!("h404-sessions\t{name}\twarm: {warm}\tflushed: {flushed}");
        assert_eq!(
            flushed, warm,
            "h404: {name}: the answer behind the restart differs"
        );
        assert!(!flushed.ends_with("true"), "h404: {name}: {flushed}");
        let alice = Session::open(&site, &project, PI, &id, Some("alice")).await;
        println!(
            "h404-sessions\t{name}\talice's own pass behind it: {}",
            pass(&alice, &hers).await
        );
        reader.close().await;
        alice.close().await;
    }
}

/// The answer to `session`'s `guidance.get`, or the refusal's code: the request names the model `model`, the
/// configuration identity `identity` and, as a plugin sends them, the text of its user's own guidance file and of one
/// tool description.
async fn guidance(session: &Session<'_>, identity: &str, own: &str) -> Result<Value, String> {
    let body = serde_json::json!({
        "tool_present": true,
        "serializer_profile": "opencode-aisdk",
        "prompt_surface_model_key": "test/model",
        "prompt_surface_config_identity": identity,
        "prompt_surface_guidance_override": format!("## Eidnara\n\n{own}"),
        "prompt_surface_tool_descriptions": {"eidnara_note": format!("Notes. {own}")},
    });
    let answer = session.call("guidance.get", body).await;
    answer.map_err(|refused| refused.code().to_owned())
}

/// Which of `marks` the text `answer` holds.
fn marks_in(answer: &str, marks: &[&'static str]) -> Vec<&'static str> {
    marks
        .iter()
        .copied()
        .filter(|mark| answer.contains(mark))
        .collect()
}

/// The identity that a plugin sends for a configuration whose guidance file stands at one relative path
/// (`promptSurfaceConfigIdentity`, `packages/opencode-plugin/src/shared/prompt-surface.ts`): it holds the file's path
/// and not its text, so two people whose files stand at that path under their own configuration directories send one
/// identity.
const IDENTITY: &str = r#"{"default":"full","models":[],"guidanceOverridePath":"guidance.md","toolDescriptions":[["eidnara_note","own"]]}"#;

/// The daemon freezes what a session's `guidance.get` or `manifest.get` selected (the user's guidance text and tool
/// descriptions) in a table of its process under the session id alone (`prompt_surface_epochs`, `lib.rs`), and gives a
/// later request under that id the frozen selection where the model's name and the configuration identity that the
/// host sent are equal (`freeze_prompt_surface_selection`). The lineage rule that both handlers ask refuses nobody
/// under an id that has sent no pass. So ahead of the first pass a second route under the first's session id, at another
/// project or in another person's name, is served the first's guidance text and tool description in the place of the
/// ones it sent. The probe prints which marks each answer holds and asserts today's answers.
#[tokio::test]
async fn h404_a_frozen_prompt_surface_is_served_under_one_session_id_to_another_project_and_person()
{
    let site = Site::start().await;
    let (project, second) = (site.project("spice-app"), site.project("spice-fork"));
    let marks = ["saffron", "walnut"];
    let (hers, his) = ("alice wants saffron answers.", "bob wants walnut answers.");
    let mut lines = Vec::new();
    for (name, id, root, first, later) in [
        ("another project, no person", "g-root", &second, None, None),
        (
            "one project, another person",
            "g-person",
            &project,
            Some("alice"),
            Some("bob"),
        ),
        (
            "another project and person",
            "g-both",
            &second,
            Some("alice"),
            Some("bob"),
        ),
    ] {
        let alice = Session::open(&site, &project, PI, id, first).await;
        let bob = Session::open(&site, root, PI, id, later).await;
        let first = guidance(&alice, IDENTITY, hers)
            .await
            .expect("h404: the first's guidance");
        let first = first.to_string();
        assert_eq!(
            marks_in(&first, &marks),
            ["saffron"],
            "h404: {name}: {first}"
        );
        let second = guidance(&bob, IDENTITY, his)
            .await
            .expect("h404: the second's guidance");
        let (bytes, tools) = (
            second["bytes"].to_string(),
            second["tool_manifest"].to_string(),
        );
        let held = (marks_in(&bytes, &marks), marks_in(&tools, &marks));
        lines.push(format!(
            "h404-surface\t{name}\tguidance text holds {:?}\ttool manifest holds {:?}",
            held.0, held.1
        ));
        lines.push(format!("h404-surface\t{name}\tthe second's bytes: {bytes}"));
        let described = second["tool_manifest"].as_array().into_iter().flatten();
        let described = described.filter(|tool| tool["name"] == "eidnara_note");
        let described: Vec<String> = described
            .map(|tool| tool["description"].to_string())
            .collect();
        lines.push(format!(
            "h404-surface\t{name}\tthe second's eidnara_note: {described:?}"
        ));
        // With the reader in the tag (this branch's prototype in `freeze_prompt_surface_selection`): what the second sent.
        // On the default branch at 97144c3e11 both held `["saffron"]`, the first's text and description.
        assert_eq!(
            held,
            (vec!["walnut"], vec!["walnut"]),
            "h404: {name}: {second}"
        );
        bob.close().await;
        alice.close().await;
    }
    // The controls. An id of its own: each is served what it sent.
    let alice = Session::open(&site, &project, PI, "g-own-1", Some("alice")).await;
    let bob = Session::open(&site, &project, PI, "g-own-2", Some("bob")).await;
    guidance(&alice, IDENTITY, hers)
        .await
        .expect("h404: the first's guidance");
    let own = guidance(&bob, IDENTITY, his)
        .await
        .expect("h404: the second's guidance");
    assert_eq!(
        marks_in(&own.to_string(), &marks),
        ["walnut"],
        "h404: {own}"
    );
    lines.push("h404-surface\tcontrol: a session id of its own\tholds [\"walnut\"]".to_owned());
    // Behind the first's pass the lineage rule refuses the second, as probe 1.12 has it.
    let alice = Session::open(&site, &project, PI, "g-passed", Some("alice")).await;
    guidance(&alice, IDENTITY, hers)
        .await
        .expect("h404: the first's guidance");
    alice
        .say(&[("a-1", "Please weigh the spice for the harbor kitchen.")])
        .await;
    let bob = Session::open(&site, &project, PI, "g-passed", Some("bob")).await;
    let refused = guidance(&bob, IDENTITY, his)
        .await
        .expect_err("h404: a refusal");
    lines.push(format!(
        "h404-surface\tcontrol: behind the first's pass\t{refused}"
    ));
    assert_eq!(refused, "host.session_unresolved");
    // The first's route closed ahead of the second's open: what stands of the frozen selection.
    let alice = Session::open(&site, &project, PI, "g-closed", Some("alice")).await;
    guidance(&alice, IDENTITY, hers)
        .await
        .expect("h404: the first's guidance");
    alice.close().await;
    let bob = Session::open(&site, &second, PI, "g-closed", Some("bob")).await;
    let later = guidance(&bob, IDENTITY, his)
        .await
        .expect("h404: the second's guidance");
    let held = marks_in(&later.to_string(), &marks);
    lines.push(format!(
        "h404-surface\tthe first's route closed ahead of the second's open\tholds {held:?}"
    ));
    for line in lines {
        println!("{line}");
    }
}

/// A route of the module `model_execution` at `root` under the session name `session`, in `person`'s name.
async fn model_route(site: &Site, root: &Path, session: &str, person: &str) -> ClientRoute {
    let target = RouteTarget {
        module_id: "model_execution".to_owned(),
        kind: TargetKind::ManagementSurface,
    };
    let mut identity = route_identity(root, "opencode", session);
    identity.principal = Some(person.to_owned());
    let route = site.client.open_route(target, identity).await;
    route.unwrap_or_else(|error| panic!("h404: {session}: no model route opens: {error}"))
}

/// The answer to `body` on `route`, or the refusal's code.
async fn model_call(site: &Site, route: ClientRoute, body: Value) -> String {
    match try_request_json(&site.client, route, body).await {
        Ok(answer) => answer.to_string(),
        Err(refused) => refused.code().to_owned(),
    }
}

/// The units that a subscription of `route` from the start is sent, by their type, with the text of an assistant's
/// message and the run's id where a unit names one.
async fn subscribed(site: &Site, route: ClientRoute) -> Vec<String> {
    let body = serde_json::json!({"method": "session.subscribe", "params": {"from": "start"}});
    let options = RequestOptions {
        timeout: BUDGET,
        ..RequestOptions::default()
    };
    let body = serde_json::to_vec(&body).expect("h404: a subscription encodes");
    let stream = site.client.request_stream(route, body, options).await;
    let mut stream: ResponseStream = match stream {
        Ok(stream) => stream,
        Err(refused) => return vec![refused.code().to_owned()],
    };
    let mut units = Vec::new();
    loop {
        match stream.next().await {
            Ok(Some(item)) => {
                let item: Value = serde_json::from_slice(&item.body).expect("h404: a unit decodes");
                let unit = &item["unit"];
                let text = &unit["message"]["content"][0]["text"];
                units.push(format!("{} {} {}", unit["type"], text, item["run_id"]));
            }
            Ok(None) => return units,
            Err(refused) => {
                units.push(refused.code().to_owned());
                return units;
            }
        }
    }
}

/// The module `model_execution` names a session by its route's project root, harness and session name (`SessionKey`,
/// `crates/host-runtime/src/model_execution/mod.rs`), and the route's person is no part of the name. So a route of
/// another person at the same root under the same session name is the same session: it is sent the units of a run that
/// it did not start, its own send is held against that run, and its delete takes the session. The probe prints what bob's
/// route is answered behind alice's send, and asserts today's answers.
#[tokio::test]
async fn h404_a_model_run_under_one_session_name_is_shared_by_two_persons() {
    if real_build() {
        println!(
            "h404-runs not run on a real build's daemon: the backend's control is the fixture's"
        );
        return;
    }
    let site = Site::start().await;
    let project = site.project("spice-app");
    let hers = model_route(&site, &project, "run-1", "alice").await;
    let his = model_route(&site, &project, "run-1", "bob").await;
    let apart = model_route(&site, &project, "run-2", "bob").await;
    assert_eq!(site.control(1, "backend-success")["ok"], true);
    let prompt = "alice asks how much saffron the harbor kitchen needs";
    let sent = request_json(&site.client, hers, send_body(prompt)).await;
    let run = sent["run_id"].as_str().expect("h404: a run id").to_owned();
    let own = subscribed(&site, hers).await;
    println!("h404-runs\talice's subscription\t{own:?}");
    let other = subscribed(&site, his).await;
    println!(
        "h404-runs\tbob's subscription under alice's session name, with no send of his\t{other:?}"
    );
    let control = subscribed(&site, apart).await;
    println!("h404-runs\tcontrol: bob's subscription under a session name of his own\t{control:?}");
    let status = serde_json::json!({"method": "run.status", "params": {"run_id": run}});
    let seen = model_call(&site, his, status.clone()).await;
    println!("h404-runs\tbob's run.status of alice's run id\t{seen}");
    let unseen = model_call(&site, apart, status).await;
    println!("h404-runs\tcontrol: the same from a session name of his own\t{unseen}");
    let conflict = model_call(&site, his, send_body("bob asks about walnut oil")).await;
    println!("h404-runs\tbob's send of a prompt of his own under alice's session name\t{conflict}");
    let same = model_call(&site, his, send_body(prompt)).await;
    println!("h404-runs\tbob's send of alice's prompt\t{same}");
    let deleted = model_call(&site, his, serde_json::json!({"method": "session.delete"})).await;
    println!("h404-runs\tbob's session.delete\t{deleted}");
    let after = subscribed(&site, hers).await;
    println!("h404-runs\talice's subscription behind bob's delete\t{after:?}");
    // With the person in the session's key (this branch's prototype in `SessionKey`): bob's route under alice's
    // session name is a session of his own, which has no run until he sends one. His first send starts a run of his,
    // his send of alice's prompt is then held against that run of his, his delete takes his session, and alice's units
    // stand behind it. On the default branch at 97144c3e11 bob was sent alice's units, read her run as `completed`, was
    // refused `idempotency_conflict` against it, was answered her run id for her prompt, and his delete ended her
    // session (`session_deleted`).
    assert_eq!(other, ["host.run_missing"], "h404: bob's units");
    assert!(
        seen.contains(&run) && seen.contains("missing"),
        "h404: {seen}"
    );
    assert!(unseen.contains("missing"), "h404: {unseen}");
    assert_eq!(control, ["host.run_missing"], "h404: the control");
    assert!(
        conflict.contains("run_id") && !conflict.contains(&run),
        "h404: {conflict}"
    );
    assert_eq!(same, "host.idempotency_conflict");
    assert_eq!(after, own, "h404: alice's session behind bob's delete");
}

/// The answer to `session`'s offer of an assistant's message under the message id `id`, and what capture's queue then
/// holds of the session's id at its own project.
async fn offered_answer(
    session: &Session<'_>,
    id: &str,
    text: &str,
) -> (String, Vec<(String, String)>) {
    let mut capture = route_request("memory.capture", &session.id, session.project);
    capture["messages"] = serde_json::json!([{"id": id, "role": "assistant", "text": text}]);
    let answer = match session.send(capture).await {
        Ok(answer) => answer.to_string(),
        Err(refused) => refused.code().to_owned(),
    };
    (answer, session.queued_here())
}

/// Where the user's file names a transient tool, `memory.capture` holds an assistant's message back until a committed
/// pass of its session has shown whether it is a transient answer, which the daemon does not keep (`Hold::sort`,
/// `crates/daemon/src/memory_capture/held.rs`). What the passes have shown stands in one `Shown` that every bound
/// route of one session id and one list shares (`RouteBindings::holds_of`), whatever its project, by the message's id
/// alone. So a pass of one project that shows a message id lets another project's route under the same session id
/// queue an assistant's message of that id at once, though no pass of its own has shown it and, with lineage on the
/// first's root, none can. The probe prints what each offer is answered and what the queue holds, and asserts today's
/// answers.
#[tokio::test]
async fn h404_a_pass_of_one_project_shows_a_message_id_for_another_under_one_session_id() {
    let site = Site::start().await;
    site.name_transient_tools(&["vault"]);
    let (first, second) = (site.project("spice-app"), site.project("spice-fork"));
    let text = "the vault answered walnut-9";
    // The control: a session id of its own, and no pass. The message is held and nothing is queued.
    let alone = Session::open(&site, &second, PI, "h-own", None).await;
    let (answer, queued) = offered_answer(&alone, "m-1", text).await;
    println!("h404-shown\tcontrol: no pass has shown the id\t{answer}\tqueued: {queued:?}");
    assert_eq!(queued, [], "h404: the control's message was queued");
    // One session id at two projects. The first's pass shows a user's message under the id `m-1`.
    let shows = Session::open(&site, &first, PI, "h-one", None).await;
    shows
        .say(&[("m-1", "Please read the vault for the harbor kitchen.")])
        .await;
    let other = Session::open(&site, &second, PI, "h-one", None).await;
    let (answer, queued) = offered_answer(&other, "m-1", text).await;
    println!(
        "h404-shown\tbehind another project's pass under the session id\t{answer}\tqueued: {queued:?}"
    );
    let own_pass = pass(&other, &[("m-2", "Please tidy the README headings.")]).await;
    println!("h404-shown\tthe second project's own pass under that session id\t{own_pass}");
    // One session id at one project, in two persons' names: the first person's pass shows the id for the second.
    let hers = Session::open(&site, &first, PI, "h-two", Some("alice")).await;
    hers.say(&[("m-1", "Please read the vault for the harbor kitchen.")])
        .await;
    let his = Session::open(&site, &first, PI, "h-two", Some("bob")).await;
    let (person, _) = offered_answer(&his, "m-1", text).await;
    let held = his.queued();
    println!(
        "h404-shown\tbehind another person's pass under the session id\t{person}\tqueued: {held:?}"
    );
    assert_eq!(
        held,
        [("m-1".to_owned(), text.to_owned())],
        "h404: {person}"
    );
    // Today's answer: the second project's message is queued at its own project, with no pass of its own.
    assert_eq!(
        queued,
        [("m-1".to_owned(), text.to_owned())],
        "h404: {answer}"
    );
    assert_eq!(own_pass, "host.session_unresolved");
}

/// The answer to `session`'s call of `method`, in short: the refusal's code, or `served` and whether the answer holds
/// the mark of alice's message.
async fn called(session: &Session<'_>, method: &str) -> String {
    match session.call(method, serde_json::json!({})).await {
        Ok(answer) => format!(
            "served, alice's mark {}",
            answer.to_string().contains("saffron")
        ),
        Err(refused) => refused.code().to_owned(),
    }
}

/// The lineage rule tests a person's mark on a session only for a route that names a person (`process_serves`,
/// `session_lineage`), so the second three-state run above met a route that names nobody served under a named person's
/// session id at her project. The probe sends that route's calls of probe 1.12 and two reads, beside the same calls of a
/// second named person as the control, and prints each answer and whether alice's rows stand.
#[tokio::test]
async fn h404_a_route_that_names_nobody_under_a_named_persons_session_id() {
    let site = Site::start().await;
    let project = site.project("spice-app");
    let hers = [("a-1", "Please weigh the saffron for the harbor kitchen.")];
    let said = [("b-1", "Please tidy the README headings.")];
    for (name, id, first, person) in [
        ("another person", "n-person", Some("alice"), Some("bob")),
        ("nobody", "n-nobody", Some("alice"), None),
        // The other way round: the first route names nobody, the second a person.
        ("a person under nobody's", "n-reverse", None, Some("bob")),
    ] {
        let alice = Session::open(&site, &project, PI, id, first).await;
        alice.say(&hers).await;
        let before = alice.rows();
        let second = Session::open(&site, &project, PI, id, person).await;
        let status = called(&second, "session.status").await;
        let boundary = called(&second, "transform.boundary").await;
        let passed = pass(&second, &said).await;
        let deleted = called(&second, "session.delete").await;
        let stand = alice.rows() == before;
        println!(
            "h404-nobody\t{name}\tsession.status: {status}\ttransform.boundary: {boundary}\tpass: {passed}\t\
             session.delete: {deleted}\tthe first's rows stand: {stand}"
        );
        let refused = "host.session_unresolved";
        match (first, person) {
            // The control, as probe 1.12 has it for the pass and the delete.
            (Some(_), Some(_)) => assert_eq!(
                (passed.as_str(), deleted.as_str(), stand),
                (refused, refused, true)
            ),
            // Today's answer where either route names nobody: the second's pass and its delete are served.
            _ => {
                assert!(passed.starts_with("served") && deleted.starts_with("served") && !stand)
            }
        }
    }
}

/// The History Summarizer names the model session of a fold by the project's slug, the 64-bit FNV-1a of the session id
/// and the firing's number (`history_summarizer_producer_session_id`). FNV-1a has no key and each of its steps can be
/// undone, so a second session id with the hash of a given one is found by meeting in the middle: the program under
/// `outside/h404/fnv-alias` found seven for `84b85b9f` in 81.8 s on this seat's host. The probe holds two of them
/// against the given id: one name for the three, at each firing.
#[test]
fn h404_two_session_ids_have_one_history_summarizer_session_name() {
    use daemon::history_summarizer::history_summarizer_producer_session_id as named;
    let given = "84b85b9f";
    for alias in ["s-wOl-h6EIDeb", "s-Tig9nqi34EA"] {
        assert_ne!(alias, given);
        for firing in [1, 2] {
            let (first, second) = (
                named("spice-app", given, firing),
                named("spice-app", alias, firing),
            );
            println!("h404-alias\t{given}\t{first}\t{alias}\t{second}");
            assert_eq!(first, second);
        }
    }
}
