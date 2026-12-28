//! The write prototype of the outside seat h175 beside a plugin's session of the same project: what a Pi session is
//! served, in the pass of its next request, of a statement that a host wrote through the gateway's `write`, and what a
//! plugin's read of the project serves of it on the explicit-search surface and on the block's own. The control is a
//! rule that a session's user typed, captured as case 1.8 captures it: the same pass must hold that rule, so a block
//! without the written statement is no empty block.
//!
//! It runs on the fixture daemon alone, as rows 1.8 and 1.9 do: a real build's daemon has no user configuration that
//! names a model, so capture issues no lease there.

use std::path::Path;

use daemon::kernel_route_fixtures::{read_request, route_identity, route_request};
use host_runtime::{ClientRoute, RouteTarget, TargetKind};
use serde_json::{Value, json};

use super::harness::{Site, Who, ended, real_build};
use super::support::applied::applied_messages;
use super::support::direct_host::request_json;

/// What the session's user types.
const RULE: &str = "Keep the tide tables in metres and name the harbour first.";

/// What the capture's extraction makes of it.
const CAPTURED: &str = "Tide tables are in metres and name the harbour first.";

/// What the host writes through the gateway.
const WRITTEN: &str = "the zorvexa ferry leaves the north quay at nine";

/// What the host corrects it to.
const CORRECTED: &str = "the zorvexa ferry leaves the north quay at ten";

struct Session<'a> {
    site: &'a Site,
    project: &'a Path,
    id: &'static str,
    route: ClientRoute,
}

impl<'a> Session<'a> {
    async fn open(site: &'a Site, project: &'a Path, id: &'static str) -> Self {
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let identity = route_identity(project, "pi", id);
        let route = site.client.open_route(target, identity).await;
        Self {
            site,
            project,
            id,
            route: route.expect("route opens"),
        }
    }

    async fn send(&self, body: Value) -> Value {
        request_json(&self.site.client, self.route, body).await
    }

    /// Captures [`RULE`] as the message this session's user typed, with an extraction the test writes itself.
    async fn state_rule(&self) {
        let mut capture = route_request("memory.capture", self.id, self.project);
        capture["messages"] = json!([{"id": "typed-1", "role": "user", "text": RULE}]);
        let accepted = self.send(capture).await;
        assert_eq!(accepted["state"], "accepted", "{accepted}");
        let next = route_request("memory.capture.next", self.id, self.project);
        let work = self.send(next).await;
        assert_eq!(work["state"], "work", "{work}");
        let prompt = work["prompt"].as_str().expect("a prompt");
        let prompt: Value = serde_json::from_str(prompt).expect("a JSON prompt");
        let message = &prompt["messages"][0];
        let memory = json!({
            "category": "PROJECT_RULES",
            "content": CAPTURED,
            "quote": RULE,
            "speaker": "user",
            "lifetime": "lasting",
        });
        let decisions = json!([{"message_id": message["id"], "memories": [memory]}]);
        let extraction = json!({"version": 1, "decisions": decisions});
        let mut submit = route_request("memory.capture.submit", self.id, self.project);
        submit["lease"] = work["lease"].clone();
        submit["model"] = work["model"].clone();
        submit["output"] = json!(extraction.to_string());
        let processed = self.send(submit).await;
        assert_eq!(processed["state"], "processed", "{processed}");
    }

    /// The rows a plugin's read of the project serves on `surface`, as one text.
    async fn rows(&self, surface: &str) -> String {
        let request = read_request(self.project, self.id, surface, None);
        let read = self.send(request).await;
        assert_eq!(read["state"]["kind"], "available", "{read}");
        read["rows"].to_string()
    }

    /// The answer to a pass of one user message, for which the daemon read the project's memory, as one text.
    async fn pass(&self) -> String {
        let asked = "Please tidy the README headings.";
        let content = json!([{"kind": {"type": "text", "text": asked}}]);
        let request = json!({
            "kind": "transform",
            "boundary": null,
            "base_revision": "base-1",
            "serializer_profile": "owned-llmrunner",
            "session_id": self.id,
            "render_config": "config-1",
            "messages": [{"mid": "m-1", "ck": {"role": "user", "content": content}}],
        });
        let answer = self.send(request.clone()).await;
        assert_eq!(
            (&answer["status"], &answer["project_memory"]["kind"]),
            (&json!("ok"), &json!("canonical")),
            "{answer}"
        );
        let served = applied_messages(&request, &answer);
        assert!(json!(served).to_string().contains(asked), "{answer}");
        answer.to_string()
    }
}

/// One `write` line of `form` under `handle`.
fn write(request_id: &str, handle: &str, write_id: &str, form: Value) -> Value {
    let mut request = json!({"request_id": request_id, "handle": handle, "write_id": write_id, "deadline_ms": 5000});
    let members = form.as_object().expect("a form").clone();
    request.as_object_mut().expect("an object").extend(members);
    json!({"write": request})
}

