//! A memory or note write of each step in every short history of a session, held against a reference that reads the
//! documents alone, and the member `request_shown` by which a write names what its host has shown of its request.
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

    /// Whether the request may hide a result that waits from a daemon that was `served` so much of it: one waits at the
    /// end of what it was served, or a listed tool's result stands behind that. Every transient answer is among these.
    fn may_hide_a_wait(&self, served: Served) -> bool {
        let (shown, behind) = self.said.split_at(served.map_or(0, |(rows, _)| rows));
        is_an_answer(shown) || behind.contains(&Said::Resulted { listed: true })
    }

    /// Whether Section 7.21 refuses a write that names nothing: the newest window that the daemon committed went to the
    /// array's end and a result waits there.
    fn waits_in_the_newest_window(&self, served: Served) -> bool {
        served.is_some_and(|(rows, is_cut)| !is_cut && is_an_answer(&self.said[..rows]))
    }
}

/// What a host names with a write of the request that its step answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Host {
    /// Nothing, as a host that does not know `request_shown`.
    NamesNothing,
    /// The end that it was served last, and each result behind it in the array of the request.
    NamesEachResult,
    /// What the plugins' session client keeps from pass to pass ([`Kept`]), where each failed pass had captured the whole
    /// array. In these histories, where no message changes either, that is the same as what the host above names. A pass
    /// that fails ahead of its capture leaves one unknown result, so each write of its step is refused: none is here.
    ReadsAsAPlugin,
}

const HOSTS: [Host; 3] = [
    Host::NamesNothing,
    Host::NamesEachResult,
    Host::ReadsAsAPlugin,
];

fn end_of(row: &Value) -> String {
    format!("{}#0", row["id"].as_str().unwrap())
}

fn tools_of(rows: &[Value]) -> Vec<Value> {
    let tools = rows.iter().map(|row| &row["message"]["toolName"]);
    tools.filter(|tool| tool.is_string()).cloned().collect()
}

/// A model of the two members as a plugin's session client keeps them
/// (`packages/opencode-plugin/src/shared/request-shown.ts`, which its own tests run): a served window sets the end and
/// names each result behind it, and one that failed behind its capture leaves the end and is searched for it.
#[derive(Default)]
struct Kept {
    end: Option<String>,
    behind: Vec<Value>,
}

impl Kept {
    fn follow(&mut self, rows: &[Value], window: Served) {
        self.behind = match window {
            Some((count, _)) => {
                self.end = Some(end_of(&rows[count - 1]));
                tools_of(&rows[count..])
            }
            None => {
                let is_end = |row: &Value| Some(end_of(row)) == self.end;
                let from = rows.iter().rposition(is_end).map_or(0, |at| at + 1);
                tools_of(&rows[from..])
            }
        };
    }

