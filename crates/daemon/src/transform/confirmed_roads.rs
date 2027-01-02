//! The roads of a consumer with the daemon's answers, one row a pass: what the request declares, how
//! its window resolves, what the pass does, the boundary that its answer names, and the rendered
//! boundary ahead of the pass and behind it.
//!
//! A turn: the host array grows by two messages, the consumer sends one request and applies or loses
//! the answer, and a run of the History Summarizer publishes one more segment of two messages behind
//! the newest stored one. A consumer declares the boundary of the answer that it applied last, or
//! `null` where it holds none or starts anew. Each request tells 60,200 of 70,000 tokens, so the
//! scheduler takes each pass as one that may fold.
//!
//! A segment is in use once a request has declared it, or its consumer has told the daemon of the
//! answer that named it. So no pass below the window's cap moves the rendered boundary on behind a
//! request that did not declare it, and on every road each message of the host array stands in each
//! answer, served or under a summary.

use super::*;

/// What a consumer declares in a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Declares {
    /// The boundary of the last answer that it applied, and `null` before one.
    Applied,
    /// `null` with the whole array: a consumer that starts anew and holds no answer.
    Nothing,
    /// The newest anchor that `transform.boundary` lists: a consumer whose process starts for the request.
    Listed,
}

/// One request of a road.
#[derive(Clone, Copy, Debug)]
struct Step {
    declares: Declares,
    /// Whether the consumer applies the answer. One that it loses or refuses is not applied.
    applies: bool,
    /// False for a body that goes out again behind a lost answer: the same array, and no segment
    /// published in between.
    grows: bool,
    /// Whether the consumer tells the daemon of the answer that it applied, where that names another boundary than
    /// the request declared: `transform.applied`.
    confirms: bool,
}

const APPLIES: Step = Step {
    declares: Declares::Applied,
    applies: true,
    grows: true,
    confirms: false,
};
const LOSES: Step = Step {
    applies: false,
    ..APPLIES
};
const AGAIN: Step = Step {
    grows: false,
    ..APPLIES
};
const ANEW: Step = Step {
    declares: Declares::Nothing,
    ..APPLIES
};
const ANEW_LOSES: Step = Step {
    applies: false,
    ..ANEW
};

/// One pass as the table shows it.
#[derive(Debug)]
struct Row {
    declared: String,
    resolution: Resolution,
    action: String,
    answered: String,
    rendered: (i64, i64),
    /// The numbers of the messages that the answer serves, in order.
    served: Vec<u32>,
    /// The messages that the summaries of the answer cover.
    covered: Vec<u32>,
}

impl Row {
    /// The pass moved the rendered boundary on, though its request did not declare the boundary
    /// that was rendered ahead of it.
    fn advanced_unconfirmed(&self) -> bool {
        self.rendered.0 > 0
            && self.rendered.1 > self.rendered.0
            && matches!(self.resolution, Resolution::StaleSlice { .. })
    }

    fn line(&self) -> String {
        let span = |numbers: &[u32]| match (numbers.first(), numbers.last()) {
            (Some(first), Some(last)) => format!("m{first}..m{last}"),
            _ => "-".to_string(),
        };
        format!(
            "{} | {:?} | {} | {} | {}>{} | {} | {}",
            self.declared,
            self.resolution,
            self.action,
            self.answered,
            self.rendered.0,
            self.rendered.1,
            span(&self.served),
            span(&self.covered),
        )
    }
}

fn short(boundary: &Value) -> String {
    match boundary["mid"].as_str() {
        Some(mid) => format!("{mid}/{}", boundary["sequence"]),
        None => "null".to_string(),
    }
}

/// The request for `host` from its message `from` on, whose message `edited` has another text.
fn body_of(host: &[String], from: usize, boundary: Value, edited: Option<u32>) -> Value {
    let names: Vec<&str> = host[from..].iter().map(String::as_str).collect();
    let mut request = body(&names, boundary);
    request["usage"] = json!({
        "current_total_input_tokens": 60_200,
        "context_limit_tokens": 70_000,
    });
    if let Some(edited) = edited {
        let mid = format!("m{edited}");
        for message in request["messages"].as_array_mut().unwrap() {
            if message["mid"] == mid.as_str() {
                message["ck"]["content"][0]["kind"]["text"] =
                    json!(format!("EDITED text of {mid}"));
            }
        }
    }
    request
}

/// The next run of the stand-in summarizer: the two messages behind the newest stored segment,
/// where the host holds them. Its summary names them.
fn publish_next(store: &MemoryStore, host_len: usize) {
    let stored = store.load_history_segments(session()).unwrap();
    let newest = stored.last().map_or(0, |newest| newest.sequence);
    if (2 * newest + 2) as usize <= host_len {
        let next = fold(newest + 1);
        store.append_history_segments(session(), &[next]).unwrap();
    }
}

/// The messages that the summaries in `answer` cover, in the order of the summaries. A message that stands under
/// two of them fails the test.
fn covered_by(answer: &str) -> Vec<u32> {
    let mut covered = Vec::new();
    for (at, _) in answer.match_indices("summary of m") {
        let words = &answer[at + "summary of m".len()..];
        let number = |text: &str| -> u32 {
            let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().unwrap()
        };
        let (first, rest) = words.split_once("..m").unwrap();
        for message in number(first)..=number(rest) {
            assert!(
                !covered.contains(&message),
                "m{message} stands under two summaries"
            );
            covered.push(message);
        }
    }
    covered
}

/// The ids of the consumer's own messages that `answer` serves, and its messages as text, under the serializer of
/// either plugin, whose answer is one of native rows, and under none.
fn served_of(answer: &Value) -> (Vec<String>, String) {
    let Some(native) = answer["native_messages"].as_array() else {
        return (served_mids(answer), answer["messages"].to_string());
    };
    fn id(row: &Value) -> Option<&str> {
        row["id"].as_str().or(row["info"]["id"].as_str())
    }
    let own = native.iter().filter_map(id);
    let own = own.filter(|id| !id.starts_with("eidnara"));
    (own.map(str::to_owned).collect(), json!(native).to_string())
}

/// Runs `steps` as one session and returns its rows. Each answer is `ok`, and each message of the
/// host array stands in it once: served, or under a summary.
async fn road(name: &str, steps: &[Step]) -> Vec<Row> {
    road_of(name, steps, "owned-llmrunner").await
}

