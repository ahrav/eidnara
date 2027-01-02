//! A `write` at each of its calls to the daemon: another write that lands between two of them, a call that fails, and an
//! answer that the daemon could give in the place of its own. The tests of an answer given in the daemon's place, of a
//! record hidden ahead of the commit and of a `write_id` spent ahead of the Read act at fixed places among a write's calls,
//! so a call that a later build adds moves them.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use portable_contract::{Request, RetireForm, WriteForm, WriteRequest};
use portable_gateway::{
    Arrival, CallFailed, Commit, Daemon as Seam, Gateway, Intent, MemoryAct, Route, Rows,
    SeedStanding, Served, Unreachable, Wire, serve_arrivals,
};
use serde_json::{Value, json};
use tokio::sync::Notify;

use super::label::{disposition, read_request};
use super::own::{note, state};
use super::write_effects::{
    Pair, WORKSPACE, Writer, commits, correct, named, next, operation_key, order, pair_of, protect,
    put, refused, retire, said, write_request, writing,
};
use super::{
    ALPHA_ROOT, ALPHA_SESSION, Daemon, ScriptedHost, Unhurried, WAIT, decoded, handle_of,
    insert_decision, request_json, start,
};

/// What happens at one call of a write, by its place among them.
#[derive(Clone)]
enum Act {
    /// The call waits until the test lets it go on.
    Wait,
    /// The call is not made and fails so.
    Fail(CallFailed),
    /// The call is made, and its answer is lost.
    Lose(CallFailed),
    /// The call is not made, and the daemon answers this.
    Answer(Value),
    /// The call waits until the test lets it go on, is not made, and the daemon answers this.
    Held(Value),
}

/// The fixture daemon's seam with one [`Act`] at the call `at`, counted from 0, of each gateway on it.
struct Script {
    wire: Unhurried,
    at: usize,
    act: Act,
    turns: Arc<Turns>,
}

#[derive(Default)]
struct Turns {
    calls: AtomicUsize,
    limits: Mutex<Vec<Duration>>,
    waits: Notify,
    goes_on: Notify,
}

impl Script {
    /// Notes the `limit` that the write gives the call.
    async fn call(
        &self,
        limit: Duration,
        made: impl Future<Output = Result<Vec<u8>, CallFailed>>,
    ) -> Result<Vec<u8>, CallFailed> {
        self.turns.limits.lock().unwrap().push(limit);
        if self.turns.calls.fetch_add(1, Ordering::SeqCst) != self.at {
            return made.await;
        }
        match &self.act {
            Act::Wait => {
                self.turns.waits.notify_one();
                self.turns.goes_on.notified().await;
                made.await
            }
            Act::Fail(failed) => Err(*failed),
            Act::Lose(failed) => made.await.and(Err(*failed)),
            Act::Answer(answer) => Ok(answer.to_string().into_bytes()),
            Act::Held(answer) => {
                self.turns.waits.notify_one();
                self.turns.goes_on.notified().await;
                Ok(answer.to_string().into_bytes())
            }
        }
    }
}

impl Seam for Script {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.wire.open(root, session, principal).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.call(limit, self.wire.read(route, rows, limit)).await
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.call(limit, self.wire.chain(route, ids, limit)).await
    }

    async fn chain_saying_hidden(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let asked = self.wire.chain_saying_hidden(route, ids, limit);
        self.call(limit, asked).await
    }

    async fn commit(
        &self,
        route: &Route,
        commit: Commit<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.call(limit, self.wire.commit(route, commit, limit))
            .await
    }
}

/// A gateway of `p-1` whose write meets `act` at its call `at`.
async fn scripted(daemon: &Daemon, at: usize, act: Act) -> (Writer<Script>, Arc<Turns>) {
    let turns = Arc::new(Turns::default());
    let script = Script {
        wire: Unhurried(Wire::at(daemon.fixture.connection_file().as_ref())),
        at,
        act,
        turns: Arc::clone(&turns),
    };
    let gateway = Gateway::with_daemon(daemon.config(), script);
    let writer = Writer::of(gateway, &writing(WORKSPACE, "p-1", "s-scripted")).await;
    (writer, turns)
}

/// The three forms, for a record whose first pair is `first`, and the pair that each answers `written` with, `None` for the
/// new pair of a `put`.
fn forms(first: &Pair, summary: &str) -> [(Value, Option<Pair>); 3] {
    [
        (put(summary), None),
        (correct(first, summary), Some(next(first))),
        (retire(first), Some(first.clone())),
    ]
}

/// `kernel.chain`'s entry of `key`.
async fn chain(daemon: &Daemon, key: &str) -> Value {
    let root = Path::new(ALPHA_ROOT);
    let route = daemon.route(root, "opencode", "reader").await;
    let request = json!({"method": "kernel.chain", "session_id": "reader", "project_root": ALPHA_ROOT, "ids": [key]});
    let answer = request_json(&daemon.client, route, request).await;
    daemon
        .client
        .close_route(route)
        .await
        .expect("route closes");
    answer["chains"][0].clone()
}

/// The answer to a scripted gateway's write `id` of `form`, ahead of whose call `at` all of `landing` has happened; its
/// outcome is `None` where the write made no such call.
async fn overtaken<T>(
    daemon: &Daemon,
    at: usize,
    sent: (&str, Value),
    landing: impl Future<Output = T>,
) -> (Value, Option<T>) {
    held(daemon, (at, Act::Wait), sent, landing).await
}

/// [`overtaken`] for a call that meets `act`, which waits.
async fn held<T>(
    daemon: &Daemon,
    (at, act): (usize, Act),
    (id, form): (&str, Value),
    landing: impl Future<Output = T>,
) -> (Value, Option<T>) {
    let (writer, turns) = scripted(daemon, at, act).await;
    let mut write = std::pin::pin!(writer.write(id, form));
    tokio::select! {
        answer = &mut write => return (answer, None),
        () = turns.waits.notified() => {}
    }
    let landed = landing.await;
    turns.goes_on.notify_one();
    (write.await, Some(landed))
}

/// The places of the forms in [`forms`].
const PUT: usize = 0;
const RETIRE: usize = 2;

/// KTD8, KTD9, I4: a second gateway's write lands whole ahead of each call of a first one's in turn. Sent under the same
/// `write_id` it is the same write, and both answer `written` with one pair; under another, the first one's answers
/// `changed` with the pair of the second, or `missing` where that one retired the record, whichever of the two forms the
/// first one has. Either way one commit lands, and the record has one head.
#[tokio::test]
async fn a_write_that_another_overtakes_at_any_call_takes_no_second_effect() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let of_two_names = [(1, 1), (1, 2), (2, 1), (2, 2)].map(|(form, winner)| (form, Some(winner)));
    let races = [(0, None), (1, None), (2, None)].into_iter();
    for (form, winner) in races.chain(of_two_names) {
        let mut met = 0;
        loop {
            let name = format!("{form} {winner:?} {met}");
            let first = pair_of(&other.write(&format!("of {name}"), put(&name)).await);
            let (sent, own) = forms(&first, "a velvet harbor")[form].clone();
            let (landing, id) = match winner {
                None => ((sent.clone(), own), name.clone()),
                Some(winner) => {
                    let form = forms(&first, "a paper lantern")[winner].clone();
                    (form, format!("winner {name}"))
                }
            };
            let tip = daemon.tip().await;
            let lands = other.write(&id, landing.0);
            let (answer, landed) = overtaken(&daemon, met, (&name, sent), lands).await;
            assert_eq!(daemon.tip().await, tip + 1, "{name}");
            let Some(landed) = landed else {
                pair_of(&answer);
                break;
            };
            let pair = landing.1.unwrap_or_else(|| pair_of(&landed));
            assert_eq!(landed, named("written", &pair), "{name}");
            let expected = match winner {
                None => landed,
                Some(RETIRE) => said("missing"),
                Some(_) => named("changed", &pair),
            };
            assert_eq!(answer, expected, "{name}");
            let head = chain(&daemon, &pair.0).await;
            assert_eq!(head["head_revision"], pair.1, "{name}: {head}");
            let is_retired = winner.unwrap_or(form) == RETIRE;
            assert_eq!(head["head_live"], !is_retired, "{name}: {head}");
            met += 1;
        }
        // The switch and the commit, and between them the look-up of the receipt and a Read's two calls.
        assert_eq!(met, if form == PUT { 2 } else { 5 }, "the calls of {form}");
    }
}

