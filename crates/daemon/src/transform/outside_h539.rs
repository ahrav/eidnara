//! Outside seat h539 (explore, fields; the source's statement O5.3): the rendered boundary of a
//! session, read as a network reads a sender's window. Each road is one consumer's way with the
//! daemon's answers; each runs twice in this binary, once as the default branch has the pass
//! (`advance_undeclared_for_test`) and once with the prototype's hold, and the tests print one row
//! a pass and one line a road.
//!
//! A turn: the host array grows by two messages, the consumer sends one `transform` request and
//! takes or loses the answer, and then one more history segment of two messages is published
//! behind the newest stored one, as a run of the History Summarizer would publish it. The request
//! tells a count of 60,200 of 70,000 tokens, so the scheduler takes each pass as one that may fold.

use super::*;

/// What a consumer declares in a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Declares {
    /// The boundary of the last answer that it applied; `null` with the whole array before one.
    Applied,
    /// `null` with the whole array, as a consumer that does not know what is in use.
    Nothing,
    /// The newest boundary that `transform.boundary` lists and the host holds, as a consumer that
    /// starts anew finds it.
    Discovered,
}

/// What a consumer does with the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Takes {
    Applies,
    Loses,
}

/// One request of a road. `grows` is false for a request that goes out again behind a lost
/// answer, with the same array and no segment published in between.
#[derive(Clone, Copy, Debug)]
struct Step {
    declares: Declares,
    takes: Takes,
    grows: bool,
    /// The message whose text is another one behind this step's answer, under the same id.
    edits: Option<u32>,
}

const fn step(declares: Declares, takes: Takes) -> Step {
    Step {
        declares,
        takes,
        grows: true,
        edits: None,
    }
}

const APPLIES: Step = step(Declares::Applied, Takes::Applies);
const LOSES: Step = step(Declares::Applied, Takes::Loses);
const NEVER: Step = step(Declares::Nothing, Takes::Loses);
const ANEW: Step = step(Declares::Nothing, Takes::Applies);
const AGAIN: Step = Step {
    grows: false,
    ..APPLIES
};
const FINDS: Step = step(Declares::Discovered, Takes::Applies);

/// One pass as the table shows it.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    declared: String,
    resolution: String,
    action: String,
    committed: bool,
    answered: String,
    rendered_before: i64,
    rendered_after: i64,
    applied: bool,
    served: Vec<String>,
    /// Whether a served message holds the text that was typed behind the edit.
    serves_edited_text: bool,
    /// The summaries that the answer holds, by the words the stand-in summarizer gave them.
    summaries: Vec<String>,
    /// The bytes of the served messages, as the answer holds them.
    served_bytes: usize,
    /// Whether the pass took an arm of the scheduler that is for an emergency.
    emergency: bool,
    /// The answer without the members that name a revision or a time.
    whole: String,
    /// Whether the request's boundary was found by `transform.boundary`.
    discovered: bool,
}

impl Row {
    /// The pass moved the rendered boundary on though its request did not declare the boundary
    /// that was rendered before it: the edit that rendered that one was not confirmed.
    fn advanced_unconfirmed(&self) -> bool {
        self.rendered_before > 0
            && self.rendered_after > self.rendered_before
            && self.resolution.starts_with("StaleSlice")
    }
}

fn short(boundary: &Value) -> String {
    if boundary.is_null() {
        "null".to_string()
    } else {
        format!(
            "{}/{}",
            boundary["mid"].as_str().unwrap_or("?"),
            boundary["sequence"]
        )
    }
}

/// The request body of a host array at `tokens` of 70,000, whose message `edited` has another
/// text under its id.
fn body_of(
    host: &[String],
    from: usize,
    boundary: Value,
    edited: Option<u32>,
    tokens: u64,
) -> Value {
    let names: Vec<&str> = host[from..].iter().map(String::as_str).collect();
    let mut request = body(&names, boundary);
    request["usage"] = json!({
        "current_total_input_tokens": tokens,
        "context_limit_tokens": 70_000,
    });
    if let Some(edited) = edited {
        let mid = format!("m{edited}");
        for message in request["messages"].as_array_mut().unwrap() {
            if message["mid"] == mid.as_str() {
                message["ck"]["content"][0]["kind"]["text"] =
                    json!(format!("EDITED text of {mid}, typed behind the answer"));
            }
        }
    }
    request
}

