//! A memory or note write of each step in every short history of a session, held against a reference that reads the
//! documents alone, and the member `answers` by which a write says which results its step answers.
//!
//! The reference (README, Configuration; `docs/host-wire-protocol.md`, Sections 7.9 and 7.21): the first step of the
//! model that ends behind a listed tool's result is the transient answer, a step that broke off is none, and what the
//! person types between them changes nothing.

use super::*;

/// A tool that the route does not list.
const OTHER: &str = "ledger";

/// What the daemon is shown of the request that a step answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Pass {
    /// A pass over the array to its end commits.
    Whole,
    /// No pass reaches the daemon, as where it is away.
    Failed,
    /// A pass commits over a window that the array goes on behind (`suffix_follows`), as at the window cap.
    Cut,
}

/// What the model does in the step that answers a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Step {
    Says,
    CallsListed,
    CallsOther,
    BreaksOff,
    /// It asks the person, and is part of no enumeration.
    Asks,
}

const PASSES: [Pass; 3] = [Pass::Whole, Pass::Failed, Pass::Cut];
const STEPS: [Step; 4] = [
    Step::Says,
    Step::CallsListed,
    Step::CallsOther,
    Step::BreaksOff,
];

/// One message of a conversation, as the reference reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    Asked,
    /// A step of the model, and whether it ended.
    Stepped {
        ended: bool,
    },
    /// A tool's result, and whether the route lists the tool.
    Resulted {
        listed: bool,
    },
}

/// Whether the step that answers `conversation` is a transient answer, by the documents' words alone.
fn is_an_answer(conversation: &[Said]) -> bool {
    let mut waits = false;
    for said in conversation {
        match said {
            Said::Resulted { listed: true } => waits = true,
            Said::Stepped { ended: true } => waits = false,
            Said::Asked | Said::Resulted { listed: false } | Said::Stepped { ended: false } => {}
        }
    }
    waits
}

/// A conversation in Pi's rows beside the reference's reading of it.
#[derive(Default)]
struct Conversation {
    rows: Vec<Value>,
    said: Vec<Said>,
}

/// The count of the rows of the newest window that a host was served, and whether the array went on behind it.
type Served = Option<(usize, bool)>;

impl Conversation {
    fn begun() -> Self {
        let mut conversation = Self::default();
        conversation.ask();
        conversation
    }

    fn put(&mut self, said: Said, message: Value) {
        let id = format!("m{}", self.rows.len());
        self.rows.push(pi_row(&id, message));
        self.said.push(said);
    }

    fn ask(&mut self) {
        let asked = json!({ "role": "user", "content": "ask", "timestamp": AT_MS });
        self.put(Said::Asked, asked);
    }

    /// The step that answers the request, and what the harness puts behind it ahead of the next request.
    fn step(&mut self, step: Step) {
        let text = |words: &str| json!([{ "type": "text", "text": words }]);
        let assistant = |stop: &str, content: Value| json!({ "role": "assistant", "stopReason": stop, "timestamp": AT_MS, "content": content });
        let (tool, listed) = match step {
            Step::Says | Step::BreaksOff => {
                let ended = step == Step::Says;
                let stop = if ended { "stop" } else { "error" };
                self.put(Said::Stepped { ended }, assistant(stop, text("say")));
                return self.ask();
            }
            Step::CallsListed => (VAULT, true),
            Step::CallsOther => (OTHER, false),
            Step::Asks => ("question", false),
        };
        let call = format!("c{}", self.rows.len());
        let calls = json!([{ "type": "toolCall", "id": call, "name": tool, "arguments": { "command": "made" } }]);
        self.put(Said::Stepped { ended: true }, assistant("toolUse", calls));
        let result = json!({ "role": "toolResult", "toolCallId": call, "toolName": tool, "isError": false,
            "content": text("made"), "timestamp": AT_MS });
        self.put(Said::Resulted { listed }, result);
    }