/// A mark that hides the record lands between a `correct`'s Read and its commit, which the daemon then refuses as its
/// policy, as it refuses a protected record's. The record reads as one never written, and so the answer is `missing` and
/// nothing is written. A `retire`'s commit asks for no mark: it takes effect and says so.
#[tokio::test]
async fn a_record_hidden_ahead_of_the_commit_is_missing_and_not_protected() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let events = ["explicit_reject", "contradict", "quarantine"].map(|event| (event, false));
    for (event, is_retire) in events.into_iter().chain([("quarantine", true)]) {
        let first = pair_of(
            &other
                .write(&format!("{event} {is_retire}"), put("a velvet harbor"))
                .await,
        );
        let hides = vec![disposition(&first.0, event)];
        let key = format!("{event} {is_retire}");
        let mark = daemon.commit(Path::new(ALPHA_ROOT), &key, hides);
        let id = format!("{event} {is_retire}, then a form");
        let form = if is_retire {
            retire(&first)
        } else {
            correct(&first, "a velvet quay")
        };
        let tip = daemon.tip().await;
        let (answer, marked) = overtaken(&daemon, COMMIT, (&id, form), mark).await;
        assert!(marked.is_some(), "{event}");
        let (expected, commits) = if is_retire {
            (named("written", &first), 2)
        } else {
            (said("missing"), 1)
        };
        assert_eq!(answer, expected, "{event}");
        assert_eq!(daemon.tip().await, tip + commits, "{event}");
        let head = chain(&daemon, &first.0).await;
        assert_eq!(head["head_live"], !is_retire, "{event}: {head}");
        assert_eq!(other.read(&first).await, said("missing"), "{event}");
    }
}

/// An operator's archive lands whole ahead of each call that follows a write's question for the switch. The write stores
/// nothing and is `unavailable`, and never `missing`, at which its caller would drop the key of a record that stands. The next
/// send is `denied`, and behind the restore the same write is written.
#[tokio::test]
async fn an_archive_that_lands_within_a_write_leaves_it_unavailable() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let of_a_pair = [1, RETIRE].map(|form| (1..=COMMIT).map(move |at| (form, at)));
    for (form, at) in of_a_pair.into_iter().flatten().chain([(PUT, 1)]) {
        let name = format!("{form} {at}");
        let first = pair_of(&other.write(&format!("of {name}"), put(&name)).await);
        let (sent, _) = forms(&first, "a velvet harbor")[form].clone();
        let archive = async {
            order(&daemon, MemoryAct::Archive).await;
            commits(&daemon)
        };
        let (answer, stored) = overtaken(&daemon, at, (&name, sent.clone()), archive).await;
        assert_eq!(answer, said("unavailable"), "{name}");
        assert_eq!(Some(commits(&daemon)), stored, "{name}");
        let next = other.write(&name, sent.clone()).await;
        assert_eq!(next, said("denied"), "{name}");
        order(&daemon, MemoryAct::Restore).await;
        pair_of(&other.write(&name, sent).await);
    }
}

/// Two gateways send their own correction of one head at one moment, with no order between their calls: one is
/// `written`, the other is told the winner's pair, and the record has one head at that pair. The two are of two
/// principals under one `write_id` in the even rounds, and of one principal under two `write_id`s in the odd ones.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn of_two_corrections_at_once_one_is_written() {
    let daemon = Daemon::start().await;
    let one = Writer::bound(&daemon, "p-1", "s-1").await;
    let two = Writer::bound(&daemon, "p-2", "s-2").await;
    let three = Writer::bound(&daemon, "p-1", "s-3").await;
    // Two principals under one `write_id`, and two gateways of one principal under two.
    for (round, (other, suffix)) in
        (0..32).zip([(&two, ""), (&three, " of the other")].iter().cycle())
    {
        let first = pair_of(&one.write(&format!("{round}"), put("a velvet harbor")).await);
        let tip = daemon.tip().await;
        let id = format!("correct {round}");
        let texts = [format!("quay {round}"), format!("pier {round}")];
        let their_id = format!("{id}{suffix}");
        let (a, b) = tokio::join!(
            one.write(&id, correct(&first, &texts[0])),
            other.write(&their_id, correct(&first, &texts[1])),
        );
        let pair = next(&first);
        let (written, changed) = (named("written", &pair), named("changed", &pair));
        let won = usize::from(b == written);
        let answers = [a, b];
        assert_eq!(answers[won], written, "{round}");
        assert_eq!(answers[1 - won], changed, "{round}");
        assert_eq!(daemon.tip().await, tip + 1, "{round}");
        let head = chain(&daemon, &first.0).await;
        assert_eq!(
            (&head["head_revision"], &head["head_live"]),
            (&json!(pair.1), &json!(true)),
            "{head}"
        );
        let content = one.read(&pair).await["content"]["summary"].clone();
        assert_eq!(content, texts[won], "{round}");
    }
}

/// What a write of the test below finds under its pair.
#[derive(Debug, Clone, Copy)]
enum Pairs {
    Head,
    Stale,
    Protected,
}

/// KTD11, I4: a call of a write that fails, whichever it is and however it ends, answers `unavailable` and ends the write's
/// calls: a gateway that could not look the earlier write up judges no pair, ahead of the Read as behind it. The same write
/// sent again from another session, with another deadline, answers `written`, and by then one commit stands, also where the
/// failed call was the commit and its answer alone was lost; or it answers `changed` where the pair was not the head's
/// before, and is refused where the record is protected. A call that lost its connection marks the gateway lost, and no
/// other does.
#[tokio::test]
async fn a_write_whose_call_fails_is_unavailable_and_settled_by_its_resend() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let acts = [
        Act::Fail(CallFailed::Answered),
        Act::Fail(CallFailed::InvalidParams),
        Act::Fail(CallFailed::Unanswered),
        Act::Lose(CallFailed::Answered),
        Act::Lose(CallFailed::RouteEnded),
        Act::Answer(json!("no answer of the daemon")),
        Act::Answer(json!({"state": {"kind": "invalid", "reason": "a_later_word"}})),
    ];
    use Pairs::{Head, Protected, Stale};
    let sends = [
        (0, Head),
        (1, Head),
        (2, Head),
        (1, Stale),
        (2, Stale),
        (1, Protected),
    ];
    for (act, (form, of)) in (0..acts.len()).flat_map(|act| sends.map(move |send| (act, send))) {
        for at in 0.. {
            let name = format!("{act} {form} {of:?} {at}");
            let first = pair_of(&other.write(&format!("of {name}"), put(&name)).await);
            match of {
                Head => {}
                Stale => {
                    let later = correct(&first, "a paper lantern");
                    pair_of(&other.write(&format!("later {name}"), later).await);
                }
                Protected => protect(&daemon, &first.0),
            }
            let (settled, whole) = match of {
                Head if form == PUT => ("written", 2),
                Head => ("written", 5),
                Stale => ("changed", 5),
                Protected => ("record_protected", 8),
            };
            let word = |answer: &Value| answer.get("outcome").or(answer.get("refusal")).cloned();
            let (sent, _) = forms(&first, "a velvet harbor")[form].clone();
            let (writer, turns) = scripted(&daemon, at, acts[act].clone()).await;
            let tip = daemon.tip().await;
            let answer = writer.write(&name, sent.clone()).await;
            let calls = turns.calls.load(Ordering::SeqCst);
            if calls <= at {
                assert_eq!(word(&answer), Some(json!(settled)), "{name}");
                assert_eq!(calls, whole, "{name}");
                break;
            }
            assert_eq!((answer, calls), (said("unavailable"), at + 1), "{name}");
            let is_lost = matches!(
                acts[act],
                Act::Fail(CallFailed::Unanswered) | Act::Lose(CallFailed::RouteEnded)
            );
            assert_eq!(writer.gateway.lost(), is_lost, "{name}");
            // Behind the failed send one commit stands only where the call that was made and lost was the commit of a
            // write that the resend then knows as written: a first send that never landed is told from one that did.
            let commit = if form == PUT { 1 } else { COMMIT };
            let is_made = matches!(acts[act], Act::Lose(_));
            let landed = i64::from(is_made && settled == "written" && at == commit);
            assert_eq!(daemon.tip().await, tip + landed, "{name}");
            let again = other.write_within(&name, sent, 2500).await;
            assert_eq!(word(&again), Some(json!(settled)), "{name}");
            let commits = i64::from(settled == "written");
            assert_eq!(daemon.tip().await, tip + commits, "{name}");
        }
    }
}

