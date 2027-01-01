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
//! A segment is in use once a request has declared it. So no pass moves the rendered boundary on
//! behind a request that did not declare it, and on every road each message of the host array stands
//! in each answer, served or under a summary.

use super::*;

/// What a consumer declares in a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Declares {
    /// The boundary of the last answer that it applied, and `null` before one.
    Applied,
    /// `null` with the whole array: a consumer that starts anew and holds no answer.
    Nothing,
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
    /// The message that has another text under its id behind this step's answer.
    edits: Option<u32>,
}

const APPLIES: Step = Step {
    declares: Declares::Applied,
    applies: true,
    grows: true,
    edits: None,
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

const fn loses_then_edits(message: u32) -> Step {
    Step {
        edits: Some(message),
        ..LOSES
    }
}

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
    /// The messages that the summaries of the answer cover, and whether a summary among them was
    /// made of an edited text.
    covered: Vec<u32>,
    holds_edited_text: bool,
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
/// where the host holds them. Its summary names them and the text that it was made of.
fn publish_next(store: &MemoryStore, host_len: usize, edited: Option<u32>) {
    let stored = store.load_history_segments(session()).unwrap();
    let (sequence, end) = stored
        .last()
        .map_or((0, 0), |newest| (newest.sequence, newest.end_message));
    if (end + 2) as usize > host_len {
        return;
    }
    let mut next = segment(sequence + 1, end + 1, end + 2);
    let is_of_edit = edited.is_some_and(|edited| (end + 1..=end + 2).contains(&i64::from(edited)));
    let made_of = if is_of_edit { "EDITED" } else { "first" };
    let words = format!(
        "summary of m{}..m{}, made of the {made_of} text",
        end + 1,
        end + 2
    );
    next.content = words.clone();
    next.p1 = Some(words);
    store.append_history_segments(session(), &[next]).unwrap();
}

/// The messages that the summaries in `answer` cover, each once, and whether one of the summaries
/// was made of an edited text.
fn covered_by(answer: &str) -> (Vec<u32>, bool) {
    let mut covered = std::collections::BTreeSet::new();
    let mut is_of_edit = false;
    for (at, _) in answer.match_indices("summary of m") {
        let words = &answer[at + "summary of m".len()..];
        let number = |text: &str| -> u32 {
            let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().unwrap()
        };
        let (first, rest) = words.split_once("..m").unwrap();
        covered.extend(number(first)..=number(rest));
        is_of_edit |= rest
            .split_once(", made of the ")
            .unwrap()
            .1
            .starts_with("EDITED");
    }
    (covered.into_iter().collect(), is_of_edit)
}

/// Runs `steps` as one session and returns its rows. Each answer is `ok`, and each message of the
/// host array stands in it once: served, or under a summary.
async fn road(name: &str, steps: &[Step]) -> Vec<Row> {
    let session: &'static str = Box::leak(format!("road-{name}").into_boxed_str());
    let (handler, store, _dir) = handler_for(session);
    let mut rows = Vec::new();
    let mut applied = Value::Null;
    let mut host: Vec<String> = mids(1..=6);
    let mut edited = None;
    for step in steps {
        if step.grows {
            let next = host.len() as u32 + 1;
            host.extend(mids(next..=next + 1));
        }
        let boundary = match step.declares {
            Declares::Applied => applied.clone(),
            Declares::Nothing => Value::Null,
        };
        let from = boundary["mid"]
            .as_str()
            .map_or(0, |mid| host.iter().position(|name| name == mid).unwrap());
        let request = body_of(&host, from, boundary.clone(), edited);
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
        }
        let text = answer["messages"].to_string();
        let served: Vec<u32> = served_mids(&answer)
            .iter()
            .map(|mid| mid[1..].parse().unwrap())
            .collect();
        let (covered, is_of_edit) = covered_by(&text);
        let mut all: Vec<u32> = covered.iter().chain(&served).copied().collect();
        all.sort_unstable();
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
            holds_edited_text: is_of_edit || text.contains("EDITED text"),
        });
        edited = edited.or(step.edits);
        if step.grows {
            publish_next(&store, host.len(), edited);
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
        // A consumer that never declares: a fold, two holds and the whole array, at every fourth pass behind the
        // first fold, and the fold of all that is stored behind it.
        (
            "applies-none-sends-null",
            vec![ANEW_LOSES; 10],
            &[
                BEGINS[0],
                BEGINS[1],
                "null | StaleSlice { cut: 1 } | SOFT+ | m2/1 | 1>1 | m3..m12 | m1..m2",
                "null | StaleSlice { cut: 1 } | SOFT+ | m2/1 | 1>1 | m3..m14 | m1..m2",
                "null | StaleSlice { cut: 1 } | HARD | null | 1>0 | m1..m16 | -",
                "null | FirstPass | HARD | m10/5 | 0>5 | m11..m18 | m1..m10",
                "null | StaleSlice { cut: 9 } | SOFT+ | m10/5 | 5>5 | m11..m20 | m1..m10",
                "null | StaleSlice { cut: 9 } | SOFT+ | m10/5 | 5>5 | m11..m22 | m1..m10",
                "null | StaleSlice { cut: 9 } | HARD | null | 5>0 | m1..m24 | -",
                "null | FirstPass | HARD | m18/9 | 0>9 | m19..m26 | m1..m18",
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
        // The third held pass ends the hold: from the declared boundary on, with no row removed.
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
                "m4/2 | StaleSlice { cut: 2 } | HARD | m4/2 | 3>2 | m5..m20 | m1..m4",
                "m4/2 | Normal | SOFT | m14/7 | 2>7 | m15..m22 | m1..m14",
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
        // The summary of m5 and m6 goes with its lost answer, and the next one is made of the new text.
        (
            "edited-behind-a-lost-answer",
            vec![
                APPLIES,
                APPLIES,
                APPLIES,
                loses_then_edits(6),
                APPLIES,
                APPLIES,
                APPLIES,
            ],
            EDITED_BEHIND_A_LOST_ANSWER,
        ),
        (
            "edited-ahead-of-the-end-behind-a-lost-answer",
            vec![
                APPLIES,
                APPLIES,
                APPLIES,
                loses_then_edits(5),
                APPLIES,
                APPLIES,
                APPLIES,
            ],
            EDITED_BEHIND_A_LOST_ANSWER,
        ),
        // Behind `null` the first fold goes, and the request is served from its first message.
        (
            "edited-behind-a-lost-answer-to-null",
            vec![
                APPLIES,
                loses_then_edits(2),
                APPLIES,
                APPLIES,
                APPLIES,
                APPLIES,
                APPLIES,
            ],
            &[
                BEGINS[0],
                BEGINS[1],
                "null | StaleSlice { cut: 1 } | HARD | null | 1>0 | m1..m12 | -",
                "null | FirstPass | HARD | m2/1 | 0>1 | m3..m14 | m1..m2",
                "m2/1 | Normal | SOFT | m4/2 | 1>2 | m5..m16 | m1..m4",
                "m4/2 | Normal | SOFT | m6/3 | 2>3 | m7..m18 | m1..m6",
                "m6/3 | Normal | SOFT | m8/4 | 3>4 | m9..m20 | m1..m8",
            ],
        ),
    ]
}

const EDITED_BEHIND_A_LOST_ANSWER: &[&str] = &[
    BEGINS[0],
    BEGINS[1],
    BEGINS[2],
    BEGINS[3],
    "m4/2 | StaleSlice { cut: 2 } | HARD | m4/2 | 3>2 | m5..m16 | m1..m4",
    "m4/2 | Normal | SOFT | m6/3 | 2>3 | m7..m18 | m1..m6",
    "m6/3 | Normal | SOFT | m8/4 | 3>4 | m9..m20 | m1..m8",
];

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
        // A person's corrected words reach the model: as they are, or in a summary made of them.
        let is_edited = steps.iter().any(|step| step.edits.is_some());
        if is_edited && !rows.last().unwrap().holds_edited_text {
            failures.push(format!(
                "{name}: the last answer holds the first text alone"
            ));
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

/// The anchors that `transform.boundary` lists, the newest first.
async fn listed(handler: &Handler) -> Vec<String> {
    let walk = json!({ "method": "transform.boundary", "session_id": session() });
    let PreparedOutcome::Response(bytes) = handler.dispatch_value(test_route(7), walk).await else {
        panic!("a walk is answered with a page");
    };
    let page: Value = serde_json::from_slice(&bytes).unwrap();
    page["anchors"]
        .as_array()
        .unwrap()
        .iter()
        .map(short)
        .collect()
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

/// The window cap and a suffix behind the window each make a pass fold what is published, whatever the pressure. A
/// pass that is held folds nothing there either.
#[tokio::test(flavor = "current_thread")]
async fn a_hold_stands_at_the_window_cap_and_ahead_of_a_suffix() {
    let cap = crate::history_summarizer_archive::WINDOW_CAP_BLOCKS as u32 + 100;
    for (id, last, suffix_follows) in [("hold-cap", cap, false), ("hold-suffix", 8, true)] {
        let (handler, store, _dir) = behind_a_lost_answer(id, last).await;
        let mut request = declares_s1(last);
        request["suffix_follows"] = json!(suffix_follows);
        let held = call(&handler, request).await;
        assert_held_at_s2(&store, &held, last);
        let mut request = declaring(last, anchor("m4", 2), None);
        request["suffix_follows"] = json!(suffix_follows);
        let confirmed = call(&handler, request).await;
        assert_eq!(short(&confirmed["boundary"]), "m6/3", "{id}: {confirmed}");
    }
}

/// The third pass in a row that is held ends the hold. It runs `HARD` from the boundary that its request declares and
/// names that one. No row is removed, no run of the summarizer starts for it and the revert epoch stands, so the
/// next request that declares that boundary gets everything that is stored.
#[tokio::test(flavor = "current_thread")]
async fn the_third_held_pass_in_a_row_ends_the_hold_and_removes_no_row() {
    let (handler, store, _dir) = behind_a_lost_answer("hold-end", 8).await;
    for _ in 0..2 {
        let held = call(&handler, declares_s1(8)).await;
        assert_held_at_s2(&store, &held, 8);
    }
    let firings = |store: &MemoryStore| {
        let meta = store.load(session()).unwrap().meta;
        meta.history_summarizer.firing_seq
    };
    let fired = firings(&store);
    let end = call(&handler, declares_s1(8)).await;
    assert_eq!(end["action"], "HARD", "{end}");
    assert_eq!(short(&end["boundary"]), "m2/1", "{end}");
    assert_eq!(served_mids(&end), mids(3..=8));
    assert_eq!(covered_by(&end["messages"].to_string()).0, [1, 2]);
    assert_eq!(state(&store), (1, vec![1, 2, 3], 0));
    assert_eq!(firings(&store), fired);
    // The consumer applied the end's answer, and a walk lists what it declared and nothing that was withdrawn.
    assert_eq!(listed(&handler).await, ["m2/1"]);
    let next = call(&handler, declares_s1(8)).await;
    assert_eq!(short(&next["boundary"]), "m6/3", "{next}");
    assert_eq!(served_mids(&next), mids(7..=8));
    assert_eq!(
        covered_by(&next["messages"].to_string()).0,
        [1, 2, 3, 4, 5, 6]
    );
    assert_eq!(state(&store), (3, vec![1, 2, 3], 0));
}

/// Behind the end of a hold the segments that it withdrew are rendered by no answer. An edit under one of them takes
/// it and the later ones, as under a fold that no request has held: the end wrote down nothing of them as rendered.
#[tokio::test(flavor = "current_thread")]
async fn an_edit_behind_the_end_of_a_hold_takes_the_folds_that_were_withdrawn() {
    let (handler, store, _dir) = behind_a_lost_answer("hold-end-edit", 8).await;
    for _ in 0..3 {
        call(&handler, declares_s1(8)).await;
    }
    assert_eq!(state(&store), (1, vec![1, 2, 3], 0));
    let edited = call(&handler, declaring(8, anchor("m2", 1), Some(3))).await;
    assert_eq!(short(&edited["boundary"]), "m2/1", "{edited}");
    assert_eq!(served_mids(&edited), mids(3..=8));
    assert!(edited["messages"].to_string().contains("EDITED text of m3"));
    assert_eq!(state(&store), (1, vec![1], 1));
}

/// A request that declares the rendered segment ends the count of the held passes. So two holds, that request and a
/// request of a consumer that starts anew make no end: the last one is held as a first one is.
#[tokio::test(flavor = "current_thread")]
async fn a_request_that_declares_the_rendered_segment_ends_the_count() {
    let (handler, store, _dir) = behind_a_lost_answer("hold-count", 10).await;
    for _ in 0..2 {
        let held = call(&handler, declares_s1(10)).await;
        assert_held_at_s2(&store, &held, 10);
    }
    let confirmed = call(&handler, declaring(10, anchor("m4", 2), None)).await;
    assert_eq!(short(&confirmed["boundary"]), "m6/3", "{confirmed}");
    store
        .append_history_segments(session(), &[fold(4)])
        .unwrap();
    let anew = call(&handler, declaring(10, Value::Null, None)).await;
    assert_eq!(short(&anew["boundary"]), "m6/3", "{anew}");
    assert_eq!(served_mids(&anew), mids(7..=10));
    assert_eq!(state(&store), (3, vec![1, 2, 3, 4], 0));
}

/// The count of the held passes stands in the session's row. A daemon that starts anew during a hold goes on where
/// the one before it stopped: the second held pass is held, and the third ends the hold.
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
    let end = call(&handler, declares_s1(8)).await;
    assert_eq!(short(&end["boundary"]), "m2/1", "{end}");
    assert_eq!(state(&store), (1, vec![1, 2, 3], 0));
    let next = call(&handler, declares_s1(8)).await;
    assert_eq!(short(&next["boundary"]), "m6/3", "{next}");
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

/// A real segment can have the sequence 0. A pass that is held at it renders it, and the end of a hold behind `null`
/// renders none: no segment is another bound than the segment 0.
#[tokio::test(flavor = "current_thread")]
async fn a_hold_at_the_segment_zero_renders_it_and_its_end_renders_none() {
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
    for _ in 0..2 {
        let held = call(&handler, declaring(8, Value::Null, None)).await;
        assert_eq!(short(&held["boundary"]), "m2/0", "{held}");
        assert_eq!(served_mids(&held), mids(3..=8));
        assert_eq!(covered_by(&held["messages"].to_string()).0, [1, 2]);
    }
    let end = call(&handler, declaring(8, Value::Null, None)).await;
    assert_eq!(short(&end["boundary"]), "null", "{end}");
    assert_eq!(served_mids(&end), mids(1..=8));
    assert!(
        covered_by(&end["messages"].to_string()).0.is_empty(),
        "{end}"
    );
    assert_eq!(sequences(&store), [0, 1]);
}

/// `transform.boundary` lists a segment once a request has declared it. The first fold of a session comes to a
/// request that declares `null`, so the page is empty behind it. The request that declares the fold writes that
/// down, once: a second one commits nothing. A plugin that starts anew behind it begins at that anchor.
#[tokio::test(flavor = "current_thread")]
async fn the_first_fold_is_listed_from_the_request_that_declares_it() {
    let (handler, store, _dir) = handler_for("mark-first-fold");
    store
        .replace_history_segments(session(), &[fold(1)])
        .unwrap();
    let first = call(&handler, declaring(8, Value::Null, None)).await;
    assert_eq!(short(&first["boundary"]), "m2/1", "{first}");
    assert!(listed(&handler).await.is_empty());

    let declared = call(&handler, declaring(8, anchor("m2", 1), None)).await;
    assert_eq!(short(&declared["boundary"]), "m2/1", "{declared}");
    assert_eq!(listed(&handler).await, ["m2/1"]);
    let written = durable(&store);
    let again = call(&handler, declaring(8, anchor("m2", 1), None)).await;
    assert_eq!(again["committed"], false, "{again}");
    assert_eq!(durable(&store), written);

    let host = mids(1..=8);
    let host: Vec<&str> = host.iter().map(String::as_str).collect();
    assert_eq!(discovered(&handler, &host).await, (1, anchor("m2", 1)));
    let anew = plugin_pass(&handler, &host).await;
    assert_eq!(short(&anew["boundary"]), "m2/1", "{anew}");
    assert_eq!(served_mids(&anew), mids(3..=8));
}

/// An edit that a request shows again takes the segment that covers the message and the later ones, also where a
/// request had declared them: the request begins ahead of them, and its person is promised the new text. What an
/// edit is goes by the check of the window's identities, so other numbers of a step in an OpenCode answer are none.
#[tokio::test(flavor = "current_thread")]
async fn an_edit_that_a_request_shows_again_takes_the_folds_that_were_declared() {
    let answer = |text: &str, tokens: u64| {
        json!({
            "info": { "id": "m2", "role": "assistant" },
            "parts": [
                { "type": "text", "text": text },
                { "type": "step-finish", "reason": "stop", "tokens": { "input": tokens } },
            ],
        })
    };
    for (id, text, tokens, stay) in [
        ("shown-as-sent", "as sent", 1, true),
        ("shown-other-step", "as sent", 2, true),
        ("shown-edited", "edited", 1, false),
    ] {
        let (handler, store, _dir) = handler_for(id);
        let host = |text: &str, tokens: u64| {
            let mut host: Vec<Value> = (1..=6).map(|n| native_user(&format!("m{n}"))).collect();
            host[1] = answer(text, tokens);
            host
        };
        let sent = host("as sent", 1);
        store
            .replace_history_segments(session(), &[segment(1, 1, 2), segment(2, 3, 4)])
            .unwrap();
        let first = call(&handler, native_rows(&sent, Value::Null)).await;
        assert_eq!(short(&first["boundary"]), "m4/2", "{first}");
        let declared = call(&handler, native_rows(&sent[3..], first["boundary"].clone())).await;
        assert_eq!(short(&declared["boundary"]), "m4/2", "{declared}");
        assert_eq!(listed(&handler).await, ["m4/2", "m2/1"]);

        let anew = call(&handler, native_rows(&host(text, tokens), Value::Null)).await;
        assert_eq!(anew["status"], "ok", "{id}: {anew}");
        if stay {
            assert_eq!(short(&anew["boundary"]), "m4/2", "{id}: {anew}");
            assert_eq!(native_served(&anew), ["m5", "m6"], "{id}");
            assert_eq!(state(&store), (2, vec![1, 2], 0), "{id}");
        } else {
            assert_eq!(anew["action"], "HARD", "{id}: {anew}");
            assert_eq!(short(&anew["boundary"]), "null", "{id}: {anew}");
            assert_eq!(
                native_served(&anew),
                ["m1", "m2", "m3", "m4", "m5", "m6"],
                "{id}"
            );
            assert!(
                anew["native_messages"].to_string().contains("edited"),
                "{anew}"
            );
            assert_eq!(state(&store), (0, vec![], 1), "{id}");
        }
    }
}

/// A message edited under the segment that a lost answer rendered: the request that declares the segment before it,
/// or `null`, shows the message, so the pass takes that segment and the later ones, runs `HARD`, and serves the new
/// text.
#[tokio::test(flavor = "current_thread")]
async fn an_edit_under_the_segment_of_a_lost_answer_takes_it_from_the_store() {
    let (handler, store, _dir) = behind_a_lost_answer("lost-edit", 8).await;
    let shown = call(&handler, declaring(8, anchor("m2", 1), Some(4))).await;
    assert_eq!(shown["action"], "HARD", "{shown}");
    assert_eq!(short(&shown["boundary"]), "m2/1", "{shown}");
    assert_eq!(served_mids(&shown), mids(3..=8));
    assert!(shown["messages"].to_string().contains("EDITED text of m4"));
    assert_eq!(state(&store), (1, vec![1], 1));

    let (handler, store, _dir) = handler_for("lost-edit-null");
    store
        .replace_history_segments(session(), &[fold(1)])
        .unwrap();
    let lost = call(&handler, declaring(8, Value::Null, None)).await;
    assert_eq!(short(&lost["boundary"]), "m2/1", "{lost}");
    let shown = call(&handler, declaring(8, Value::Null, Some(2))).await;
    assert_eq!(shown["action"], "HARD", "{shown}");
    assert_eq!(short(&shown["boundary"]), "null", "{shown}");
    assert_eq!(served_mids(&shown), mids(1..=8));
    assert!(shown["messages"].to_string().contains("EDITED text of m2"));
    assert_eq!(state(&store), (0, vec![], 1));
}

/// The record of the declared segment names it by its sequence, its end message and the revert epoch. A removal
/// lowers it to what stays, so a segment that is published anew under a removed one's sequence is not listed before
/// a request declares it, and a reset takes the record away.
#[tokio::test(flavor = "current_thread")]
async fn the_record_of_the_declared_segment_follows_a_removal_and_a_reset() {
    let (handler, store, _dir) = handler_for("mark-removal");
    store
        .replace_history_segments(session(), &[fold(1), fold(2)])
        .unwrap();
    let first = call(&handler, declaring(8, Value::Null, None)).await;
    assert_eq!(short(&first["boundary"]), "m4/2", "{first}");
    call(&handler, declaring(8, anchor("m4", 2), None)).await;
    assert_eq!(listed(&handler).await, ["m4/2", "m2/1"]);

    // The request shows m3 with another text, so the second segment goes.
    let edited = call(&handler, declaring(8, anchor("m2", 1), Some(3))).await;
    assert_eq!(short(&edited["boundary"]), "m2/1", "{edited}");
    assert_eq!(state(&store), (1, vec![1], 1));
    assert_eq!(listed(&handler).await, ["m2/1"]);

    // Another one is published under its sequence and rendered by an answer that no request confirms.
    store
        .append_history_segments(session(), &[fold(2)])
        .unwrap();
    let lost = call(&handler, declaring(8, anchor("m2", 1), Some(3))).await;
    assert_eq!(short(&lost["boundary"]), "m4/2", "{lost}");
    assert_eq!(listed(&handler).await, ["m2/1"]);
    let declared = store.load(session()).unwrap().meta.declared_boundary;
    let declared = declared.map(|declared| (declared.revert_epoch, declared.segment));
    assert_eq!(declared, Some((1, Some((1, 2)))));

    // A window that holds none of the folded messages resets the session.
    let reset = call(&handler, body(&["n1", "n2"], Value::Null)).await;
    assert_eq!(short(&reset["boundary"]), "null", "{reset}");
    assert!(sequences(&store).is_empty());
    assert!(listed(&handler).await.is_empty());
    assert_eq!(store.load(session()).unwrap().meta.declared_boundary, None);
}

/// A request that does not declare the rendered segment, behind which no newer one is stored, holds nothing back. It
/// is answered as before the hold, it writes no count, and however many of them come, none ends a hold. The count
/// begins with the first pass that has a segment to hold back.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_with_nothing_stored_behind_the_rendered_segment_counts_nothing() {
    let (handler, store, _dir) = handler_for("hold-nothing-behind");
    store
        .replace_history_segments(session(), &[fold(1)])
        .unwrap();
    let first = call(&handler, declaring(8, Value::Null, None)).await;
    assert_eq!(short(&first["boundary"]), "m2/1", "{first}");
    store
        .append_history_segments(session(), &[fold(2)])
        .unwrap();
    let lost = call(&handler, declaring(8, anchor("m2", 1), None)).await;
    assert_eq!(short(&lost["boundary"]), "m4/2", "{lost}");
    let written = durable(&store);
    for _ in 0..4 {
        let again = call(&handler, declares_s1(8)).await;
        assert_eq!(short(&again["boundary"]), "m4/2", "{again}");
        assert_eq!(served_mids(&again), mids(5..=8));
        assert_eq!(durable(&store), written);
    }
    store
        .append_history_segments(session(), &[fold(3)])
        .unwrap();
    for _ in 0..2 {
        let held = call(&handler, declares_s1(8)).await;
        assert_held_at_s2(&store, &held, 8);
    }
    let end = call(&handler, declares_s1(8)).await;
    assert_eq!(short(&end["boundary"]), "m2/1", "{end}");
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
        covered_by(&confirmed["messages"].to_string()).0,
        [1, 2, 3, 4, 5, 6]
    );
    assert!(index().is_none_or(|rows| rows.contains(&3)));
}