    /// The window that a pass over the array shows the daemon. One that is cut ends ahead of the newest exchange: what
    /// the person asked, or a call with its result.
    fn window(&self, pass: Pass) -> Served {
        let newest = match self.said.last() {
            Some(Said::Resulted { .. }) => 2,
            _ => 1,
        };
        match pass {
            Pass::Whole => Some((self.rows.len(), false)),
            Pass::Cut => Some((self.rows.len() - newest, true)),
            Pass::Failed => None,
        }
    }

    /// What a write of the step that answers the request says, as Section 7.21 asks: each result behind the last step that
    /// ended.
    fn answers(&self) -> Value {
        let ended = |said: &Said| *said == Said::Stepped { ended: true };
        let from = self.said.iter().rposition(ended).map_or(0, |at| at + 1);
        let results = self.rows[from..]
            .iter()
            .filter(|row| row["message"]["toolName"].is_string());
        let (places, tools): (Vec<_>, Vec<_>) = results
            .map(|row| {
                (
                    format!("{}#0", row["id"].as_str().unwrap()),
                    &row["message"]["toolName"],
                )
            })
            .unzip();
        // The answer to a question repeats its call, and its place is not told.
        let is_told = |(_, tool): &(String, &Value)| *tool != "question";
        let told = places
            .into_iter()
            .zip(tools.iter().copied())
            .filter(is_told);
        let places: Vec<_> = told.map(|(place, _)| place).collect();
        json!({ "results": places, "tools": tools, "sessions": [] })
    }

    /// Whether Section 7.21 refuses a write that names nothing: the newest window that the daemon committed went to the
    /// array's end and a result waits there.
    fn waits_in_the_newest_window(&self, served: Served) -> bool {
        served.is_some_and(|(rows, is_cut)| !is_cut && is_an_answer(&self.said[..rows]))
    }
}

/// What a host says with a write of the step that makes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Host {
    /// Nothing, as a host that does not know `answers`.
    SaysNothing,
    /// Which results the step answers, by its own array.
    SaysWhatItAnswers,
}

const HOSTS: [Host; 2] = [Host::SaysNothing, Host::SaysWhatItAnswers];

/// Every history of a session up to its request number `requests`: how each earlier request was shown to the daemon and
/// the step that answered it, and how the last one is. The array of the first request holds one message, so no window
/// ends ahead of it.
fn beginnings(requests: usize) -> Vec<(Vec<(Pass, Step)>, Pass)> {
    let passes = |at: usize| {
        let mut passes = PASSES.to_vec();
        passes.retain(|pass| at > 0 || *pass != Pass::Cut);
        passes
    };
    let mut answered = vec![Vec::new()];
    for at in 0..requests - 1 {
        let longer = answered.iter().flat_map(|history: &Vec<_>| {
            let requests = passes(at)
                .into_iter()
                .flat_map(|pass| STEPS.map(|step| (pass, step)));
            requests.map(|request| [&history[..], &[request]].concat())
        });
        answered = longer.collect();
    }
    let last = |history: Vec<_>| {
        passes(requests - 1)
            .into_iter()
            .map(move |pass| (history.clone(), pass))
    };
    answered.into_iter().flat_map(last).collect()
}

/// What the daemon answered the writes of one kind of step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Verdicts {
    asked: usize,
    refused: usize,
}

/// A pass of `session` over `rows`, behind which the array goes on where `is_cut`.
async fn show(handler: &Handler, route: RouteHandle, session: &str, rows: &[Value], is_cut: bool) {
    let mut request = request("pi", rows, 0, 1_000);
    request["session_id"] = json!(session);
    if is_cut {
        request["suffix_follows"] = json!(true);
    }
    let served = source_capture_tests::pass_on(handler, route, request).await;
    settled(handler).await;
    assert_eq!(served["status"], "ok", "{served}");
}

