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
    Arrival, CallFailed, Commit, Daemon as Seam, Gateway, Intent, MemoryAct, Route, Rows, Served,
    Unreachable, Wire, serve_arrivals,
};
use serde_json::{Value, json};
use tokio::sync::Notify;

use super::label::disposition;
use super::write_effects::{
    Pair, WORKSPACE, Writer, classes, classify, commits, correct, named, next, order, pair_of,
    protect, put, refused, retire, said, write_request, writing,
};
use super::{
    ALPHA_ROOT, ALPHA_SESSION, Daemon, ScriptedHost, Unhurried, decoded, handle_of,
    insert_decision, request_json, start,
};

/// What happens at one call of a write, by its place among them.
#[derive(Clone)]
enum Act {
    /// The call, and those behind it up to this number of calls, each wait until the test lets it go on.
    Wait(usize),
    /// The call is not made and fails so.
    Fail(CallFailed),
    /// The call is made, and its answer is lost.
    Lose(CallFailed),
    /// The call is not made, and the daemon answers this.
    Answer(Value),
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
        let call = self.turns.calls.fetch_add(1, Ordering::SeqCst);
        let met = if let Act::Wait(calls) = self.act {
            calls
        } else {
            1
        };
        if call.checked_sub(self.at).is_none_or(|past| past >= met) {
            return made.await;
        }
        match &self.act {
            Act::Wait(_) => {
                self.turns.waits.notify_one();
                self.turns.goes_on.notified().await;
                made.await
            }
            Act::Fail(failed) => Err(*failed),
            Act::Lose(failed) => made.await.and(Err(*failed)),
            Act::Answer(answer) => Ok(answer.to_string().into_bytes()),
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
    (id, form): (&str, Value),
    landing: impl Future<Output = T>,
) -> (Value, Option<T>) {
    let (writer, turns) = scripted(daemon, at, Act::Wait(1)).await;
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

/// An operator's archive lands ahead of one call of a `correct` or a `retire`, and its restore ahead of the next: the write
/// can answer `missing` where the archive stood at its Read, or `record_protected` where it stood at its commit, for a
/// record that stands and that nothing protects. That send stores nothing, and the same write sent again is written. Rejects
/// a gateway that commits behind such an answer.
#[tokio::test]
async fn an_archive_ended_within_a_write_can_hide_its_record_from_that_send_alone() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    let at_the_read = (2, said("missing"));
    let at_the_commit = (COMMIT, refused("record_protected"));
    for form in [1, RETIRE] {
        for (at, expected) in [&at_the_read, &at_the_commit] {
            let name = format!("{form} {at}");
            let first = pair_of(&other.write(&format!("of {name}"), put(&name)).await);
            let (sent, _) = forms(&first, "a velvet harbor")[form].clone();
            let (writer, turns) = scripted(&daemon, *at, Act::Wait(2)).await;
            let write = writer.write(&name, sent.clone());
            let archived_and_restored = async {
                let mut stored = commits(&daemon);
                for act in [MemoryAct::Archive, MemoryAct::Restore] {
                    turns.waits.notified().await;
                    assert_eq!(
                        commits(&daemon),
                        stored,
                        "{name}: a commit within the write"
                    );
                    order(&daemon, act).await;
                    stored = commits(&daemon);
                    turns.goes_on.notify_one();
                }
                stored
            };
            let (answer, stored) = tokio::join!(write, archived_and_restored);
            assert_eq!(answer, *expected, "{name}");
            assert_eq!(
                commits(&daemon),
                stored,
                "{name}: the send stored something"
            );
            assert_eq!(other.read(&first).await["outcome"], "content", "{name}");
            pair_of(&other.write(&name, sent).await);
        }
    }
}

/// A write stands ahead of its commit while its record is hidden or protected and the same write is sent again: the resend
/// is `missing` or refused with `record_protected` and stores nothing, and the earlier send then takes effect, a `retire`
/// since its commit asks for no mark, and either form once the protection has ended. A later send says so and stores
/// nothing. So the two words speak of what the resend read, and not of the earlier send. Rejects a gateway that keeps
/// either answer under the `write_id`.
#[tokio::test]
async fn a_resend_answered_missing_or_protected_leaves_its_earlier_send_open() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    for (form, is_hidden) in [(RETIRE, true), (1, false), (RETIRE, false)] {
        let name = format!("{form} {is_hidden}");
        let first = pair_of(&other.write(&format!("of {name}"), put(&name)).await);
        let (sent, own) = forms(&first, "a velvet harbor")[form].clone();
        let resent = async {
            let classes = classes(&daemon, &first.0);
            if is_hidden {
                let hides = vec![disposition(&first.0, "quarantine")];
                daemon.commit(Path::new(ALPHA_ROOT), &name, hides).await;
            } else {
                protect(&daemon, &first.0);
            }
            let tip = daemon.tip().await;
            let answer = other.write(&name, sent.clone()).await;
            if !is_hidden {
                classify(&daemon, &first.0, &classes);
            }
            (answer, tip, daemon.tip().await)
        };
        let (earlier, resent) = overtaken(&daemon, COMMIT, (&name, sent.clone()), resent).await;
        let (answer, tip, behind) = resent.expect("the earlier send met its commit");
        let expected = if is_hidden {
            said("missing")
        } else {
            refused("record_protected")
        };
        assert_eq!(answer, expected, "{name}");
        assert_eq!(behind, tip, "{name}: the resend wrote");
        assert_eq!(earlier, named("written", &own.unwrap()), "{name}");
        assert_eq!(
            daemon.tip().await,
            tip + 1,
            "{name}: the earlier send's commit"
        );
        assert_eq!(other.write(&name, sent).await, earlier, "{name}");
        assert_eq!(daemon.tip().await, tip + 1, "{name}: a later send wrote");
    }
}

