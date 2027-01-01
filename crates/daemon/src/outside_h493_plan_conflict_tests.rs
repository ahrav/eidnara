//! Outside seat h493 (explore, fields): what a frozen plan's conflict at its commit charges the host's account.
//!
//! Capture's publication is optimistic: a claim reads the project's rows into a work's prompt, the host's model
//! answers, and the commit checks that each row the plan names is still the row the claim read. Where one moved,
//! the plan is released and the source "is extracted again": a further lease and a further model call. These tests
//! run that race on the daemon's own handler with a scripted model and count the leases of each source.
//!
//! They are measurements, kept on the seat's own branch and run by hand:
//!
//! ```text
//! cargo test --locked -p daemon --lib h493_ -- --ignored --nocapture --test-threads=1
//! ```
//!
//! A row of a table is one line that begins `H493|`.

use super::*;
use sha2::{Digest, Sha256};

/// One route of a session, with the calls that its client makes.
struct Host<'h> {
    handler: &'h Handler,
    route: u16,
    session: String,
    /// The works that this host was handed, in order: each is one model call on its account.
    works: std::cell::RefCell<Vec<Value>>,
}

impl<'h> Host<'h> {
    fn bind(
        handler: &'h Handler,
        route: u16,
        project: &Path,
        harness: &str,
        session: &str,
    ) -> Self {
        let binding = SessionBinding {
            session: session.to_owned(),
            ..capture_binding(project, harness)
        };
        handler.bind_route(test_route(route), binding);
        Self {
            handler,
            route,
            session: session.to_owned(),
            works: Default::default(),
        }
    }

    fn request(&self, method: &str, fields: Value) -> Value {
        let mut request = json!({"method": method, "session_id": self.session});
        let fields = fields.as_object().unwrap().clone();
        request.as_object_mut().unwrap().extend(fields);
        request
    }

    /// One checkpoint of one typed message.
    async fn type_message(&self, id: &str, text: &str) {
        let messages = json!([{"id": id, "role": "user", "text": text}]);
        let request = self.request("memory.capture", json!({"messages": messages}));
        let route = test_route(self.route);
        let offered = tool_body(self.handler.handle_memory_capture(route, &request).await);
        assert_eq!(offered["state"], "accepted", "{offered}");
    }

    async fn next(&self) -> Value {
        let request = self.request("memory.capture.next", json!({}));
        let route = test_route(self.route);
        let work = tool_body(
            self.handler
                .handle_native_capture_next(route, &request)
                .await,
        );
        if work["state"] == "work" {
            self.works.borrow_mut().push(work.clone());
        }
        work
    }

    async fn submit(&self, work: &Value, output: &Value) -> Value {
        let mut fields = json!({"lease": work["lease"], "output": output.to_string()});
        if let Some(model) = work.get("model") {
            fields["model"] = model.clone();
        }
        let request = self.request("memory.capture.submit", fields);
        let route = test_route(self.route);
        tool_body(
            self.handler
                .handle_native_capture_submit(route, &request)
                .await,
        )
    }

    fn calls(&self) -> usize {
        self.works.borrow().len()
    }

    fn prompt_bytes(&self) -> usize {
        let works = self.works.borrow();
        works
            .iter()
            .map(|work| {
                work["system"].as_str().unwrap().len() + work["prompt"].as_str().unwrap().len()
            })
            .sum()
    }
}

fn prompt_of(work: &Value) -> Value {
    serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap()
}

fn digest(work: &Value) -> String {
    let mut hasher = Sha256::new();
    hasher.update(work["system"].as_str().unwrap().as_bytes());
    hasher.update([0]);
    hasher.update(work["prompt"].as_str().unwrap().as_bytes());
    let digest = hasher.finalize();
    digest
        .iter()
        .take(8)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Ends every wait that the store holds of a source: the clock does not run here.
fn end_waits(store: &MemoryStore) {
    store
        .execute_tag_sql_for_test("UPDATE memory_capture_jobs SET retry_at_ms=0,paused_until_ms=0")
        .unwrap();
}

/// What a model that follows the extractor's system prompt answers for each message of `work`: for a message that
/// holds `states`, one memory of the user's whose quotation is `states`, with the link that `link` names to the
/// offered row that holds `target`; for any other message, and where `link` is `none`, what the prompt asks for a
/// repeat of an uncontested statement: an empty list.
fn answer(work: &Value, states: &str, link: &str, target: &str) -> Value {
    let prompt = prompt_of(work);
    let offered = prompt["existing_memories"].as_array().unwrap();
    let row = offered
        .iter()
        .find(|row| row["content"].as_str().unwrap().contains(target))
        .map(|row| row["id"].clone());
    let decisions: Vec<Value> = prompt["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| {
            let holds = message["text"].as_str().unwrap().contains(states);
            let mut memories = Vec::new();
            if holds && link != "none" {
                let mut memory = json!({"category": "PROJECT_RULES", "content": states, "quote": states,
                    "speaker": "user", "lifetime": "lasting"});
                if let Some(row) = &row {
                    match link {
                        "replaces" => memory["replaces"] = row.clone(),
                        "duplicate_of" => memory["duplicate_of"] = row.clone(),
                        "contests" => memory["contests"] = json!([row]),
                        _ => {}
                    }
                }
                memories.push(memory);
            }
            json!({"message_id": message["id"], "memories": memories})
        })
        .collect();
    json!({"version": 1, "decisions": decisions})
}