/// A request of the memory tool in `session` that carries `member` where there is one.
fn commit_of(
    session: &str,
    project: &Path,
    key: &str,
    operation: Value,
    is_preview: bool,
    member: Option<&Value>,
) -> Value {
    let digest = sha256_hex(operation.to_string().as_bytes());
    let mut commit = json!({ "method": "kernel.commit", "session_id": session, "project_root": project,
        "intent": { "producer": "plugin", "operation_key": key, "request_digest": digest, "actor": "assistant", "cause": "made" },
        "tokens": [], "operations": [operation], "source_kind": "assistant", "preview": is_preview });
    if let Some(member) = member {
        commit["answers"] = member.clone();
    }
    commit
}

fn refusal() -> Value {
    json!({ "state": { "kind": "invalid", "reason": "unsupported_retention", "path": "memory_write" } })
}

/// Whether the daemon refuses the write of the step under way, asked as a preview, which leaves no trace: it is refused
/// where its commit is, and the check behind that one answers that a new memory has no preview.
async fn is_write_refused(
    handler: &Handler,
    route: RouteHandle,
    session: &str,
    project: &Path,
    member: Option<&Value>,
) -> bool {
    let words = create("asked", "plain words");
    let preview = commit_of(session, project, "asked", words, true, member);
    match Box::pin(handler.dispatch_value(route, preview)).await {
        PreparedOutcome::Error { code, message } => {
            let told = "kernel.commit preview supports disposition operations only";
            assert_eq!((&*code, &*message), ("invalid_params", told));
            false
        }
        answered => {
            assert_eq!(tool_body(answered), refusal());
            true
        }
    }
}

/// The counts of the gate's verdicts over every history of `requests` requests, by the host and by whether the step that
/// writes is a transient answer. Each beginning of a history is asked once for each host, and each verdict is held
/// against the reference: for a write that says nothing, Section 7.21's first paragraphs; for one that says what it
/// answers, a refusal exactly where it is a transient answer or the first paragraphs refuse it.
async fn verdicts(requests: usize) -> BTreeMap<(Host, bool), Verdicts> {
    let (handler, _store, _dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
    let mut table: BTreeMap<(Host, bool), Verdicts> = BTreeMap::new();
    let mut asked = BTreeSet::new();
    for (number, (answered, last)) in beginnings(requests).into_iter().enumerate() {
        let session = format!("history-{number}");
        let route = test_route(100 + u16::try_from(number).unwrap());
        let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", &session);
        bound.config = keeping(listed(&[VAULT]));
        handler.bind_route(route, bound);
        let mut conversation = Conversation::begun();
        let mut served: Served = None;
        let passes = answered.iter().map(|(pass, step)| (*pass, Some(*step)));
        for (at, (pass, step)) in passes.chain([(last, None)]).enumerate() {
            let rows = &conversation.rows;
            let window = conversation.window(pass);
            if let Some((count, is_cut)) = window {
                show(&handler, route, &session, &rows[..count], is_cut).await;
                served = window;
            }
            let begun = (answered[..at].to_vec(), pass);
            if asked.insert(begun.clone()) {
                let is_answer = is_an_answer(&conversation.said);
                let is_refused_unnamed = conversation.waits_in_the_newest_window(served);
                let mut refused_by = Vec::new();
                for host in HOSTS {
                    let (member, is_due) = match host {
                        Host::SaysNothing => (None, is_refused_unnamed),
                        Host::SaysWhatItAnswers => (
                            Some(conversation.answers()),
                            is_answer || is_refused_unnamed,
                        ),
                    };
                    let member = member.as_ref();
                    let is_refused =
                        is_write_refused(&handler, route, &session, &project, member).await;
                    assert_eq!(is_refused, is_due, "{host:?} at {begun:?}");
                    let verdicts = table.entry((host, is_answer)).or_default();
                    verdicts.asked += 1;
                    verdicts.refused += usize::from(is_refused);
                    refused_by.push(is_refused);
                }
                // The member lets no write in that is refused without it, so a host gives itself no authority by it.
                assert!(!refused_by[0] || !refused_by.contains(&false), "{begun:?}");
            }
            if let Some(step) = step {
                conversation.step(step);
            }
        }
        handler.unbind_route(route);
    }
    table
}

/// In every history of three requests no transient answer writes where the write says what it answers, whatever the daemon
/// was shown of the request, and a write of another step is refused for no result that the daemon was not shown: 4 of the
/// 218 are refused, as with a host that says nothing, each for a result that waits in the newest committed window. That
/// window alone takes 60 of the 96. Rejects a daemon that judges a write by what it was shown where the write says what it
/// answers, one that refuses for an unseen request alone, and one that takes any write for its member.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_short_history_lets_a_transient_answer_write_where_the_write_says_what_it_answers() {
    let table = verdicts(3).await;
    for (host, answers_refused, others_refused) in [
        (Host::SaysNothing, 96 - 60, 4),
        (Host::SaysWhatItAnswers, 96, 4),
    ] {
        let verdicts = |asked, refused| Verdicts { asked, refused };
        assert_eq!(table[&(host, true)], verdicts(96, answers_refused));
        assert_eq!(table[&(host, false)], verdicts(218, others_refused));
    }
}

