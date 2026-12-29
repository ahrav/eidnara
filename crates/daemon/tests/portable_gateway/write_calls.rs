//! A `write` at each of its calls to the daemon: another write that lands between two of them, a call that fails, and an
//! answer that the daemon could give in the place of its own. Each test goes through the calls of a whole write, from the
//! first on, so a call that a later build adds is met too.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use portable_gateway::{
    CallFailed, Commit, CommitFailed, Daemon as Seam, Gateway, Route, Rows, Unreachable, Wire,
};
use serde_json::{Value, json};
use tokio::sync::Notify;

use super::write_effects::{
    Pair, WORKSPACE, Writer, correct, named, next, pair_of, put, refused, retire, said,
    write_request, writing,
};
use super::{ALPHA_ROOT, Daemon, request_json, start};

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
}

/// The fixture daemon's seam with one [`Act`] at the call `at`, counted from 0, of each gateway on it.
struct Script {
    wire: Wire,
    at: usize,
    act: Act,
    turns: Arc<Turns>,
}

#[derive(Default)]
struct Turns {
    calls: AtomicUsize,
    waits: Notify,
    goes_on: Notify,
}

impl Script {
    async fn call(
        &self,
        made: impl Future<Output = Result<Vec<u8>, CallFailed>>,
    ) -> Result<Vec<u8>, CallFailed> {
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
        self.call(self.wire.read(route, rows, limit)).await
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.call(self.wire.chain(route, ids, limit)).await
    }

