//! Version 2's `capture` on the gateway over [`Workspaces`], the double of the seam: which bindings are denied one, with no
//! call; what a step of the capture queue carries; which outcome each word of the daemon is; and what the log holds. The
//! tests against the fixture daemon stand in `leases.rs`.

use std::io;
use std::time::{Duration, Instant};

use portable_contract::{
    CLIENT_GRACE_MS, CaptureRequest, MAX_SAID_AT_MS, Operation, Request, decode_request,
};
use portable_gateway::{
    Arrival, CallFailed, Gateway, GatewayConfig, Served, serve, serve_arrivals, unmapped_root,
};
use serde_json::{Value, json};

use super::reach::{Bound, HOST, Workspaces, bind_of, without_id};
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

/// An `offer` of the parts, each its `id`, its `by` and its `text`. Each states the last time of the contract's range, which
/// the daemon reads as its arrival.
pub(super) fn offer_of(parts: &[(&str, &str, &str)]) -> Value {
    let said: Vec<_> = parts.iter().map(|part| (*part, MAX_SAID_AT_MS)).collect();
    offer_said(&said)
}

/// An `offer` of the parts, each with the time at which it was said.
pub(super) fn offer_said(parts: &[((&str, &str, &str), u64)]) -> Value {
    let part = |((id, by, text), said_at_ms): &((&str, &str, &str), u64)| json!({"id": id, "by": by, "said_at_ms": said_at_ms, "text": text});
    json!({"offer": {"parts": parts.iter().map(part).collect::<Vec<_>>()}})
}