fn note_of(content: &str, member: &Value) -> Value {
    json!({ "name": "eidnara_note", "arguments": { "action": "write", "content": content }, "answers": member })
}

/// [`note_of`] as a plugin sends it, under the id of its call.
fn keyed_note(content: &str, member: &Value) -> Value {
    let mut note = note_of(content, member);
    note["arguments"]["command_id"] = json!("made-note");
    note
}

/// What a transient answer gives the memory tool and the note tool to write stands nowhere under the data root, nor does
/// the digest that the commit brings, whatever the daemon was shown of its request, and each refusal is the same bytes for other words and for a commit that no check
/// would pass. A refused commit keeps no receipt: once a pass has shown that the answer stands, the same commit is
/// applied, a second time only by its receipt, and the scan finds its words, as it does the note's. Rejects a daemon that
/// takes the writes where no pass has shown it the result or later messages followed its window, one that checks what
/// they hold ahead of the refusal, and one that records them.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_words_of_a_transient_answers_write_stand_nowhere() {
    const WORDS: &str = "nine copper keys under the green stair";
    let digest = sha256_hex(create("one", WORDS).to_string().as_bytes());
    let words = [("words", WORDS), ("digest", &digest)];
    let words = words.map(|(what, text)| (what.to_owned(), text.as_bytes().to_vec()));
    for pass in PASSES {
        let (handler, _store, dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
        let route = test_route(7);
        let send = async |request: Value| {
            let answer = tool_body(Box::pin(handler.dispatch_value(route, request)).await);
            settled(&handler).await;
            answer
        };
        let commit = |operation: Value, member: &Value| {
            commit_of(SESSION, &project, "made", operation, false, Some(member))
        };
        let mut conversation = Conversation::begun();
        show(&handler, route, SESSION, &conversation.rows, false).await;
        conversation.step(Step::CallsListed);
        let window = conversation.window(pass);
        if let Some((count, is_cut)) = window {
            let rows = &conversation.rows[..count];
            show(&handler, route, SESSION, rows, is_cut).await;
        }
        let member = conversation.answers();
        let nothing_stored = json!({ "op": "retire_decision", "object_id": "no-such" });
        for operation in [create("one", WORDS), create("one", "other"), nothing_stored] {
            assert_eq!(send(commit(operation, &member)).await, refusal());
        }
        for content in [WORDS, "other"] {
            assert_eq!(send(keyed_note(content, &member)).await, refused_note());
        }
        assert_eq!(found_below(dir.path(), &words), BTreeSet::new(), "{pass:?}");

        conversation.step(Step::Says);
        show(&handler, route, SESSION, &conversation.rows, false).await;
        let member = conversation.answers();
        for is_replayed in [false, true] {
            let taken = send(commit(create("one", WORDS), &member)).await;
            assert_eq!(taken["state"]["kind"], "available", "{taken}");
            assert_eq!(taken["receipt"]["replayed"], is_replayed, "{taken}");
        }
        // So is the note, under the id of the call that was refused.
        let taken = send(keyed_note(WORDS, &member)).await;
        let said = taken["content"][0]["text"].as_str().unwrap();
        assert!(said.starts_with("Saved session note"), "{taken}");
        let replayed = send(keyed_note(WORDS, &member)).await;
        assert_eq!(replayed["content"], taken["content"]);
        assert_eq!(replayed["replayed"], true, "{replayed}");
        let found = found_below(dir.path(), &words);
        for place in [
            "decisions.decision_payload: words",
            "notes.content: words",
            "commit_log.request_digest: digest",
        ] {
            let is_found = found.iter().any(|found| found.contains(place));
            assert!(is_found, "{place}: {found:#?}");
        }
    }
}