    async fn commit(
        &self,
        route: &Route,
        commit: Commit<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CommitFailed> {
        let made = async {
            let answer = self.wire.commit(route, commit, limit).await;
            Ok(answer.expect("the daemon answers"))
        };
        let answer = self.call(made).await;
        answer.map_err(match self.act {
            Act::Fail(_) => CommitFailed::NoEffect,
            _ => CommitFailed::Unknown,
        })
    }
}

/// A gateway of `p-1` whose write meets `act` at its call `at`.
async fn scripted(daemon: &Daemon, at: usize, act: Act) -> (Writer<Script>, Arc<Turns>) {
    let turns = Arc::new(Turns::default());
    let script = Script {
        wire: Wire::at(daemon.fixture.connection_file().as_ref()),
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

/// KTD8, KTD9, I4: a second gateway's write lands whole ahead of each call of a first one's in turn. Sent under the same
/// `write_id` it is the same write, and both answer `written` with one pair; under another, the first one's answers
/// `changed` with the pair of the second, or `missing` where that one retired the record. Either way one commit lands, and
/// the record has one head.
#[tokio::test]
async fn a_write_that_another_overtakes_at_any_call_takes_no_second_effect() {
    let daemon = Daemon::start().await;
    let other = Writer::bound(&daemon, "p-1", "s-other").await;
    for form in 0..3 {
        for is_same in [true, false] {
            // Two `put`s under two names are two records, and no race.
            if form == 0 && !is_same {
                continue;
            }
            let mut met = 0;
            loop {
                let name = format!("{form} {is_same} {met}");
                let first = pair_of(&other.write(&format!("of {name}"), put(&name)).await);
                let (sent, pair) = forms(&first, "a velvet harbor")[form].clone();
                let (winner, id) = if is_same {
                    (sent.clone(), name.clone())
                } else {
                    let winner = forms(&first, "a paper lantern")[form].0.clone();
                    (winner, format!("winner {name}"))
                };
                let (writer, turns) = scripted(&daemon, met, Act::Wait).await;
                let tip = daemon.tip().await;
                let mut overtaken = std::pin::pin!(writer.write(&name, sent));
                let landed = tokio::select! {
                    answer = &mut overtaken => Err(answer),
                    () = turns.waits.notified() => Ok(other.write(&id, winner).await),
                };
                let is_met = landed.is_ok();
                let (answer, landed) = match landed {
                    Ok(landed) => {
                        turns.goes_on.notify_one();
                        (overtaken.await, landed)
                    }
                    Err(answer) => (answer.clone(), answer),
                };
                let pair = pair.unwrap_or_else(|| pair_of(&landed));
                assert_eq!(landed, named("written", &pair), "{name}");
                let lost = if form == 2 {
                    said("missing")
                } else {
                    named("changed", &pair)
                };
                let expected = if is_same || !is_met { landed } else { lost };
                assert_eq!(answer, expected, "{name}");
                assert_eq!(daemon.tip().await, tip + 1, "{name}");
                let head = chain(&daemon, &pair.0).await;
                assert_eq!(head["head_revision"], pair.1, "{name}: {head}");
                assert_eq!(head["head_live"], form != 2, "{name}: {head}");
                if !is_met {
                    break;
                }
                met += 1;
            }
            // The switch and the commit, and between them the look-up of the receipt and a Read's two calls.
            assert_eq!(
                met,
                if form == 0 { 2 } else { 5 },
                "the calls of form {form}"
            );
        }
    }
    other.gateway.close().await;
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
    one.gateway.close().await;
    two.gateway.close().await;
}

/// KTD11, I4: a call of a write that fails, whichever it is and however it ends, answers `unavailable` and ends the write's
/// calls: a gateway that could not look the earlier write up judges no pair. The same write sent again from another
/// session, with another deadline, answers `written`, and by then one commit stands, also where the failed call was the
/// commit and its answer alone was lost. A call that lost its connection marks the gateway lost, and no other does.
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
    for (act, form) in (0..acts.len()).flat_map(|act| (0..3).map(move |form| (act, form))) {
        for at in 0.. {
            let name = format!("{act} {form} {at}");
            let first = pair_of(&other.write(&format!("of {name}"), put(&name)).await);
            let (sent, _) = forms(&first, "a velvet harbor")[form].clone();
            let (writer, turns) = scripted(&daemon, at, acts[act].clone()).await;
            let tip = daemon.tip().await;
            let answer = writer.write(&name, sent.clone()).await;
            let calls = turns.calls.load(Ordering::SeqCst);
            if calls <= at {
                pair_of(&answer);
                assert!(at > 0, "{name}");
                break;
            }
            assert_eq!((answer, calls), (said("unavailable"), at + 1), "{name}");
            let is_lost = matches!(
                acts[act],
                Act::Fail(CallFailed::Unanswered) | Act::Lose(CallFailed::RouteEnded)
            );
            assert_eq!(writer.gateway.lost(), is_lost, "{name}");
            pair_of(&other.write_within(&name, sent, 2500).await);
            assert_eq!(daemon.tip().await, tip + 1, "{name}");
        }
    }
    other.gateway.close().await;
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
        (COMMIT, committed(token.clone(), json!([])), &unavailable),
        (
            COMMIT,
            committed(token, json!(["mem_of_another"])),
            &unavailable,
        ),
        (1, invalid("operation_key_reused"), &reused),
        (1, invalid("admission_policy"), &unavailable),
        (1, closed.clone(), &unavailable),
        (0, switch(0), &said("denied")),
        (0, switch(2), &unavailable),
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
        // A switch that was not learned is asked for again, and one that was is not.
        if at == 0 {
            let again = writer.write(&format!("again {row}"), form).await;
            let is_off = answer == switch(0);
            let expected = if is_off {
                expected.clone()
            } else {
                named("written", &next(&first))
            };
            assert_eq!(again, expected, "{answer}");
        }
    }
    // A store that is not open answers so to a route whose memory is on alone.
    let (writer, _) = scripted(&daemon, 0, Act::Answer(closed)).await;
    pair_of(&writer.write("on", put("a kite")).await);
    other.gateway.close().await;
}

/// A write whose budget is spent, as that of a line which waited past its client's cutoff, sends nothing and is
/// `unavailable`, on a binding that knows its switch and on one that does not.
#[tokio::test]
async fn a_write_whose_budget_is_spent_makes_no_call() {
    let daemon = Daemon::start().await;
    let (writer, turns) = scripted(&daemon, usize::MAX, Act::Wait).await;
    let late = start() - Duration::from_millis(5000);
    let request = write_request(&writer.handle, "late", put("a velvet harbor"), 5000);
    let answer = async |received: Instant| {
        let answer = writer.gateway.write(&request, received).await;
        (
            json!(answer)["outcome"].clone(),
            turns.calls.load(Ordering::SeqCst),
        )
    };
    assert_eq!(answer(late).await, (json!("unavailable"), 0));
    assert_eq!(answer(start()).await, (json!("written"), 2));
    assert_eq!(answer(late).await, (json!("unavailable"), 2));
}
