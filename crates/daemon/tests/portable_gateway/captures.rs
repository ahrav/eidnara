//! Version 2's `capture` on the gateway over [`Workspaces`], the double of the seam: which bindings are denied one, with no
//! call; what a step of the capture queue carries; which outcome each word of the daemon is; and what the log holds. The
//! tests against the fixture daemon stand in `leases.rs`.

use std::io;
use std::time::Duration;

use portable_contract::{CLIENT_GRACE_MS, CaptureRequest, Operation, Request, decode_request};
use portable_gateway::{
    Arrival, CallFailed, Gateway, GatewayConfig, Received, Served, serve, serve_arrivals,
    unmapped_root,
};
use serde_json::{Value, json};

use super::reach::{Bound, HOST, Workspaces, bind_of};
use super::scripted::{json_lines, read_request};
use super::{ScriptedHost, handle_of};

/// A lease token of the daemon's form.
const LEASE: &str = "0123456789abcdef0123456789abcdef";

/// The `capture` of `form` under `handle`, as the contract's decoder reads its line.
pub(super) fn capture_of(handle: &str, form: Value) -> CaptureRequest {
    let mut body = json!({"request_id": "c-1", "handle": handle, "deadline_ms": 5_000});
    (body.as_object_mut().unwrap()).extend(form.as_object().unwrap().clone());
    let line = json!({ "capture": body }).to_string();
    match decode_request(line.as_bytes()) {
        Ok(Request::Capture(request)) => request,
        other => panic!("no `capture`: {other:?}"),
    }
}

/// An `offer` of the parts, each its `id`, its `by` and its `text`.
pub(super) fn offer_of(parts: &[(&str, &str, &str)]) -> Value {
    let part = |(id, by, text): &(&str, &str, &str)| json!({"id": id, "by": by, "text": text});
    json!({"offer": {"parts": parts.iter().map(part).collect::<Vec<_>>()}})
}

pub(super) fn work() -> Value {
    json!({"work": {}})
}

pub(super) fn result_of(work_id: &str, output: &str) -> Value {
    json!({"result": {"work_id": work_id, "output": output}})
}

/// A `result` that hands back this outcome in the place of an output.
pub(super) fn outcome_of(work_id: &str, outcome: &str) -> Value {
    json!({"result": {"work_id": work_id, "outcome": outcome}})
}

/// An `offer` of one part of this author for each of `sources`, which names it, or none where the text is empty.
fn offer_from(by: &str, sources: &[&str]) -> Value {
    let part = |(n, source): (usize, &&str)| {
        let id = format!("a-marked-part-{n}");
        let mut part = json!({"id": id, "by": by, "text": "a marked harbor"});
        if !source.is_empty() {
            part["source"] = json!(source);
        }
        part
    };
    json!({"offer": {"parts": sources.iter().enumerate().map(part).collect::<Vec<_>>()}})
}

/// The log of a serving, each line's one duration taken out once it is a number.
fn timeless(log: &mut [Value]) -> Vec<Value> {
    for line in log.iter_mut().filter(|line| line["event"] == "answered") {
        assert!(line["duration_us"].take().is_u64(), "{line}");
    }
    log.to_vec()
}

/// The whole log of a serving that answers a `capture` with each of `words` and then meets the input's end.
fn noted<const N: usize>(words: [&str; N]) -> Vec<Value> {
    let line = |word| json!({"event": "answered", "request_id": "c-1", "outcome": word, "duration_us": null, "wait_us": 0});
    let ended = json!({"event": "input_ended"});
    words.map(line).into_iter().chain([ended]).collect()
}

/// A gateway on the double whose binding has `capture`.
async fn capturing(double: &Workspaces) -> Bound {
    let mut bind = bind_of("ws-own", &[]);
    let words = ["capture", "infer"].map(str::to_owned);
    bind.operations.extend(words);
    Bound::new(double, &bind).await
}

/// The answer to the `capture` of `form` on the binding, received as its clock began. A step that it takes gets the next
/// answer of [`Store::step_answers`](super::reach::Store::step_answers).
async fn answered(bound: &Bound, form: Value) -> Value {
    let received = Received {
        at: bound.began,
        unix_ms: 1_000_000,
    };
    let request = capture_of(&bound.handle, form);
    let answer = json!(bound.gateway.capture(&request, received).await);
    assert_eq!(answer["request_id"], "c-1");
    answer
}