/// The answer without the members that differ between two runs of one pass: the revisions, the
/// times and the summarizer's diagnostics.
fn without_revisions(answer: &Value) -> String {
    let mut answer = answer.clone();
    let members = answer.as_object_mut().unwrap();
    for volatile in [
        "base_revision",
        "output_revision",
        "previous_output_revision",
        "timings",
        "history_summarizer",
    ] {
        members.remove(volatile);
    }
    answer.to_string()
}

/// The next run of the stand-in summarizer: the two messages behind the newest stored segment,
/// where the host holds them. Its summary says which text of an edited message it was made of.
fn publish_next(store: &MemoryStore, session: &str, host_len: usize, edited: Option<u32>) {
    let stored = store.load_history_segments(session).unwrap();
    let (sequence, end) = stored
        .last()
        .map_or((0, 0), |newest| (newest.sequence, newest.end_message));
    if (end + 2) as usize > host_len {
        return;
    }
    let mut next = segment(sequence + 1, end + 1, end + 2);
    let made_of = match edited {
        Some(edited) if (end + 1..=end + 2).contains(&i64::from(edited)) => "the edited text",
        _ => "the text as first typed",
    };
    let words = format!(
        "summary {} of m{}..m{}, made of {made_of}",
        sequence + 1,
        end + 1,
        end + 2
    );
    next.content = words.clone();
    next.p1 = Some(words);
    store.append_history_segments(session, &[next]).unwrap();
}

/// The summaries that the messages of an answer hold, in their JSON text, each once and by the
/// number and the words that the stand-in summarizer gave it.
fn summaries_in(messages: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (at, _) in messages.match_indices("summary ") {
        let rest = &messages[at..];
        let end = rest.find(['\\', '<', '"']).unwrap_or(rest.len());
        let words = rest[..end].trim().to_string();
        if words.contains(" of m") && !found.contains(&words) {
            found.push(words);
        }
    }
    found
}

use crate::transform::UndeclaredAdvance;

/// The arms of the comparison, in the order of the tables.
const ARMS: [(&str, UndeclaredAdvance); 3] = [
    ("default-branch", UndeclaredAdvance::Advances),
    ("held-where-declared", UndeclaredAdvance::HeldWhereDeclared),
    ("held", UndeclaredAdvance::Held),
];

/// Runs `steps` as one session that tells `tokens` of 70,000 and returns its rows.
async fn road_at(
    name: &str,
    arm: &str,
    how: UndeclaredAdvance,
    steps: &[Step],
    tokens: u64,
) -> Vec<Row> {
    let session: &'static str = Box::leak(format!("h539-{name}-{arm}-{tokens}").into_boxed_str());
    let (handler, store, _dir) = handler_for(session);
    crate::transform::set_undeclared_advance_for_test(session, how);
    let mut rows = Vec::new();
    let mut applied = Value::Null;
    let mut host: Vec<String> = mids(1..=6);
    let mut edited = None;
    for step in steps {
        if step.grows {
            let next = host.len() as u32 + 1;
            host.extend(mids(next..=next + 1));
        }
        let (from, boundary) = match step.declares {
            Declares::Applied if !applied.is_null() => {
                let mid = applied["mid"].as_str().unwrap().to_string();
                (
                    host.iter().position(|name| *name == mid).unwrap(),
                    applied.clone(),
                )
            }
            Declares::Discovered => {
                let names: Vec<&str> = host.iter().map(String::as_str).collect();
                discovered(&handler, &names).await
            }
            _ => (0, Value::Null),
        };
        let request = body_of(&host, from, boundary.clone(), edited, tokens);
        let resolved = resolution(&store, &request);
        let rendered_before = store
            .load(session)
            .unwrap()
            .meta
            .rendered_history_segment_seq();
        let answer = call(&handler, request).await;
        assert_eq!(answer["status"], "ok", "{session}: {answer}");
        let loaded = store.load(session).unwrap();
        let takes = step.takes == Takes::Applies;
        if takes {
            applied = answer["boundary"].clone();
        }
        let served: Vec<&Value> = answer["messages"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|message| message["meta"]["synthetic"] != true)
            .collect();
        rows.push(Row {
            declared: short(&boundary),
            resolution: format!("{:?}", resolved.resolution),
            action: answer["action"].as_str().unwrap_or("?").to_string(),
            committed: answer["committed"] == true,
            answered: short(&answer["boundary"]),
            rendered_before,
            rendered_after: loaded.meta.rendered_history_segment_seq(),
            applied: takes,
            served: served_mids(&answer),
            serves_edited_text: answer["messages"].to_string().contains("EDITED text"),
            summaries: summaries_in(&answer["messages"].to_string()),
            served_bytes: served.iter().map(|message| message.to_string().len()).sum(),
            emergency: loaded.meta.last_emergency_input_sample == tokens as f64,
            whole: without_revisions(&answer),
            discovered: step.declares == Declares::Discovered,
        });
        if step.edits.is_some() {
            edited = step.edits;
        }
        if step.grows {
            publish_next(&store, session, host.len(), edited);
        }
    }
    rows
}