#[tokio::test]
async fn a_pi_session_s_next_pass_holds_the_typed_rule_and_not_the_statement_a_host_wrote() {
    if real_build() {
        return;
    }
    let site = Site::start().await;
    let tier = site.config_home.join("eidnara");
    std::fs::create_dir(&tier).expect("the user tier's directory");
    let config = json!({"history_summarizer": {"model": "test/model"}});
    std::fs::write(tier.join("eidnara.jsonc"), config.to_string()).expect("the user tier");
    let project = site.project("ferry-app");

    // The host: a binding of version 2 that maps the project and lists `write`.
    let mut process = site.gateway(1).await;
    let mut bind = Who::new("ferry", "host-principal")
        .mapped(&project)
        .line("b-1");
    let operations = bind["bind"]["operations"].as_array_mut().expect("a list");
    operations.push(json!("write"));
    bind["bind"]["versions"] = json!([1, 2]);
    let bound = process.exchange(&bind);
    assert_eq!(bound["version"], 2, "{bound}");
    let handle = bound["handle"].as_str().expect("a handle").to_owned();
    let text = |summary: &str| json!({"category": "PROJECT_RULES", "summary": summary, "rationale": "made-up text"});
    let written = process.exchange(&write(
        "w-1",
        &handle,
        "ferry-1",
        json!({"put": text(WRITTEN)}),
    ));
    assert_eq!(written["outcome"], "written", "{written}");
    let key = written["key"].as_str().expect("a key").to_owned();

    // A plugin's session of that project: its user types a rule, and a second session sends its next pass.
    let typist = Session::open(&site, &project, "typist-1").await;
    typist.state_rule().await;
    let next = Session::open(&site, &project, "next-1").await;
    let pass = next.pass().await;
    let (explicit, auto) = (
        next.rows("explicit_search").await,
        next.rows("auto_inject").await,
    );
    println!(
        "h175 after the put: the next session's pass holds the typed rule: {}; holds the written statement: {}; a \
         plugin's read on explicit_search holds the written statement: {}, under its key: {}; on auto_inject holds \
         it: {}; on auto_inject holds the typed rule: {}",
        pass.contains(RULE),
        pass.contains(WRITTEN),
        explicit.contains(WRITTEN),
        explicit.contains(&key),
        auto.contains(WRITTEN),
        auto.contains(RULE)
    );
    assert!(pass.contains(RULE), "the control: {pass}");
    assert!(!pass.contains(WRITTEN), "{pass}");
    assert!(
        explicit.contains(WRITTEN) && explicit.contains(&key) && !auto.contains(WRITTEN),
        "{explicit}"
    );

    // The correction of it, and the pass of a third session.
    let mut form = text(CORRECTED);
    form["key"] = json!(key);
    form["revision"] = json!(1);
    let corrected = process.exchange(&write("w-2", &handle, "ferry-2", json!({"correct": form})));
    assert_eq!(
        (&corrected["outcome"], &corrected["revision"]),
        (&json!("written"), &json!(2)),
        "{corrected}"
    );
    let third = Session::open(&site, &project, "third-1").await;
    let pass = third.pass().await;
    let explicit = third.rows("explicit_search").await;
    println!(
        "h175 after the correction: the next session's pass holds the typed rule: {}; holds the corrected statement: \
         {}; holds the first: {}; explicit_search holds the corrected statement: {}; holds the first: {}",
        pass.contains(RULE),
        pass.contains(CORRECTED),
        pass.contains(WRITTEN),
        explicit.contains(CORRECTED),
        explicit.contains(WRITTEN)
    );
    assert!(
        pass.contains(RULE) && !pass.contains(CORRECTED) && !pass.contains(WRITTEN),
        "{pass}"
    );

    // The host finds the rule that the user typed and tries to correct it and to retire it.
    let find = json!({"find": {"request_id": "f-1", "handle": handle, "query": "harbour", "sources": ["memory"],
        "limit": 8, "deadline_ms": 5000}});
    let found = process.exchange(&find);
    let [rule] = &found["results"].as_array().expect("results")[..] else {
        panic!("not one result: {found}");
    };
    let (rule_key, rule_revision) = (rule["key"].clone(), rule["revision"].clone());
    let read = json!({"read": {"request_id": "r-1", "handle": handle, "source": "memory", "key": rule_key,
        "revision": rule_revision, "deadline_ms": 5000}});
    let typed = process.exchange(&read);
    let mut form = text("the host rewrote the rule zorvexb");
    form["key"] = rule_key.clone();
    form["revision"] = rule_revision.clone();
    let rewritten = process.exchange(&write("w-4", &handle, "ferry-4", json!({"correct": form})));
    let retire = json!({"retire": {"key": rule_key, "revision": rule_revision}});
    let dropped = process.exchange(&write("w-5", &handle, "ferry-5", retire));
    let fourth = Session::open(&site, &project, "fourth-1").await;
    let pass = fourth.pass().await;
    println!(
        "h175 the user's typed rule: its Read's provenance {}; a correct of it answers {}; a retire of it answers {}; the \
         next session's pass holds the typed rule: {}; holds the host's text: {}",
        typed["provenance"],
        rewritten["outcome"],
        dropped["outcome"],
        pass.contains(RULE),
        pass.contains("zorvexb")
    );
    assert_eq!(
        (&rewritten["outcome"], &dropped["outcome"]),
        (&json!("rejected"), &json!("rejected"))
    );
    assert!(pass.contains(RULE) && !pass.contains("zorvexb"), "{pass}");

    // The retirement, and a plugin's read behind it.
    let retire = json!({"retire": {"key": key, "revision": 2}});
    let retired = process.exchange(&write("w-3", &handle, "ferry-3", retire));
    assert_eq!(retired["outcome"], "retired", "{retired}");
    let explicit = third.rows("explicit_search").await;
    println!(
        "h175 after the retirement: explicit_search holds either statement: {}",
        explicit.contains(CORRECTED) || explicit.contains(WRITTEN)
    );
    assert!(
        !explicit.contains(CORRECTED) && !explicit.contains(WRITTEN),
        "{explicit}"
    );
    ended(process);
}