/// Whether the memory tool's door and the note tool's both refuse a write that carries `member`.
async fn both_refuse(handler: &Handler, project: &Path, member: &Value) -> bool {
    let route = test_route(7);
    let is_refused = is_write_refused(handler, route, SESSION, project, Some(member)).await;
    let note = note_of("plain words", member);
    let note = tool_body(Box::pin(handler.dispatch_value(route, note)).await);
    assert_eq!(note["isError"], is_refused, "{member}: {note}");
    assert_eq!(note == refused_note(), is_refused, "{member}: {note}");
    is_refused
}

/// The member holds three lists of at most 1,024 texts of at most 256 bytes each, and nothing else, on both doors. One that
/// is read is judged: a write is refused for a listed tool's name, and for the name of a result without one. Rejects a
/// daemon without one of the bounds, one that is a byte or a text off, and one that reads another shape as no member and
/// takes the write.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_member_beyond_its_bounds_or_of_another_shape_is_invalid() {
    let (handler, _store, _dir, project) = bound(Arc::default(), "pi", &["vau*"]).await;
    let route = test_route(7);
    let says = |tools: Value, sessions: Value| json!({ "results": [], "tools": tools, "sessions": sessions });
    let stand = |results: Value| json!({ "results": results, "tools": [], "sessions": [] });
    let none = || json!([]);
    // The bound is on bytes, and each of these letters has two.
    let (longest, longer) = ("é".repeat(128), "é".repeat(128) + "x");
    let judged = [
        (says(none(), none()), false),
        (says(json!([longest]), json!([longest])), false),
        (says(json!(vec![OTHER; 1_024]), none()), false),
        (stand(json!([longest])), false),
        (stand(json!(vec!["m0#0"; 1_024])), false),
        (
            stand(json!(["m0", "#", "m0#", "#0", "m0#-1", "m0#x"])),
            false,
        ),
        (says(json!([OTHER, VAULT]), none()), true),
        (says(json!(["tool"]), none()), true),
    ];
    for (member, is_due) in judged {
        let is_refused = both_refuse(&handler, &project, &member).await;
        assert_eq!(is_refused, is_due, "{member}");
    }
    let mut malformed = vec![
        json!({ "results": [], "tools": [], "sessions": [], "more": true }),
        json!({ "tools": [], "sessions": [] }),
        json!({ "results": [], "tools": [] }),
        stand(json!("m0#0")),
        says(json!(OTHER), none()),
        says(none(), json!([null])),
        json!({}),
        json!(null),
        json!("m0"),
        json!([[], [], []]),
    ];
    for list in [json!([longer]), json!(vec![OTHER; 1_025])] {
        malformed.push(stand(list.clone()));
        malformed.push(says(list.clone(), none()));
        malformed.push(says(none(), list));
    }
    for member in malformed {
        let words = create("one", "plain words");
        let commit = commit_of(SESSION, &project, "one", words, false, Some(&member));
        for write in [commit, note_of("plain words", &member)] {
            let answered = Box::pin(handler.dispatch_value(route, write)).await;
            let PreparedOutcome::Error { code, .. } = answered else {
                panic!("{member} is read");
            };
            assert_eq!(code, "invalid_params", "{member}");
        }
    }
}

