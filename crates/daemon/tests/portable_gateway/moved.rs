//! The member `moved` of a later answer (prototype of the outside seat h572). A gateway process whose Bind lists
//! `watch` names, in the answer to its next Find or Read, each pair that its binding was answered `content` for and
//! that a Read would now answer `changed` or `missing`, with that word and, beside `changed`, the pair a Read names;
//! each that a Read would now answer under another label, as `content` with that label; and each that it has forgotten
//! at its bound, as `unwatched`. It names no other pair and none twice, and a binding whose Bind did not list the word
//! is answered no member.

use std::path::Path;

use serde_json::{Value, json};

use super::write_effects::{Pair, WORKSPACE, Writer, correct, pair_of, put, retire};
use super::{ALPHA_ROOT, Daemon};
use crate::support::gateway_process::{GatewayProcess as Process, find, handle_of, read};

/// A gateway process bound to [`WORKSPACE`] at version 2 under `host_session`, with `operations`.
fn bound(daemon: &Daemon, host_session: &str, operations: Value) -> (Process, String) {
    let mut process = Process::start(daemon.fixture.root(), &[]);
    let bind = json!({"bind": {"request_id": "b-1", "versions": [2], "workspace": WORKSPACE, "principal": "p-1",
        "host_session": host_session, "sources": ["memory"], "operations": operations}});
    let handle = handle_of(&process.exchange(&bind), "b-1");
    (process, handle)
}

/// The entry of `moved` for a pair that a Read answers `missing`.
fn missing((key, revision): &Pair) -> Value {
    json!({"source": "memory", "key": key, "revision": revision, "outcome": "missing"})
}

/// Eight records are read by a binding that listed `watch` and by one that did not. Then one is corrected, one retired,
/// one marked stale, one marked disputed, and one each rejected, contradicted and quarantined by a disposition, which
/// hides it; one is left alone. The watching binding's next answer, to a Find for a word that no record holds, names
/// seven pairs in the order it read them: the corrected one as `changed` with its key at revision 2, the retired
/// and the three hidden ones as `missing`, and the two marked ones as `content` with the labels `outdated` and
/// `disputed`. The contract gives each word: a correction keeps the key and gives the record another revision, a
/// retirement reads `missing`, a record that a disposition hides reads as a key never written, and a marked record
/// keeps its pair and reads `content` under the label of its mark. The record that was left alone is not named. The
/// answer behind it names nothing, and so does a Read of a named pair, which says the word itself. The other binding
/// is answered no member at any point.
///
/// Rejects a gateway that names a marked record as moved, or not at all; one that judges by the chain lookup alone and
/// so names no hidden record, whose head stays live; one that names a pair in two answers; one that names the pair of a
/// Read that answers `changed` beside that answer; and one that serves the member to a binding that did not ask.
#[tokio::test]
async fn a_later_answer_names_each_held_pair_that_a_read_would_answer_changed_or_missing() {
    let daemon = Daemon::start().await;
    let (mut watching, watched) = bound(&daemon, "s-watching", json!(["find", "read", "watch"]));
    let (mut plain, unwatched) = bound(&daemon, "s-plain", json!(["find", "read"]));
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let names = [
        "alone",
        "corrected",
        "retired",
        "stale",
        "disputed",
        "rejected",
        "contradicted",
        "quarantined",
    ];
    let mut pairs: Vec<Pair> = Vec::new();
    for name in names {
        let text = format!("a harbor lamp kept {name}");
        pairs.push(pair_of(&writer.write(name, put(&text)).await));
    }
    for (at, (key, revision)) in pairs.iter().enumerate() {
        for (process, handle) in [(&mut watching, &watched), (&mut plain, &unwatched)] {
            let answer = process.exchange(&read(&format!("r-{at}"), handle, key, *revision));
            assert_eq!(answer["outcome"], "content", "{answer}");
            assert_eq!(answer.get("moved"), None, "{answer}");
        }
    }

    let corrected = writer
        .write(
            "a correction",
            correct(&pairs[1], "a harbor lamp, corrected"),
        )
        .await;
    assert_eq!(pair_of(&corrected), (pairs[1].0.clone(), 2));
    writer.write("a retirement", retire(&pairs[2])).await;
    let root = Path::new(ALPHA_ROOT);
    for (at, event, word) in [
        (3, "mark_stale", "stale"),
        (4, "mark_disputed", "disputed"),
        (5, "explicit_reject", "rejected"),
        (6, "contradict", "contradicted"),
        (7, "quarantine", "quarantined"),
    ] {
        daemon.dispose(root, &pairs[at].0, event, word).await;
    }

    let (key, revision) = &pairs[1];
    let named = json!([
        {"source": "memory", "key": key, "revision": revision, "outcome": "changed",
            "current": {"key": key, "revision": 2}},
        missing(&pairs[2]),
        {"source": "memory", "key": pairs[3].0, "revision": 1, "outcome": "content", "label": "outdated"},
        {"source": "memory", "key": pairs[4].0, "revision": 1, "outcome": "content", "label": "disputed"},
        missing(&pairs[5]),
        missing(&pairs[6]),
        missing(&pairs[7]),
    ]);
    let first = watching.exchange(&find("f-1", &watched, "lighthouse"));
    assert_eq!(first["results"], json!([]), "{first}");
    assert_eq!(first["moved"], named, "{first}");
    let second = watching.exchange(&find("f-2", &watched, "lighthouse"));
    assert_eq!(second.get("moved"), None, "{second}");

    // A Read says of each pair what the member said of it, and of the marked and the untouched ones `content`.
    let words = [
        "content", "changed", "missing", "content", "content", "missing", "missing", "missing",
    ];
    for (at, ((key, revision), word)) in pairs.iter().zip(words).enumerate() {
        for (process, handle) in [(&mut watching, &watched), (&mut plain, &unwatched)] {
            let answer = process.exchange(&read(&format!("again-{at}"), handle, key, *revision));
            assert_eq!(answer["outcome"], word, "{}: {answer}", names[at]);
            assert_eq!(answer.get("moved"), None, "{}: {answer}", names[at]);
        }
    }
    for (at, label) in [(3, "outdated"), (4, "disputed")] {
        let (key, revision) = &pairs[at];
        let answer = plain.exchange(&read("a-label", &unwatched, key, *revision));
        assert_eq!(answer["provenance"]["label"], label, "{answer}");
    }
    let last = plain.exchange(&find("f-3", &unwatched, "lighthouse"));
    assert_eq!(last.get("moved"), None, "{last}");

    // A pair whose own Read tells of its move is named by no member, beside that answer or behind it.
    writer.write("a second retirement", retire(&pairs[0])).await;
    let (key, revision) = &pairs[0];
    let own = watching.exchange(&read("own", &watched, key, *revision));
    assert_eq!(own["outcome"], "missing", "{own}");
    assert_eq!(own.get("moved"), None, "{own}");
    let behind = watching.exchange(&find("f-4", &watched, "lighthouse"));
    assert_eq!(behind.get("moved"), None, "{behind}");

    assert_eq!(watching.finish().0, 0);
    assert_eq!(plain.finish().0, 0);
}