/// What an `available` answer has to say for a `retire`: at its commit it names the head that was read and no fold, by
/// which another record's content was kept, and at the look-up of a receipt it is a replay, since a look-up writes nothing.
#[tokio::test]
async fn an_answer_that_is_not_the_retires_own_is_unavailable() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let first = pair_of(&other.write("put", put("a kite")).await);
    let (own, unavailable) = (&*first.0, said("unavailable"));
    for (at, object, merged, replayed, expected) in [
        (COMMIT, own, json!(["mem_of_another"]), false, &unavailable),
        (COMMIT, "mem_of_another", json!([]), false, &unavailable),
        (COMMIT, own, json!([]), false, &named("written", &first)),
        (1, own, json!([]), false, &unavailable),
        (1, own, json!([]), true, &named("written", &first)),
    ] {
        let answer = json!({"state": {"kind": "available"}, "known_as_of": 9, "merged": merged,
            "tokens": [{"object_id": object, "known_as_of": 9}],
            "receipt": {"commit_seq": 9, "replayed": replayed}});
        let (writer, _) = scripted(&daemon, at, Act::Answer(answer.clone())).await;
        let said = writer.write("retire", retire(&first)).await;
        assert_eq!(said, *expected, "{at} {answer}");
    }
}

/// A `correct`'s commit is its fifth call.
const COMMIT: usize = 4;

/// The table of the parent's specification, for the answers that the daemon can give a `correct`: at its commit, and at the
/// look-up of the receipt ahead of the pair.
#[tokio::test]
async fn each_answer_of_the_daemon_gives_the_word_of_the_table() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let invalid = |reason: &str| json!({"state": {"kind": "invalid", "reason": reason}});
    let committed = |tokens: Value, merged: Value| {
        json!({"state": {"kind": "available"}, "known_as_of": 9, "tokens": tokens, "merged": merged,
            "receipt": {"commit_seq": 9, "replayed": false}})
    };
    let token = json!([{"object_id": "mem_of_another", "known_as_of": 9}]);
    let unavailable = said("unavailable");
    let (reused, protected) = (refused("write_id_reused"), refused("record_protected"));
    let switch = |known_as_of: u64| json!({"state": {"kind": "available"}, "known_as_of": known_as_of, "rows": [], "truncated": false});
    let broken = |at: u64, member: &str, value: Value| {
        let mut page = switch(at);
        page[member] = value;
        page
    };
    let closed = json!({"state": {"kind": "unavailable", "reason": "store_unavailable"}});
    let after = json!({"created_commit_seq": 1, "object_id": "mem_of_another"});
    for (row, (at, answer, expected)) in [
        (COMMIT, invalid("operation_key_reused"), &reused),
        (COMMIT, invalid("admission_policy"), &protected),
        // The pair is judged again, and a head that stands all the same says nothing of the commit.
        (COMMIT, invalid("not_found"), &unavailable),
        (COMMIT, invalid("revision_not_advanced"), &unavailable),
        (COMMIT, invalid("invalid_input"), &unavailable),
        (COMMIT, invalid("internal"), &unavailable),
        (COMMIT, closed.clone(), &unavailable),
        (COMMIT, committed(json!([]), json!([])), &unavailable),
        (COMMIT, committed(token, json!([])), &unavailable),
        (1, invalid("operation_key_reused"), &reused),
        (1, invalid("admission_policy"), &unavailable),
        (1, closed.clone(), &unavailable),
        (0, switch(0), &said("denied")),
        (0, switch(2), &unavailable),
        // A page of no object is empty and whole.
        (0, broken(0, "rows", Value::Null), &unavailable),
        (0, broken(1, "rows", json!([{}])), &unavailable),
        (0, broken(1, "truncated", json!(true)), &unavailable),
        // Nor does it name a position to read on from, at either snapshot: the review round's C22.
        (0, broken(0, "next", after.clone()), &unavailable),
        (0, broken(1, "next", after.clone()), &unavailable),
        // A store that is not open answers its state alone, with the reason.
        (0, json!({"state": {"kind": "unavailable"}}), &unavailable),
        (0, broken(1, "state", closed["state"].clone()), &unavailable),
        (0, invalid("project_mismatch"), &unavailable),
    ]
    .into_iter()
    .enumerate()
    {
        let first = pair_of(&other.write(&format!("of {row}"), put("a kite")).await);
        let (writer, turns) = scripted(&daemon, at, Act::Answer(answer.clone())).await;
        let tip = daemon.tip().await;
        let form = correct(&first, "a velvet harbor");
        let said = writer.write(&format!("{row}"), form.clone()).await;
        assert_eq!(said, *expected, "{at} {answer}");
        assert_eq!(daemon.tip().await, tip, "{at} {answer}");
        // Each write asks for the switch, whatever the one ahead of it was told.
        if at == 0 {
            assert_eq!(turns.calls.load(Ordering::SeqCst), 1, "{answer}");
            let again = writer.write(&format!("again {row}"), form).await;
            assert_eq!(again, named("written", &next(&first)), "{answer}");
        }
    }
    // A store that is not open answers so, which does not say that memory is off: the commit decides.
    let (writer, _) = scripted(&daemon, 0, Act::Answer(closed)).await;
    pair_of(&writer.write("on", put("a kite")).await);
}