/// Each form is `denied` alike before Bind, under a handle of no binding and on each binding that lacks one of what a
/// `capture` needs: version 2, `capture`, `infer`, `memory` among Bind's sources. None calls the daemon. The same forms on a
/// binding that has all four each take a step, which is the control of the calls. The log holds the word of each answer and
/// nothing of a part, a lease or an output, served or denied.
#[tokio::test]
async fn a_binding_that_lacks_what_a_capture_needs_is_denied_it_with_no_call() {
    let double = Workspaces::default();
    let forms = [
        offer_of(&[("a-marked-part", "user", "a marked harbor")]),
        work(),
        result_of(LEASE, "a marked output"),
    ];
    let lines = |handle: &str| {
        let line = |form: &Value| json!({"capture": capture_of(handle, form.clone())});
        let lines = forms.iter().map(|form| line(form).to_string() + "\n");
        lines.collect::<String>()
    };
    let denied = async |gateway: &mut Gateway<Workspaces>, handle: &str, case: &str| {
        let before = double.store().seam_calls;
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let input = lines(handle);
        let served = serve(gateway, input.as_bytes(), &mut output, &mut log).await;
        assert_eq!(served.unwrap(), Served::Ended);
        let denied = json!({"request_id": "c-1", "outcome": "denied"});
        assert_eq!(json_lines(output), vec![denied; 3], "{case}");
        assert_eq!(double.store().seam_calls, before, "{case}");
        let mut log = json_lines(log);
        assert_eq!(timeless(&mut log), noted(["denied"; 3]), "{case}");
    };
    let mut unbound =
        Gateway::with_daemon(GatewayConfig::new("/no-connection-file"), double.clone());
    denied(&mut unbound, "h", "before Bind").await;

    let all = ["capture", "infer"];
    let cases: [(&str, u32, &[&str], &[&str]); 5] = [
        ("version 1", 1, &["memory"], &all),
        ("no `capture`", 2, &["memory"], &["infer"]),
        ("no `infer`", 2, &["memory"], &["capture"]),
        ("no `memory`", 2, &["host_records"], &all),
        ("an alias in the place of `memory`", 2, &["notes"], &all),
    ];
    for (case, version, sources, words) in cases {
        let mut bind = bind_of("ws-own", &[]);
        bind.versions = vec![version];
        bind.sources = sources.iter().map(|source| (*source).to_owned()).collect();
        bind.operations
            .extend(words.iter().map(|word| (*word).to_owned()));
        let mut bound = Bound::new(&double, &bind).await;
        let handle = bound.handle.clone();
        denied(&mut bound.gateway, &handle, case).await;
        if sources == ["notes"] {
            let reached = bound.reach(&[("notes", "w-notes")]).await;
            assert_eq!(reached, json!({"outcome": "reached"}));
            denied(&mut bound.gateway, &handle, "a mapped alias").await;
            let binding = bound.gateway.binding(&handle).unwrap();
            assert!(binding.allows("notes", Operation::Read));
            assert!(!binding.allows("notes", Operation::Capture));
        }
    }

    let mut bound = capturing(&double).await;
    denied(&mut bound.gateway, "another-handle", "another handle").await;
    let states = ["accepted", "ready", "processed"];
    let states = states.map(|state| Ok(json!({ "state": state })));
    double.store().step_answers.extend(states);
    let input = lines(&bound.handle);
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve(&mut bound.gateway, input.as_bytes(), &mut output, &mut log).await;
    assert_eq!(served.unwrap(), Served::Ended);
    let words = ["accepted", "idle", "taken"];
    let expected = words.map(|word| json!({"request_id": "c-1", "outcome": word}));
    assert_eq!(json_lines(output), expected);
    assert_eq!(timeless(&mut json_lines(log)), noted(words));
    assert_eq!(double.store().steps.len(), 3);
}