/// [`road`] of a consumer with the serializer `profile`.
async fn road_of(name: &str, steps: &[Step], profile: &str) -> Vec<Row> {
    let session: &'static str = Box::leak(format!("road-{name}").into_boxed_str());
    let (handler, store, _dir) = handler_for(session);
    let mut rows = Vec::new();
    let mut applied = Value::Null;
    let mut host: Vec<String> = mids(1..=6);
    for step in steps {
        if step.grows {
            let next = host.len() as u32 + 1;
            host.extend(mids(next..=next + 1));
        }
        let boundary = match step.declares {
            Declares::Applied => applied.clone(),
            Declares::Nothing => Value::Null,
            Declares::Listed => {
                let mut anchors = walked(&handler).await.into_iter();
                let newest = anchors.find(|anchor| anchor["in_use"] != false);
                newest.unwrap_or(Value::Null)
            }
        };
        let from = boundary["mid"]
            .as_str()
            .map_or(0, |mid| host.iter().position(|name| name == mid).unwrap());
        let mut request = body_of(&host, from, boundary.clone(), None);
        request["serializer_profile"] = json!(profile);
        let resolution = resolution(&store, &request).resolution;
        let rendered = |store: &MemoryStore| {
            let meta = store.load(session).unwrap().meta;
            meta.rendered_history_segment_seq()
        };
        let before = rendered(&store);
        let answer = call(&handler, request).await;
        assert_eq!(answer["status"], "ok", "{name}: {answer}");
        if step.applies {
            applied = answer["boundary"].clone();
            if step.confirms && applied != boundary && !applied.is_null() {
                assert!(confirm(&handler, &applied).await, "{name}: {answer}");
            }
        }
        let (served, text) = served_of(&answer);
        let served: Vec<u32> = served.iter().map(|mid| mid[1..].parse().unwrap()).collect();
        let covered = covered_by(&text);
        // Each message once and in its place: under the summaries first, and served behind them.
        let all: Vec<u32> = covered.iter().chain(&served).copied().collect();
        let whole: Vec<u32> = (1..=host.len() as u32).collect();
        assert_eq!(all, whole, "{name}, pass {}: {answer}", rows.len() + 1);
        rows.push(Row {
            declared: short(&boundary),
            resolution,
            action: answer["action"].as_str().unwrap().to_string(),
            answered: short(&answer["boundary"]),
            rendered: (before, rendered(&store)),
            served,
            covered,
        });
        if step.grows {
            publish_next(&store, host.len());
        }
    }
    rows
}