/// The review round's C11, C14 and C23: three answers in the daemon's place that this build's daemon does not give.
/// A receipt confirms a write only with a sequence that a commit can have, 1 to `i64::MAX`, at the commit and at a
/// look-up's replay. A replayed `correct` of the last revision would name a revision that the contract cannot carry and
/// is `unavailable`, at the look-up ahead of the Read and at the one behind it, while a spent key still says so, and the
/// revision before the last and a `retire` of the last are written. An empty page of the head's read that names a
/// position to read on from is no proof that a key is missing: a `correct` and a Read are `unavailable` with no
/// further call. Nothing is stored.
#[tokio::test]
async fn an_answer_that_no_commit_and_no_whole_page_gives_confirms_nothing() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let first = pair_of(&other.write("first", put("a kite")).await);
    let tip = daemon.tip().await;
    let successor = format!("mem_{}", &operation_key("p-1", "lamp")[..32]);
    let receipt = |sequence: u64, replayed: bool| {
        json!({"state": {"kind": "available"}, "known_as_of": sequence, "merged": [],
            "tokens": [{"object_id": successor, "known_as_of": sequence}],
            "receipt": {"commit_seq": sequence, "replayed": replayed}})
    };
    let unavailable = said("unavailable");
    let last = i64::MAX.unsigned_abs();
    for (at, replayed) in [(COMMIT, false), (1, true)] {
        for (sequence, is_a_commits) in [(0, false), (1, true), (last, true), (last + 1, false)] {
            let answer = Act::Answer(receipt(sequence, replayed));
            let (writer, _) = scripted(&daemon, at, answer).await;
            let answered = writer.write("lamp", correct(&first, "a harbor")).await;
            let written = named("written", &next(&first));
            let expected = if is_a_commits { &written } else { &unavailable };
            assert_eq!(answered, *expected, "{at} {sequence}");
        }
    }
    let end = portable_contract::MAX_REVISION;
    let at_end = (first.0.clone(), end);
    let before_end = (first.0.clone(), end - 1);
    let unwritten = ("never-written".to_owned(), end);
    let replay = Act::Answer(receipt(9, true));
    let spent =
        Act::Answer(json!({"state": {"kind": "invalid", "reason": "operation_key_reused"}}));
    for (at, act, form, expected) in [
        (1, &replay, correct(&at_end, "a harbor"), &unavailable),
        (3, &replay, correct(&unwritten, "a harbor"), &unavailable),
        (
            1,
            &spent,
            correct(&at_end, "a harbor"),
            &refused("write_id_reused"),
        ),
        (
            1,
            &replay,
            correct(&before_end, "a harbor"),
            &named("written", &at_end),
        ),
        (1, &replay, retire(&at_end), &named("written", &at_end)),
    ] {
        let (writer, _) = scripted(&daemon, at, act.clone()).await;
        assert_eq!(
            writer.write("lamp", form.clone()).await,
            *expected,
            "{at} {form}"
        );
    }
    let after = json!({"created_commit_seq": 1, "object_id": "mem_of_another"});
    let empty = json!({"state": {"kind": "available"}, "known_as_of": tip, "rows": [],
        "truncated": false, "next": after});
    // The head's read is the fourth call of a `correct` and the second of a Read.
    let (writer, turns) = scripted(&daemon, 3, Act::Answer(empty.clone())).await;
    let answered = writer.write("moth", correct(&first, "a harbor")).await;
    assert_eq!(
        (answered, turns.calls.load(Ordering::SeqCst)),
        (unavailable.clone(), 4)
    );
    let (reader, turns) = scripted(&daemon, 1, Act::Answer(empty)).await;
    let answered = reader.read(&first).await;
    assert_eq!(
        (answered, turns.calls.load(Ordering::SeqCst)),
        (unavailable, 2)
    );
    assert_eq!(daemon.tip().await, tip);
}

/// A write whose line waited longer than its deadline and the client's grace is shed: it sends nothing and is
/// `unavailable`, ahead of a binding's first write and behind one. One that waited exactly so long is worked.
#[tokio::test]
async fn a_write_that_its_client_gave_up_makes_no_call() {
    let daemon = Daemon::start().await;
    let (mut writer, turns) = scripted(&daemon, usize::MAX, Act::Wait).await;
    let cutoff = Duration::from_millis(5250);
    let past = cutoff + Duration::from_millis(1);
    for (id, waited, outcome, calls) in [
        ("late", past, "unavailable", 0),
        ("in time", cutoff, "written", 2),
        ("late", past, "unavailable", 2),
    ] {
        let request = write_request(&writer.handle, id, put("a velvet harbor"), 5000);
        let line = json!(Request::Write(request)).to_string().into_bytes();
        let arrival = Arrival {
            line: Some(line),
            at: start() - waited,
        };
        let (mut output, log) = (Vec::new(), std::io::sink());
        let served = serve_arrivals(&mut writer.gateway, [Ok(arrival)], &mut output, log).await;
        assert_eq!(served.unwrap(), Served::Ended);
        assert_eq!(decoded(&output)["outcome"], outcome, "{id}");
        assert_eq!(turns.calls.load(Ordering::SeqCst), calls, "{id}");
    }
}

/// Each call of a write is given what is left of the write's one budget, and none is made once it is spent: the daemon's
/// every answer takes 700 ms of the gateway's clock. A commit that has begun is taken back by no deadline: its answer comes
/// too late in the second row, the write is `unavailable`, and sent again it is `written` with no further commit. The wire
/// itself waits no longer than the limit it is given.
#[tokio::test]
async fn each_call_of_a_write_is_given_what_is_left_of_its_deadline() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    for (deadline, outcome, limits) in [
        (5000, "written", &[5000, 4300, 3600, 2900, 2200][..]),
        (3499, "unavailable", &[3499, 2799, 2099, 1399, 699]),
        (1500, "unavailable", &[1500, 800, 100]),
    ] {
        let first = pair_of(&other.write(&format!("of {deadline}"), put("a kite")).await);
        let (writer, turns) = scripted(&daemon, usize::MAX, Act::Wait).await;
        let clock = Arc::clone(&turns);
        let passed = move || Duration::from_millis(700) * clock.limits.lock().unwrap().len() as u32;
        let writer = Writer {
            gateway: writer.gateway.with_clock(move || start() + passed()),
            handle: writer.handle,
        };
        let form = correct(&first, "a velvet harbor");
        let (id, tip) = (format!("{deadline}"), daemon.tip().await);
        let answer = writer.write_within(&id, form.clone(), deadline).await;
        assert_eq!(answer["outcome"], outcome);
        let has_committed = limits.len() == 5;
        assert_eq!(daemon.tip().await, tip + i64::from(has_committed));
        let given: Vec<u128> = (turns.limits.lock().unwrap().iter())
            .map(Duration::as_millis)
            .collect();
        assert_eq!(given, limits);
        pair_of(&other.write(&id, form).await);
        assert_eq!(daemon.tip().await, tip + 1);
    }
    let wire = Wire::at(daemon.fixture.connection_file().as_ref());
    let route = wire.open(Path::new(ALPHA_ROOT), "s-late", None).await;
    let late = Commit {
        intent: Intent {
            producer: "plugin",
            operation_key: "late",
            actor: "p-1",
            cause: "late",
        },
        request_digest: &"a".repeat(64),
        source_kind: "assistant",
        operation: insert_decision("late", "a late kite", json!({})),
        is_look_up: false,
    };
    let tip = daemon.tip().await;
    let answer = wire.commit(&route.unwrap(), late, Duration::ZERO).await;
    assert_eq!(answer, Err(CallFailed::Answered));
    assert_eq!(daemon.tip().await, tip);
}

/// Two corrections go under one `write_id`: one of the revision behind the last lands ahead of the other's Read, which then
/// finds its pair at the last revision, where nothing is corrected. The spent `write_id` is told ahead of that.
#[tokio::test]
async fn a_write_id_spent_ahead_of_the_read_of_a_protected_pair_is_reused() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let last = ("a-kite".to_owned(), 9_007_199_254_740_991_u64);
    let before = (last.0.clone(), last.1 - 1);
    let near = insert_decision("a-kite", "a tin kite", json!({"source_revision": before.1}));
    let root = Path::new(ALPHA_ROOT);
    daemon.commit(root, "a-kite", vec![near]).await;
    let tip = daemon.tip().await;
    let lands = other.write("lamp", correct(&before, "a wool kite"));
    let sent = ("lamp", correct(&last, "a wax kite"));
    let (answer, landed) = overtaken(&daemon, 2, sent, lands).await;
    assert_eq!(landed, Some(named("written", &last)));
    assert_eq!(answer, refused("write_id_reused"));
    let answer = other.write("unspent", correct(&last, "a wax kite"));
    assert_eq!(answer.await, refused("record_protected"));
    assert_eq!(daemon.tip().await, tip + 1);
}

