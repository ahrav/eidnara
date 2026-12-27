//! The table of seat h165: two statements of the user on one rule, typed in one order and stored in each order a
//! capture queue can reach, with a scripted extractor on the handler's own calls. The file holds no assertion on
//! what a build serves: it prints one line an order, so the same file measures the default branch's tip and the
//! prototype. Run it with `RUST_MIN_STACK=268435456 cargo test -p daemon --lib typed_order_table -- --nocapture
//! --test-threads=1`: the one test holds every order, and its future is larger than a test thread's own stack.

use super::*;

/// The made-up word both statements name, so the scripted extractor reads them as one rule.
const RULE: &str = "zorblax";
const TABS: &str = "Indent the zorblax module with tabs.";
const SPACES: &str = "Indent the zorblax module with spaces.";

const PI_ONE: u16 = 61;
const PI_TWO: u16 = 62;
const OPENCODE: u16 = 63;
const READER: u16 = 64;
const ELSEWHERE: u16 = 65;

/// One typed message: where it was typed, and when its harness says so.
#[derive(Clone, Copy)]
pub(super) struct Said {
    channel: u16,
    session: &'static str,
    id: &'static str,
    text: &'static str,
    /// Milliseconds since the epoch, as the plugins send `created_at_ms`; `None` where a harness gives none.
    at_ms: Option<i64>,
}

/// What the extractions of one order cost: the requests a model would have got and the bytes of their prompts.
#[derive(Default)]
struct Cost {
    requests: usize,
    prompt_bytes: usize,
    /// The bytes of the system prompt of the requests, each time one was sent.
    system_bytes: usize,
    /// The messages of each request in its prompt's order, with `!` behind a request that got no answer.
    trace: Vec<String>,
}

fn bind_as(handler: &Handler, channel: u16, project: &Path, harness: &str, session: &str) {
    handler.bind_route(
        test_route(channel),
        SessionBinding {
            config: capture_config(),
            ..binding_with_harness(project.to_str().unwrap(), harness, session)
        },
    );
}

/// Queues one typed message through `memory.capture`, as a plugin does, and returns the queue's answer.
async fn offer(handler: &Handler, said: Said) -> Value {
    let mut message = json!({"id": said.id, "role": "user", "text": said.text});
    if let Some(at_ms) = said.at_ms {
        message["created_at_ms"] = json!(at_ms);
    }
    let request = json!({
        "method": "memory.capture",
        "session_id": said.session,
        "model": "test/model",
        "messages": [message],
    });
    body(
        handler
            .handle_memory_capture(test_route(said.channel), &request)
            .await,
    )
}

/// The scripted extractor, the same on every build. It reads what the prompt gives it and nothing else. Of the
/// user messages of one request that name the rule it keeps the last in the prompt's order, as the system prompt
/// asks ("Within the new messages, keep the latest adopted version of a corrected fact"). That statement
/// replaces the stored memory of the rule with another value, the user's own statement before any other.
/// With `H165_EXTRACTOR=each` in the environment it keeps every such message of a request instead, as a model
/// does that reads two sessions' statements as two facts; the last one alone names a stored memory.
fn scripted(prompt: &Value) -> Value {
    let each = std::env::var("H165_EXTRACTOR").is_ok_and(|policy| policy == "each");
    let messages = prompt["messages"].as_array().unwrap();
    let existing = prompt["existing_memories"].as_array().unwrap();
    let names_rule = |message: &Value| {
        message["role"] == "user" && message["text"].as_str().unwrap().contains(RULE)
    };
    let last = messages.iter().rposition(names_rule);
    let decisions: Vec<Value> = messages
        .iter()
        .enumerate()
        .map(|(index, message)| {
            let text = message["text"].as_str().unwrap();
            let mut memories = Vec::new();
            if Some(index) == last || (each && names_rule(message)) {
                let mut memory = json!({
                    "category": "PROJECT_RULES",
                    "content": format!("A project fact: {text}"),
                    "quote": text,
                    "speaker": "user",
                    "lifetime": "lasting",
                });
                let mut rivals: Vec<&Value> = existing
                    .iter()
                    .filter(|row| {
                        let content = row["content"].as_str().unwrap();
                        row["can_replace"] == true
                            && content.contains(RULE)
                            && !content.contains(text)
                    })
                    .collect();
                rivals.sort_by_key(|row| row["user_statement"] != true);
                if let Some(rival) = rivals.first().filter(|_| Some(index) == last) {
                    memory["replaces"] = rival["id"].clone();
                }
                memories.push(memory);
            }
            json!({"message_id": message["id"], "memories": memories})
        })
        .collect();
    json!({"version": 1, "decisions": decisions})
}