/// Each part of `user` and of `assistant` is one message of that role, with its text as it stands and the wall time of
/// the request's receipt, on the route of Bind's own workspace. Its id follows from the part's `id` and `by`: the digests are
/// `sha256sum`'s, over the tag `eidnara.portable.part.v1` and then `id` and `by`, each behind its length as eight
/// big-endian bytes. A part of `tool` and one of white space alone are in no message, and with no other part no step is
/// taken. An `id` that holds a control character, which the daemon takes in no id, is no part of the message's.
#[tokio::test]
async fn an_offer_is_one_step_that_holds_its_parts_of_the_user_and_of_the_assistant_alone() {
    let double = Workspaces::default();
    let bound = capturing(&double).await;
    let kite = " delta is the word\nfor a paper kite ";
    let accepted = json!({"request_id": "c-1", "outcome": "accepted"});
    double
        .store()
        .step_answers
        .push_back(Ok(json!({"state": "accepted", "jobs": ["j-1", "j-2"]})));
    let mixed = offer_of(&[
        ("a-kite", "user", kite),
        ("a-count", "tool", "delta: 3 kites counted"),
        ("a-blank", "user", " \n\t\u{3000}"),
        ("a-claim", "assistant", "gamma"),
    ]);
    assert_eq!(answered(&bound, mixed).await, accepted);
    // The same id under the other author is another message.
    double
        .store()
        .step_answers
        .push_back(Ok(json!({"state": "accepted", "jobs": ["j-3"]})));
    let other = offer_of(&[("a-kite", "assistant", kite)]);
    assert_eq!(answered(&bound, other).await, accepted);
    let dropped = [
        ("a-count", "tool", "delta: 3 kites counted"),
        ("a-blank", "assistant", " "),
    ];
    for parts in [&dropped[..], &dropped[..1], &dropped[1..]] {
        assert_eq!(answered(&bound, offer_of(parts)).await, accepted);
    }
    let steps = std::mem::take(&mut double.store().steps);
    let [(root, first), (_, second)] = &steps[..] else {
        panic!("two steps: {steps:?}");
    };
    assert_eq!(root.as_os_str(), unmapped_root("ws-own").as_os_str());
    let message = |digest: &str, role: &str, text: &str| json!({"id": format!("part-{digest}"), "role": role, "text": text, "created_at_ms": 1_000_000});
    let as_user = "c728660afb8e42404134a49e1c35c9203816ce7f8c2224240aa1c253ca4f9800";
    let as_assistant = "5ad26b1b423efe861d11e6515dfaec95b30a0a94c4c7e72de0939234b96cb006";
    let messages = first["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2, "{first}");
    assert_eq!(messages[0], message(as_user, "user", kite));
    assert_eq!(messages[1]["role"], "assistant");
    assert_eq!(
        *second,
        json!({"messages": [message(as_assistant, "assistant", kite)]})
    );

    double
        .store()
        .step_answers
        .push_back(Ok(json!({"state": "accepted"})));
    let control = offer_of(&[("a\n\u{7}kite", "user", "gamma")]);
    assert_eq!(answered(&bound, control).await, accepted);
    let (_, step) = double.store().steps.pop().unwrap();
    let id = step["messages"][0]["id"].as_str().unwrap().to_owned();
    assert!(!id.chars().any(char::is_control), "{id:?}");
}

/// What the daemon says of each step, and a step that gave no answer, as an outcome of the contract. The work's answer
/// holds the lease's token, the daemon's two texts and its bound of the output, 180,000 ms, and none of the daemon's
/// counts. The daemon's `pending` behind an outcome says that the lease is over, and behind an output that it may still
/// settle it; one that it marks as dropped, since an earlier `result` under the lease is still being settled, is
/// `unavailable` behind either. A step that failed is `unavailable` whether or not it can have taken effect, and marks the gateway lost only
/// where its connection or Bind's own route ended.
#[tokio::test]
async fn each_word_of_the_daemon_is_one_outcome_of_the_contract() {
    const PROMPT: &str = r#"{"message":"a text"}"#;
    let offer = || offer_of(&[("a-kite", "user", "delta")]);
    let result = || result_of(LEASE, "an output");
    let leased = json!({"state": "work", "lease": LEASE, "system": "a system", "prompt": PROMPT,
        "max_output_tokens": 8192, "max_output_bytes": 131_072, "max_duration_ms": 90_000, "given_up": 3,
        "given_up_first_at_ms": 1, "given_up_last_at_ms": 2, "rejected_repeats": ["mem_1"]});
    let no_lease = {
        let mut answer = leased.clone();
        answer.as_object_mut().unwrap().remove("lease");
        answer
    };
    let state = |state: &str| Ok(json!({"state": state, "pending": 4, "given_up": 3}));
    let unavailable = "unavailable";
    let cases = [
        (offer(), state("accepted"), "accepted"),
        (offer(), state("disabled"), "denied"),
        (offer(), state("queue_full"), unavailable),
        (offer(), state("project_mismatch"), unavailable),
        (offer(), state("store_failed"), unavailable),
        (offer(), state("unavailable"), unavailable),
        (work(), state("ready"), "idle"),
        (work(), state("pending"), "idle"),
        (work(), state("stale"), "idle"),
        (work(), state("disabled"), "denied"),
        (work(), state("store_failed"), unavailable),
        (work(), state("unavailable"), unavailable),
        (work(), state("processed"), unavailable),
        (work(), Ok(no_lease), unavailable),
        (work(), Ok(json!([])), unavailable),
        (result(), state("processed"), "taken"),
        (result(), state("stale"), "expired"),
        (result(), state("disabled"), "denied"),
        (result(), state("pending"), unavailable),
        (result(), state("store_failed"), unavailable),
        (result(), state("unavailable"), unavailable),
        (result(), state("ready"), unavailable),
        (offer(), Err(CallFailed::Answered), unavailable),
        (work(), Err(CallFailed::Answered), unavailable),
        (result(), Err(CallFailed::InvalidParams), unavailable),
    ];
    let mut cases = cases.to_vec();
    let dropped = || Ok(json!({"state": "pending", "settling": true}));
    cases.push((result(), dropped(), unavailable));
    for outcome in ["refused", "cancelled", "failed"] {
        cases.push((outcome_of(LEASE, outcome), dropped(), unavailable));
        for (word, answer) in [
            ("pending", "taken"),
            ("processed", "taken"),
            ("stale", "expired"),
            ("disabled", "denied"),
            ("store_failed", unavailable),
            ("unavailable", unavailable),
            ("ready", unavailable),
        ] {
            cases.push((outcome_of(LEASE, outcome), state(word), answer));
        }
    }
    let double = Workspaces::default();
    let mut bound = capturing(&double).await;
    for (form, answer, word) in cases {
        let case = format!("{form} {answer:?}");
        double.store().step_answers.push_back(answer);
        let answer = answered(&bound, form).await;
        let expected = json!({"request_id": "c-1", "outcome": word});
        assert_eq!(answer, expected, "{case}");
        assert!(!bound.gateway.lost(), "{case}");
    }
    double.store().step_answers.push_back(Ok(leased));
    let requests = [Request::Capture(capture_of(&bound.handle, work()))];
    let (served, answers, mut log) = bound.serve(&requests).await;
    assert_eq!(served, Served::Ended);
    let work_answer = json!({"request_id": "c-1", "outcome": "work", "work_id": LEASE, "system": "a system",
        "prompt": PROMPT, "max_output_tokens": 8192, "lease_ms": 180_000});
    assert_eq!(answers, [work_answer]);
    assert_eq!(timeless(&mut log), noted(["work"]));

    for ended in [CallFailed::RouteEnded, CallFailed::Unanswered] {
        let double = Workspaces::default();
        let mut bound = capturing(&double).await;
        double.store().step_answers.push_back(Err(ended));
        let request = Request::Capture(capture_of(&bound.handle, result()));
        let (served, answers, _) = bound.serve(&[request.clone(), request]).await;
        assert_eq!(served, Served::Lost, "{ended:?}");
        let expected = json!({"request_id": "c-1", "outcome": unavailable});
        assert_eq!(answers, [expected], "{ended:?}");
    }
}

/// Of a stored memory that the daemon's prompt shows under the memory's own id, a host gets neither the commit nor the
/// revision, nor a member that the gateway does not know, of a memory or of a message; all else of the prompt stands. A
/// memory that came as a list and a role that came as an object are handed on in the daemon's form. A prompt with none of
/// these, and one of a reading, is handed on byte for byte. A prompt of any other form is `unavailable`: no document, another
/// member at its root, a known one twice, a message of a third role, and a memory that is a text, lacks a member or has an
/// object in the place of a text. Rejects a gateway that hands each prompt on as it came, one that takes out the two members
/// alone or those of the first memory alone, one that looks for their names in a text, one that writes each prompt anew, and
/// one that hands on what it read in another form than it read it in.
#[tokio::test]
async fn a_hosts_prompt_tells_no_place_of_a_memory_in_the_store() {
    let message = json!({"id": "s1", "role": "user", "text": "what is \"created_commit_seq\": 7?"});
    let shown = json!({"can_replace": true, "category": "NAMING", "content": "source_revision is 3", "contested": true,
        "current_work": true, "id": "mem_1", "user_statement": false});
    let mut stored = shown.clone();
    stored["created_commit_seq"] = json!(41);
    stored["source_revision"] = json!(3);
    let plain = json!({"can_replace": false, "category": "NAMING", "content": "a kite", "id": "m1", "user_statement": true});
    let changed = |name: &str, value: Option<Value>| {
        let mut row = stored.clone();
        let members = row.as_object_mut().unwrap();
        members.remove(name);
        members.extend(value.map(|value| (name.to_owned(), value)));
        row
    };
    let prompt = |memories: &[&Value]| {
        json!({"existing_memories": memories, "messages": [message]}).to_string()
    };
    let same = [
        // The members stand in another order than the gateway would write them in.
        r#"{"messages": [], "existing_memories": [{"id": "m1", "category": "NAMING", "content": "a kite", "can_replace": true, "user_statement": true}]}"#,
        r#"{"message": "{\"created_commit_seq\": 7}"}"#,
        r#"{"message": "a text", "delivered": [{"text": "created_commit_seq", "id": "s1"}]}"#,
    ];
    let with_objects = changed("content", Some(json!({"text": "a kite", "commit": 41})));
    let unknown = [
        "a prompt at 41".to_owned(),
        prompt(&[&stored])[1..].to_owned(),
        "[]".to_owned(),
        r#"{"message": "a text", "commit": 41}"#.to_owned(),
        r#"{"message": "a text", "delivered": null}"#.to_owned(),
        json!({"existing_memories": [], "messages": [{"id": "s1", "role": "at 41", "text": "a"}]})
            .to_string(),
        json!({"existing_memories": {"mem_1": stored}, "messages": []}).to_string(),
        json!({"existing_memories": [], "messages": [], "commit": 41}).to_string(),
        format!(r#"{{"existing_memories": [{stored}], "existing_memories": [], "messages": []}}"#),
        prompt(&[&stored]).replace("\"id\":\"mem_1\"", "\"id\":\"mem_1\",\"id\":\"mem_2\""),
        prompt(&[&shown, &json!("mem_2 at 41")]),
        prompt(&[&shown, &with_objects]),
        prompt(&[&shown, &changed("user_statement", None)]),
        prompt(&[&shown, &changed("contested", Some(json!("at 41")))]),
    ];
    let in_a_list = json!([
        true,
        "NAMING",
        "source_revision is 3",
        true,
        true,
        "mem_1",
        false
    ]);
    let twice = "\"source_revision\":3,\"source_revision\":4";
    let of_a_memory = [
        prompt(&[&stored]),
        prompt(&[&changed("created_commit_seq", None)]),
        prompt(&[&changed("later", Some(json!(9)))]),
        prompt(&[&changed("source_revision", Some(json!(null)))]),
        prompt(&[&stored]).replace("\"source_revision\":3", twice),
        prompt(&[&in_a_list]),
    ];
    let of_a_message = |message: Value| json!({"existing_memories": [], "messages": [message]});
    let message_told = of_a_message(json!({"id": "s1", "role": "user", "text": "a"}));
    let filtered = [
        (
            prompt(&[&plain, &stored, &shown, &stored]),
            serde_json::from_str(&prompt(&[&plain, &shown, &shown, &shown])).unwrap(),
        ),
        (
            of_a_message(json!({"id": "s1", "role": "user", "text": "a", "commit": 41}))
                .to_string(),
            message_told.clone(),
        ),
        (
            of_a_message(json!({"id": "s1", "role": {"user": null}, "text": "a"})).to_string(),
            message_told,
        ),
        (
            r#"{"message": "a text", "delivered": [{"id": "s1", "text": "b", "commit": 41}]}"#
                .to_owned(),
            json!({"message": "a text", "delivered": [{"id": "s1", "text": "b"}]}),
        ),
    ];
    let memory_told: Value = serde_json::from_str(&prompt(&[&shown])).unwrap();
    let filtered = (of_a_memory
        .map(|sent| (sent, memory_told.clone()))
        .into_iter())
    .chain(filtered);
    let told = (same
        .map(|sent| (sent.to_owned(), serde_json::from_str(sent).unwrap()))
        .into_iter())
    .chain(filtered)
    .map(|(sent, told)| (sent, Some(told)));
    let unknown = unknown.map(|prompt| (prompt, None));
    let double = Workspaces::default();
    let mut bound = capturing(&double).await;
    for (sent, told) in told.chain(unknown) {
        let leased = json!({"state": "work", "lease": LEASE, "system": "a system", "prompt": sent,
            "max_output_tokens": 8192});
        double.store().step_answers.push_back(Ok(leased));
        let requests = [Request::Capture(capture_of(&bound.handle, work()))];
        let (_, answers, _) = bound.serve(&requests).await;
        let word = told.as_ref().map_or("unavailable", |_| "work");
        assert_eq!(answers[0]["outcome"], word, "{sent}");
        let handed_on = answers[0]["prompt"].as_str();
        let read = handed_on.map(|prompt| serde_json::from_str::<Value>(prompt).unwrap());
        assert_eq!(read, told, "{sent}");
        if same.contains(&sent.as_str()) {
            assert_eq!(handed_on, Some(sent.as_str()));
        }
    }
}

/// A `result` under a `work_id` that has not the form of a lease of the daemon's, which would refuse the submission, is
/// `expired` with no call. One of that form is submitted as it stands.
#[tokio::test]
async fn a_work_id_that_is_no_lease_token_is_expired_with_no_call() {
    let double = Workspaces::default();
    let bound = capturing(&double).await;
    for work_id in [
        "k",
        &LEASE[1..],
        &format!("{LEASE}0"),
        &LEASE.to_uppercase(),
        &LEASE.replace('0', "g"),
        &LEASE.replace("01", "é"),
    ] {
        let answer = answered(&bound, result_of(work_id, "an output")).await;
        assert_eq!(answer["outcome"], "expired", "{work_id}");
        let answer = answered(&bound, outcome_of(work_id, "failed")).await;
        assert_eq!(answer["outcome"], "expired", "{work_id}");
    }
    assert_eq!(double.store().steps, []);
    let processed = Ok(json!({"state": "processed"}));
    double.store().step_answers.push_back(processed);
    let answer = answered(&bound, result_of(LEASE, "an \"output\"\n")).await;
    assert_eq!(answer["outcome"], "taken");
    let (_, step) = double.store().steps.pop().unwrap();
    assert_eq!(step, json!({"lease": LEASE, "output": "an \"output\"\n"}));
}

/// A step gets what is left of the deadline from the receipt as its limit, and an answer that comes is read also behind the
/// deadline: that of a `work` alone names its lease. A `capture` whose budget is spent as it is worked, as one that its client
/// gave up while it waited, takes no step: a lease that a `work` took for nobody would hold the queue for three minutes.
#[tokio::test]
async fn a_capture_has_its_deadline_as_its_one_budget_and_takes_no_step_behind_it() {
    let double = Workspaces::default();
    let mut bound = capturing(&double).await;
    let own = unmapped_root("ws-own");
    double.store().takes = [(own, Duration::from_millis(4_000))].into();
    for limit in [5_000, 1_000] {
        let accepted = Ok(json!({"state": "accepted"}));
        double.store().step_answers.push_back(accepted);
        let offer = offer_of(&[("a-kite", "user", "delta")]);
        assert_eq!(answered(&bound, offer).await["outcome"], "accepted");
        let given = double.store().step_limits.pop();
        assert_eq!(given, Some(Duration::from_millis(limit)));
    }
    double.store().steps.clear();
    double.store().elapsed = Duration::from_millis(5_000);
    let count = ("a-count", "tool", "delta: 3 kites counted");
    let kite = ("a-kite", "user", "delta");
    for form in [
        work(),
        offer_of(&[kite]),
        offer_of(&[count]),
        result_of(LEASE, "an output"),
        result_of("k", "an output"),
    ] {
        assert_eq!(answered(&bound, form).await["outcome"], "unavailable");
    }
    assert_eq!(double.store().steps, []);
    // The same over lines read ahead of their turn: one that waited past its deadline and the grace is given up.
    double.store().elapsed = Duration::from_millis(5_000 + u64::from(CLIENT_GRACE_MS) + 1);
    let line = json!({"capture": capture_of(&bound.handle, work())}).to_string();
    let arrival = Arrival {
        line: Some(line.into_bytes()),
        at: bound.began,
    };
    let mut output = Vec::new();
    let served = serve_arrivals(&mut bound.gateway, [Ok(arrival)], &mut output, io::sink()).await;
    assert_eq!(served.unwrap(), Served::Ended);
    let given_up = json!({"request_id": "c-1", "outcome": "unavailable"});
    assert_eq!(json_lines(output), [given_up]);
    assert_eq!(double.store().steps, []);
    // The deadline passes between the check at the start and the step.
    double.store().elapsed = Duration::ZERO;
    double.store().tick = Duration::from_millis(5_000);
    assert_eq!(answered(&bound, work()).await["outcome"], "unavailable");
    assert_eq!(double.store().steps, []);
}

/// A part is dated by the arrival of its line, ahead of the time that the line waited for an earlier one: the user may have
/// turned capture on meanwhile.
#[tokio::test]
async fn a_part_is_dated_by_the_arrival_of_its_line() {
    let double = Workspaces::default();
    let mut bound = capturing(&double).await;
    double.store().elapsed = Duration::from_millis(4_000);
    let accepted = Ok(json!({"state": "accepted"}));
    double.store().step_answers.push_back(accepted);
    let offer = offer_of(&[("a-kite", "user", "delta")]);
    let line = json!({"capture": capture_of(&bound.handle, offer)}).to_string();
    let arrival = Arrival {
        line: Some(line.into_bytes()),
        at: bound.began,
    };
    let ahead = Received::now().unix_ms;
    let served = serve_arrivals(&mut bound.gateway, [Ok(arrival)], io::sink(), io::sink()).await;
    let behind = Received::now().unix_ms;
    assert_eq!(served.unwrap(), Served::Ended);
    let (_, step) = double.store().steps.pop().unwrap();
    let dated = step["messages"][0]["created_at_ms"].as_u64().unwrap();
    assert!((ahead - 4_000..=behind - 4_000).contains(&dated), "{dated}");
}

/// The whole body that the gateway sends for each form, as a host of the test's own reads it, on the one route that Bind
/// opened: no step names a model or a time at which the host told of anything.
#[tokio::test]
async fn each_step_names_its_route_and_no_model_on_the_wire() {
    let host = ScriptedHost::start();
    let mut gateway = Gateway::new(host.config());
    let mut bind = bind_of("ws-own", &[]);
    bind.operations
        .extend(["capture", "infer"].map(str::to_owned));
    let handle = handle_of(&gateway.bind(&bind).await);
    let (_, identity) = host.opens().remove(0);
    let received = Received {
        unix_ms: 1_000_000,
        ..Received::now()
    };
    let body = |method: &str, step: Value| {
        let mut body = json!({"method": method, "session_id": identity.session, "project_root": identity.project_root});
        body.as_object_mut()
            .unwrap()
            .extend(step.as_object().unwrap().clone());
        body
    };
    let id = "part-c728660afb8e42404134a49e1c35c9203816ce7f8c2224240aa1c253ca4f9800";
    let message = json!({"id": id, "role": "user", "text": "delta", "created_at_ms": 1_000_000});
    let without_output = |error: &str| {
        let step = json!({"unattended": true, "lease": LEASE, "error": error});
        body("memory.capture.submit", step)
    };
    let cases = [
        (
            offer_of(&[("a-kite", "user", "delta")]),
            body("memory.capture", json!({"messages": [message]})),
        ),
        (
            work(),
            body("memory.capture.next", json!({"unattended": true})),
        ),
        (
            result_of(LEASE, "an output"),
            body(
                "memory.capture.submit",
                json!({"unattended": true, "lease": LEASE, "output": "an output"}),
            ),
        ),
        (outcome_of(LEASE, "refused"), without_output("model_failed")),
        (outcome_of(LEASE, "cancelled"), without_output("cancelled")),
        (
            outcome_of(LEASE, "failed"),
            without_output("provider_unavailable"),
        ),
    ];
    for (form, sent) in cases {
        host.script.requests.lock().unwrap().clear();
        let _ = gateway.capture(&capture_of(&handle, form), received).await;
        assert_eq!(*host.script.requests.lock().unwrap(), [sent]);
    }
    assert_eq!(host.opens().len(), 1);
}

/// The source of each part decides an `offer` from the binding and the name alone, with no call, also where its budget is
/// spent and where the part is one of `tool`, of which nothing would be queued: an alias, mapped or not, or a source that
/// Bind did not list is `denied`, beside one of the host's records too and in either order, and else one of the host's
/// records or references is refused. On a binding of the host's records alone, which has no `capture`, it is `denied`. The log holds the
/// word alone. A part that names `memory`
/// is handed to the daemon as one that names no source, in the same bytes, which is the control of the calls. On the
/// binding that a `reach` has mapped, a part of `assistant` that names no source refuses the `offer` so too, alone and
/// beside one that names `memory` in either order; on a binding that has reached nothing it is handed to the daemon.
#[tokio::test]
async fn the_source_of_a_part_is_decided_with_no_call() {
    let double = Workspaces::default();
    let words = ["capture", "infer"].map(str::to_owned);
    let mut bind = bind_of("ws-own", &["notes", "team", "host_references"]);
    bind.operations.extend(words);
    let mut listing = Bound::new(&double, &bind).await;
    let reached = listing.reach(&[("notes", "w-notes")]).await;
    assert_eq!(reached, json!({"outcome": "reached"}));
    bind.sources = vec!["memory".to_owned()];
    let plain = Bound::new(&double, &bind).await;
    bind.sources = vec![HOST.to_owned()];
    let hosted = Bound::new(&double, &bind).await;
    let mut bounds = [listing, plain, hosted];
    let denied = json!({"request_id": "c-1", "outcome": "denied"});
    let refused = json!({"request_id": "c-1", "refusal": "unsupported_use"});
    let before = double.store().seam_calls;
    for (tick, by) in [(0, "user"), (0, "tool"), (5_000, "assistant")] {
        // Behind each look at the clock the tick has passed, so at 5,000 ms the budget is spent by the check ahead of a call.
        double.store().tick = Duration::from_millis(tick);
        if tick > 0 {
            let kept = answered(&bounds[0], offer_from(by, &["memory"])).await;
            assert_eq!(kept["outcome"], "unavailable");
        }
        for sources in [&[""][..], &["", "memory"], &["memory", ""]] {
            let silent = answered(&bounds[0], offer_from("assistant", sources)).await;
            assert_eq!(silent["refusal"], "unsupported_use", "{sources:?}, {tick}");
        }
        for (place, sources, answer) in [
            (0, &["host_records"][..], &refused),
            (0, &["host_references"], &refused),
            (0, &["", "memory", "host_records"], &refused),
            (0, &["notes"], &denied),
            (0, &["team"], &denied),
            (0, &["south"], &denied),
            (0, &["memory", "notes"], &denied),
            (0, &["host_records", "notes"], &denied),
            (0, &["team", "host_records"], &denied),
            (1, &["host_records"], &denied),
            (2, &["host_records"], &denied),
        ] {
            let bound = &mut bounds[place];
            let offer = capture_of(&bound.handle, offer_from(by, sources));
            let input = format!("{}\n", json!({ "capture": offer }));
            let (mut output, mut log) = (Vec::new(), Vec::new());
            let served = serve(&mut bound.gateway, input.as_bytes(), &mut output, &mut log).await;
            assert_eq!(served.unwrap(), Served::Ended);
            assert_eq!(
                json_lines(output),
                std::slice::from_ref(answer),
                "{sources:?}"
            );
            let word = answer["outcome"].as_str().unwrap_or("unsupported_use");
            let log = timeless(&mut json_lines(log));
            assert_eq!(log, noted([word]), "{sources:?}");
        }
    }
    assert_eq!(double.store().seam_calls, before);

    double.store().tick = Duration::ZERO;
    double.store().elapsed = Duration::ZERO;
    let mut steps = Vec::new();
    for (place, by, source) in [(0, "user", ""), (0, "user", "memory"), (1, "assistant", "")] {
        let accepted = Ok(json!({"state": "accepted"}));
        double.store().step_answers.push_back(accepted);
        let answer = answered(&bounds[place], offer_from(by, &[source])).await;
        assert_eq!(answer["outcome"], "accepted");
        steps.push(double.store().steps.pop());
    }
    assert!(steps.iter().all(Option::is_some));
    assert_eq!(steps[0], steps[1]);
}

/// A `capture` that the contract refuses leaves its fault in the log and nothing of its part or its lease: neither an id, nor
/// a word that is no author, no source or no outcome, nor a text, on a binding that is served a `capture`, with no call.
#[tokio::test]
async fn a_refused_capture_leaves_its_fault_and_nothing_of_a_part_in_the_log() {
    let double = Workspaces::default();
    let mut bound = capturing(&double).await;
    let before = double.store().seam_calls;
    let part = |by: &str| json!({"id": "a-marked-kite", "by": by, "text": "a marked harbor"});
    let mut sourced = part("user");
    sourced["source"] = json!("a-marked-source");
    let outcome = json!({"work_id": "a-marked-lease", "outcome": "a-marked-outcome"});
    let cases = [
        (
            json!({"offer": {"parts": [part("a-marked-author")]}}),
            json!({"what": "out_of_range", "member": "offer"}),
        ),
        (
            json!({"offer": {"parts": [sourced]}}),
            json!({"what": "out_of_range", "member": "offer"}),
        ),
        (
            json!({ "result": outcome }),
            json!({"what": "out_of_range", "member": "result"}),
        ),
    ];
    for (form, fault) in cases {
        let mut body = json!({"request_id": "c-1", "handle": bound.handle, "deadline_ms": 1000});
        (body.as_object_mut().unwrap()).extend(form.as_object().unwrap().clone());
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let input = format!("{}\n", json!({ "capture": body }));
        let served = serve(&mut bound.gateway, input.as_bytes(), &mut output, &mut log).await;
        assert_eq!(served.unwrap(), Served::Ended);
        let refused = json!({"request_id": "c-1", "refusal": "malformed_request"});
        assert_eq!(json_lines(output), [refused], "{form}");
        let mut expected = noted(["malformed_request"]);
        expected[0]["fault"] = fault;
        assert_eq!(timeless(&mut json_lines(log)), expected, "{form}");
    }
    assert_eq!(double.store().seam_calls, before);
    let read = Request::Read(read_request(&bound.handle, "own", 1, 1000));
    let (_, answers, _) = bound.serve(&[read]).await;
    assert_eq!(answers[0]["outcome"], "missing");
    assert!(double.store().seam_calls > before);
}