/// A request built in code that the contract's decoder would refuse is refused as its line would be, ahead of the handle
/// and with no call, so no store holds a text or a name past the contract's bounds.
#[tokio::test]
async fn a_write_built_in_code_is_held_to_the_contracts_bounds() {
    let daemon = Daemon::start().await;
    let (writer, turns) = scripted(&daemon, usize::MAX, Act::Wait).await;
    let sound = write_request(&writer.handle, "lamp", put("a kite"), 5000);
    let with = |change: &dyn Fn(&mut WriteRequest)| {
        let mut request = sound.clone();
        change(&mut request);
        request
    };
    let past = |request: &mut WriteRequest| {
        let WriteForm::Put(put) = &mut request.form else {
            unreachable!("a `put`");
        };
        put.content.rationale = "a".repeat(131_072);
    };
    let of_no_revision = |request: &mut WriteRequest| {
        let (key, revision, order) = ("a-key".to_owned(), u64::MAX, None);
        request.form = WriteForm::Retire(RetireForm {
            key,
            revision,
            order,
        });
    };
    for request in [
        with(&|request| request.write_id.clear()),
        with(&|request| request.write_id = "a".repeat(129)),
        with(&past),
        with(&of_no_revision),
        with(&|request| (request.handle, request.deadline_ms) = ("another".to_owned(), 0)),
    ] {
        let answer = json!(writer.gateway.write(&request, start()).await);
        let malformed = json!({"request_id": "w-1", "refusal": "malformed_request"});
        assert_eq!(answer, malformed, "{request:?}");
    }
    let unnamed = with(&|request| request.request_id.clear());
    let answer = json!(writer.gateway.write(&unnamed, start()).await);
    assert_eq!(answer, json!({"refusal": "malformed_request"}));
    assert_eq!(turns.calls.load(Ordering::SeqCst), 0);
    let answer = json!(writer.gateway.write(&sound, start()).await);
    assert_eq!(answer["outcome"], "written");
}

/// KTD5, KTD7: what a `put` and the look-ups of two `retire`s send, whole, as a scripted host reads it: the commit goes on
/// Bind's route with the principal as its actor, and with the time that is left of the write's deadline as its bound, and a
/// look-up holds one token at snapshot 0, which names the empty id, that no object has, and so is the same for every pair
/// and every `write_id`. The key and the digests are worked with `sha256sum`, as the gateway's own test of them says.
#[tokio::test]
async fn the_commit_of_a_write_carries_its_identity_and_its_bound() {
    const KEY: &str = "b97a31caecaa5294b165e9bb6cf21814d686f92120ae1dbf967bfb1ac713841c";
    let host = ScriptedHost::start();
    let mut gateway = Gateway::new(host.config()).with_clock(start);
    let handle = handle_of(&gateway.bind(&writing(WORKSPACE, "p-1", "s-1")).await);
    host.answer(json!({"state": {"kind": "unavailable", "reason": "store_busy"}}));
    let pairs = ["mem_of_a_kite", "mem_of_a_lamp"].map(|key| (key.to_owned(), 3));
    for (form, deadline) in [
        (put("a velvet harbor"), 5000),
        (retire(&pairs[0]), 4000),
        (retire(&pairs[1]), 2500),
    ] {
        let request = write_request(&handle, "lamp", form, deadline);
        let received = start() - Duration::from_millis(1234);
        let answer = json!(gateway.write(&request, received).await);
        assert_eq!(answer["outcome"], "unavailable");
    }
    let sent = host.script.requests.lock().unwrap().clone();
    let on_route = |method: &str| json!({"method": method, "session_id": ALPHA_SESSION, "project_root": ALPHA_ROOT});
    // Each write asks for the switch ahead of its commit: no object at snapshot 1, on its binding's route.
    let mut switch = on_route("kernel.read");
    switch["surface"] = json!("explicit_search");
    switch["gated"] = json!(false);
    switch["object_ids"] = json!([]);
    switch["as_of"] = json!(1);
    let commit = |digest: &str, tokens: Value, operation: Value, left: u32| {
        json!({"method": "kernel.commit", "session_id": ALPHA_SESSION, "project_root": ALPHA_ROOT,
            "intent": {"producer": "plugin", "operation_key": KEY, "request_digest": digest,
                "actor": "p-1", "cause": "portable_write"},
            "tokens": tokens, "operations": [operation], "source_kind": "assistant", "deadline_ms": left})
    };
    let insert = json!({"op": "insert_decision", "spec": {
        "decision_id": "dec_b97a31caecaa5294b165e9bb6cf21814", "object_id": "mem_b97a31caecaa5294b165e9bb6cf21814",
        "domain_id": "memory", "decision_kind": "DECISION", "source_id": "eidnara_memory", "source_revision": 1,
        "payload": {"summary": "a velvet harbor", "rationale": "a copper reason"}}});
    let look_up = |digest: &str, (key, _): &Pair, left: u32| {
        let token = json!([{"object_id": "", "known_as_of": 0}]);
        let operation = json!({"op": "retire_decision", "object_id": key});
        commit(digest, token, operation, left)
    };
    let of_put = "a80e22283e66488dfee8325dbf286091f3e07cac1346afd989690abae54085aa";
    let of_kite = "36b4f1587812ccdc6f1035c91e9acc2e3b8dfc2911254315d48efe9634d53e1e";
    let of_lamp = "63d9511348d6a73cd150b9b665bf4c13011d64a969e6395105e6692833e019a8";
    // The whole trace in its order, behind the read that follows Bind's open.
    let expected = [
        on_route("kernel.project.show"),
        switch.clone(),
        commit(of_put, json!([]), insert, 3766),
        switch.clone(),
        look_up(of_kite, &pairs[0], 2766),
        switch,
        look_up(of_lamp, &pairs[1], 1266),
    ];
    assert_eq!(sent, expected);
    gateway.close().await;
}

/// The review round's C7: the time that encoding a call's body takes is taken from the call's limit, so a commit whose
/// limit is spent by then is not sent. The scripted host sees no commit, where it saw one while the limit was handed on
/// whole. The limit is 16 milliseconds at most, under a third of what an unoptimized build takes over the body on an
/// idle core of the hosts that run this test; a wait for a core only lengthens the encoding inside the call, so no load
/// of such a host lets the commit through. On a host or a build that encodes faster, a third of the shorter of two
/// measures lowers the limit. The same commit under [`WAIT`], which no load spends, reaches the host.
#[tokio::test]
async fn a_commit_whose_limit_its_encoding_spends_is_not_sent() {
    let host = ScriptedHost::start();
    let wire = Wire::at(&host.connection_file);
    let root = Path::new(ALPHA_ROOT);
    let route = wire.open(root, "s-1", None).await.expect("a route");
    let padded = json!({"op": "retire_decision", "object_id": "k", "padding": vec![7; 400_000]});
    // The shorter of two measures, so that a pause of the thread inside one of them lengthens no limit, and no more than
    // the bound, so that a wait which lengthens both does not either.
    let measured = [(); 2].map(|()| {
        let began = std::time::Instant::now();
        (padded.to_string().len(), began.elapsed())
    });
    let encoded = measured[0].0;
    let limit = (measured[0].1.min(measured[1].1) / 3).min(Duration::from_millis(16));
    assert!(
        encoded < 1 << 20 && limit > Duration::ZERO,
        "{encoded} {limit:?}"
    );
    let commit = |operation: Value| Commit {
        intent: Intent {
            producer: "plugin",
            operation_key: "k-1",
            actor: "p-1",
            cause: "portable_write",
        },
        request_digest: "d-1",
        source_kind: "assistant",
        operation,
        is_look_up: false,
    };
    let commits = || {
        let sent = host.script.requests.lock().unwrap();
        let of_commit = |body: &&Value| body["method"] == "kernel.commit";
        sent.iter().filter(of_commit).count()
    };
    let spent = wire.commit(&route, commit(padded.clone()), limit).await;
    assert_eq!(spent, Err(CallFailed::Answered));
    // A frame that was handed to the client reaches the host within this.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(commits(), 0);
    let in_time = wire.commit(&route, commit(padded), WAIT);
    assert!(in_time.await.is_ok());
    assert_eq!(commits(), 1);
}