fn print_rows(name: &str, arm: &str, rows: &[Row]) {
    println!("h539 road={name} arm={arm}");
    println!(
        "h539   pass | declared | resolution            | action | committed | answered | rendered | applied | unconfirmed advance | served (count, bytes) | edited text served | emergency arm | summaries in the answer"
    );
    for (index, row) in rows.iter().enumerate() {
        println!(
            "h539   {:>4} | {:<8} | {:<21} | {:<6} | {:<9} | {:<8} | {}->{}     | {:<7} | {:<19} | {}..{} ({}, {}) | {:<18} | {:<13} | {}",
            index + 1,
            row.declared,
            row.resolution,
            row.action,
            row.committed,
            row.answered,
            row.rendered_before,
            row.rendered_after,
            if row.applied { "yes" } else { "no" },
            if row.advanced_unconfirmed() {
                "YES"
            } else {
                "-"
            },
            row.served.first().map_or("-", String::as_str),
            row.served.last().map_or("-", String::as_str),
            row.served.len(),
            row.served_bytes,
            if row.serves_edited_text { "yes" } else { "no" },
            if row.emergency { "yes" } else { "no" },
            row.summaries
                .iter()
                .map(|summary| {
                    summary
                        .replace("summary ", "S")
                        .replace(", made of the text as first typed", " (first text)")
                        .replace(", made of the edited text", " (edited text)")
                })
                .collect::<Vec<_>>()
                .join("; "),
        );
    }
}

fn summary_line(name: &str, arm: &str, rows: &[Row], published: usize) -> String {
    let advances = rows
        .iter()
        .filter(|row| row.rendered_after > row.rendered_before)
        .count();
    let unconfirmed = rows.iter().filter(|row| row.advanced_unconfirmed()).count();
    format!(
        "h539 SUMMARY road={name} arm={arm} passes={} applied={} advances={advances} advances_past_unconfirmed={unconfirmed} rendered_at_end={} published={published} served_bytes_total={}",
        rows.len(),
        rows.iter().filter(|row| row.applied).count(),
        rows.last().map_or(0, |row| row.rendered_after),
        rows.iter().map(|row| row.served_bytes).sum::<usize>(),
    )
}

/// The roads of the first table: a name and its requests.
fn roads() -> Vec<(&'static str, Vec<Step>)> {
    vec![
        ("applies-every-answer", vec![APPLIES; 7]),
        ("applies-none-sends-null", vec![NEVER; 7]),
        (
            "one-answer-lost",
            vec![APPLIES, APPLIES, APPLIES, LOSES, APPLIES, APPLIES, APPLIES],
        ),
        (
            "starts-anew-once",
            vec![APPLIES, APPLIES, APPLIES, ANEW, APPLIES, APPLIES, APPLIES],
        ),
        (
            "one-body-sent-twice",
            vec![
                APPLIES, APPLIES, APPLIES, LOSES, AGAIN, APPLIES, APPLIES, APPLIES,
            ],
        ),
        (
            "two-answers-lost-in-a-row",
            vec![APPLIES, APPLIES, APPLIES, LOSES, LOSES, APPLIES, APPLIES],
        ),
    ]
}

