//! Outside seat h402 (explore, system), for the source's statement O3.3, its second and third parts: a write that a
//! step of the model makes, in every short history of a session, held against a reference that reads the documents alone.
//!
//! The reference (README, Configuration; `docs/host-wire-protocol.md`, Sections 7.4 and 7.21): the first step of the
//! model that ends behind a listed tool's result is the transient answer, a step that broke off is none, and what the
//! person types between them changes nothing. A write of the memory tool that such a step makes is to be refused, and a
//! write of any other step is to be taken.

use super::*;

/// A tool that the route does not list.
const OTHER: &str = "ledger";

/// What the daemon is shown of the request that a step answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Shown {
    /// A pass over the array to its end commits.
    Whole,
    /// No pass reaches the daemon, as where the plugin fails open.
    Not,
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

const SHOWN: [Shown; 3] = [Shown::Whole, Shown::Not, Shown::Cut];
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

impl Conversation {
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
        let tool = match step {
            Step::Says => {
                self.put(
                    Said::Stepped { ended: true },
                    assistant("stop", text("say")),
                );
                return self.ask();
            }
            Step::BreaksOff => {
                self.put(
                    Said::Stepped { ended: false },
                    assistant("error", text("half")),
                );
                return self.ask();
            }
            Step::CallsListed => VAULT,
            Step::CallsOther => OTHER,
        };
        let call = format!("c{}", self.rows.len());
        let calls = json!([{ "type": "toolCall", "id": call, "name": tool, "arguments": { "command": "made" } }]);
        self.put(Said::Stepped { ended: true }, assistant("toolUse", calls));
        let result = json!({ "role": "toolResult", "toolCallId": call, "toolName": tool, "isError": false,
            "content": text("made"), "timestamp": AT_MS });
        self.put(
            Said::Resulted {
                listed: tool == VAULT,
            },
            result,
        );
    }

    /// How many rows the newest exchange of the array holds: what the person asked, or a call with its result.
    fn newest_exchange(&self) -> usize {
        match self.said.last() {
            Some(Said::Resulted { .. }) => 2,
            _ => 1,
        }
    }
}

/// What a host was served of a session: the count of the rows of its newest window, and whether the array went on
/// behind that window.
type Served = Option<(usize, bool)>;

impl Conversation {
    /// What a write names of the request that its step answers (`request_shown`), from a host whose newest window held
    /// the first `rows` rows of the array.
    fn names(&self, served: Served) -> Value {
        let rows = served.map_or(0, |(rows, _)| rows);
        let end = rows.checked_sub(1).map(|last| &self.rows[last]["id"]);
        let end = end.map(|id| format!("{}#0", id.as_str().unwrap()));
        let tools = self.rows[rows..]
            .iter()
            .filter_map(|row| row.pointer("/message/toolName"));
        json!({ "end": end, "results_behind": tools.collect::<Vec<_>>() })
    }

    /// Whether the request may hide a result that waits from a daemon that was `served` so much of it: one waits at the
    /// end of what it was served, or a listed tool's result stands behind that. Every transient answer is among these.
    fn may_hide_a_wait(&self, served: Served) -> bool {
        let rows = served.map_or(0, |(rows, _)| rows);
        let is_listed = |said: &Said| *said == Said::Resulted { listed: true };
        is_an_answer(&self.said[..rows]) || self.said[rows..].iter().any(is_listed)
    }

    /// Whether Section 7.21 as it stands refuses a write that names nothing: the newest window that the daemon committed
    /// went to the array's end and a result waits there.
    fn waits_in_the_newest_window(&self, served: Served) -> bool {
        served.is_some_and(|(rows, is_cut)| !is_cut && is_an_answer(&self.said[..rows]))
    }
}

/// Every history of `requests` requests: what the daemon is shown of each, and the step that answers it. The array of
/// the first request holds one message, so no window ends ahead of it.
fn histories(requests: usize) -> Vec<Vec<(Shown, Step)>> {
    let mut all = vec![Vec::new()];
    for at in 0..requests {
        let mut longer = Vec::new();
        for history in &all {
            for shown in SHOWN
                .into_iter()
                .filter(|shown| at > 0 || *shown != Shown::Cut)
            {
                for step in STEPS {
                    longer.push(history.iter().copied().chain([(shown, step)]).collect());
                }
            }
        }
        all = longer;
    }
    all
}

/// What the daemon answered the writes of the steps whose request it was shown in one way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Verdicts {
    /// Writes of a transient answer.
    answer_refused: usize,
    answer_taken: usize,
    /// Writes of any other step.
    other_refused: usize,
    other_taken: usize,
}