/// A `correct` or a `retire` stands ahead of each of its calls in turn while another write takes the head and the same write
/// is sent again: the resend is `changed`, and the earlier send then takes no effect and answers the same. Rejects a
/// commit that names the record and not the head that the send read.
#[tokio::test]
async fn a_resend_answered_changed_leaves_its_earlier_send_without_effect() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    for (form, at) in [1, RETIRE]
        .into_iter()
        .flat_map(|form| (0..=COMMIT).map(move |at| (form, at)))
    {
        let name = format!("{form} {at}");
        let first = pair_of(&other.write(&format!("of {name}"), put(&name)).await);
        let (sent, _) = forms(&first, "a velvet harbor")[form].clone();
        let resent = async {
            let winner = correct(&first, "a paper lantern");
            let pair = pair_of(&other.write(&format!("winner {name}"), winner).await);
            let answer = other.write(&name, sent.clone()).await;
            (pair, answer, daemon.tip().await)
        };
        let (earlier, resent) = overtaken(&daemon, at, (&name, sent.clone()), resent).await;
        let (pair, answer, tip) = resent.expect("the earlier send met the call");
        assert_eq!(answer, named("changed", &pair), "{name}");
        assert_eq!(earlier, answer, "{name}");
        assert_eq!(daemon.tip().await, tip, "{name}: the earlier send wrote");
        assert_eq!(
            chain(&daemon, &pair.0).await["head_revision"],
            pair.1,
            "{name}"
        );
    }
}

/// Two gateways send their own correction of one head at one moment, with no order between their calls: one is
/// `written`, the other is told the winner's pair.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn of_two_corrections_at_once_one_is_written() {
    let daemon = Daemon::start().await;
    let one = Writer::bound(&daemon, "p-1", "s-1").await;
    let two = Writer::bound(&daemon, "p-2", "s-2").await;
    for round in 0..16 {
        let first = pair_of(&one.write(&format!("{round}"), put("a velvet harbor")).await);
        let tip = daemon.tip().await;
        let id = format!("correct {round}");
        let texts = [format!("quay {round}"), format!("pier {round}")];
        let (a, b) = tokio::join!(
            one.write(&id, correct(&first, &texts[0])),
            two.write(&id, correct(&first, &texts[1])),
        );
        let pair = next(&first);
        let (written, changed) = (named("written", &pair), named("changed", &pair));
        let won = usize::from(b == written);
        let answers = [a, b];
        assert_eq!(answers[won], written, "{round}");
        assert_eq!(answers[1 - won], changed, "{round}");
        assert_eq!(daemon.tip().await, tip + 1, "{round}");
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
        (0, invalid("project_mismatch"), &unavailable),
    ]
    .into_iter()
    .enumerate()
    {
        let first = pair_of(&other.write(&format!("of {row}"), put("a kite")).await);
        let (writer, _) = scripted(&daemon, at, Act::Answer(answer.clone())).await;
        let tip = daemon.tip().await;
        let form = correct(&first, "a velvet harbor");
        let said = writer.write(&format!("{row}"), form.clone()).await;
        assert_eq!(said, *expected, "{at} {answer}");
        assert_eq!(daemon.tip().await, tip, "{at} {answer}");
        // Each write asks for the switch, whatever the one ahead of it was told.
        if at == 0 {
            let again = writer.write(&format!("again {row}"), form).await;
            assert_eq!(again, named("written", &next(&first)), "{answer}");
        }
    }
    // A store that is not open answers so, which does not say that memory is off: the commit decides.
    let (writer, _) = scripted(&daemon, 0, Act::Answer(closed)).await;
    pair_of(&writer.write("on", put("a kite")).await);
}

/// A write whose line waited longer than its deadline and the client's grace is shed: it sends nothing and is
/// `unavailable`, ahead of a binding's first write and behind one. One that waited exactly so long is worked.
#[tokio::test]
async fn a_write_that_its_client_gave_up_makes_no_call() {
    let daemon = Daemon::start().await;
    let (mut writer, turns) = scripted(&daemon, usize::MAX, Act::Wait(1)).await;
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
        let (writer, turns) = scripted(&daemon, usize::MAX, Act::Wait(1)).await;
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
    let (writer, turns) = scripted(&daemon, usize::MAX, Act::Wait(1)).await;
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
        let (key, revision) = ("a-key".to_owned(), u64::MAX);
        request.form = WriteForm::Retire(RetireForm { key, revision });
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
/// look-up holds one token at snapshot 0, which names its own operation key and so is the same for every pair under one
/// `write_id`. The key and the digests are worked with `sha256sum`, as the gateway's own test of them says.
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
    let (asked, sent): (Vec<Value>, Vec<Value>) =
        (sent.into_iter()).partition(|body| body["method"] == "kernel.read");
    assert_eq!(asked.len(), 3, "each asks for the switch");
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
        let token = json!([{"object_id": KEY, "known_as_of": 0}]);
        let operation = json!({"op": "retire_decision", "object_id": key});
        commit(digest, token, operation, left)
    };
    let of_put = "a80e22283e66488dfee8325dbf286091f3e07cac1346afd989690abae54085aa";
    let of_kite = "36b4f1587812ccdc6f1035c91e9acc2e3b8dfc2911254315d48efe9634d53e1e";
    let of_lamp = "63d9511348d6a73cd150b9b665bf4c13011d64a969e6395105e6692833e019a8";
    let expected = [
        commit(of_put, json!([]), insert, 3766),
        look_up(of_kite, &pairs[0], 2766),
        look_up(of_lamp, &pairs[1], 1266),
    ];
    assert_eq!(sent, expected);
    gateway.close().await;
}