/// A road: its name, its requests, and the row that each pass has to show: what the request
/// declares, its resolution, the pass's action, the boundary that the answer names, the rendered
/// sequence ahead of the pass and behind it, the messages served, and those under a summary.
type Road = (&'static str, Vec<Step>, &'static [&'static str]);

/// The first passes of each road: nothing to fold, the first fold, and two folds more.
const BEGINS: [&str; 4] = [
    "null | FirstPass | HARD | null | 0>0 | m1..m8 | -",
    "null | FirstPass | HARD | m2/1 | 0>1 | m3..m10 | m1..m2",
    "m2/1 | Normal | SOFT | m4/2 | 1>2 | m5..m12 | m1..m4",
    "m4/2 | Normal | SOFT | m6/3 | 2>3 | m7..m14 | m1..m6",
];

fn roads() -> Vec<Road> {
    vec![
        // The rows of the build ahead of the hold, at `031e7aab64`.
        (
            "applies-every-answer",
            vec![APPLIES; 7],
            &[
                BEGINS[0],
                BEGINS[1],
                BEGINS[2],
                BEGINS[3],
                "m6/3 | Normal | SOFT | m8/4 | 3>4 | m9..m16 | m1..m8",
                "m8/4 | Normal | SOFT | m10/5 | 4>5 | m11..m18 | m1..m10",
                "m10/5 | Normal | SOFT | m12/6 | 5>6 | m13..m20 | m1..m12",
            ],
        ),
        // A consumer that never declares: the first fold, and a hold at it for as long as it goes on so.
        (
            "applies-none-sends-null",
            vec![ANEW_LOSES; 10],
            &[
                BEGINS[0],
                BEGINS[1],
                "null | StaleSlice { cut: 1 } | SOFT+ | m2/1 | 1>1 | m3..m12 | m1..m2",
                "null | StaleSlice { cut: 1 } | SOFT+ | m2/1 | 1>1 | m3..m14 | m1..m2",
                "null | StaleSlice { cut: 1 } | SOFT+ | m2/1 | 1>1 | m3..m16 | m1..m2",
                "null | StaleSlice { cut: 1 } | SOFT+ | m2/1 | 1>1 | m3..m18 | m1..m2",
                "null | StaleSlice { cut: 1 } | SOFT+ | m2/1 | 1>1 | m3..m20 | m1..m2",
                "null | StaleSlice { cut: 1 } | SOFT+ | m2/1 | 1>1 | m3..m22 | m1..m2",
                "null | StaleSlice { cut: 1 } | SOFT+ | m2/1 | 1>1 | m3..m24 | m1..m2",
                "null | StaleSlice { cut: 1 } | SOFT+ | m2/1 | 1>1 | m3..m26 | m1..m2",
            ],
        ),
        (
            "one-answer-lost",
            vec![APPLIES, APPLIES, APPLIES, LOSES, APPLIES, APPLIES, APPLIES],
            &[
                BEGINS[0],
                BEGINS[1],
                BEGINS[2],
                BEGINS[3],
                "m4/2 | StaleSlice { cut: 2 } | SOFT+ | m6/3 | 3>3 | m7..m16 | m1..m6",
                "m6/3 | Normal | SOFT | m10/5 | 3>5 | m11..m18 | m1..m10",
                "m10/5 | Normal | SOFT | m12/6 | 5>6 | m13..m20 | m1..m12",
            ],
        ),
        (
            "starts-anew-once",
            vec![APPLIES, APPLIES, APPLIES, ANEW, APPLIES, APPLIES, APPLIES],
            &[
                BEGINS[0],
                BEGINS[1],
                BEGINS[2],
                "null | StaleSlice { cut: 3 } | SOFT+ | m4/2 | 2>2 | m5..m14 | m1..m4",
                "m4/2 | Normal | SOFT | m8/4 | 2>4 | m9..m16 | m1..m8",
                "m8/4 | Normal | SOFT | m10/5 | 4>5 | m11..m18 | m1..m10",
                "m10/5 | Normal | SOFT | m12/6 | 5>6 | m13..m20 | m1..m12",
            ],
        ),
        // The body that goes out again is answered as the lost answer was.
        (
            "one-body-sent-twice",
            vec![
                APPLIES, APPLIES, APPLIES, LOSES, AGAIN, APPLIES, APPLIES, APPLIES,
            ],
            &[
                BEGINS[0],
                BEGINS[1],
                BEGINS[2],
                BEGINS[3],
                "m4/2 | StaleSlice { cut: 2 } | SOFT+ | m6/3 | 3>3 | m7..m14 | m1..m6",
                "m6/3 | Normal | SOFT | m8/4 | 3>4 | m9..m16 | m1..m8",
                "m8/4 | Normal | SOFT | m10/5 | 4>5 | m11..m18 | m1..m10",
                "m10/5 | Normal | SOFT | m12/6 | 5>6 | m13..m20 | m1..m12",
            ],
        ),
        (
            "two-answers-lost-in-a-row",
            vec![APPLIES, APPLIES, APPLIES, LOSES, LOSES, APPLIES, APPLIES],
            &[
                BEGINS[0],
                BEGINS[1],
                BEGINS[2],
                BEGINS[3],
                "m4/2 | StaleSlice { cut: 2 } | SOFT+ | m6/3 | 3>3 | m7..m16 | m1..m6",
                "m4/2 | StaleSlice { cut: 2 } | SOFT+ | m6/3 | 3>3 | m7..m18 | m1..m6",
                "m6/3 | Normal | SOFT | m12/6 | 3>6 | m13..m20 | m1..m12",
            ],
        ),
        // The hold goes on behind a third lost answer, and the request that declares its segment gets what is stored.
        (
            "three-answers-lost-in-a-row",
            vec![
                APPLIES, APPLIES, APPLIES, LOSES, LOSES, LOSES, APPLIES, APPLIES,
            ],
            &[
                BEGINS[0],
                BEGINS[1],
                BEGINS[2],
                BEGINS[3],
                "m4/2 | StaleSlice { cut: 2 } | SOFT+ | m6/3 | 3>3 | m7..m16 | m1..m6",
                "m4/2 | StaleSlice { cut: 2 } | SOFT+ | m6/3 | 3>3 | m7..m18 | m1..m6",
                "m4/2 | StaleSlice { cut: 2 } | SOFT+ | m6/3 | 3>3 | m7..m20 | m1..m6",
                "m6/3 | Normal | SOFT | m14/7 | 3>7 | m15..m22 | m1..m14",
            ],
        ),
        // A client that refuses the answer with the first fold declares `null` again.
        (
            "first-fold-refused",
            vec![APPLIES, LOSES, APPLIES, APPLIES, APPLIES, APPLIES, APPLIES],
            &[
                BEGINS[0],
                BEGINS[1],
                "null | StaleSlice { cut: 1 } | SOFT+ | m2/1 | 1>1 | m3..m12 | m1..m2",
                "m2/1 | Normal | SOFT | m6/3 | 1>3 | m7..m14 | m1..m6",
                "m6/3 | Normal | SOFT | m8/4 | 3>4 | m9..m16 | m1..m8",
                "m8/4 | Normal | SOFT | m10/5 | 4>5 | m11..m18 | m1..m10",
                "m10/5 | Normal | SOFT | m12/6 | 5>6 | m13..m20 | m1..m12",
            ],
        ),
        (
            "first-answer-behind-a-start-refused",
            vec![
                APPLIES, APPLIES, APPLIES, ANEW_LOSES, ANEW, APPLIES, APPLIES,
            ],
            &[
                BEGINS[0],
                BEGINS[1],
                BEGINS[2],
                "null | StaleSlice { cut: 3 } | SOFT+ | m4/2 | 2>2 | m5..m14 | m1..m4",
                "null | StaleSlice { cut: 3 } | SOFT+ | m4/2 | 2>2 | m5..m16 | m1..m4",
                "m4/2 | Normal | SOFT | m10/5 | 2>5 | m11..m18 | m1..m10",
                "m10/5 | Normal | SOFT | m12/6 | 5>6 | m13..m20 | m1..m12",
            ],
        ),
    ]
}

/// Every road against its stored rows. The rows of the ordinary road are those of the build ahead
/// of the hold, so a consumer that applies every answer is answered as before. A road that fails
/// does not stop the ones behind it, so one run tells the whole table.
#[tokio::test(flavor = "current_thread")]
async fn no_pass_folds_behind_a_boundary_that_its_request_did_not_declare() {
    let mut failures = Vec::new();
    for (name, steps, expected) in roads() {
        let rows = road(name, &steps).await;
        let lines: Vec<String> = rows.iter().map(Row::line).collect();
        if lines != expected {
            failures.push(format!("{name}:\n  {}", lines.join("\n  ")));
        }
        let unconfirmed = rows.iter().filter(|row| row.advanced_unconfirmed()).count();
        if unconfirmed != 0 {
            failures.push(format!("{name}: {unconfirmed} passes advanced unconfirmed"));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// The segment with `sequence` as the stand-in summarizer publishes it: over two messages, and named by them.
fn fold(sequence: i64) -> StoredHistorySegment {
    let (start, end) = (2 * sequence - 1, 2 * sequence);
    let words = format!("summary of m{start}..m{end}, made of the first text");
    StoredHistorySegment {
        content: words.clone(),
        p1: Some(words),
        ..segment(sequence, start, end)
    }
}

/// The request of a consumer whose array is m1..m`last`, with `edited` under another text: it declares `boundary`,
/// and its window begins at that one's message.
fn declaring(last: u32, boundary: Value, edited: Option<u32>) -> Value {
    let host = mids(1..=last);
    let begins = boundary["mid"].as_str();
    let from = begins.map_or(0, |mid| host.iter().position(|name| name == mid).unwrap());
    body_of(&host, from, boundary, edited)
}

fn sequences(store: &MemoryStore) -> Vec<i64> {
    let stored = store.load_history_segments(session()).unwrap();
    stored.iter().map(|row| row.sequence).collect()
}

/// The rendered sequence, the stored ones, and the revert epoch.
fn state(store: &MemoryStore) -> (i64, Vec<i64>, u64) {
    let meta = store.load(session()).unwrap().meta;
    let rendered = meta.rendered_history_segment_seq();
    (rendered, sequences(store), meta.revert_epoch)
}

/// The first page of `transform.boundary`.
async fn first_page(handler: &Handler) -> Value {
    let walk = json!({ "method": "transform.boundary", "session_id": session() });
    let PreparedOutcome::Response(bytes) = handler.dispatch_value(test_route(7), walk).await else {
        panic!("a walk is answered with a page");
    };
    serde_json::from_slice(&bytes).unwrap()
}

/// The anchors that `transform.boundary` lists, the newest first.
async fn walked(handler: &Handler) -> Vec<Value> {
    first_page(handler).await["anchors"]
        .as_array()
        .unwrap()
        .clone()
}

/// `transform.applied` of a consumer that has applied the answer which named `boundary`: whether the daemon
/// recorded it.
async fn confirm(handler: &Handler, boundary: &Value) -> bool {
    let applied = json!({
        "method": "transform.applied", "session_id": session(), "boundary": boundary,
    });
    let told = handler.dispatch_value(test_route(7), applied).await;
    let PreparedOutcome::Response(bytes) = told else {
        panic!("an applied answer is told to a daemon that says whether it recorded it");
    };
    let answer: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(answer.as_object().unwrap().len(), 1, "{answer}");
    answer["recorded"].as_bool().unwrap()
}

/// A session of m1..m`last` behind a lost answer: S1 over m1..m2 is in use, since a request has declared it. S2 over
/// m3..m4 is rendered by the answer to that request, which its consumer did not apply, and S3 over m5..m6 is stored
/// behind it.
async fn behind_a_lost_answer(
    id: &'static str,
    last: u32,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    let (handler, store, dir) = handler_for(id);
    store
        .replace_history_segments(session(), &[fold(1)])
        .unwrap();
    let first = call(&handler, declaring(last, Value::Null, None)).await;
    assert_eq!(short(&first["boundary"]), "m2/1", "{first}");
    store
        .append_history_segments(session(), &[fold(2)])
        .unwrap();
    let lost = call(&handler, declaring(last, first["boundary"].clone(), None)).await;
    assert_eq!(short(&lost["boundary"]), "m4/2", "{lost}");
    store
        .append_history_segments(session(), &[fold(3)])
        .unwrap();
    assert_eq!(state(&store).0, 2);
    (handler, store, dir)
}

/// The request that declares S1 behind the lost answer that named S2.
fn declares_s1(last: u32) -> Value {
    declaring(last, anchor("m2", 1), None)
}

/// A pass that is held names the rendered segment again, serves the messages behind it, and folds no newer one.
fn assert_held_at_s2(store: &MemoryStore, answer: &Value, last: u32) {
    assert_eq!(short(&answer["boundary"]), "m4/2", "{answer}");
    assert_eq!(served_mids(answer), mids(5..=last), "{answer}");
    assert_eq!(state(store), (2, vec![1, 2, 3], 0), "{answer}");
}

/// The segment that is in use, by the session's record: its sequence and the number of its end message.
fn in_use(store: &MemoryStore) -> Option<(i64, i64)> {
    let declared = store.load(session()).unwrap().meta.declared_boundary;
    declared.expect("a pass has written the record").segment
}

/// The anchors of the first page, the newest first, each with `?` behind it where it is not in use.
async fn marked(handler: &Handler) -> Vec<String> {
    let mark = |anchor: &Value| match anchor.get("in_use") {
        None => short(anchor),
        Some(is) => {
            assert_eq!(*is, json!(false), "{anchor}");
            format!("{}?", short(anchor))
        }
    };
    walked(handler).await.iter().map(mark).collect()
}

/// A `HARD` that another cause owes runs during a hold and commits: its fence is the store's newest sequence, and
/// what it renders ends at the segment that it may name. A fence at the held sequence would refuse every retry.
#[tokio::test(flavor = "current_thread")]
async fn a_hard_that_another_cause_owes_is_served_during_a_hold() {
    let (handler, store, _dir) = behind_a_lost_answer("hold-hard", 8).await;
    let other_config = |mut request: Value| {
        request["render_config"] = json!("cfg1");
        request
    };
    let held = call(&handler, other_config(declares_s1(8))).await;
    assert_eq!(held["status"], "ok", "{held}");
    assert_eq!(
        (&held["action"], &held["committed"]),
        (&json!("HARD"), &json!(true)),
        "{held}"
    );
    assert_held_at_s2(&store, &held, 8);
    let render_config = store.load(session()).unwrap().meta.last_render_config;
    assert!(render_config.starts_with("cfg1"), "{render_config}");
    let confirmed = call(&handler, other_config(declaring(8, anchor("m4", 2), None))).await;
    assert_eq!(short(&confirmed["boundary"]), "m6/3", "{confirmed}");
    assert_eq!(served_mids(&confirmed), mids(7..=8));
}

/// A pass whose window is at the cap, or that a suffix follows, folds what is published, whatever the pressure and
/// whatever its request declares: its answer names the newest segment and is whole from the declared boundary on.
/// What is in use moves only with a confirmation, so behind such an answer the record stands where it stood, and
/// the same request can be sent again.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_at_the_window_cap_folds_what_is_published_and_leaves_what_is_in_use() {
    let cap = crate::history_summarizer_archive::WINDOW_CAP_BLOCKS as u32 + 100;
    for (id, last, suffix_follows) in [("cap", cap, false), ("suffix", 8, true)] {
        let (handler, store, _dir) = behind_a_lost_answer(id, last).await;
        let with_suffix = |mut request: Value| {
            request["suffix_follows"] = json!(suffix_follows);
            request
        };
        for _ in 0..2 {
            let folded = call(&handler, with_suffix(declares_s1(last))).await;
            assert_eq!(short(&folded["boundary"]), "m6/3", "{id}: {folded}");
            assert_eq!(served_mids(&folded), mids(7..=last), "{id}");
            let covered = covered_by(&folded["messages"].to_string());
            assert_eq!(covered, [1, 2, 3, 4, 5, 6], "{id}");
            assert_eq!(state(&store), (3, vec![1, 2, 3], 0), "{id}");
            assert_eq!(in_use(&store), Some((1, 2)), "{id}");
            assert_eq!(marked(&handler).await, ["m6/3?", "m4/2?", "m2/1"], "{id}");
        }
        // The consumer that applied the answer which named the second segment, and whose word of it was lost,
        // declares that segment: the declaration is its confirmation, though a newer segment is rendered by now.
        let older = call(&handler, declaring(last, anchor("m4", 2), None)).await;
        assert_eq!(short(&older["boundary"]), "m6/3", "{id}: {older}");
        assert_eq!(in_use(&store), Some((2, 4)), "{id}");
        assert_eq!(marked(&handler).await, ["m6/3?", "m4/2", "m2/1"], "{id}");
        let confirmed = call(
            &handler,
            with_suffix(declaring(last, anchor("m6", 3), None)),
        )
        .await;
        assert_eq!(short(&confirmed["boundary"]), "m6/3", "{id}: {confirmed}");
        assert_eq!(marked(&handler).await, ["m6/3", "m4/2", "m2/1"], "{id}");
    }
}

/// A hold has no end. However often a consumer declares the older segment, each pass is cut at the rendered one and
/// names it again, folds nothing newer, removes nothing and writes nothing, also where a message that the rendered
/// segment covers has left the array. The request that declares the rendered segment folds what is stored.
#[tokio::test(flavor = "current_thread")]
async fn a_hold_has_no_end() {
    let (handler, store, _dir) = behind_a_lost_answer("hold-no-end", 8).await;
    let without_m3: Vec<String> = [2, 4, 5, 6, 7, 8].map(|n| format!("m{n}")).to_vec();
    let written = durable(&store);
    for pass in 0..6 {
        let request = match pass % 2 {
            0 => declares_s1(8),
            _ => body_of(&without_m3, 0, anchor("m2", 1), None),
        };
        let held = call(&handler, request).await;
        assert_held_at_s2(&store, &held, 8);
        assert_eq!(covered_by(&held["messages"].to_string()), [1, 2, 3, 4]);
        assert_eq!(durable(&store), written, "{pass}");
    }
    assert_eq!(marked(&handler).await, ["m4/2?", "m2/1"]);
    let confirmed = call(&handler, declaring(8, anchor("m4", 2), None)).await;
    assert_eq!(short(&confirmed["boundary"]), "m6/3", "{confirmed}");
    assert_eq!(served_mids(&confirmed), mids(7..=8));
    assert_eq!(state(&store), (3, vec![1, 2, 3], 0));
    assert_eq!(marked(&handler).await, ["m6/3?", "m4/2", "m2/1"]);
}

/// A hold is decided by the request and the rendered segment alone, so a daemon that starts anew during one goes on
/// where the one before it stopped.
#[tokio::test(flavor = "current_thread")]
async fn a_hold_goes_on_behind_a_restart_of_the_daemon() {
    let (handler, store, dir) = behind_a_lost_answer("hold-restart", 8).await;
    let held = call(&handler, declares_s1(8)).await;
    assert_held_at_s2(&store, &held, 8);
    drop(handler);
    drop(store);
    let (handler, store) = reopened(&dir).await;
    let held = call(&handler, declares_s1(8)).await;
    assert_held_at_s2(&store, &held, 8);
    assert_eq!(marked(&handler).await, ["m4/2?", "m2/1"]);
}

/// A subagent's session renders no segment, so its requests declare `null` and there is nothing to hold: each is
/// answered with its whole window, the fourth as the first, and its row gets no record of a declared segment.
#[tokio::test(flavor = "current_thread")]
async fn a_session_of_a_subagent_has_nothing_to_hold() {
    let (handler, store, _dir) = handler_for("hold-subagent");
    store
        .replace_history_segments(session(), &[fold(1), fold(2)])
        .unwrap();
    for pass in 1..=4 {
        let mut request = declaring(8, Value::Null, None);
        request["is_subagent"] = json!(true);
        let answer = call(&handler, request).await;
        assert_eq!(short(&answer["boundary"]), "null", "{pass}: {answer}");
        assert_eq!(served_mids(&answer), mids(1..=8), "{pass}");
        let meta = store.load(session()).unwrap().meta;
        assert_eq!(meta.declared_boundary, None, "{pass}");
        assert_eq!(state(&store), (0, vec![1, 2], 0), "{pass}");
    }
}

/// A real segment can have the sequence 0. A pass that is held at it renders it: no segment is another bound than
/// the segment 0.
#[tokio::test(flavor = "current_thread")]
async fn a_hold_at_the_segment_zero_renders_it() {
    let (handler, store, _dir) = handler_for("hold-zero");
    let zero = |sequence: i64| StoredHistorySegment {
        sequence,
        ..fold(sequence + 1)
    };
    store
        .replace_history_segments(session(), &[zero(0)])
        .unwrap();
    let first = call(&handler, declaring(8, Value::Null, None)).await;
    assert_eq!(short(&first["boundary"]), "m2/0", "{first}");
    store
        .append_history_segments(session(), &[zero(1)])
        .unwrap();
    for _ in 0..3 {
        let held = call(&handler, declaring(8, Value::Null, None)).await;
        assert_eq!(short(&held["boundary"]), "m2/0", "{held}");
        assert_eq!(served_mids(&held), mids(3..=8));
        assert_eq!(covered_by(&held["messages"].to_string()), [1, 2]);
    }
    assert_eq!(sequences(&store), [0, 1]);
    assert_eq!(marked(&handler).await, ["m2/0?"]);
}

/// `transform.boundary` lists every anchor at or below the rendered boundary, and says of each whether it is in
/// use. The first fold of a session comes to a request that declares `null`, so it is listed as not in use behind
/// it. The request that declares the fold writes that down, once: a second one commits nothing. A plugin that
/// starts anew behind it begins at that anchor.
#[tokio::test(flavor = "current_thread")]
async fn the_first_fold_is_in_use_from_the_request_that_declares_it() {
    let (handler, store, _dir) = handler_for("mark-first-fold");
    store
        .replace_history_segments(session(), &[fold(1)])
        .unwrap();
    let first = call(&handler, declaring(8, Value::Null, None)).await;
    assert_eq!(short(&first["boundary"]), "m2/1", "{first}");
    assert_eq!(marked(&handler).await, ["m2/1?"]);
    let host = mids(1..=8);
    let host: Vec<&str> = host.iter().map(String::as_str).collect();
    assert_eq!(discovered(&handler, &host).await, (0, Value::Null));

    let declared = call(&handler, declaring(8, anchor("m2", 1), None)).await;
    assert_eq!(short(&declared["boundary"]), "m2/1", "{declared}");
    assert_eq!(marked(&handler).await, ["m2/1"]);
    let written = durable(&store);
    let again = call(&handler, declaring(8, anchor("m2", 1), None)).await;
    assert_eq!(again["committed"], false, "{again}");
    assert_eq!(durable(&store), written);

    assert_eq!(discovered(&handler, &host).await, (1, anchor("m2", 1)));
    let anew = plugin_pass(&handler, &host).await;
    assert_eq!(short(&anew["boundary"]), "m2/1", "{anew}");
    assert_eq!(served_mids(&anew), mids(3..=8));
}

/// An edit under a rendered segment is not seen, as before: the request that declares the older segment shows the
/// message with its new text, and the pass is cut at the rendered segment and removes nothing. An edit under a
/// segment that no answer has rendered takes that one, as before.
#[tokio::test(flavor = "current_thread")]
async fn an_edit_under_a_rendered_segment_removes_nothing() {
    let (handler, store, _dir) = behind_a_lost_answer("edit-rendered", 8).await;
    let held = call(&handler, declaring(8, anchor("m2", 1), Some(3))).await;
    assert_held_at_s2(&store, &held, 8);
    assert_eq!(covered_by(&held["messages"].to_string()), [1, 2, 3, 4]);
    assert!(!held["messages"].to_string().contains("EDITED text"));

    let unrendered = call(&handler, declaring(8, anchor("m2", 1), Some(5))).await;
    assert_eq!(short(&unrendered["boundary"]), "m4/2", "{unrendered}");
    assert_eq!(served_mids(&unrendered), mids(5..=8));
    assert!(
        unrendered["messages"]
            .to_string()
            .contains("EDITED text of m5")
    );
    assert_eq!(state(&store), (2, vec![1, 2], 1));
}

/// The record of the segment in use names it by its sequence, its end message and the revert epoch. A removal lowers
/// it to what stays, so a segment that is published anew under a removed one's sequence is not in use before a
/// request declares it, and behind a reset the record is that of a session in which none is in use.
#[tokio::test(flavor = "current_thread")]
async fn the_record_of_the_segment_in_use_follows_a_removal_and_a_reset() {
    let (handler, store, _dir) = behind_a_lost_answer("mark-removal", 8).await;
    assert!(confirm(&handler, &anchor("m4", 2)).await);
    assert_eq!(in_use(&store), Some((2, 4)));
    assert_eq!(marked(&handler).await, ["m4/2", "m2/1"]);

    // A message has come in ahead of the end of the second segment, so that one and the third go.
    let host = ["m2", "m3", "put-in", "m4", "m5", "m6", "m7", "m8"];
    let host: Vec<String> = host.map(String::from).to_vec();
    let reverted = call(&handler, body_of(&host, 0, anchor("m2", 1), None)).await;
    assert_eq!(short(&reverted["boundary"]), "m2/1", "{reverted}");
    assert_eq!(state(&store), (1, vec![1], 1));
    assert_eq!(in_use(&store), Some((1, 2)));
    assert_eq!(marked(&handler).await, ["m2/1"]);

    // Another one is published under the second one's sequence and rendered by an answer that nobody confirms.
    let again = StoredHistorySegment {
        end_message_id: "put-in#0".to_string(),
        ..fold(2)
    };
    store.append_history_segments(session(), &[again]).unwrap();
    let lost = call(&handler, body_of(&host, 0, anchor("m2", 1), None)).await;
    assert_eq!(short(&lost["boundary"]), "put-in/2", "{lost}");
    assert_eq!(marked(&handler).await, ["put-in/2?", "m2/1"]);
    let declared = store.load(session()).unwrap().meta.declared_boundary;
    let declared = declared.map(|declared| (declared.revert_epoch, declared.segment));
    assert_eq!(declared, Some((1, Some((1, 2)))));

    // A window that holds none of the folded messages resets the session. Its pass writes the record of a session
    // in which no segment is in use.
    let reset = call(&handler, body(&["n1", "n2"], Value::Null)).await;
    assert_eq!(short(&reset["boundary"]), "null", "{reset}");
    assert!(sequences(&store).is_empty());
    assert!(marked(&handler).await.is_empty());
    let declared = store.load(session()).unwrap().meta.declared_boundary;
    let declared = declared.map(|declared| (declared.revert_epoch, declared.segment));
    assert_eq!(declared, Some((2, None)));
}

/// A pass that is held reads the folds up to its bound. What it read is no index of the session's legacy rows: one
/// that stands behind the bound is missing from no index that the session stores, and the pass that folds it tells
/// its text.
#[tokio::test(flavor = "current_thread")]
async fn a_held_fold_leaves_no_index_without_a_legacy_row_behind_its_bound() {
    let (handler, store, _dir) = handler_for("hold-legacy");
    let other_config = |mut request: Value| {
        request["render_config"] = json!("cfg1");
        request
    };
    store
        .replace_history_segments(session(), &[fold(1)])
        .unwrap();
    let first = call(&handler, declaring(8, Value::Null, None)).await;
    assert_eq!(short(&first["boundary"]), "m2/1", "{first}");
    store
        .append_history_segments(session(), &[fold(2)])
        .unwrap();
    let lost = call(&handler, declares_s1(8)).await;
    assert_eq!(short(&lost["boundary"]), "m4/2", "{lost}");
    let legacy = StoredHistorySegment {
        legacy: 1,
        p1: None,
        ..fold(3)
    };
    store.append_history_segments(session(), &[legacy]).unwrap();
    // The writer of a legacy row clears the index of them, which this test's writer leaves to its caller.
    let mut loaded = store.load(session()).unwrap();
    loaded.meta.legacy_history_segment_seqs = None;
    let version = loaded.row_version;
    store
        .commit(session(), version, &loaded.core, &loaded.meta)
        .unwrap();

    let held = call(&handler, other_config(declares_s1(8))).await;
    assert_eq!(held["action"], "HARD", "{held}");
    assert_eq!(short(&held["boundary"]), "m4/2", "{held}");
    let index = || {
        store
            .load(session())
            .unwrap()
            .meta
            .legacy_history_segment_seqs
    };
    let names_it = index().is_none_or(|rows| rows.contains(&3));
    assert!(names_it, "{:?}", index());
    let confirmed = call(&handler, other_config(declaring(8, anchor("m4", 2), None))).await;
    assert_eq!(short(&confirmed["boundary"]), "m6/3", "{confirmed}");
    assert_eq!(
        covered_by(&confirmed["messages"].to_string()),
        [1, 2, 3, 4, 5, 6]
    );
    assert!(index().is_none_or(|rows| rows.contains(&3)));
}

/// A window whose part ahead of the rendered segment's end does not project, here by a tool's result with no call, is
/// cut there unread, so each pass of a hold serves it.
#[tokio::test(flavor = "current_thread")]
async fn each_pass_of_a_hold_serves_a_window_whose_hidden_part_does_not_project() {
    let (handler, store, _dir) = behind_a_lost_answer("hold-no-projection", 8).await;
    let orphaned = || {
        let mut request = declaring(8, anchor("m2", 1), None);
        let result = json!({ "kind": {
            "type": "tool_result", "id": "call-gone", "tool_name": "read",
            "output": { "kind": { "type": "json", "value": { "ok": true } } },
        } });
        let content = &mut request["messages"][1]["ck"]["content"];
        content.as_array_mut().unwrap().push(result);
        request
    };
    for _ in 0..3 {
        let held = call(&handler, orphaned()).await;
        assert_eq!(held["status"], "ok", "{held}");
        assert_held_at_s2(&store, &held, 8);
    }
}

/// A process of its own for the request: it walks `transform.boundary`, declares the newest anchor in use that it
/// is given, applies the answer and tells the daemon so.
const PROCESS: Step = Step {
    declares: Declares::Listed,
    confirms: true,
    ..APPLIES
};

/// A consumer that starts a process for each request, over five new segments, under the serializer of each plugin.
/// Every answer that it applied is in use for the next process: no pass is held, and each window begins at the
/// newest rendered segment. Its rows are those of the consumer that keeps its answers.
#[tokio::test(flavor = "current_thread")]
async fn a_process_for_each_request_begins_at_the_newest_rendered_segment() {
    let (_, _, keeps_its_answers) = roads().swap_remove(0);
    for profile in ["pi", "opencode-aisdk"] {
        let name = format!("a-process-a-request-{profile}");
        let rows = road_of(&name, &[PROCESS; 7], profile).await;
        let lines: Vec<String> = rows.iter().map(Row::line).collect();
        assert_eq!(lines, keeps_its_answers, "{profile}");
    }
}

/// `transform.applied` for the rendered segment: it is in use at once, so the next walk gives it as one to begin
/// at. Nothing that is stored or rendered changes, and the same word once more writes nothing.
#[tokio::test(flavor = "current_thread")]
async fn an_applied_answer_is_in_use_at_once() {
    let (handler, store, _dir) = behind_a_lost_answer("applied-in-use", 8).await;
    let held = call(&handler, declares_s1(8)).await;
    assert_held_at_s2(&store, &held, 8);
    assert_eq!(marked(&handler).await, ["m4/2?", "m2/1"]);
    assert_eq!(in_use(&store), Some((1, 2)));

    assert!(confirm(&handler, &held["boundary"]).await);
    assert_eq!(marked(&handler).await, ["m4/2", "m2/1"]);
    assert_eq!(in_use(&store), Some((2, 4)));
    assert_eq!(state(&store), (2, vec![1, 2, 3], 0));
    let written = durable(&store);
    assert!(confirm(&handler, &held["boundary"]).await);
    assert_eq!(durable(&store), written);
}

/// A pair that no applied answer can have named changes nothing: a stored segment behind the rendered one, a
/// sequence under another segment's message, and a pair of no segment. A segment that is in use is answered as
/// recorded, and nothing is written for it.
#[tokio::test(flavor = "current_thread")]
async fn a_pair_that_is_neither_rendered_nor_in_use_is_not_recorded() {
    let (handler, store, _dir) = behind_a_lost_answer("applied-other", 8).await;
    let written = durable(&store);
    for (mid, sequence) in [("m6", 3), ("m4", 1), ("m2", 2), ("m9", 9)] {
        assert!(!confirm(&handler, &anchor(mid, sequence)).await, "{mid}");
        assert_eq!(durable(&store), written, "{mid}");
    }
    assert!(confirm(&handler, &anchor("m2", 1)).await);
    assert_eq!(durable(&store), written);
    assert_eq!(marked(&handler).await, ["m4/2?", "m2/1"]);
}

/// A body of `transform.applied` that is not a session and one pair of an anchor's form is refused as a body of
/// `transform.boundary` is, and changes nothing.
#[tokio::test(flavor = "current_thread")]
async fn an_applied_body_without_a_pair_of_an_anchors_form_is_refused() {
    let (handler, store, _dir) = behind_a_lost_answer("applied-body", 8).await;
    let written = durable(&store);
    let of = |boundary: Value| json!({ "method": "transform.applied", "session_id": session(), "boundary": boundary });
    let mut without = of(Value::Null);
    without.as_object_mut().unwrap().remove("boundary");
    let mut with_more = of(anchor("m4", 2));
    with_more["before_sequence"] = json!(3);
    let mut three = anchor("m4", 2);
    three["v"] = json!(1);
    let bodies = [
        without,
        with_more,
        of(Value::Null),
        of(three),
        of(json!({ "mid": "m4" })),
        of(json!({ "mid": "m4#0", "sequence": 2 })),
        of(json!({ "mid": "", "sequence": 2 })),
        of(json!({ "mid": "m4", "sequence": 2.5 })),
        of(json!({ "mid": "m4", "sequence": "2" })),
        of(json!({ "mid": "m4", "sequence": 9_007_199_254_740_992_i64 })),
    ];
    for body in bodies {
        let refused = handler.dispatch_value(test_route(7), body.clone()).await;
        let PreparedOutcome::Error { code, .. } = refused else {
            panic!("{body} is answered");
        };
        assert_eq!(code, "invalid_params", "{body}");
    }
    assert_eq!(durable(&store), written);
}

/// The first answer that names a segment, to a consumer that cuts its own history at a boundary once the daemon has
/// confirmed it, as Pi does, and whose process ends behind that answer. Where the daemon was told of the applied
/// answer, the next process is given the segment's anchor as one in use and finds it in what the cut kept. Where
/// that word was lost, the consumer has cut nothing: the next process is given no anchor in use and sends its whole
/// array, and its pass holds the segment for it. On neither way a stored segment goes or the epoch moves.
#[tokio::test(flavor = "current_thread")]
async fn the_first_segment_stays_whether_its_confirmation_arrives_or_is_lost() {
    for (id, arrives) in [("first-confirmed", true), ("first-unconfirmed", false)] {
        let (handler, store, _dir) = handler_for(id);
        store
            .replace_history_segments(session(), &[fold(1)])
            .unwrap();
        let first = call(&handler, declaring(8, Value::Null, None)).await;
        assert_eq!(short(&first["boundary"]), "m2/1", "{first}");
        if arrives {
            assert!(confirm(&handler, &first["boundary"]).await);
        }
        let given = if arrives { "m2/1" } else { "m2/1?" };
        assert_eq!(marked(&handler).await, [given]);
        let host = mids(1..=8);
        let host: Vec<&str> = host.iter().map(String::as_str).collect();
        let next = plugin_pass(&handler, &host).await;
        assert_eq!(short(&next["boundary"]), "m2/1", "{next}");
        assert_eq!(served_mids(&next), mids(3..=8));
        assert_eq!(covered_by(&next["messages"].to_string()), [1, 2]);
        assert_eq!(state(&store), (1, vec![1], 0));
        // The answer of the pass that held the segment is applied and told in its turn.
        assert!(confirm(&handler, &next["boundary"]).await);
        assert_eq!(marked(&handler).await, ["m2/1"]);
        assert_eq!(in_use(&store), Some((1, 2)));
    }
}

/// An answer is lost and its consumer's process ends. Ahead of the end of the segment that the answer named, a
/// message is put in, with or without another text for a message beside it. The next process begins at the anchor
/// in use, so its window shows what came in: the segments that were made without it go, and the answer serves each
/// of the texts once.
#[tokio::test(flavor = "current_thread")]
async fn a_new_process_behind_a_lost_answer_is_served_what_came_in_ahead_of_its_end() {
    for (id, edited) in [("lost-edit-and-insert", Some(3)), ("lost-insert", None)] {
        let (handler, store, _dir) = behind_a_lost_answer(id, 8).await;
        assert_eq!(marked(&handler).await, ["m4/2?", "m2/1"]);
        let host = ["m2", "m3", "put-in", "m4", "m5", "m6", "m7", "m8"];
        let host: Vec<String> = host.map(String::from).to_vec();
        let answer = call(&handler, body_of(&host, 0, anchor("m2", 1), edited)).await;
        assert_eq!(answer["status"], "ok", "{id}: {answer}");
        assert_eq!(short(&answer["boundary"]), "m2/1", "{id}: {answer}");
        assert_eq!(served_mids(&answer), host[1..], "{id}: {answer}");
        let text = answer["messages"].to_string();
        let third = edited.map_or("text of m3", |_| "EDITED text of m3");
        for new in [third, "text of put-in"] {
            assert_eq!(text.matches(new).count(), 1, "{id}, {new}: {answer}");
        }
        assert_eq!(state(&store), (1, vec![1], 1), "{id}");
    }
}

/// The answer that named the first segment is lost, and the consumer's array from its first message on fits no
/// request. The page lists the segment as not in use, and in this one case the consumer begins there: its request
/// declares the segment, which confirms it, so the pass is one of an ordinary request and the segment is in use.
#[tokio::test(flavor = "current_thread")]
async fn a_consumer_whose_array_fits_no_request_begins_at_a_segment_that_is_not_in_use() {
    let (handler, store, _dir) = handler_for("not-in-use");
    store
        .replace_history_segments(session(), &[fold(1)])
        .unwrap();
    let lost = call(&handler, declaring(8, Value::Null, None)).await;
    assert_eq!(short(&lost["boundary"]), "m2/1", "{lost}");
    store
        .append_history_segments(session(), &[fold(2)])
        .unwrap();
    let page = first_page(&handler).await;
    let unused = json!({ "mid": "m2", "sequence": 1, "in_use": false });
    assert_eq!(page, json!({ "anchors": [unused] }));

    let begun = call(&handler, declaring(8, anchor("m2", 1), None)).await;
    assert_eq!(begun["action"], "SOFT", "{begun}");
    assert_eq!(short(&begun["boundary"]), "m4/2", "{begun}");
    assert_eq!(served_mids(&begun), mids(5..=8));
    assert_eq!(state(&store), (2, vec![1, 2], 0));
    assert_eq!(marked(&handler).await, ["m4/2?", "m2/1"]);
}

/// An end id without an index, or with one that is no number of the host's, is no anchor. The page leaves such a row
/// out, and a word that an answer which named it was applied is not recorded, also where the row stands below the
/// segment in use.
#[tokio::test(flavor = "current_thread")]
async fn a_row_whose_end_id_has_no_index_is_confirmed_by_no_word() {
    for (id, end) in [
        ("applied-no-index", "m2#"),
        ("applied-long-index", "m2#18446744073709551616"),
    ] {
        let (handler, store, _dir) = handler_for(id);
        let without_index = StoredHistorySegment {
            end_message_id: end.to_string(),
            ..fold(1)
        };
        store
            .replace_history_segments(session(), &[without_index, fold(2)])
            .unwrap();
        let first = call(&handler, declaring(8, Value::Null, None)).await;
        assert_eq!(short(&first["boundary"]), "m4/2", "{first}");
        call(&handler, declaring(8, anchor("m4", 2), None)).await;
        assert_eq!(marked(&handler).await, ["m4/2"], "{end}");
        let written = durable(&store);
        assert!(!confirm(&handler, &anchor("m2", 1)).await, "{end}");
        assert_eq!(durable(&store), written);
    }
}

/// The word is written inside one transaction with a look at the store's count of first marks, as it stood ahead of
/// the question whether the route may ask about the session. Where the count has moved, a session of this name can
/// be another one by now, and nothing is written.
#[tokio::test(flavor = "current_thread")]
async fn a_word_behind_a_moved_count_of_first_marks_writes_nothing() {
    let (_handler, store, _dir) = behind_a_lost_answer("applied-marks", 8).await;
    let written = durable(&store);
    let asked = store.first_marks();
    let word = |asked| store.confirm_applied_boundary(session(), "m4", 2, Some(asked));
    assert_eq!(word(asked + 1).unwrap(), None);
    assert_eq!(durable(&store), written);
    assert_eq!(word(asked).unwrap(), Some(true));
    assert_eq!(in_use(&store), Some((2, 4)));
}

/// The word is no pass: what the last pass found of a divergence stands behind it, as the session's status tells
/// it. Rejects a confirmation that is written as a pass without a divergence is.
#[tokio::test(flavor = "current_thread")]
async fn a_word_leaves_the_divergence_that_the_last_pass_found() {
    let (handler, store, _dir) = behind_a_lost_answer("applied-divergence", 8).await;
    let found = || store.load_pass_trace(session()).unwrap().unwrap();
    let ahead = found().first_divergence;
    assert!(ahead.is_some(), "the pass that folded found a divergence");
    assert!(confirm(&handler, &anchor("m4", 2)).await);
    assert_eq!(in_use(&store), Some((2, 4)));
    assert_eq!(found().first_divergence, ahead);
}