/// The text of each memory that every reader of `project` is served on explicit search, sorted.
fn stored(handler: &Handler, project: &Path) -> Vec<String> {
    let read = kernel_routes::read::read_visible(
        &handler.kernel.kernel_store().unwrap(),
        &kernel_routes::ProjectBinding::new(project).read_by(None),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("memory"),
    );
    let decisions = read.unwrap().decisions.into_values();
    let mut texts: Vec<String> = decisions.map(|decision| decision.payload.summary).collect();
    texts.sort();
    texts
}

fn queue(store: &MemoryStore, project: &Path) -> String {
    let status = store.memory_capture_status(&capture_key(project)).unwrap();
    format!(
        "pending={} failed={} completed={}",
        status.pending, status.failed, status.completed
    )
}

/// The id and the text of each memory that every reader of `project` is served on explicit search.
fn rows(handler: &Handler, project: &Path) -> Vec<(String, String)> {
    let read = kernel_routes::read::read_visible(
        &handler.kernel.kernel_store().unwrap(),
        &kernel_routes::ProjectBinding::new(project).read_by(None),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("memory"),
    );
    let decisions = read.unwrap().decisions.into_values();
    let mut rows: Vec<(String, String)> = decisions
        .map(|decision| (decision.object_id, decision.payload.summary))
        .collect();
    rows.sort();
    rows
}

const RULE: &str = "Deploys of the harbor run from tags.";

/// A first look: two sessions of one project, one in each harness, in which the user types the same standing rule
/// that an earlier session stated. The session whose message arrived second is answered first.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h493, run by hand"]
async fn h493_probe_repeat_race() {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    let seed = Host::bind(&handler, 8, &project, "pi", "ses-seed");
    seed.type_message("seed-1", RULE).await;
    let work = seed.next().await;
    assert_eq!(work["state"], "work", "{work}");
    let taken = seed.submit(&work, &answer(&work, RULE, "new", "")).await;
    assert_eq!(taken["state"], "processed", "{taken}");
    assert_eq!(seed.next().await["state"], "ready");
    println!("H493|probe|seeded|{:?}", rows(&handler, &project));

    let a = Host::bind(&handler, 9, &project, "pi", "ses-a");
    let b = Host::bind(&handler, 10, &project, "opencode", "ses-b");
    let typed = format!("{RULE} Now look at why the harbor test fails.");
    a.type_message("a-1", &typed).await;
    b.type_message("b-1", &typed).await;
    let work_a = a.next().await;
    let work_b = b.next().await;
    println!("H493|probe|work_a|{}|{}", work_a["state"], work_a["prompt"]);
    println!("H493|probe|work_b|{}|{}", work_b["state"], work_b["prompt"]);
    let taken_b = b
        .submit(&work_b, &answer(&work_b, RULE, "none", RULE))
        .await;
    println!("H493|probe|taken_b|{taken_b}|{}", queue(&store, &project));
    println!("H493|probe|rows_behind_b|{:?}", rows(&handler, &project));
    let taken_a = a
        .submit(&work_a, &answer(&work_a, RULE, "none", RULE))
        .await;
    println!("H493|probe|taken_a|{taken_a}|{}", queue(&store, &project));
    println!("H493|probe|rows_behind_a|{:?}", rows(&handler, &project));
    end_waits(&store);
    let again = a.next().await;
    println!("H493|probe|again_a|{}|{}", again["state"], again["prompt"]);
    if again["state"] == "work" {
        println!(
            "H493|probe|same_request|{}|{}|{}",
            digest(&work_a),
            digest(&again),
            work_a["prompt"] == again["prompt"] && work_a["system"] == again["system"]
        );
        let taken = a.submit(&again, &answer(&again, RULE, "none", RULE)).await;
        println!(
            "H493|probe|taken_again_a|{taken}|{}",
            queue(&store, &project)
        );
    }
    end_waits(&store);
    println!("H493|probe|last_a|{}", a.next().await);
    println!("H493|probe|last_b|{}", b.next().await);
    println!("H493|probe|rows|{:?}", rows(&handler, &project));
    println!("H493|probe|stored|{:?}", stored(&handler, &project));
    println!(
        "H493|probe|calls|a={} b={}|bytes a={} b={}",
        a.calls(),
        b.calls(),
        a.prompt_bytes(),
        b.prompt_bytes()
    );
}
