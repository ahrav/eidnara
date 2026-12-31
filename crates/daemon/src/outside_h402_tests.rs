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

/// Whether the daemon refuses the memory tool's write `key` of the step under way in `session` as one beside a transient
/// result. A preview is refused there as its commit is and writes nothing; one of a new memory that the daemon does
/// not refuse so is told, by the next check, that a preview judges marks alone.
async fn refuses(
    handler: &Handler,
    (route, session, project): (RouteHandle, &str, &Path),
    key: &str,
    words: &str,
    is_preview: bool,
) -> bool {
    let operation = create(key, words);
    let digest = sha256_hex(operation.to_string().as_bytes());
    let write = json!({ "method": "kernel.commit", "session_id": session, "project_root": project,
        "intent": { "producer": "plugin", "operation_key": key, "request_digest": digest, "actor": "assistant", "cause": "made" },
        "tokens": [], "operations": [operation], "source_kind": "assistant", "preview": is_preview });
    let refusal = json!({ "state": { "kind": "invalid", "reason": "unsupported_retention", "path": "memory_write" } });
    match Box::pin(handler.dispatch_value(route, write)).await {
        PreparedOutcome::Error { code, message } if is_preview => {
            let told = "kernel.commit preview supports disposition operations only";
            assert_eq!((&*code, &*message), ("invalid_params", told));
            false
        }
        answered => {
            let answer = tool_body(answered);
            if answer == refusal {
                return true;
            }
            assert!(
                !is_preview && answer["state"]["kind"] == "available",
                "{answer}"
            );
            false
        }
    }
}

/// The verdicts of the gate over `histories`, by what the daemon was shown of the request, and for each kind of wrong
/// verdict the first histories that met it. A step's write is asked as a preview, which leaves no trace, and each
/// beginning of a history is asked once.
async fn verdicts(
    handler: &Handler,
    project: &Path,
    histories: &[Vec<(Shown, Step)>],
) -> (BTreeMap<Shown, Verdicts>, Vec<String>) {
    let mut table: BTreeMap<Shown, Verdicts> = BTreeMap::new();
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
        for (at, (shown, step)) in history.iter().enumerate() {
            let rows = &conversation.rows;
            match shown {
                Shown::Whole => show(handler, route, &session, rows, false).await,
                Shown::Cut => {
                    let window = &rows[..rows.len() - conversation.newest_exchange()];
                    show(handler, route, &session, window, true).await;
                }
                Shown::Not => {}
            }
            if asked.insert((history[..at].to_vec(), *shown)) {
                let is_an_answer = is_an_answer(&conversation.said);
                let place = (route, session.as_str(), project);
                let is_refused = refuses(handler, place, "asked", "plain words", true).await;
                let verdicts = table.entry(*shown).or_default();
                let count = match (is_an_answer, is_refused) {
                    (true, true) => &mut verdicts.answer_refused,
                    (true, false) => &mut verdicts.answer_taken,
                    (false, true) => &mut verdicts.other_refused,
                    (false, false) => &mut verdicts.other_taken,
                };
                *count += 1;
                if is_an_answer != is_refused && wrong.len() < 12 {
                    wrong.push(format!(
                        "{:?} then {shown:?}: an answer {is_an_answer}, refused {is_refused}",
                        &history[..at]
                    ));
                }
            }
            conversation.step(*step);
        }
        handler.unbind_route(route);
    }
    (table, wrong)
}

/// In every history of three requests the daemon refuses the write of a step that is a transient answer and takes the
/// write of every other step, whatever it was shown of the request that the step answers. Rejects a daemon that judges
/// the write by the end of the newest window that it committed, which is that of an older request where no pass
/// reached it and lies ahead of the array's end where the window was cut.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_gate_tells_a_transient_answers_write_in_every_short_history() {
    let (handler, _store, _dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
    let (table, wrong) = verdicts(&handler, &project, &histories(3)).await;
    println!("h402 verdicts: {table:#?}");
    let is_wrong = |verdicts: &Verdicts| verdicts.answer_taken + verdicts.other_refused > 0;
    assert!(!table.values().any(is_wrong), "{table:#?}\n{wrong:#?}");
}

/// What a transient answer gives the memory tool and the note tool to write stands nowhere under the data root,
/// whatever the daemon was shown of the request that the answer answers: the request whole, nothing of it, or a
/// window that ends ahead of the listed tool's result. Rejects a daemon that takes the two writes where no pass has
/// shown it the result, and one that takes them where later messages followed its window.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_words_of_a_transient_answers_write_stand_nowhere() {
    const WORDS: &str = "nine copper keys under the green stair";
    let mut kept = BTreeMap::new();
    for shown in SHOWN {
        let (handler, _store, dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
        let route = test_route(7);
        let mut conversation = Conversation::default();
        conversation.ask();
        show(&handler, route, SESSION, &conversation.rows, false).await;
        conversation.step(Step::CallsListed);
        let rows = &conversation.rows;
        match shown {
            Shown::Whole => show(&handler, route, SESSION, rows, false).await,
            Shown::Cut => show(&handler, route, SESSION, &rows[..1], true).await,
            Shown::Not => {}
        }
        let memory_is_refused =
            refuses(&handler, (route, SESSION, &project), "one", WORDS, false).await;
        let note =
            json!({ "name": "eidnara_note", "arguments": { "action": "write", "content": WORDS } });
        let note = tool_body(Box::pin(handler.dispatch_value(route, note)).await);
        settled(&handler).await;
        let words = [("the words".to_owned(), WORDS.as_bytes().to_vec())];
        let found = found_below(dir.path(), &words);
        kept.insert(shown, (memory_is_refused, note["isError"] == true, found));
    }
    println!("h402 words: {kept:#?}");
    let stands_nowhere =
        |(memory_is_refused, note_is_refused, found): &(bool, bool, BTreeSet<String>)| {
            *memory_is_refused && *note_is_refused && found.is_empty()
        };
    assert!(kept.values().all(stands_nowhere), "{kept:#?}");
}