/// The review round's C55. The daemon refuses a `correct`'s commit with `revision_not_advanced`, or with `not_found`,
/// because another gateway's write took the head while that commit waited: the pair is judged again, and the answer is
/// `changed` with the winner's pair, or `missing` where the winner retired the record. An arm that read either word as
/// no answer gave `unavailable`.
#[tokio::test]
async fn a_commit_refused_behind_a_moved_head_names_what_stands_there() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    for reason in ["revision_not_advanced", "not_found"] {
        for winner in [1, RETIRE] {
            let name = format!("{reason} {winner}");
            let first = pair_of(&other.write(&format!("of {name}"), put(&name)).await);
            let (winning, _) = forms(&first, "a paper lantern")[winner].clone();
            let refused = json!({"state": {"kind": "invalid", "reason": reason}});
            let winners = format!("winner {name}");
            let landing = other.write(&winners, winning);
            let sent = (&*name, correct(&first, "a velvet harbor"));
            let (answer, landed) = held(&daemon, (COMMIT, Act::Held(refused)), sent, landing).await;
            pair_of(&landed.expect("the commit was reached"));
            let expected = match winner {
                RETIRE => said("missing"),
                _ => named("changed", &next(&first)),
            };
            assert_eq!(answer, expected, "{name}");
        }
    }
}

/// The review round's C52. A call that the daemon refuses with `invalid_params` leaves a `correct` `unavailable`
/// wherever it falls. The log names another build once where the refused call is the read of the pair's head, the
/// request that a Read sends too, and not where it is the question for the memory switch or the commit.
#[tokio::test]
async fn a_refused_call_of_a_write_names_another_build_at_the_read_of_its_pair_alone() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let first = pair_of(&other.write("put", put("a kite")).await);
    for (at, names_it) in [(0, false), (3, true), (COMMIT, false)] {
        let act = Act::Fail(CallFailed::InvalidParams);
        let (mut writer, _) = scripted(&daemon, at, act).await;
        let form = correct(&first, "a velvet harbor");
        let request = write_request(&writer.handle, &format!("at {at}"), form, 5000);
        let line = json!(Request::Write(request)).to_string().into_bytes();
        let arrival = Arrival {
            line: Some(line),
            at: start(),
        };
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let served =
            serve_arrivals(&mut writer.gateway, [Ok(arrival)], &mut output, &mut log).await;
        assert_eq!(served.unwrap(), Served::Ended);
        assert_eq!(decoded(&output)["outcome"], "unavailable", "{at}");
        let log = super::scripted::json_lines(log);
        let named = |line: &&Value| line["event"] == "another_build";
        assert_eq!(
            log.iter().filter(named).count(),
            usize::from(names_it),
            "{at}: {log:?}"
        );
    }
}

/// The bound on corrections goes by the count of the daemon's look-up, and not by the revision. The daemon's own entry
/// counts 0, 1 and 2 behind a `put` and two corrections through the gateway. A record that stands at revision 70,000
/// with no correction behind it, as an import brings one, takes its `correct`. In the daemon's place at the look-up of
/// such a record's head, whose revision leaves room for each count, an entry that counts 65,536, 65,001 or 65,000
/// corrections leaves a `correct` refused with `record_protected`, behind the head's read and the second look-up, and
/// stores nothing; one that counts 64,999 lets the same `correct` be written; and a `retire` is written behind an entry
/// that counts 65,000 and behind one that counts 65,001. An entry is no answer of the look-up, and the `correct` is
/// `unavailable` behind that call, where it names no count, counts none behind a head that is not its own first id,
/// counts one behind a head that is, or counts more than a walk takes. Rejects a build that refuses only past 65,000
/// or at 65,000 alone, one that refuses a `retire` at or past the bound, one that takes a missing count for none or a
/// count that its entry contradicts as it stands, and one that asks the revision, which refuses the first `correct`.
#[tokio::test]
async fn a_correct_behind_65000_corrections_is_refused_and_a_retire_is_not() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let fresh = pair_of(&other.write("put", put("a velvet harbor")).await);
    let mut pair = fresh.clone();
    for (hops, summary) in [(0, "a velvet quay"), (1, "a velvet pier")] {
        assert_eq!(chain(&daemon, &fresh.0).await["head_hops"], hops);
        pair = pair_of(&other.write(summary, correct(&pair, summary)).await);
    }
    assert_eq!(chain(&daemon, &fresh.0).await["head_hops"], 2);
    let mut brought = Vec::new();
    for key in ["brought", "brought-too"] {
        let row = insert_decision(key, "a tin kite", json!({"source_revision": 70_000}));
        daemon.commit(Path::new(ALPHA_ROOT), key, vec![row]).await;
        let first = (key.to_owned(), 70_000);
        assert_eq!(chain(&daemon, key).await["head_hops"], 0);
        let answer = other.write(key, correct(&first, "a tin kite"));
        assert_eq!(pair_of(&answer.await), next(&first));
        brought.push(next(&first));
    }
    let [second, too] = [&brought[0], &brought[1]];
    let uncorrected = pair_of(&other.write("uncorrected", put("a silk kite")).await);
    // A gateway whose look-up of the key's head, the third call of a `correct` and of a `retire`, is answered with the
    // daemon's own entry but for its count: `hops`, or none. Behind one correction each count from 1 on is one that a
    // store can hold at the head's revision, 70,001 or 70,002.
    let scripted_at = async |key: &str, hops: Option<u64>| {
        let mut entry = chain(&daemon, key).await;
        let members = entry.as_object_mut().unwrap();
        match hops {
            Some(hops) => members.insert("head_hops".to_owned(), json!(hops)),
            None => members.remove("head_hops"),
        };
        let answer = json!({"state": {"kind": "available"}, "chains": [entry]});
        scripted(&daemon, 2, Act::Answer(answer)).await
    };
    let tip = daemon.tip().await;
    let (protected, lost) = (refused("record_protected"), said("unavailable"));
    let third = named("written", &next(second));
    for (pair, hops, expected, calls, moved) in [
        (second, None, lost.clone(), 3, 0),
        (second, Some(0), lost.clone(), 3, 0),
        (&uncorrected, Some(1), lost.clone(), 3, 0),
        (second, Some(65_537), lost, 3, 0),
        (second, Some(65_536), protected.clone(), 5, 0),
        (second, Some(65_001), protected.clone(), 5, 0),
        (second, Some(65_000), protected, 5, 0),
        (second, Some(64_999), third, 5, 1),
    ] {
        let (writer, turns) = scripted_at(&pair.0, hops).await;
        let id = format!("{} at {hops:?}", pair.0);
        let answered = (
            writer.write(&id, correct(pair, "a kite, corrected")).await,
            turns.calls.load(Ordering::SeqCst),
        );
        assert_eq!(answered, (expected, calls), "{id}");
        assert_eq!(daemon.tip().await, tip + moved, "{id}");
    }
    for (pair, hops) in [(next(second), 65_000), (too.clone(), 65_001)] {
        let (writer, _) = scripted_at(&pair.0, Some(hops)).await;
        let tip = daemon.tip().await;
        let id = format!("retire at {hops}");
        let retired = writer.write(&id, retire(&pair));
        assert_eq!(retired.await, named("written", &pair), "{hops}");
        assert_eq!(daemon.tip().await, tip + 1, "{hops}");
        assert_eq!(other.read(&pair).await, said("missing"), "{hops}");
    }
}