/// Asks the queue of `channel` for work and answers it. `answer` gives the extractor's document for a prompt, or
/// `None` for a provider that could not be reached. Returns the queue's state where it had no work.
async fn extract_with(
    handler: &Handler,
    (channel, session): (u16, &str),
    cost: &mut Cost,
    answer: impl Fn(&Value) -> Option<Value>,
) -> Result<Value, String> {
    let next = json!({"method": "memory.capture.next", "session_id": session, "model": "custom-native/model"});
    let work = body(
        handler
            .handle_native_capture_next(test_route(channel), &next)
            .await,
    );
    if work["state"] != "work" {
        return Err(work["state"].as_str().unwrap_or("?").to_owned());
    }
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let ids: Vec<&str> = prompt["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| match message["text"].as_str().unwrap() {
            TABS => "tabs",
            SPACES => "spaces",
            _ => message["id"].as_str().unwrap(),
        })
        .collect();
    let mut submission = json!({
        "method": "memory.capture.submit",
        "session_id": session,
        "lease": work["lease"],
    });
    match answer(&prompt) {
        Some(output) => {
            cost.requests += 1;
            cost.prompt_bytes += work["prompt"].as_str().unwrap().len();
            cost.system_bytes += work["system"].as_str().map_or(0, str::len);
            if std::env::var_os("H165_RAW").is_some() {
                println!("H165-PROMPT|{}", work["prompt"].as_str().unwrap());
            }
            cost.trace.push(ids.join("+"));
            submission["model"] = work["model"].clone();
            submission["output"] = json!(output.to_string());
        }
        None => {
            cost.trace.push(format!("{}!", ids.join("+")));
            submission["error"] = json!("provider_unavailable");
        }
    }
    let settled = body(
        handler
            .handle_native_capture_submit(test_route(channel), &submission)
            .await,
    );
    Ok(json!({"prompt": prompt, "settled": settled["state"]}))
}

/// Extracts whatever the queue of `channel` holds ripe, one request after another.
async fn extract(handler: &Handler, route: (u16, &str), cost: &mut Cost) -> Vec<Value> {
    let mut requests = Vec::new();
    while let Ok(request) =
        extract_with(handler, route, cost, |prompt| Some(scripted(prompt))).await
    {
        requests.push(request);
        assert!(requests.len() <= 8, "the queue never ran dry: {requests:?}");
    }
    requests
}

/// One request of the queue ends with no answer from the provider, so its messages wait a second for the next try.
async fn fail(handler: &Handler, route: (u16, &str), cost: &mut Cost) {
    let failed = extract_with(handler, route, cost, |_| None).await;
    assert!(failed.is_ok(), "the queue held no work to fail: {failed:?}");
}

/// Longer than the second for which the queue holds a message behind its first failed dispatch.
pub(super) async fn past_the_first_wait() {
    tokio::time::sleep(Duration::from_millis(1_300)).await;
}

/// What one order left behind, read as a new session and as the memory list read it.
struct Seen {
    /// The statements a new session's block holds: `tabs`, `spaces`, `both` or `neither`.
    served: &'static str,
    /// The lines the list would show, in the words of `listedRow` of the plugins' `memory-list.ts`.
    listed: Vec<String>,
    /// Where the words of the first statement and of the second still stand.
    words: [Stands; 2],
}

/// Where a statement's words stand behind an order.
#[derive(Clone, Copy)]
struct Stands {
    /// A row that the list reads at the tip holds them.
    listed: bool,
    /// A file of the Kernel store holds their bytes, in a live row or a retired one.
    in_kernel_files: bool,
    /// The first commit as of which a read of the list's surface holds them.
    as_of: Option<i64>,
}