    fn member(&self) -> Value {
        json!({ "end": self.end, "results_behind": self.behind })
    }
}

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
        commit["request_shown"] = member.clone();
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
/// against the reference: for a write that names nothing, Section 7.21's first paragraphs; for one that names what its
/// host has shown, a refusal exactly where the request may hide a result that waits.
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
        let (mut served, mut kept): (Served, Kept) = Default::default();
        let passes = answered.iter().map(|(pass, step)| (*pass, Some(*step)));
        for (at, (pass, step)) in passes.chain([(last, None)]).enumerate() {
            let rows = &conversation.rows;
            let window = conversation.window(pass);
            if let Some((count, is_cut)) = window {
                show(&handler, route, &session, &rows[..count], is_cut).await;
                served = window;
            }
            kept.follow(rows, window);
            let begun = (answered[..at].to_vec(), pass);
            if asked.insert(begun.clone()) {
                let from = served.map_or(0, |(count, _)| count);
                let end = from.checked_sub(1).map(|last| end_of(&rows[last]));
                let each = json!({ "end": end, "results_behind": tools_of(&rows[from..]) });
                let may_hide = conversation.may_hide_a_wait(served);
                let is_refused_unnamed = conversation.waits_in_the_newest_window(served);
                let mut refused_by = Vec::new();
                for host in HOSTS {
                    let (member, is_due) = match host {
                        Host::NamesNothing => (None, is_refused_unnamed),
                        Host::NamesEachResult => (Some(each.clone()), may_hide),
                        Host::ReadsAsAPlugin => (Some(kept.member()), may_hide),
                    };
                    let member = member.as_ref();
                    let is_refused =
                        is_write_refused(&handler, route, &session, &project, member).await;
                    assert_eq!(is_refused, is_due, "{host:?} at {begun:?}");
                    let is_answer = is_an_answer(&conversation.said);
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

/// In every history of three requests no transient answer writes where the write names what its host has shown of the
/// request, whatever the daemon was shown, and at most 18 of the 218 other writes are refused. A write that names nothing
/// is judged by the newest committed window alone, which takes 60 of the 96. Rejects a daemon that judges a write which
/// names what was shown by that window, which is of an older request where no pass reached it and ends ahead of the array's
/// end where it was cut; one that refuses a host which names nothing; and one that takes any write for its member.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_short_history_lets_a_transient_answer_write_where_the_write_names_what_was_shown() {
    let table = verdicts(3).await;
    for (host, answers_refused, others_refused) in [
        (Host::NamesNothing, 96 - 60, 4),
        (Host::NamesEachResult, 96, 18),
        (Host::ReadsAsAPlugin, 96, 18),
    ] {
        let verdicts = |asked, refused| Verdicts { asked, refused };
        assert_eq!(table[&(host, true)], verdicts(96, answers_refused));
        assert_eq!(table[&(host, false)], verdicts(218, others_refused));
    }
}

fn note_of(content: &str, member: &Value) -> Value {
    json!({ "name": "eidnara_note", "arguments": { "action": "write", "content": content }, "request_shown": member })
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
        let mut kept = Kept::default();
        kept.follow(&conversation.rows, conversation.window(Pass::Whole));
        conversation.step(Step::CallsListed);
        let window = conversation.window(pass);
        if let Some((count, is_cut)) = window {
            let rows = &conversation.rows[..count];
            show(&handler, route, SESSION, rows, is_cut).await;
        }
        kept.follow(&conversation.rows, window);
        let member = kept.member();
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
        kept.follow(&conversation.rows, conversation.window(Pass::Whole));
        for is_replayed in [false, true] {
            let taken = send(commit(create("one", WORDS), &kept.member())).await;
            assert_eq!(taken["state"]["kind"], "available", "{taken}");
            assert_eq!(taken["receipt"]["replayed"], is_replayed, "{taken}");
        }
        // So is the note, under the id of the call that was refused.
        let taken = send(keyed_note(WORDS, &kept.member())).await;
        let said = taken["content"][0]["text"].as_str().unwrap();
        assert!(said.starts_with("Saved session note"), "{taken}");
        let replayed = send(keyed_note(WORDS, &kept.member())).await;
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

/// The member holds an end of at most 256 bytes or `null`, and at most 1,024 names of at most 256 bytes each, and
/// nothing else, on both doors. One that is read is judged: here the daemon holds no end, so it takes a write that names
/// none and refuses one that names any, and an empty name counts as a listed tool's. Rejects a daemon without one of the
/// bounds, one that is a byte or a name off, and one that reads another shape as no member and takes the write.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_member_beyond_its_bounds_or_of_another_shape_is_invalid() {
    let (handler, _store, _dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
    let route = test_route(7);
    let shown = |end: Value, behind: Value| json!({ "end": end, "results_behind": behind });
    // The bound is on bytes, and each of these letters has two.
    let (longest, longer) = ("é".repeat(128), "é".repeat(128) + "x");
    let error = |answered: PreparedOutcome| match answered {
        PreparedOutcome::Error { code, .. } => Some(code),
        _ => None,
    };
    let judged = [
        (shown(json!(null), json!([])), false),
        (shown(json!(null), json!([longest])), false),
        (shown(json!(null), json!(vec![OTHER; 1_024])), false),
        (shown(json!(longest), json!([])), true),
        (shown(json!(null), json!([OTHER, VAULT])), true),
        (shown(json!(null), json!([""])), true),
    ];
    for (member, is_due) in judged {
        let is_refused = both_refuse(&handler, &project, &member).await;
        assert_eq!(is_refused, is_due, "{member}");
    }
    for member in [
        shown(json!(longer), json!([])),
        shown(json!(null), json!([longer])),
        shown(json!(null), json!(vec![OTHER; 1_025])),
        shown(json!(7), json!([])),
        shown(json!(null), json!(OTHER)),
        shown(json!(null), json!([null])),
        json!({ "end": null, "results_behind": [], "more": true }),
        json!({ "end": null }),
        json!({ "results_behind": [] }),
        json!({}),
        json!(null),
        json!("m0#0"),
        json!([null, []]),
    ] {
        let words = create("one", "plain words");
        let commit = commit_of(SESSION, &project, "one", words, false, Some(&member));
        for write in [commit, note_of("plain words", &member)] {
            let answered = Box::pin(handler.dispatch_value(route, write)).await;
            let code = error(answered);
            assert_eq!(code.as_deref(), Some("invalid_params"), "{member}");
        }
    }
}

/// A write is taken only at the very end that the daemon holds, also where nothing listed stands anywhere, and behind a
/// reset of the folds the daemon holds none until the next pass. Rejects a daemon that asks only whether both sides have
/// an end, one that counts the blocks of a native row or nothing without one, one that looks a name up byte for byte, a
/// reset that keeps the end, and one that judges the user's own mark, an erase or a route without a list by the member.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_write_is_taken_only_at_the_very_end_that_the_daemon_holds() {
    let (handler, store, _dir, project) = bound(Arc::default(), "opencode", &["vau*"]).await;
    let shown = |end: Value, behind: Value| json!({ "end": end, "results_behind": behind });
    let asked = async |cases: &[(Value, Value, bool)]| {
        for (end, behind, is_due) in cases {
            let member = shown(end.clone(), behind.clone());
            let is_refused = both_refuse(&handler, &project, &member).await;
            assert_eq!(is_refused, *is_due, "{member}");
        }
    };
    let (none, no_end) = (json!([]), json!(null));
    let rows = [("m0", "ask"), ("m1", "step, call ledger, end")];
    let window = |count: usize| shown_as("opencode", &rows[..count]);
    pass(&handler, window(1)).await;
    asked(&[
        (json!("m0#1"), none.clone(), false),
        (json!("m9#1"), none.clone(), true),
        (json!("m0#0"), none.clone(), true),
        (no_end.clone(), none.clone(), true),
    ])
    .await;
    pass(&handler, window(2)).await;
    let held = json!("m1#3");
    asked(&[
        (json!("m0#1"), none.clone(), true),
        (json!("m1#4"), none.clone(), true),
        (held.clone(), none.clone(), false),
        (held.clone(), json!([OTHER]), false),
        (held.clone(), json!([VAULT]), true),
        (held.clone(), json!(["tool"]), true),
    ])
    .await;

    let listed_behind = shown(held.clone(), json!([VAULT]));
    let mark = json!({ "op": "disposition", "object_id": "mem-one", "event": "mark_stale" });
    let erase = json!({ "op": "erase_decision", "object_id": "mem-one", "operator_id": "made" });
    bind(&handler, 8, &project, "opencode", &[]);
    for (at, kind, key, operation) in [
        (8, "assistant", "one", create("one", "plain words")),
        (7, "user", "mark", mark),
        (7, "user", "erase", erase),
    ] {
        let mut commit = commit_of(
            SESSION,
            &project,
            key,
            operation,
            false,
            Some(&listed_behind),
        );
        commit["source_kind"] = json!(kind);
        let answer = tool_body(Box::pin(handler.dispatch_value(test_route(at), commit)).await);
        assert_eq!(answer["state"]["kind"], "available", "{key}: {answer}");
    }
    let version = store.load(SESSION).unwrap().row_version;
    store.reset_session_for_recomp(SESSION, version).unwrap();
    asked(&[
        (held.clone(), none.clone(), true),
        (no_end, none.clone(), false),
    ])
    .await;
    pass(&handler, window(2)).await;
    asked(&[(held, none.clone(), false)]).await;

    let text = json!({ "kind": { "type": "text", "text": "ask" } });
    let said = json!({ "role": "user", "content": [text, text], "meta": { "harness_id": "m0" } });
    let mut request = owned_turn().request(0, 1_000);
    request["messages"] = json!([{ "mid": "m0", "ck": said }]);
    let (handler, _store, _dir, project) = bound(Arc::default(), "daemon-test", &[VAULT]).await;
    pass(&handler, request).await;
    // The note tool knows the sessions of the two plugins alone.
    for (end, is_due) in [("m0#2", false), ("m0#0", true)] {
        let named = Some(&shown(json!(end), none.clone()));
        let is_refused = is_write_refused(&handler, test_route(7), SESSION, &project, named).await;
        assert_eq!(is_refused, is_due, "{end}");
    }
}

/// The rows of two hosts beside what the plugins name of them (`request-shown.test.ts` holds the plugins to the same file).
const PARITY: &str = include_str!(
    "../../../packages/opencode-plugin/src/shared/__fixtures__/request-shown-parity.json"
);

/// A write that names as the plugins do is refused for each result by which the daemon's own walk finds that one waits: a
/// listed tool's, a script's that called one, a subagent's report, and a read of the file to which one was saved. So it is
/// where no pass has shown the daemon that result and where a cut one has not. Behind a pass that has, the wait alone
/// refuses it. The plugins name more than the walk finds, as a report of a subagent that has gone on, and a write beside
/// that is taken once a pass has shown it. Rejects a plugin that names such a result by its own tool, and a walk that finds
/// one which they do not name.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_the_plugins_name_refuses_the_write_of_each_answer_that_the_walk_finds() {
    let cases: Vec<Value> = serde_json::from_str(PARITY).unwrap();
    for kind in ["pi", "opencode"].map(|harness| [true, false].map(|waits| (harness, waits))) {
        for (harness, waits) in kind {
            let is_one = |case: &Value| case["harness"] == harness && case["waits"] == waits;
            assert!(cases.iter().any(is_one), "{harness}, {waits}");
        }
    }
    for case in &cases {
        let (name, harness) = (&case["name"], case["harness"].as_str().unwrap());
        let waits = case["waits"].as_bool().unwrap();
        let [shown, behind] = ["shown", "behind"].map(|rows| case[rows].as_array().unwrap());
        let lists = case["lists"].as_str().unwrap_or(VAULT);
        let names = case["results_behind"].as_array().unwrap();
        let is_named = names.iter().any(|name| name == lists || name == "");
        assert!(is_named || !waits, "{name}");
        for pass in PASSES {
            let (handler, store, _dir) = with_a_child(false).await;
            let route = test_route(7);
            let bound = handler.bindings.lock().unwrap().get(&route).cloned();
            let mut bound = bound.unwrap();
            bound.harness = harness.to_owned();
            bound.config = keeping(listed(&[lists]));
            let project = bound.project_root.clone();
            handler.bind_route(route, bound);
            let child = if case["child"] == "gone on" {
                GONE_ON
            } else {
                WAITING
            };
            child_pass(&handler, child).await;
            let is_whole = pass == Pass::Whole;
            let rows = if is_whole {
                [&shown[..], behind].concat()
            } else {
                shown.clone()
            };
            let mut request = request(harness, &rows, 0, 1_000);
            request["suffix_follows"] = json!(pass == Pass::Cut);
            let served = source_capture_tests::pass_on(&handler, route, request).await;
            settled(&handler).await;
            assert_eq!(served["status"], "ok", "{name}: {served}");
            let last = rows.last().unwrap();
            let id = last.pointer("/info/id").or_else(|| last.get("id")).unwrap();
            let parts = last["parts"].as_array().map_or(0, Vec::len);
            let end = format!("{}#{parts}", id.as_str().unwrap());
            if !is_whole {
                assert_eq!(case["end"], end, "{name}");
            }
            let meta = store.load(SESSION).unwrap().meta;
            let held = crate::transient::place_of(&end);
            assert_eq!(meta.shown_end, Some(held), "{name}, {pass:?}");
            let has_wait = meta.transient_behind.is_some();
            assert_eq!(has_wait, is_whole && waits, "{name}, {pass:?}");
            let named = if is_whole { json!([]) } else { json!(names) };
            let member = json!({ "end": end, "results_behind": named });
            let is_refused = both_refuse(&handler, &project, &member).await;
            let is_due = if is_whole { waits } else { is_named };
            assert_eq!(is_refused, is_due, "{name}, {pass:?}: {member}");
        }
    }
}

/// The end of a session that another root or another person holds says nothing of a write under the same id: it is judged
/// as in a session of which the daemon holds none, and that of the root and the person who hold it by the end. Rejects a
/// daemon that loads the end by the session's id alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_end_of_another_roots_or_persons_session_says_nothing_of_a_write() {
    let (handler, _store, dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
    let elsewhere = dir.path().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    for (route, root, person, session) in [
        (7, &project, Some("alice"), SESSION),
        (8, &elsewhere, Some("alice"), SESSION),
        (9, &project, Some("bob"), SESSION),
        (10, &elsewhere, Some("alice"), "ses-unused"),
    ] {
        let mut bound = binding_with_harness(root.to_str().unwrap(), "pi", session);
        bound.config = keeping(listed(&[VAULT]));
        bound.principal = person.map(str::to_owned);
        handler.bind_route(test_route(route), bound);
    }
    let rows = [row("pi", "m0", "ask")];
    show(&handler, test_route(7), SESSION, &rows, false).await;
    for (route, root, session, holds) in [
        (7, &project, SESSION, true),
        (8, &elsewhere, SESSION, false),
        (9, &project, SESSION, false),
        (10, &elsewhere, "ses-unused", false),
    ] {
        for (end, is_held) in [(json!("m0#0"), true), (json!(null), false)] {
            let member = json!({ "end": end, "results_behind": [] });
            let route = test_route(route);
            let is_refused = is_write_refused(&handler, route, session, root, Some(&member)).await;
            assert_eq!(
                is_refused,
                is_held != holds,
                "{session} at {root:?}: {member}"
            );
        }
    }
}