/// The gateway remembers 256 pairs. The Read that answers `content` for a 257th names the first, which the bound
/// pushes out, as `unwatched` in its own answer, and no Read before it names anything. Behind that, a retirement of
/// the first record is named by no answer, and one of the second, which is still remembered, is named `missing`.
///
/// Rejects a gateway that forgets a pair without a word; one that names the forgotten pair as moved; and one that
/// goes on following it.
#[tokio::test]
async fn a_pair_that_the_bound_pushes_out_is_named_unwatched_and_followed_no_more() {
    let daemon = Daemon::start().await;
    let (mut watching, watched) = bound(&daemon, "s-watching", json!(["find", "read", "watch"]));
    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let mut pairs: Vec<Pair> = Vec::new();
    for at in 0..257 {
        let text = format!("a harbor lamp of number {at}");
        pairs.push(pair_of(
            &writer.write(&format!("lamp-{at}"), put(&text)).await,
        ));
    }
    let pushed_out =
        json!([{"source": "memory", "key": pairs[0].0, "revision": 1, "outcome": "unwatched"}]);
    for (at, (key, revision)) in pairs.iter().enumerate() {
        let answer = watching.exchange(&read(&format!("r-{at}"), &watched, key, *revision));
        assert_eq!(answer["outcome"], "content", "{at}: {answer}");
        let named = (at == 256).then_some(&pushed_out);
        assert_eq!(answer.get("moved"), named, "{at}: {answer}");
    }
    writer.write("the first retired", retire(&pairs[0])).await;
    writer.write("the second retired", retire(&pairs[1])).await;
    let answer = watching.exchange(&find("f-1", &watched, "lighthouse"));
    assert_eq!(answer["moved"], json!([missing(&pairs[1])]), "{answer}");
    assert_eq!(watching.finish().0, 0);
}