/// The kinds of memory a block renders, as `BLOCK_CATEGORIES` of `memory-list.ts` lists them.
const BLOCK_KINDS: [&str; 5] = [
    "PROJECT_RULES",
    "ARCHITECTURE",
    "CONSTRAINTS",
    "CONFIG_VALUES",
    "NAMING",
];

fn holds_bytes(directory: &Path, words: &str) -> bool {
    std::fs::read_dir(directory).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            let path = entry.path();
            if path.is_dir() {
                return holds_bytes(&path, words);
            }
            std::fs::read(&path).is_ok_and(|bytes| {
                bytes
                    .windows(words.len())
                    .any(|window| window == words.as_bytes())
            })
        })
    })
}

/// The answer of an ungated `kernel.read` of the surface the memory list reads, at the tip or as of a commit.
async fn listed_read(
    handler: &Handler,
    (channel, session): (u16, &str),
    project: &Path,
    as_of: Option<i64>,
) -> Value {
    let request = kernel_route_fixtures::read_request(project, session, "explicit_search", as_of);
    body(
        handler
            .dispatch_value_for_test(test_route(channel), request)
            .await,
    )
}

fn memory_rows(read: &Value) -> Vec<Value> {
    let rows = read["rows"].as_array().into_iter().flatten();
    rows.filter(|row| row["object"]["domain_id"] == "memory")
        .cloned()
        .collect()
}

async fn listed_rows(handler: &Handler, route: (u16, &str), project: &Path) -> Vec<Value> {
    let read = listed_read(handler, route, project, None).await;
    assert_eq!(read["state"]["kind"], "available", "{read}");
    memory_rows(&read)
}

fn listed_line(row: &Value) -> String {
    let decision = &row["decision"];
    let rationale: Value =
        serde_json::from_str(decision["payload"]["rationale"].as_str().unwrap_or("{}"))
            .unwrap_or_default();
    let labeled = row["labeled"] == true;
    let kind = decision["decision_kind"].as_str().unwrap_or("");
    let enters =
        !labeled && row["object"]["sensitivity"] == "normal" && BLOCK_KINDS.contains(&kind);
    let mut state = vec![if enters { "block" } else { "not in block" }];
    let change = &rationale["changed_by"];
    if labeled && change["session"].is_string() && change["message"].is_string() {
        match change["effect"].as_str() {
            Some("replaced") => state.push("replaced"),
            Some("moot") => state.push("no longer applies"),
            _ => {}
        }
    }
    if rationale
        .get("contested_by")
        .is_some_and(|contest| !contest.is_null())
    {
        state.push("contested");
    }
    let summary = decision["payload"]["summary"].as_str().unwrap_or("");
    format!("{}: {summary}", state.join(", "))
}

async fn observe(handler: &Handler, data: &Path, project: &Path, number: &str) -> Seen {
    bind_as(handler, READER, project, "pi", "reader");
    let block = project_memory_block(&serve(handler, READER, "reader").await).unwrap_or_default();
    let served = match (block.contains(TABS), block.contains(SPACES)) {
        (true, true) => "both",
        (true, false) => "tabs",
        (false, true) => "spaces",
        (false, false) => "neither",
    };
    let read = listed_read(handler, (READER, "reader"), project, None).await;
    assert_eq!(read["state"]["kind"], "available", "{read}");
    let rows = memory_rows(&read);
    if std::env::var_os("H165_RAW").is_some() {
        println!("H165-READ|{number}|{read}");
        println!("H165-BLOCK|{number}|{}", json!(block));
    }
    let listed: Vec<String> = rows.iter().map(listed_line).collect();
    // The first commits as of which a read still lists a statement that the tip no longer lists.
    let mut as_of = [None; 2];
    for commit in 1..=read["known_as_of"].as_i64().unwrap_or(0).min(24) {
        let earlier = listed_read(handler, (READER, "reader"), project, Some(commit)).await;
        let lines: Vec<String> = memory_rows(&earlier).iter().map(listed_line).collect();
        for (found, words) in as_of.iter_mut().zip([TABS, SPACES]) {
            if found.is_none() && lines.iter().any(|line| line.contains(words)) {
                *found = Some(commit);
            }
        }
    }
    let stands = |words: &str, as_of: Option<i64>| Stands {
        listed: listed.iter().any(|line| line.contains(words)),
        in_kernel_files: holds_bytes(&data.join("kernel"), words),
        as_of,
    };
    Seen {
        served,
        words: [stands(TABS, as_of[0]), stands(SPACES, as_of[1])],
        listed,
    }
}