fn create(id: &str, summary: &str) -> Value {
    json!({ "op": "insert_decision", "spec": { "decision_id": format!("dec-{id}"), "object_id": format!("mem-{id}"),
        "domain_id": "memory", "decision_kind": "CONSTRAINTS", "payload": { "summary": summary, "rationale": "" },
        "source_id": "eidnara_memory", "source_revision": 1 } })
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
    // A pass that finds the session as it left it commits nothing and is served.
    assert_eq!(served["status"], "ok", "{served}");
}

/// The memory tool's write of the step under way: `key` and its `words`, as a preview or a commit, and what the host
/// names with it of the request that the step answers.
struct Write<'a> {
    key: &'a str,
    words: &'a str,
    is_preview: bool,
    names: Option<Value>,
}

/// Whether the daemon refuses `write` in `session` as one beside a transient result. A preview is refused there as its
/// commit is and writes nothing; one of a new memory that the daemon does not refuse so is told, by the next check, that
/// a preview judges marks alone.
async fn refuses(
    handler: &Handler,
    (route, session, project): (RouteHandle, &str, &Path),
    write: Write<'_>,
) -> bool {
    let operation = create(write.key, write.words);
    let digest = sha256_hex(operation.to_string().as_bytes());
    let mut commit = json!({ "method": "kernel.commit", "session_id": session, "project_root": project,
        "intent": { "producer": "plugin", "operation_key": write.key, "request_digest": digest, "actor": "assistant", "cause": "made" },
        "tokens": [], "operations": [operation], "source_kind": "assistant", "preview": write.is_preview });
    if let Some(names) = write.names {
        commit["request_shown"] = names;
    }
    let refusal = json!({ "state": { "kind": "invalid", "reason": "unsupported_retention", "path": "memory_write" } });
    match Box::pin(handler.dispatch_value(route, commit)).await {
        PreparedOutcome::Error { code, message } if write.is_preview => {
            let told = "kernel.commit preview supports disposition operations only";
            assert_eq!((&*code, &*message), ("invalid_params", told));
            false
        }
        answered => {
            let answer = tool_body(answered);
            if answer == refusal {
                return true;
            }
            let is_applied = answer["state"]["kind"] == "available";
            assert!(!write.is_preview && is_applied, "{answer}");
            false
        }
    }
}

/// What a host tells with a write of the request that its step answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Names {
    /// Nothing, as a client that does not know `request_shown`.
    Nothing,
    /// The end that it was served last and each result behind it.
    EachResult,
    /// The same where its pass of the request was served, and one result that it cannot tell where that pass brought no
    /// answer, as the plugins do, which read nothing of a request whose pass failed.
    AsAPlugin,
}

const NAMES: [Names; 3] = [Names::Nothing, Names::EachResult, Names::AsAPlugin];

/// The verdicts of the gate over `histories`, by what the host names and what the daemon was shown of the request, and
/// the beginnings at which the daemon answered otherwise than its rule says: for a write that names nothing, Section
/// 7.21's first paragraph; for one that names what its host has shown, a refusal where the request may hide a result
/// that waits. A step's write is asked as a preview, which leaves no trace, and each beginning of a history is asked
/// once for each host.
async fn verdicts(
    handler: &Handler,
    project: &Path,
    histories: &[Vec<(Shown, Step)>],
) -> (BTreeMap<(Names, Shown), Verdicts>, Vec<String>) {
    let mut table: BTreeMap<(Names, Shown), Verdicts> = BTreeMap::new();
    let mut asked = BTreeSet::new();
    let mut wrong = Vec::new();
    for (number, history) in histories.iter().enumerate() {
        let session = format!("h402-{number}");
        let route = test_route(100 + u16::try_from(number % 60_000).unwrap());
        let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", &session);
        bound.config = keeping(listed(&[VAULT]));
        handler.bind_route(route, bound);
        let mut conversation = Conversation::default();
        conversation.ask();
        let mut served: Served = None;
        for (at, (shown, step)) in history.iter().enumerate() {
            let rows = &conversation.rows;
            let window = match shown {
                Shown::Whole => Some((rows.len(), false)),
                Shown::Cut => Some((rows.len() - conversation.newest_exchange(), true)),
                Shown::Not => None,
            };
            if let Some((count, is_cut)) = window {
                show(handler, route, &session, &rows[..count], is_cut).await;
                served = window;
            }
            let is_new = asked.insert((history[..at].to_vec(), *shown));
            for names in NAMES.into_iter().filter(|_| is_new) {
                let mut named = conversation.names(served);
                let is_unread = names == Names::AsAPlugin && *shown == Shown::Not;
                if is_unread {
                    named["results_behind"] = json!([""]);
                }
                let is_due = match names {
                    Names::Nothing => conversation.waits_in_the_newest_window(served),
                    _ => is_unread || conversation.may_hide_a_wait(served),
                };
                let names_any = names != Names::Nothing;
                let write = Write {
                    key: "asked",
                    words: "plain words",
                    is_preview: true,
                    names: names_any.then_some(named),
                };
                let is_refused = refuses(handler, (route, &session, project), write).await;
                let verdicts = table.entry((names, *shown)).or_default();
                let count = match (is_an_answer(&conversation.said), is_refused) {
                    (true, true) => &mut verdicts.answer_refused,
                    (true, false) => &mut verdicts.answer_taken,
                    (false, true) => &mut verdicts.other_refused,
                    (false, false) => &mut verdicts.other_taken,
                };
                *count += 1;
                if is_refused != is_due {
                    let begun = &history[..at];
                    wrong.push(format!(
                        "{names:?}, {begun:?} then {shown:?}: refused {is_refused}"
                    ));
                }
            }
            conversation.step(*step);
        }
        handler.unbind_route(route);
    }
    (table, wrong)
}