/// A caution is a word. In the daemon's place at the look-up of a head that is marked stale, the daemon's own entry
/// reads `outdated`, behind the head's read. An entry whose caution is an object, which the derived decoder of the
/// label takes for `inferred`, is no answer of the look-up: the Read is `unavailable` behind that one call. A `null`
/// reads as an absent member does, and the Read is `unavailable` one call later: the head's read serves a marked row,
/// and the look-up gave no word for its mark. Rejects a build that takes such an object for the word, which answers
/// the stale record as `inferred`, and one to which a `null` is no entry.
#[tokio::test]
async fn a_caution_that_is_no_word_is_no_label() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let first = pair_of(&other.write("put", put("a velvet harbor")).await);
    let root = Path::new(ALPHA_ROOT);
    daemon.dispose(root, &first.0, "mark_stale", "stale").await;
    let entry = chain(&daemon, &first.0).await;
    assert_eq!(entry["caution"], "outdated", "{entry}");
    for (caution, label, calls) in [
        (json!("outdated"), Some("outdated"), 2),
        (json!({"inferred": null}), None, 1),
        (Value::Null, None, 2),
    ] {
        let mut entry = entry.clone();
        entry["caution"] = caution;
        let answer = json!({"state": {"kind": "available"}, "chains": [entry]});
        // The look-up of the head is the first call of a Read.
        let (writer, turns) = scripted(&daemon, 0, Act::Answer(answer.clone())).await;
        let read = writer.read(&first).await;
        let calls_made = turns.calls.load(Ordering::SeqCst);
        match label {
            Some(label) => assert_eq!(read["provenance"]["label"], label, "{answer}: {read}"),
            None => assert_eq!(read, said("unavailable"), "{answer}"),
        }
        assert_eq!(calls_made, calls, "{answer}");
    }
}