/// What the write says lets none in beside a result that waits, and says nothing of the user's own mark, of an erase or on a
/// route without a list. A step that answers what a transient answer asked the person is an answer no more, though the
/// pass has withheld that result as well. Rejects a daemon that takes a write's word against its own, one that judges the
/// person by it, one that asks it where no tool is listed, and one that goes by each result that a pass has withheld.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_a_write_says_lets_it_in_nowhere_and_refuses_it_for_its_own_step_alone() {
    let (handler, _store, _dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
    let route = test_route(7);
    let says = |tools: &[&str]| json!({ "results": [], "tools": tools, "sessions": [] });
    let mut conversation = Conversation::begun();
    conversation.step(Step::CallsListed);
    show(&handler, route, SESSION, &conversation.rows, false).await;
    assert!(both_refuse(&handler, &project, &says(&[])).await);
    conversation.step(Step::Asks);
    show(&handler, route, SESSION, &conversation.rows, false).await;
    assert!(!both_refuse(&handler, &project, &conversation.answers()).await);

    let listed = says(&[VAULT]);
    let mark = json!({ "op": "disposition", "object_id": "mem-one", "event": "mark_stale" });
    let erase = json!({ "op": "erase_decision", "object_id": "mem-one", "operator_id": "made" });
    bind(&handler, 8, &project, "pi", &[]);
    for (at, kind, key, operation) in [
        (8, "assistant", "one", create("one", "plain words")),
        (7, "user", "mark", mark),
        (7, "user", "erase", erase),
    ] {
        let mut commit = commit_of(SESSION, &project, key, operation, false, Some(&listed));
        commit["source_kind"] = json!(kind);
        let answer = tool_body(Box::pin(handler.dispatch_value(test_route(at), commit)).await);
        assert_eq!(answer["state"]["kind"], "available", "{key}: {answer}");
    }
}

/// A result that a pass has withheld stays so whatever the list names later: a write is refused that says by its place that it
/// answers one, also once its session waits no more, and for no other result of the same message. Rejects a daemon that goes
/// by the present list alone, and one that goes by the message and not by the result.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_write_is_refused_for_what_an_earlier_list_withheld_by_the_place_of_the_result() {
    let time = json!({ "created": AT_MS, "completed": AT_MS });
    let tool = |call: &str, name: &str| {
        json!({ "type": "tool", "callID": call, "tool": name,
        "state": { "status": "completed", "input": { "command": "made" }, "output": "made", "title": "",
            "metadata": {}, "time": { "start": AT_MS, "end": AT_MS } } })
    };
    let (begins, ends) = (
        json!({ "type": "step-start" }),
        json!({ "type": "step-finish" }),
    );
    let steps = json!([
        begins,
        tool("c1", VAULT),
        ends,
        begins,
        tool("c2", OTHER),
        ends
    ]);
    let opencode = [
        json!({ "info": { "id": "m0", "role": "user", "time": { "created": AT_MS } },
            "parts": [{ "type": "text", "text": "ask" }] }),
        json!({ "info": { "id": "m2", "role": "assistant", "time": time }, "parts": steps }),
    ];
    let mut pi = Conversation::begun();
    pi.step(Step::CallsListed);
    pi.step(Step::Says);
    for (harness, rows) in [("pi", &pi.rows[..]), ("opencode", &opencode[..])] {
        let (handler, _store, _dir, project) = bound(Arc::default(), harness, &[VAULT]).await;
        let request = request(harness, rows, 0, 1_000);
        let served = source_capture_tests::pass_on(&handler, test_route(7), request).await;
        assert_eq!(served["status"], "ok", "{served}");
        settled(&handler).await;
        handler.unbind_route(test_route(7));
        bind(&handler, 7, &project, harness, &["another"]);
        for (place, is_due) in [
            ("m2#0", true),
            ("m2#1", false),
            ("m1#0", false),
            ("m9#0", false),
        ] {
            let says = json!({ "results": [place], "tools": [VAULT], "sessions": [] });
            let is_refused = both_refuse(&handler, &project, &says).await;
            assert_eq!(is_refused, is_due, "{harness}: {place}");
        }
    }
}