fn row(number: &str, order: &str, seen: &Seen, cost: &Cost) {
    let stands = |words: Stands| match (words.listed, words.as_of, words.in_kernel_files) {
        (true, ..) => "listed".to_owned(),
        (false, Some(commit), _) => format!("kept; a read as of commit {commit} lists it"),
        (false, None, true) => "kept in the Kernel's files; no read lists it".to_owned(),
        (false, None, false) => "gone".to_owned(),
    };
    println!(
        "H165|{number}|{order}|served={}|tabs={}|spaces={}|requests={}|prompt_bytes={}|system_bytes={}|trace={}|list={}",
        seen.served,
        stands(seen.words[0]),
        stands(seen.words[1]),
        cost.requests,
        cost.prompt_bytes,
        cost.system_bytes,
        json!(cost.trace),
        json!(seen.listed),
    );
}

pub(super) struct Rig {
    pub(super) handler: Handler,
    pub(super) store: Arc<MemoryStore>,
    data: tempfile::TempDir,
    project: PathBuf,
    cost: Cost,
}

pub(super) const ONE: (u16, &str) = (PI_ONE, "one");
pub(super) const TWO: (u16, &str) = (PI_TWO, "two");
const OTHER_HARNESS: (u16, &str) = (OPENCODE, "oc");
pub(super) const HALF_MINUTE: i64 = 30_000;
const HOUR: i64 = 3_600_000;
/// Eight statements that name no common rule, for the cost of a queue that holds several typed messages.
const OTHER_RULES: [&str; 8] = [
    "Run the linter before every commit.",
    "Name the release branches after their month.",
    "Keep the changelog in the docs directory.",
    "Write error messages in the present tense.",
    "Pin the toolchain in the repository's root.",
    "Review a migration with two people.",
    "Tag a release from the main branch alone.",
    "Store fixtures beside the test that reads them.",
];
const OTHER_IDS: [&str; 8] = ["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8"];

pub(super) async fn rig() -> Rig {
    let (handler, store, data, project) = delivery_handler(capture_config()).await;
    bind_as(&handler, ONE.0, &project, "pi", ONE.1);
    bind_as(&handler, TWO.0, &project, "pi", TWO.1);
    bind_as(
        &handler,
        OTHER_HARNESS.0,
        &project,
        "opencode",
        OTHER_HARNESS.1,
    );
    Rig {
        handler,
        store,
        data,
        project,
        cost: Cost::default(),
    }
}