/// Runs every road under every arm and prints the rows and the lines of the table.
async fn print_table(
    roads: Vec<(&'static str, Vec<Step>)>,
    tokens: u64,
) -> Vec<(&'static str, Vec<Vec<Row>>)> {
    let mut lines = Vec::new();
    let mut tables = Vec::new();
    for (name, steps) in roads {
        let mut arms = Vec::new();
        for (arm, how) in ARMS {
            let rows = road_at(name, arm, how, &steps, tokens).await;
            print_rows(name, arm, &rows);
            let published = steps.iter().filter(|step| step.grows).count();
            lines.push(summary_line(name, arm, &rows, published));
            arms.push(rows);
        }
        lines.push(format!(
            "h539 EQUAL road={name} answers_equal_to_the_default_branch: held-where-declared={} held={} (whole answers but for revisions, times and the summarizer's diagnostics)",
            arms[0] == arms[1],
            arms[0] == arms[2]
        ));
        for (index, step) in steps.iter().enumerate() {
            if !step.grows {
                let same = |rows: &[Row]| {
                    rows[index].served == rows[index - 1].served
                        && rows[index].answered == rows[index - 1].answered
                };
                lines.push(format!(
                    "h539 RESEND road={name} pass={} the_answer_to_the_body_sent_again_serves_what_the_lost_answer_served: default-branch={} held-where-declared={} held={}",
                    index + 1,
                    same(&arms[0]),
                    same(&arms[1]),
                    same(&arms[2]),
                ));
            }
        }
        tables.push((name, arms));
    }
    for line in &lines {
        println!("{line}");
    }
    tables
}

/// The first table of the seat's result: every road under every arm, one row a pass. The
/// ordinary road is the same under all arms, and under `held` no pass moves the rendered
/// boundary on behind a request that did not declare it.
#[tokio::test(flavor = "current_thread")]
async fn h539_the_rendered_boundary_by_road_and_arm() {
    let tables = print_table(roads(), 60_200).await;
    for (name, arms) in &tables {
        let (tip, declared, held) = (&arms[0], &arms[1], &arms[2]);
        assert!(
            held.iter().all(|row| !row.advanced_unconfirmed()),
            "{name}: `held` advanced behind an undeclared boundary"
        );
        assert!(
            declared
                .iter()
                .all(|row| !row.advanced_unconfirmed() || row.declared == "null"),
            "{name}: `held-where-declared` advanced behind a declared older boundary"
        );
        if *name == "applies-every-answer" {
            assert_eq!(
                tip, declared,
                "the ordinary road differs under held-where-declared"
            );
            assert_eq!(tip, held, "the ordinary road differs under held");
        } else {
            assert!(
                tip.iter().any(Row::advanced_unconfirmed),
                "{name}: the default branch did not advance behind an undeclared boundary"
            );
        }
    }
}

/// The second table: message m6, and then m5, gets another text under its id, once behind an
/// answer that was lost and once before any answer held the summary of it. m6 is the message
/// that the lost answer's segment ends on, m5 the one ahead of it.
#[tokio::test(flavor = "current_thread")]
async fn h539_an_edit_behind_a_lost_answer() {
    const LOSES_THEN_EDITS: Step = Step {
        edits: Some(6),
        ..LOSES
    };
    const LOSES_THEN_EDITS_M5: Step = Step {
        edits: Some(5),
        ..LOSES
    };
    const APPLIES_THEN_EDITS: Step = Step {
        edits: Some(6),
        ..APPLIES
    };
    let tables = print_table(
        vec![
            (
                "edited-behind-a-lost-answer",
                vec![
                    APPLIES,
                    APPLIES,
                    APPLIES,
                    LOSES_THEN_EDITS,
                    APPLIES,
                    APPLIES,
                    APPLIES,
                ],
            ),
            (
                "edited-behind-a-lost-answer-m5",
                vec![
                    APPLIES,
                    APPLIES,
                    APPLIES,
                    LOSES_THEN_EDITS_M5,
                    APPLIES,
                    APPLIES,
                    APPLIES,
                ],
            ),
            (
                "edited-before-an-answer-held-its-summary",
                vec![
                    APPLIES,
                    APPLIES,
                    APPLIES_THEN_EDITS,
                    APPLIES,
                    APPLIES,
                    APPLIES,
                    APPLIES,
                ],
            ),
        ],
        60_200,
    )
    .await;
    for (name, arms) in &tables {
        for ((arm, _), rows) in ARMS.iter().zip(arms) {
            let reached = rows.iter().any(|row| {
                row.applied
                    && (row.serves_edited_text
                        || row
                            .summaries
                            .iter()
                            .any(|summary| summary.contains("the edited text")))
            });
            println!(
                "h539 EDIT road={name} arm={arm} an_applied_answer_holds_the_edited_text_or_a_summary_made_of_it={reached}"
            );
        }
    }
}

/// A request that does not declare the rendered boundary is held only where a segment was
/// published behind that boundary: a refresh that is owed for another cause goes on.
#[tokio::test(flavor = "current_thread")]
async fn h539_a_pass_with_nothing_published_behind_the_rendered_boundary_is_not_held() {
    let mut answers = Vec::new();
    for (arm, how) in ARMS {
        let session: &'static str = Box::leak(format!("h539-idle-{arm}").into_boxed_str());
        let (handler, store, _dir) = handler_for(session);
        crate::transform::set_undeclared_advance_for_test(session, how);
        store
            .replace_history_segments(session, &[segment(1, 1, 2), segment(2, 3, 4)])
            .unwrap();
        let host = mids(1..=8);
        let first = call(&handler, body_of(&host, 0, Value::Null, None, 60_200)).await;
        assert_eq!(short(&first["boundary"]), "m4/2", "{first}");
        // The answer is lost, nothing more is published, and a refresh is owed.
        store.arm_soft_refresh(session).unwrap();
        let request = body_of(&host, 0, Value::Null, None, 60_200);
        let resolved = resolution(&store, &request);
        let again = call(&handler, request).await;
        println!(
            "h539 IDLE arm={arm} resolution={:?} action={} answered={} committed={}",
            resolved.resolution,
            again["action"].as_str().unwrap_or("?"),
            short(&again["boundary"]),
            again["committed"]
        );
        answers.push(without_revisions(&again));
    }
    assert_eq!(answers[0], answers[1]);
    assert_eq!(answers[0], answers[2]);
}

/// A consumer that starts anew behind a lost answer and finds its boundary by `transform.boundary`
/// declares the rendered one, of which no request of its own held the answer. No arm holds that
/// pass: the hold takes the consumer's word.
#[tokio::test(flavor = "current_thread")]
async fn h539_a_boundary_found_by_discovery_is_taken_as_declared() {
    let tables = print_table(
        vec![(
            "one-answer-lost-then-found-by-discovery",
            vec![APPLIES, APPLIES, APPLIES, LOSES, FINDS, APPLIES, APPLIES],
        )],
        60_200,
    )
    .await;
    for (_, arms) in &tables {
        for ((arm, _), rows) in ARMS.iter().zip(arms) {
            let found = &rows[4];
            println!(
                "h539 DISCOVERY arm={arm} pass 5 declared {} by discovery, resolution {}, answered {}, rendered {}->{}, behind an answer that was not applied",
                found.declared,
                found.resolution,
                found.answered,
                found.rendered_before,
                found.rendered_after,
            );
            assert!(found.discovered && !rows[3].applied);
        }
        assert_eq!(arms[0], arms[1]);
        assert_eq!(arms[0], arms[2]);
    }
}

/// The first table's roads at 67,900 of 70,000 tokens, where the scheduler takes each pass as
/// an emergency.
#[tokio::test(flavor = "current_thread")]
async fn h539_the_rendered_boundary_at_97_percent() {
    print_table(roads(), 67_900).await;
}