/// A write is refused for the report of a subagent that waits, and not by a session of another root, whose state tells the
/// caller nothing, nor on a route without a list. Rejects a daemon that asks the wait of each session that a write names.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_wait_of_another_roots_session_says_nothing_of_a_write() {
    let (handler, _store, _dir) = with_a_child(false).await;
    child_pass(&handler, WAITING).await;
    let elsewhere = tempfile::tempdir().unwrap();
    let root = elsewhere.path().canonicalize().unwrap();
    let mut other = binding_with_harness(root.to_str().unwrap(), "opencode", "elsewhere");
    other.config = keeping(listed(&[VAULT]));
    handler.bind_route(test_route(9), other);
    let here = handler
        .bindings
        .lock()
        .unwrap()
        .get(&test_route(7))
        .cloned();
    let here = here.unwrap().project_root;
    bind(&handler, 10, &here, "opencode", &[]);
    let reports = json!({ "results": [], "tools": ["task"], "sessions": [CHILD] });
    for (route, session, root, is_due) in [
        (7, SESSION, &here, true),
        (9, "elsewhere", &root, false),
        (10, SESSION, &here, false),
    ] {
        let route = test_route(route);
        let is_refused = is_write_refused(&handler, route, session, root, Some(&reports)).await;
        assert_eq!(is_refused, is_due, "{session}");
    }
}

/// The rows of two hosts beside what the plugins say of the step that answers them (`request-answers.test.ts` holds the
/// plugins to the same file).
const PARITY: &str = include_str!(
    "../../../packages/opencode-plugin/src/shared/__fixtures__/request-answers-parity.json"
);

/// A write that says what the plugins say of its step is refused exactly where the daemon's own walk over the same rows finds
/// that a result waits: a listed tool's, a script's that called one, a subagent's report, a read of the file to which one was
/// saved, and a file that came with a message. So it is where no pass has shown the daemon the rows, and where one has.
/// Rejects a plugin that leaves such a result out or names one that is answered.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_the_plugins_say_refuses_the_write_of_each_answer_that_the_walk_finds_and_no_other() {
    let cases: Vec<Value> = serde_json::from_str(PARITY).unwrap();
    for (harness, waits) in [
        ("pi", true),
        ("pi", false),
        ("opencode", true),
        ("opencode", false),
    ] {
        let is_one = |case: &Value| case["harness"] == harness && case["waits"] == waits;
        assert!(cases.iter().any(is_one), "{harness}, {waits}");
    }
    for case in &cases {
        let (name, harness) = (&case["name"], case["harness"].as_str().unwrap());
        let waits = case["waits"].as_bool().unwrap();
        let rows = case["rows"].as_array().unwrap();
        for is_shown in [false, true] {
            let (handler, store, _dir) = with_a_child(false).await;
            let route = test_route(7);
            let bound = handler.bindings.lock().unwrap().get(&route).cloned();
            let mut bound = bound.unwrap();
            bound.harness = harness.to_owned();
            bound.config = keeping(listed(&[case["lists"].as_str().unwrap_or(VAULT)]));
            let project = bound.project_root.clone();
            handler.bind_route(route, bound);
            let child = if case["child"] == "gone on" {
                GONE_ON
            } else {
                WAITING
            };
            child_pass(&handler, child).await;
            if is_shown {
                let request = request(harness, rows, 0, 1_000);
                let served = source_capture_tests::pass_on(&handler, route, request).await;
                settled(&handler).await;
                assert_eq!(served["status"], "ok", "{name}: {served}");
                let has_wait = store.load_transient_wait(SESSION).unwrap();
                assert_eq!(has_wait, waits, "{name}");
            }
            let is_refused = both_refuse(&handler, &project, &case["answers"]).await;
            assert_eq!(is_refused, waits, "{harness}: {name}, shown: {is_shown}");
        }
    }
}