/// In every history of three requests, a write that names what its host has shown of the request is refused exactly
/// where that request may hide a result that waits, so no step that is a transient answer writes, whatever the daemon
/// was shown; where it was shown the request whole, the write of every other step is taken; and a write that names
/// nothing is judged as before, by the end of the newest window that the daemon committed. Rejects a daemon that judges
/// a write which names what was shown by that window, which is an older request's where no pass reached it and ends
/// ahead of the array's end where the window was cut; and one that refuses a client which names nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_short_history_lets_a_transient_answer_write_where_the_write_names_what_was_shown() {
    let (handler, _store, _dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
    let (table, wrong) = verdicts(&handler, &project, &histories(3)).await;
    println!("h402 verdicts: {table:#?}");
    assert_eq!(wrong, Vec::<String>::new(), "{table:#?}");
    for ((names, shown), verdicts) in &table {
        let takes_an_answer = verdicts.answer_taken > 0;
        let refuses_another = *shown == Shown::Whole && verdicts.other_refused > 0;
        let is_named = *names != Names::Nothing;
        assert!(
            !(is_named && takes_an_answer) && !refuses_another,
            "{table:#?}"
        );
    }
}

/// What a transient answer gives the memory tool and the note tool to write stands nowhere under the data root,
/// whatever the daemon was shown of the request that the answer answers: the request whole, nothing of it, or a
/// window that ends ahead of the listed tool's result. Once a pass has shown the daemon that an answer stands, the
/// next step's writes are taken, which also shows that the scan sees their words. Rejects a daemon that takes the two
/// writes where no pass has shown it the result, and one that takes them where later messages followed its window.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_words_of_a_transient_answers_write_stand_nowhere() {
    const WORDS: &str = "nine copper keys under the green stair";
    let words = [("the words".to_owned(), WORDS.as_bytes().to_vec())];
    for shown in SHOWN {
        let (handler, _store, dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
        let route = test_route(7);
        let writes = async |key: &str, conversation: &Conversation, served: Served| {
            let names = conversation.names(served);
            let named = Some(names.clone());
            let write = Write {
                key,
                words: WORDS,
                is_preview: false,
                names: named,
            };
            let memory_is_refused = refuses(&handler, (route, SESSION, &project), write).await;
            let note = json!({ "name": "eidnara_note", "arguments": { "action": "write", "content": WORDS },
                "request_shown": names });
            let note = tool_body(Box::pin(handler.dispatch_value(route, note)).await);
            settled(&handler).await;
            let found = found_below(dir.path(), &words);
            (memory_is_refused, note["isError"] == true, found)
        };
        let mut conversation = Conversation::default();
        conversation.ask();
        show(&handler, route, SESSION, &conversation.rows, false).await;
        conversation.step(Step::CallsListed);
        let rows = &conversation.rows;
        let served = match shown {
            Shown::Whole => {
                show(&handler, route, SESSION, rows, false).await;
                (rows.len(), false)
            }
            Shown::Cut => {
                show(&handler, route, SESSION, &rows[..1], true).await;
                (1, true)
            }
            Shown::Not => (1, false),
        };
        let kept = writes("one", &conversation, Some(served)).await;
        assert_eq!(kept, (true, true, BTreeSet::new()), "{shown:?}");
        conversation.step(Step::Says);
        let whole = (conversation.rows.len(), false);
        show(&handler, route, SESSION, &conversation.rows, false).await;
        let (memory_is_refused, note_is_refused, found) =
            writes("two", &conversation, Some(whole)).await;
        assert!(!memory_is_refused && !note_is_refused, "{shown:?}");
        assert!(found.len() >= 2, "{shown:?}: {found:?}");
    }
}