/// The keys that `p-1` may not see, each at its first revision, behind a key never written: a retired record of the
/// workspace, a rejected, a contradicted and a quarantined one, a record of another workspace and a note that `p-2`
/// alone reads. Beside them a record of the workspace and a note of `p-1`'s own, which `p-1` reads.
async fn unseen(daemon: &Daemon) -> (Vec<(&'static str, Pair)>, [Pair; 2]) {
    let lays = Writer::bound(daemon, "p-1", "s-lays").await;
    let lay = async |id: &str| pair_of(&lays.write(id, put(id)).await);
    let (shared, retired) = (lay("shared").await, lay("gone").await);
    let gone = lays.write("retire", retire(&retired)).await;
    assert_eq!(gone["outcome"], "written");
    let never = ("never-written".to_owned(), 1);
    let mut unseen = vec![("never written", never), ("retired", retired)];
    let marks = ["explicit_reject", "contradict", "quarantine"];
    for (event, word) in marks
        .into_iter()
        .zip(["rejected", "contradicted", "quarantined"])
    {
        let hid = lay(word).await;
        let hides = daemon.dispose(Path::new(ALPHA_ROOT), &hid.0, event, word);
        hides.await;
        unseen.push((word, hid));
    }
    let beta = Writer::of(daemon.unhurried(), &writing("ws-beta", "p-1", "s-beta")).await;
    unseen.push((
        "another workspace's",
        pair_of(&beta.write("theirs", put("theirs")).await),
    ));
    let own = async |principal: &str| {
        let name = format!("own of {principal}");
        let note = note(&name, "a note of one's own", principal);
        let written = state(daemon, principal, &note, SeedStanding::Own).await;
        (written.expect("a note").object_id, 1)
    };
    unseen.push(("another principal's own", own("p-2").await));
    (unseen, [shared, own("p-1").await])
}

/// Asks a Read, a `correct` and a `retire` of each of `unseen` in the state `state`, and holds their answers, in every
/// byte that the transport writes, and the counts of the daemon's calls behind them equal to those of the first, whose
/// outcome is `word`. A Read takes one call, and no ask appends a commit.
async fn alike(
    daemon: &Daemon,
    asker: &(Writer<Script>, Arc<Turns>),
    unseen: &[(&str, Pair)],
    state: &str,
    word: &str,
) {
    let ((writer, turns), stored) = (asker, commits(daemon));
    for ask in ["read", "correct", "retire"] {
        let mut answers = Vec::new();
        for (kind, pair) in unseen {
            turns.calls.store(0, Ordering::SeqCst);
            let line = if ask == "read" {
                let request = read_request(&writer.handle, &pair.0, pair.1);
                serde_json::to_string(&writer.gateway.read(&request, start()).await)
            } else {
                let tin = "a tin roof";
                let form = if ask == "correct" {
                    correct(pair, tin)
                } else {
                    retire(pair)
                };
                let id = format!("{state} {ask} {kind}");
                let request = write_request(&writer.handle, &id, form, 5000);
                serde_json::to_string(&writer.gateway.write(&request, start()).await)
            };
            answers.push((line.unwrap(), turns.calls.load(Ordering::SeqCst)));
        }
        let request_id = if ask == "read" { "r-1" } else { "w-1" };
        let expected = json!({"request_id": request_id, "outcome": word});
        assert_eq!(decoded(answers[0].0.as_bytes()), expected, "{state}, {ask}");
        assert_eq!(
            answers,
            vec![answers[0].clone(); unseen.len()],
            "{state}, {ask}"
        );
        assert!(ask != "read" || answers[0].1 == 1, "{state}: {answers:?}");
    }
    assert_eq!(commits(daemon), stored, "{state}");
}

/// A Read, a `correct` and a `retire` of a key that the binding may not see answer as those of a key never written, in
/// every byte that the transport writes and behind as many calls of the daemon, one for a Read, and they append no
/// commit. The two records that the binding reads answer their content beside them. A Read whose one lookup fails is
/// `unavailable`.
#[tokio::test]
async fn a_key_that_the_binding_may_not_see_is_asked_and_answered_as_one_never_written() {
    let daemon = Daemon::start().await;
    let (unseen, seen) = unseen(&daemon).await;
    let asker = scripted(&daemon, usize::MAX, Act::Wait).await;
    alike(&daemon, &asker, &unseen, "whole", "missing").await;
    for pair in &seen {
        assert_eq!(asker.0.read(pair).await["outcome"], "content");
    }
    let (failing, _) = scripted(&daemon, 0, Act::Fail(CallFailed::Answered)).await;
    assert_eq!(failing.read(&unseen[2].1).await, said("unavailable"));
}

/// Changes the terms of the scope that the record `object_id` stands under, in the daemon's store.
fn change_scope(daemon: &Daemon, object_id: &str, change: &str) {
    let store = rusqlite::Connection::open(daemon.kernel_file()).unwrap();
    let of = "(SELECT scope_id FROM decisions WHERE object_id=?1)";
    let sql = format!("UPDATE scope_term SET {change} AND scope_id={of}");
    assert_eq!(store.execute(&sql, [object_id]), Ok(1), "{change}");
}

/// What `eidnara-host workspace show` tells an operator of the workspace: `read`, or the word that it is refused with.
async fn shown(daemon: &Daemon) -> String {
    let show = portable_gateway::WorkspaceShow {
        workspace: WORKSPACE.to_owned(),
        directory: None,
    };
    let shown = show.send(&daemon.config()).await;
    shown.map_or_else(|word| word, |_| "read".to_owned())
}

/// Beside a scope that does not load and that can hold a record for the binding, the keys that lead to no served
/// record answer alike, a key never written among them: `unavailable`, each Read from its one lookup, where the route
/// keeps its list of scopes and where it keeps none. A lookup that answered `missing` for the key never written there
/// would tell it from the hidden key under that scope, whose lookup fails. The scope is the workspace's own, with a set
/// that is no JSON or a project value that is no text, or the one of the binding's own principal. Another principal's
/// scope can hold no record for the binding: its id settles it, whatever of it does not load, and every such key
/// answers `missing`; so where the one set that is no JSON stands in another workspace's scope. A record that the
/// binding reads is read beside the damage as before, by its lookup and the read of its head. The operator's
/// `workspace show` of the workspace is refused while a scope that holds the workspace's project value does not load,
/// and it reads again once the scope is mended.
#[tokio::test]
async fn beside_a_scope_that_does_not_load_a_hidden_key_answers_as_one_never_written() {
    let daemon = Daemon::start().await;
    let (unseen, [shared, mine]) = unseen(&daemon).await;
    let asker = scripted(&daemon, usize::MAX, Act::Wait).await;
    let of = |kind: &str| {
        unseen
            .iter()
            .find(|(named, _)| *named == kind)
            .unwrap()
            .1
            .0
            .clone()
    };
    let (hers, theirs, ours) = (
        of("another principal's own"),
        of("another workspace's"),
        of("rejected"),
    );
    // What leaves the `dimension` value of the scope of the record `of` no text, and what mends it.
    let no_text = |dimension: &str, of: &str| {
        let store = rusqlite::Connection::open(daemon.kernel_file()).unwrap();
        let stored = format!(
            "SELECT exact_value FROM scope_term WHERE dimension='{dimension}' \
             AND scope_id=(SELECT scope_id FROM decisions WHERE object_id=?1)"
        );
        let value: String = store.query_row(&stored, [of], |row| row.get(0)).unwrap();
        (
            format!("exact_value=CAST(x'ff' AS TEXT) WHERE dimension='{dimension}'"),
            format!("exact_value='{value}' WHERE dimension='{dimension}'"),
        )
    };
    let her_value = no_text("entity", &hers);
    let (our_value, my_value) = (no_text("project", &ours), no_text("entity", &mine.0));
    let read = async |pair: &Pair, state: &str| {
        asker.1.calls.store(0, Ordering::SeqCst);
        assert_eq!(asker.0.read(pair).await["outcome"], "content", "{state}");
        assert_eq!(asker.1.calls.load(Ordering::SeqCst), 2, "{state}");
    };
    let no_set = |dimension: &str| {
        (
            format!("set_values=x'' WHERE dimension='{dimension}'"),
            format!("set_values=NULL WHERE dimension='{dimension}'"),
        )
    };
    let (her_set, our_set) = (no_set("entity"), no_set("project"));
    // The state, the record whose scope is damaged, the damage, the outcome of each key with no served head, a record
    // that the binding still reads, and what the operator's command says.
    let states = [
        (
            "her set",
            &hers,
            &her_set,
            "missing",
            &shared,
            "store_unsupported",
        ),
        (
            "her value",
            &hers,
            &her_value,
            "missing",
            &shared,
            "store_unavailable",
        ),
        (
            "our set",
            &ours,
            &our_set,
            "unavailable",
            &mine,
            "store_unsupported",
        ),
        ("our value", &ours, &our_value, "unavailable", &mine, "read"),
        (
            "my value",
            &mine.0,
            &my_value,
            "unavailable",
            &shared,
            "store_unavailable",
        ),
    ];
    for (state, of, (damage, mend), word, seen, said) in states {
        change_scope(&daemon, of, damage);
        assert_eq!(shown(&daemon).await, said, "{state}");
        alike(&daemon, &asker, &unseen, state, word).await;
        read(seen, state).await;
        change_scope(&daemon, of, mend);
        assert_eq!(shown(&daemon).await, "read", "{state}");
    }
    // No list of scopes: the statement that lists them fails on this set of another workspace's scope, once the first
    // note of a further principal has the route list anew. That scope's project value settles it as another project's.
    change_scope(
        &daemon,
        &theirs,
        "set_values=x'00ff' WHERE dimension='project'",
    );
    let later = note("later", "a later note", "p-3");
    let written = state(&daemon, "p-3", &later, SeedStanding::Own).await;
    written.expect("a later note");
    alike(&daemon, &asker, &unseen, "no list", "missing").await;
    change_scope(&daemon, &mine.0, &my_value.0);
    alike(&daemon, &asker, &unseen, "no list, my value", "unavailable").await;
    change_scope(&daemon, &mine.0, &my_value.1);
    alike(&daemon, &asker, &unseen, "no list, mended", "missing").await;
    change_scope(&daemon, &ours, &our_set.0);
    alike(&daemon, &asker, &unseen, "no list, our set", "unavailable").await;
    change_scope(&daemon, &ours, &our_set.1);
}

/// The lookup of a Read reads the surface at the tip that the read of its head reads it at. The kernel's writers date
/// no admission past the tip; here some stand one commit past it, laid by hand. A rejection dated so is in force for
/// neither read: the Read answers the record's content from its two calls. The admissions of a record of the
/// workspace, all dated so, serve it to neither: the Read answers `missing` from its one lookup, as for a key never
/// written. Rejects a lookup that reads the surface by the number of the commit that comes next: it answers the first
/// `missing`, and the second from three calls.
#[tokio::test]
async fn the_lookup_of_a_read_and_the_read_of_its_head_take_one_tip() {
    let daemon = Daemon::start().await;
    let (unseen, [shared, _]) = unseen(&daemon).await;
    let asker = scripted(&daemon, usize::MAX, Act::Wait).await;
    let rejected = unseen.iter().find(|(kind, _)| *kind == "rejected");
    let rejected = &rejected.unwrap().1;
    let store = rusqlite::Connection::open(daemon.kernel_file()).unwrap();
    // The log holds no commit of that number, so the fixture's connection checks no foreign key.
    store.pragma_update(None, "foreign_keys", "OFF").unwrap();
    let past = "UPDATE admission_decisions SET commit_seq=(SELECT MAX(commit_seq) FROM commit_log)+1 \
                WHERE subject_object_id=?1";
    let newest = "SELECT MAX(commit_seq) FROM admission_decisions WHERE subject_object_id=?1";
    let its_newest = format!("{past} AND commit_seq=({newest})");
    assert_eq!(store.execute(&its_newest, [&rejected.0]), Ok(1));
    assert!(store.execute(past, [&shared.0]).unwrap() > 0);
    for (pair, outcome, calls) in [(rejected, "content", 2), (&shared, "missing", 1)] {
        asker.1.calls.store(0, Ordering::SeqCst);
        assert_eq!(asker.0.read(pair).await["outcome"], outcome);
        assert_eq!(asker.1.calls.load(Ordering::SeqCst), calls, "{outcome}");
    }
}