/// The same form as versions 1 and 2 have it: no part of an `offer` states a time.
pub(super) fn untimed(mut form: Value) -> Value {
    let parts = form.get_mut("offer").map(|offer| &mut offer["parts"]);
    for part in parts.and_then(Value::as_array_mut).into_iter().flatten() {
        part.as_object_mut().unwrap().remove("said_at_ms");
    }
    form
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
        let mut part = json!({"id": id, "by": by, "said_at_ms": 7, "text": "a marked harbor"});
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

/// Versions 1 and 2 define no `source` of a part: an `offer` that names one is refused for its form with no call to the
/// daemon, wherever the part stands, and the log names the rule it broke. Under a handle of no binding it is `denied`, and
/// version 3 takes it. Rejects a gateway that denies it as it denies each `capture` of those versions, and a log that
/// leaves the fault out.
#[tokio::test]
async fn a_part_that_names_a_source_is_refused_under_a_version_that_defines_none() {
    let double = Workspaces::default();
    let mut timed = offer_of(&[("k", "user", "a harbor"), ("l", "tool", "a lantern")]);
    timed["offer"]["parts"][1]["source"] = json!("memory");
    let mut bind = bind_of("ws-own", &[]);
    bind.operations
        .extend(["capture", "infer"].map(str::to_owned));
    for version in [1, 2, 3] {
        bind.versions = vec![version];
        let mut bound = Bound::new(&double, &bind).await;
        let before = double.store().seam_calls;
        // The `source` alone breaks the rule under the earlier versions: their parts state no time.
        let form = if version == 3 {
            timed.clone()
        } else {
            untimed(timed.clone())
        };
        let line = |handle: &str| json!({"capture": capture_of(handle, form.clone())});
        let input = format!("{}\n{}\n", line("another-handle"), line(&bound.handle));
        let (mut output, mut log) = (Vec::new(), Vec::new());
        if version == 3 {
            (double.store().step_answers).push_back(Ok(json!({"state": "accepted"})));
        }
        let served = serve(&mut bound.gateway, input.as_bytes(), &mut output, &mut log).await;
        assert_eq!(served.unwrap(), Served::Ended);
        let (member, word) = match version {
            3 => ("outcome", "accepted"),
            _ => ("refusal", "malformed_request"),
        };
        let denied = json!({"request_id": "c-1", "outcome": "denied"});
        let answered = json!({"request_id": "c-1", member: word});
        assert_eq!(json_lines(output), [denied, answered], "{version}");
        let calls = double.store().seam_calls - before;
        assert_eq!(calls > 0, version == 3, "{version}");
        let mut expected = noted(["denied", word]);
        if version != 3 {
            expected[1]["fault"] = json!({"what": "unknown_member"});
        }
        assert_eq!(timeless(&mut json_lines(log)), expected, "{version}");
    }
}

/// A gateway on the double whose binding has `capture`.
async fn capturing(double: &Workspaces) -> Bound {
    let mut bind = bind_of("ws-own", &[]);
    bind.versions = vec![3];
    let words = ["capture", "infer"].map(str::to_owned);
    bind.operations.extend(words);
    Bound::new(double, &bind).await
}

/// The answer to the `capture` of `form` on the binding, received as its clock began. A step that it takes gets the next
/// answer of [`Store::step_answers`](super::reach::Store::step_answers).
async fn answered(bound: &Bound, form: Value) -> Value {
    let request = capture_of(&bound.handle, form);
    let answer = json!(bound.gateway.capture(&request, bound.began).await);
    assert_eq!(answer["request_id"], "c-1");
    answer
}

/// Each form is `denied` alike before Bind, under a handle of no binding and on each binding that lacks one of what a
/// `capture` needs: version 3, `capture`, `infer`, `memory` among Bind's sources. None calls the daemon. The same forms on a
/// binding that has all four each take a step, which is the control of the calls. A part states its time but for those of
/// versions 1 and 2, whose bindings refuse an `offer` with one that does as malformed, with no call. The log holds the word
/// of each answer and nothing of a part, a lease or an output, served or denied.
#[tokio::test]
async fn a_binding_that_lacks_what_a_capture_needs_is_denied_it_with_no_call() {
    let double = Workspaces::default();
    let forms = [
        offer_of(&[("a-marked-part", "user", "a marked harbor")]),
        work(),
        result_of(LEASE, "a marked output"),
    ];
    let line =
        |handle: &str, form: Value| json!({"capture": capture_of(handle, form)}).to_string() + "\n";
    let lines = |handle: &str, case: &str| {
        let has_times = !["version 1", "version 2"].contains(&case);
        let form = |form: &Value| match has_times {
            true => form.clone(),
            false => untimed(form.clone()),
        };
        let lines = forms.iter().map(|of| line(handle, form(of)));
        lines.collect::<String>()
    };
    let denied = async |gateway: &mut Gateway<Workspaces>, handle: &str, case: &str| {
        let before = double.store().seam_calls;
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let input = lines(handle, case);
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
    let cases: [(&str, u32, &[&str], &[&str]); 6] = [
        ("version 1", 1, &["memory"], &all),
        ("version 2", 2, &["memory"], &all),
        ("no `capture`", 3, &["memory"], &["infer"]),
        ("no `infer`", 3, &["memory"], &["capture"]),
        ("no `memory`", 3, &["host_records"], &all),
        ("an alias in the place of `memory`", 3, &["notes"], &all),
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
        if version < 3 {
            let before = double.store().seam_calls;
            let (timed, mut output, mut log) =
                (line(&handle, forms[0].clone()), Vec::new(), Vec::new());
            let served = serve(&mut bound.gateway, timed.as_bytes(), &mut output, &mut log).await;
            assert_eq!(served.unwrap(), Served::Ended);
            let refused = json!({"request_id": "c-1", "refusal": "malformed_request"});
            assert_eq!(json_lines(output), [refused], "{case}");
            let fault = &json_lines(log)[0]["fault"];
            assert_eq!(*fault, json!({"what": "unknown_member"}), "{case}");
            assert_eq!(double.store().seam_calls, before, "{case}");
        }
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
    let input = lines(&bound.handle, "a binding that has all four");
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve(&mut bound.gateway, input.as_bytes(), &mut output, &mut log).await;
    assert_eq!(served.unwrap(), Served::Ended);
    let words = ["accepted", "idle", "taken"];
    let expected = words.map(|word| json!({"request_id": "c-1", "outcome": word}));
    assert_eq!(json_lines(output), expected);
    assert_eq!(timeless(&mut json_lines(log)), noted(words));
    assert_eq!(double.store().steps.len(), 3);
}

/// Each part of `user` and of `assistant` is one message of that role, with its text as it stands and the time that its
/// host states for it, on the route of Bind's own workspace. Its id follows from the part's `id` and `by`: the digests are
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
    let message = |digest: &str, role: &str, text: &str| json!({"id": format!("part-{digest}"), "role": role, "text": text, "created_at_ms": MAX_SAID_AT_MS});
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
    let offer = || offer_of(&[("a-kite", "user", "delta")]);
    let result = || result_of(LEASE, "an output");
    let leased = json!({"state": "work", "lease": LEASE, "system": "a system", "prompt": "a prompt",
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
    // The one word that is a refusal, and of an `offer` alone.
    for (form, body) in [
        (offer(), json!({"refusal": "unsupported_use"})),
        (work(), json!({"outcome": unavailable})),
        (result(), json!({"outcome": unavailable})),
    ] {
        double.store().step_answers.push_back(state("withheld"));
        let answer = without_id(answered(&bound, form).await, "c-1");
        assert_eq!(answer, body);
    }
    double.store().step_answers.push_back(Ok(leased));
    let requests = [Request::Capture(capture_of(&bound.handle, work()))];
    let (served, answers, mut log) = bound.serve(&requests).await;
    assert_eq!(served, Served::Ended);
    let work_answer = json!({"request_id": "c-1", "outcome": "work", "work_id": LEASE, "system": "a system",
        "prompt": "a prompt", "max_output_tokens": 8192, "lease_ms": 180_000});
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

/// The daemon is given the time that the host states for each part, also where the line waited for an earlier one. Rejects a
/// gateway that dates a part by its own clock, one that gives every part the time of one, and one that takes the wait off.
#[tokio::test]
async fn each_part_is_handed_on_with_the_time_that_its_host_states() {
    let double = Workspaces::default();
    let mut bound = capturing(&double).await;
    double.store().elapsed = Duration::from_millis(4_000);
    let accepted = Ok(json!({"state": "accepted"}));
    double.store().step_answers.push_back(accepted);
    let parts = [
        (("a-kite", "user", "delta"), 0),
        (("a-lamp", "assistant", "gamma"), 9_007_199_254_740_991),
    ];
    let offer = offer_said(&parts);
    let line = json!({"capture": capture_of(&bound.handle, offer)}).to_string();
    let arrival = Arrival {
        line: Some(line.into_bytes()),
        at: bound.began,
    };
    let served = serve_arrivals(&mut bound.gateway, [Ok(arrival)], io::sink(), io::sink()).await;
    assert_eq!(served.unwrap(), Served::Ended);
    let (_, step) = double.store().steps.pop().unwrap();
    let said = [0, 1].map(|at| step["messages"][at]["created_at_ms"].as_u64());
    assert_eq!(said, [Some(0), Some(9_007_199_254_740_991)]);
}

/// The whole body that the gateway sends for each form, as a host of the test's own reads it, on the one route that Bind
/// opened: no step names a model or a time at which the host told of anything.
#[tokio::test]
async fn each_step_names_its_route_and_no_model_on_the_wire() {
    let host = ScriptedHost::start();
    let mut gateway = Gateway::new(host.config());
    let mut bind = bind_of("ws-own", &[]);
    bind.versions = vec![3];
    bind.operations
        .extend(["capture", "infer"].map(str::to_owned));
    let handle = handle_of(&gateway.bind(&bind).await);
    let (_, identity) = host.opens().remove(0);
    let body = |method: &str, step: Value| {
        let mut body = json!({"method": method, "session_id": identity.session, "project_root": identity.project_root});
        body.as_object_mut()
            .unwrap()
            .extend(step.as_object().unwrap().clone());
        body
    };
    let id = "part-c728660afb8e42404134a49e1c35c9203816ce7f8c2224240aa1c253ca4f9800";
    let message =
        json!({"id": id, "role": "user", "text": "delta", "created_at_ms": MAX_SAID_AT_MS});
    let without_output = |error: &str| {
        let step = json!({"unattended": true, "lease": LEASE, "error": error});
        body("memory.capture.submit", step)
    };
    let cases = [
        (
            offer_of(&[("a-kite", "user", "delta")]),
            body(
                "memory.capture",
                json!({"messages": [message], "whole": true}),
            ),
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
        let _ = gateway
            .capture(&capture_of(&handle, form), Instant::now())
            .await;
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
    bind.versions = vec![3];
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
    let part = |by: &str| json!({"id": "a-marked-kite", "by": by, "said_at_ms": 7, "text": "a marked harbor"});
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