pub(super) fn tabs((channel, session): (u16, &'static str), at_ms: impl Into<Option<i64>>) -> Said {
    Said {
        channel,
        session,
        id: "typed-tabs",
        text: TABS,
        at_ms: at_ms.into(),
    }
}

pub(super) fn spaces(
    (channel, session): (u16, &'static str),
    at_ms: impl Into<Option<i64>>,
) -> Said {
    Said {
        channel,
        session,
        id: "typed-spaces",
        text: SPACES,
        at_ms: at_ms.into(),
    }
}

impl Rig {
    pub(super) async fn say(&self, said: Said) {
        let queued = offer(&self.handler, said).await;
        assert_eq!(queued["state"], "accepted", "{queued}");
        assert_eq!(queued["jobs"].as_array().map(Vec::len), Some(1), "{queued}");
    }

    pub(super) async fn extract(&mut self, route: (u16, &str)) {
        extract(&self.handler, route, &mut self.cost).await;
    }

    pub(super) async fn fail(&mut self, route: (u16, &str)) {
        fail(&self.handler, route, &mut self.cost).await;
    }

    pub(super) async fn report(&self, number: &str, order: &str) {
        let seen = observe(&self.handler, self.data.path(), &self.project, number).await;
        row(number, order, &seen, &self.cost);
    }
}

/// The statement of tabs is typed first and the statement of spaces second in every order, so a build serves the
/// last typed rule where the line of an order says `served=spaces`.
#[tokio::test]
async fn typed_order_table() {
    println!();
    let recent = || crate::now_ms() - 40_000;

    let mut order = rig().await;
    let at = recent();
    order.say(tabs(ONE, at)).await;
    order.extract(ONE).await;
    order.say(spaces(ONE, at + HALF_MINUTE)).await;
    order.extract(ONE).await;
    order
        .report("01", "one session; extracted in the typed order")
        .await;

    let mut order = rig().await;
    let at = recent();
    order.say(tabs(ONE, at)).await;
    order.fail(ONE).await;
    order.say(spaces(ONE, at + HALF_MINUTE)).await;
    order.extract(ONE).await;
    past_the_first_wait().await;
    order.extract(ONE).await;
    order
        .report("02", "one session; the first statement extracted late")
        .await;

    let mut order = rig().await;
    let at = recent();
    order.say(tabs(ONE, at)).await;
    order.say(spaces(TWO, at + HALF_MINUTE)).await;
    order.extract(ONE).await;
    order
        .report(
            "03",
            "two sessions of one harness inside a minute; queued in the typed order",
        )
        .await;

    let mut order = rig().await;
    let at = recent();
    order.say(spaces(TWO, at + HALF_MINUTE)).await;
    order.say(tabs(ONE, at)).await;
    order.extract(ONE).await;
    order
        .report(
            "04",
            "two sessions of one harness inside a minute; queued in the other order",
        )
        .await;

    let mut order = rig().await;
    let at = recent();
    order.say(tabs(ONE, at)).await;
    order.say(spaces(OTHER_HARNESS, at + HALF_MINUTE)).await;
    order.extract(ONE).await;
    order.extract(OTHER_HARNESS).await;
    order
        .report(
            "05",
            "two harnesses (two queues); extracted in the typed order",
        )
        .await;

    let mut order = rig().await;
    let at = recent();
    order.say(tabs(ONE, at)).await;
    order.say(spaces(OTHER_HARNESS, at + HALF_MINUTE)).await;
    order.extract(OTHER_HARNESS).await;
    order.extract(ONE).await;
    order
        .report(
            "06",
            "two harnesses (two queues); extracted in the other order",
        )
        .await;

    let mut order = rig().await;
    let at = crate::now_ms() - HOUR;
    order.say(tabs(ONE, at)).await;
    order.say(spaces(TWO, at + HALF_MINUTE)).await;
    order.extract(ONE).await;
    order
        .report(
            "07",
            "both typed an hour before the queue got them (daemon away); sent in the typed order",
        )
        .await;

    let mut order = rig().await;
    let at = crate::now_ms() - HOUR;
    order.say(spaces(TWO, at + HALF_MINUTE)).await;
    order.say(tabs(ONE, at)).await;
    order.extract(ONE).await;
    order
        .report(
            "08",
            "both typed an hour before the queue got them (daemon away); sent in the other order",
        )
        .await;

    let mut order = rig().await;
    order.say(tabs(ONE, crate::now_ms() - 5_000)).await;
    order.extract(ONE).await;
    kernel::test_clock::step(-HOUR);
    order.say(spaces(ONE, crate::now_ms())).await;
    order.extract(ONE).await;
    kernel::test_clock::step(HOUR);
    order
        .report(
            "09",
            "clock set back an hour between the two; one session; extracted in the typed order",
        )
        .await;

    let mut order = rig().await;
    order.say(tabs(ONE, crate::now_ms() - 5_000)).await;
    kernel::test_clock::step(-HOUR);
    order.fail(ONE).await;
    order.say(spaces(ONE, crate::now_ms())).await;
    order.extract(ONE).await;
    past_the_first_wait().await;
    order.extract(ONE).await;
    kernel::test_clock::step(HOUR);
    order
        .report(
            "10",
            "clock set back an hour between the two; one session; the first extracted late",
        )
        .await;

    let mut order = rig().await;
    order.say(tabs(ONE, crate::now_ms() - 5_000)).await;
    order.extract(ONE).await;
    kernel::test_clock::step(-HOUR);
    order.say(spaces(TWO, crate::now_ms())).await;
    order.extract(TWO).await;
    kernel::test_clock::step(HOUR);
    order
        .report(
            "11",
            "clock set back an hour between the two; two sessions; extracted in the typed order",
        )
        .await;

    let mut order = rig().await;
    order.say(tabs(ONE, crate::now_ms() - 5_000)).await;
    kernel::test_clock::step(-HOUR);
    order.fail(ONE).await;
    order.say(spaces(TWO, crate::now_ms())).await;
    order.extract(TWO).await;
    past_the_first_wait().await;
    order.extract(ONE).await;
    kernel::test_clock::step(HOUR);
    order
        .report(
            "12",
            "clock set back an hour between the two; two sessions; the first extracted late",
        )
        .await;

    let mut order = rig().await;
    let second = recent().div_euclid(1_000) * 1_000;
    order.say(tabs(ONE, second + 100)).await;
    order.say(spaces(TWO, second + 700)).await;
    order.extract(ONE).await;
    order
        .report(
            "13",
            "two sessions; typed in one second; queued in the typed order",
        )
        .await;

    let mut order = rig().await;
    let second = recent().div_euclid(1_000) * 1_000;
    order.say(spaces(TWO, second + 700)).await;
    order.say(tabs(ONE, second + 100)).await;
    order.extract(ONE).await;
    order
        .report(
            "14",
            "two sessions; typed in one second; queued in the other order",
        )
        .await;

    let mut order = rig().await;
    order.say(spaces(TWO, None)).await;
    order.say(tabs(ONE, None)).await;
    order.extract(ONE).await;
    order
        .report(
            "15",
            "two sessions; no time from the harness; queued in the other order",
        )
        .await;

    let mut order = rig().await;
    let at = recent();
    order.say(tabs(ONE, at)).await;
    order.extract(ONE).await;
    order.say(spaces(TWO, at + HALF_MINUTE)).await;
    order.fail(TWO).await;
    let again = Said {
        id: "typed-tabs-again",
        ..tabs(ONE, at + 2 * HALF_MINUTE)
    };
    order.say(again).await;
    order.extract(ONE).await;
    past_the_first_wait().await;
    order.extract(ONE).await;
    order.report("18", "three statements: tabs, spaces, tabs again word for word; the second extracted late (the last typed rule is tabs)").await;

    let mut order = rig().await;
    order
        .say(tabs(ONE, crate::now_ms() + 365 * 24 * HOUR))
        .await;
    order.extract(ONE).await;
    order.say(spaces(TWO, crate::now_ms())).await;
    order.extract(TWO).await;
    order.report("19", "the first statement's harness gave a time a year ahead; two sessions; extracted in the typed order").await;

    let mut order = rig().await;
    let at = recent();
    order.say(tabs(ONE, at)).await;
    order.say(spaces(ONE, at + HALF_MINUTE)).await;
    order.extract(ONE).await;
    order
        .report("20", "one session; both queued before the first extraction")
        .await;

    let mut order = rig().await;
    kernel::test_clock::step(-100_000);
    order.say(tabs(ONE, crate::now_ms() - 5_000)).await;
    order.extract(ONE).await;
    kernel::test_clock::step(70_000);
    order.say(spaces(TWO, crate::now_ms() - 98_000)).await;
    order.extract(TWO).await;
    kernel::test_clock::step(30_000);
    order.report("21", "clock set back 30 s between the two, inside the second's turn of 98 s; two sessions; extracted in the typed order").await;

    let mut order = rig().await;
    let at = recent();
    for (index, text) in OTHER_RULES.into_iter().enumerate() {
        let said = Said {
            id: OTHER_IDS[index],
            text,
            ..tabs(ONE, at + index as i64 * 1_000)
        };
        order.say(said).await;
    }
    order.extract(ONE).await;
    order
        .report(
            "22",
            "cost alone: eight statements of eight other rules queued before the first extraction",
        )
        .await;

    for (number, far_at, order_words) in [
        ("16", HALF_MINUTE, "typed later than it"),
        ("17", -HALF_MINUTE, "typed earlier than it"),
    ] {
        let mut order = rig().await;
        let at = recent();
        let far_project = order.data.path().join("other-project");
        std::fs::create_dir_all(&far_project).unwrap();
        bind_as(&order.handler, ELSEWHERE, &far_project, "pi", "far");
        order.say(tabs(ONE, at)).await;
        order.extract(ONE).await;
        let near = listed_rows(&order.handler, ONE, &order.project).await;
        let target = near[0]["object"]["object_id"].clone();
        order.say(spaces((ELSEWHERE, "far"), at + far_at)).await;
        let mut answers = Vec::new();
        while answers.len() < 3 {
            let forged = |prompt: &Value| {
                let mut document = scripted(prompt);
                document["decisions"][0]["memories"][0]["replaces"] = target.clone();
                Some(document)
            };
            let far = (ELSEWHERE, "far");
            match extract_with(&order.handler, far, &mut order.cost, forged).await {
                Ok(request) => answers.push(request["settled"].to_string()),
                Err(state) => {
                    answers.push(format!("no work: {state}"));
                    break;
                }
            }
        }
        bind_as(
            &order.handler,
            ELSEWHERE + 1,
            &far_project,
            "pi",
            "far-reader",
        );
        let far_block =
            project_memory_block(&serve(&order.handler, ELSEWHERE + 1, "far-reader").await);
        let far_rows =
            listed_rows(&order.handler, (ELSEWHERE + 1, "far-reader"), &far_project).await;
        let far_list: Vec<String> = far_rows.iter().map(listed_line).collect();
        println!(
            "H165-NOTE|{number}|the other project's extractor named {target} under replaces; its queue answered {answers:?}; the other project's block holds spaces: {}; its list: {}",
            far_block.is_some_and(|block| block.contains(SPACES)),
            json!(far_list),
        );
        let words = format!(
            "a statement of another project names this project's memory under replaces; {order_words}"
        );
        order.report(number, &words).await;
    }
    println!("H165|end");
}

const PI_THREE: (u16, &str) = (67, "three");
const TWO_SPACES: &str = "Indent the zorblax module with two spaces.";

/// Three statements on the rule from three sessions of one harness, typed half a minute apart in the order tabs,
/// spaces, two spaces, an hour before the queue gets them. They reach the queue in each of the six orders, and
/// each is extracted as it arrives. A build serves the last typed rule where a line says `served=two spaces`.
#[tokio::test]
async fn three_statements_table() {
    println!();
    let typed = [
        ("tabs", "typed-tabs", ONE, TABS),
        ("spaces", "typed-spaces", TWO, SPACES),
        ("two spaces", "typed-two-spaces", PI_THREE, TWO_SPACES),
    ];
    for arrival in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut order = rig().await;
        bind_as(&order.handler, PI_THREE.0, &order.project, "pi", PI_THREE.1);
        let at = crate::now_ms() - HOUR;
        for index in arrival {
            let (_, id, (channel, session), text) = typed[index];
            let said = Said {
                channel,
                session,
                id,
                text,
                at_ms: Some(at + index as i64 * HALF_MINUTE),
            };
            order.say(said).await;
            order.extract((channel, session)).await;
        }
        bind_as(&order.handler, READER, &order.project, "pi", "reader");
        let response = serve(&order.handler, READER, "reader").await;
        let block = project_memory_block(&response).unwrap_or_default();
        let served: Vec<&str> = typed
            .iter()
            .filter(|(_, _, _, text)| block.contains(text))
            .map(|(name, ..)| *name)
            .collect();
        let rows = listed_rows(&order.handler, (READER, "reader"), &order.project).await;
        let listed: Vec<String> = rows.iter().map(listed_line).collect();
        let queued: Vec<&str> = arrival.iter().map(|&index| typed[index].0).collect();
        println!(
            "H165-3|queued: {}|served={}|requests={}|list={}",
            queued.join(", "),
            served.join("+"),
            order.cost.requests,
            json!(listed),
        );
    }
    println!("H165-3|end");
}
