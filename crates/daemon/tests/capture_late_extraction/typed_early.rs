//! What earlier words that are read late leave as it is: a contest of newer words, the rule that stands by now, and what
//! one message says of a rule that it states again.

use super::*;

/// A sentence that contests the rule in the message that states it again.
const DOUBT: &str = "The staging server answered on port 6000 today.";
/// A rule that another rule can contest.
const NIGHTLY: &str = "The staging server restarts nightly.";
/// A correction of [`CORRECTION`].
const THIRD: &str = "Use port 6000 for the staging server, not 5000.";

/// An answer that holds `text` as a passing remark which contests the offered memory of `rule`.
fn doubts(offered: &Value, text: &str, rule: &str) -> Value {
    json!({"category": "PROJECT_RULES", "speaker": "user", "content": text, "quote": text, "lifetime": "status",
        "contests": [offered_id(offered, rule)]})
}

/// An answer that repeats the offered memory `words`, and has it contest those of `others`.
fn against(offered: &Value, words: &str, others: &[&str]) -> Value {
    let contests: Vec<Value> = others
        .iter()
        .map(|other| offered_id(offered, other))
        .collect();
    json!({"content": words, "quote": words, "duplicate_of": offered_id(offered, words), "contests": contests})
}

/// Stores `rules` one behind another as OpenCode's, and lets a message of OpenCode's wait behind them. Returns the
/// commit that recorded each.
async fn store_ahead_of_a_waiting_message(daemon: &KernelDaemon, rules: &[&str]) -> Vec<Value> {
    let opencode = (bind_opencode(daemon).await, SECOND);
    let mut stated = Vec::new();
    for (at, rule) in rules.iter().enumerate() {
        offer_on(daemon, opencode, (&format!("first-{at}"), "user", rule)).await;
        extract_on(daemon, opencode, no_links).await;
        let row = &memories_of(daemon, "explicit_search", rule).await[0];
        stated.push(row["object"]["created_commit_seq"].clone());
    }
    offer_on(daemon, opencode, ("waits", "user", OTHER)).await;
    stated
}

/// What the record of a rule holds under `stated_again` once the message `id` of Pi's session stated it again.
fn stated_again(id: &str) -> Value {
    json!({"session": SESSION, "message": id})
}

/// One message states a rule again, while another message waits ahead of it, and says what speaks against the rule. One
/// row of the rule holds both: the repeat as its newest statement, and the contest. A daemon that passes the rule over
/// for the contest once the repeat wrote its row anew drops the contest, and one that records the contest alone drops
/// the repeat. Both name the commit that first recorded the rule, whose row an earlier repeat has written anew by then: a
/// daemon that dates the rule by the commit of the repeat, or by that of the row that it writes anew, does not.
#[tokio::test]
async fn a_rule_stated_again_in_a_message_that_doubts_it_holds_the_repeat_and_the_contest() {
    if ran_in_a_child(
        "typed_early::a_rule_stated_again_in_a_message_that_doubts_it_holds_the_repeat_and_the_contest",
    ) {
        return;
    }
    let daemon = start().await;
    let stated = store_ahead_of_a_waiting_message(&daemon, &[NIGHTLY, RULE]).await;
    offer_on(&daemon, PI_SESSION, ("once", "user", RULE)).await;
    extract_on(&daemon, PI_SESSION, |offered| json!([copy(offered)])).await;
    let (_, once) = record_of(&daemon, RULE).await;
    assert_eq!(once["stated_again"], stated_again("once"), "{once}");
    let opencode = (bind_opencode(&daemon).await, SECOND);
    extract_on(&daemon, opencode, no_links).await;
    offer_on(&daemon, opencode, ("waits-too", "user", FIRST)).await;
    let both = format!("{RULE} {DOUBT}");
    offer_on(&daemon, PI_SESSION, ("again", "user", &both)).await;
    extract_on(&daemon, PI_SESSION, |offered| {
        json!([copy(offered), doubts(offered, DOUBT, RULE)])
    })
    .await;
    let (doubt, _) = record_of(&daemon, DOUBT).await;
    let (_, rule) = record_of(&daemon, RULE).await;
    assert_ne!(stated[0], stated[1]);
    assert_eq!(
        (
            &rule["stated_again"],
            &rule["stated_seq"],
            &rule["contested_by"],
            memories_of(&daemon, "auto_inject", RULE).await[0]["object"]["source_revision"]
                .as_i64()
        ),
        (
            &stated_again("again"),
            &stated[1],
            &json!({"memory": doubt, "stated_seq": stated[1], "session": SESSION}),
            Some(3)
        ),
        "{rule}"
    );
    daemon.shutdown().await;
}

/// One message states two rules again, while another message waits ahead of it, and its answer has each contest the
/// other, and the first a third rule too. Two contests that name each other have no order and are not recorded. The
/// repeats are, and the third rule names the row that the first one's repeat wrote, whichever of the two the answer gives
/// first. A daemon that leaves a repeat to the contest of its row loses both, and one that writes the repeats behind the
/// contests has the third rule name a row that is gone, so its contest is on no line.
#[tokio::test]
async fn two_rules_stated_again_against_each_other_hold_their_repeats() {
    if ran_in_a_child("typed_early::two_rules_stated_again_against_each_other_hold_their_repeats") {
        return;
    }
    for is_first in [true, false] {
        let daemon = start().await;
        let stated = store_ahead_of_a_waiting_message(&daemon, &[FIRST, RULE, NIGHTLY]).await;
        let both = format!("{FIRST} {RULE}");
        offer_on(&daemon, PI_SESSION, ("again", "user", &both)).await;
        extract_on(&daemon, PI_SESSION, |offered| {
            let first = against(offered, FIRST, &[RULE, NIGHTLY]);
            let second = against(offered, RULE, &[FIRST]);
            match is_first {
                true => json!([first, second]),
                false => json!([second, first]),
            }
        })
        .await;
        for rule in [FIRST, RULE] {
            let (_, record) = record_of(&daemon, rule).await;
            assert_eq!(
                (&record["stated_again"], record.get("contested_by")),
                (&stated_again("again"), None),
                "{record}"
            );
        }
        let (first, _) = record_of(&daemon, FIRST).await;
        let (_, nightly) = record_of(&daemon, NIGHTLY).await;
        let contest = json!({"memory": first, "stated_seq": stated[2], "session": SESSION});
        assert_eq!(nightly["contested_by"], contest, "{nightly}");
        let block = next_block(&daemon).await;
        let shown = format!("by {}: ", first.as_str().unwrap());
        assert!(block.contains(&shown), "{shown} in {block}");
        daemon.shutdown().await;
    }
}

/// A rule contests another one. A later message states it again and has the two contest each other, where the other
/// rule's words are a passing remark of that message, so no contest is recorded. The other rule follows the repeat to the
/// row that it wrote. A daemon that takes each contest of the answer for a recorded one leaves the other rule with the
/// name of a row that is gone, and its contest is on no line.
#[tokio::test]
async fn a_contested_rule_follows_a_repeat_whose_contests_are_not_recorded() {
    if ran_in_a_child(
        "typed_early::a_contested_rule_follows_a_repeat_whose_contests_are_not_recorded",
    ) {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, opencode, ("first", "user", FIRST)).await;
    extract_on(&daemon, opencode, no_links).await;
    offer_on(&daemon, opencode, ("rule", "user", RULE)).await;
    extract_on(
        &daemon,
        opencode,
        |offered| json!({"contests": [offered_id(offered, FIRST)]}),
    )
    .await;
    offer_on(&daemon, opencode, ("waits", "user", OTHER)).await;
    let (rule, _) = record_of(&daemon, RULE).await;
    let (_, first) = record_of(&daemon, FIRST).await;
    assert_eq!(first["contested_by"]["memory"], rule, "{first}");
    let both = format!("{RULE} {FIRST}");
    offer_on(&daemon, PI_SESSION, ("again", "user", &both)).await;
    extract_on(&daemon, PI_SESSION, |offered| {
        let mut remark = against(offered, FIRST, &[RULE]);
        remark["lifetime"] = json!("status");
        json!([against(offered, RULE, &[FIRST]), remark])
    })
    .await;
    let (again, record) = record_of(&daemon, RULE).await;
    assert_ne!(again, rule);
    assert_eq!(
        (&record["stated_again"], record.get("contested_by")),
        (&stated_again("again"), None),
        "{record}"
    );
    let (_, followed) = record_of(&daemon, FIRST).await;
    let mut contest = first["contested_by"].clone();
    assert_eq!(contest["session"], SECOND, "{first}");
    contest["memory"] = again;
    assert_eq!(followed["contested_by"], contest, "{followed}");
    daemon.shutdown().await;
}

/// One message states a rule again, contests another rule with it, and repeats a remark that the user marked stale while
/// the model answered, as what speaks against the first. A marked observation contests nothing. The repeat is recorded
/// on the first rule, and the other one names the row that the repeat wrote as what contests it. A daemon that writes the
/// repeat behind the other contest, once the first one is left out, has that one name a row that is gone.
#[tokio::test]
async fn a_rule_stated_again_beside_a_doubt_that_was_marked_stale_contests_by_its_new_row() {
    if ran_in_a_child(
        "typed_early::a_rule_stated_again_beside_a_doubt_that_was_marked_stale_contests_by_its_new_row",
    ) {
        return;
    }
    let daemon = start().await;
    let stated = store_ahead_of_a_waiting_message(&daemon, &[RULE, NIGHTLY, DOUBT]).await;
    let both = format!("{RULE} {DOUBT}");
    offer_on(&daemon, PI_SESSION, ("again", "user", &both)).await;
    let work = next(&daemon).await;
    let (remark, _) = record_of(&daemon, DOUBT).await;
    mark(&daemon, "mark_stale", &remark).await;
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let offered = &prompt["existing_memories"];
    let mut answer: Value = serde_json::from_str(&whole_answer(&work)).unwrap();
    let mut repeat = against(offered, RULE, &[NIGHTLY]);
    repeat["category"] = json!("PROJECT_RULES");
    repeat["speaker"] = json!("user");
    let mut doubt = doubts(offered, DOUBT, RULE);
    doubt["duplicate_of"] = offered_id(offered, DOUBT);
    answer["decisions"][0]["memories"] = json!([repeat, doubt]);
    let settled = daemon
        .call(
            json!({"method": "memory.capture.submit", "session_id": SESSION, "lease": work["lease"],
            "model": work["model"], "output": answer.to_string()}),
        )
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    let (rule, record) = record_of(&daemon, RULE).await;
    assert_eq!(
        (&record["stated_again"], record.get("contested_by")),
        (&stated_again("again"), None),
        "{record}"
    );
    let (_, nightly) = record_of(&daemon, NIGHTLY).await;
    let contest = json!({"memory": rule, "stated_seq": stated[1], "session": SESSION});
    assert_eq!(nightly["contested_by"], contest, "{nightly}");
    daemon.shutdown().await;
}

/// The user doubts the correction behind it, and the first statement is read behind that doubt, or in one batch with
/// it. The correction's line keeps the newer doubt, and the first statement says alone that it was typed before the
/// correction. A daemon that records the contest which it reads last shows the older words in the doubt's place, and one
/// that gives the contest to the first source of a batch does so in the batch.
#[tokio::test]
async fn earlier_words_take_the_place_of_no_newer_contest() {
    if ran_in_a_child("typed_early::earlier_words_take_the_place_of_no_newer_contest") {
        return;
    }
    for is_batch in [false, true] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        let doubting = if is_batch { PI_SESSION } else { opencode };
        offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
        offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
        extract_on(&daemon, opencode, no_links).await;
        offer_on(&daemon, doubting, ("typed-3", "user", DOUBT)).await;
        if !is_batch {
            extract_on(&daemon, opencode, |offered| {
                doubts(offered, DOUBT, CORRECTION)
            })
            .await;
        }
        answer_on(&daemon, PI_SESSION, |work, prompt| {
            let offered = &prompt["existing_memories"];
            let mut answer: Value = serde_json::from_str(&whole_answer(work)).unwrap();
            let decisions = answer["decisions"].as_array_mut().unwrap();
            assert_eq!(decisions.len(), 1 + usize::from(is_batch), "{prompt}");
            decisions[0]["memories"][0]["replaces"] = offered_id(offered, CORRECTION);
            if let Some(doubting) = decisions.get_mut(1) {
                doubting["memories"] = json!([doubts(offered, DOUBT, CORRECTION)]);
            }
            answer
        })
        .await;
        let (doubt, _) = record_of(&daemon, DOUBT).await;
        let (rule, record) = record_of(&daemon, CORRECTION).await;
        assert_eq!(
            (
                &record["contested_by"]["memory"],
                record["contested_by"].get("said_before")
            ),
            (&doubt, None),
            "in one batch: {is_batch}: {record}"
        );
        let order = format!(
            " (typed before {}, which stands): User stated: {FIRST}",
            rule.as_str().unwrap()
        );
        let block = next_block(&daemon).await;
        assert!(block.contains(&order), "{order} in {block}");
        daemon.shutdown().await;
    }
}

/// The user states the words of the first statement again behind the correction, and then the first message is read,
/// whose answer names the correction. The stored fact holds the words, so it is what contests the correction, and it
/// was said behind it. A daemon that goes by the message that it reads says of the user's newest words that they are the
/// older ones.
#[tokio::test]
async fn words_that_the_user_said_again_behind_the_correction_contest_it_as_newer_ones() {
    if ran_in_a_child(
        "typed_early::words_that_the_user_said_again_behind_the_correction_contest_it_as_newer_ones",
    ) {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    for (id, text) in [("typed-2", CORRECTION), ("typed-3", FIRST)] {
        offer_on(&daemon, opencode, (id, "user", text)).await;
        extract_on(&daemon, opencode, no_links).await;
    }
    extract_on(
        &daemon,
        PI_SESSION,
        |offered| json!({"replaces": offered_id(offered, CORRECTION)}),
    )
    .await;
    let (again, _) = record_of(&daemon, FIRST).await;
    let (_, record) = record_of(&daemon, CORRECTION).await;
    let contest = &record["contested_by"];
    assert_eq!(
        (&contest["memory"], contest.get("said_before")),
        (&again, None),
        "{record}"
    );
    daemon.shutdown().await;
}

/// The late statement stands beside the correction, and the user says its words again behind both. They are her newest
/// ones now: its line names no later rule, and the correction's says no more that they were said before it. The answer
/// for that repeat names the statement as its copy, or holds no memory, or gives beside the copy what the message says
/// against the statement, which one row then holds with the repeat. A repeat that waited in the other harness, and
/// was typed ahead of the correction too, is read first and changes neither line. The row keeps the commit that first
/// recorded the statement, also where nothing waits and no repeat is recorded. A daemon that keeps the record of the
/// first reading says of what the user said last that it is older than the correction, and one that takes each repeat
/// for a newer word drops the order for the one that waited.
#[tokio::test]
async fn late_words_that_the_user_says_again_behind_the_correction_are_her_newest() {
    if ran_in_a_child(
        "typed_early::late_words_that_the_user_says_again_behind_the_correction_are_her_newest",
    ) {
        return;
    }
    let names_it = |offered: &Value| json!({"duplicate_of": offered_id(offered, FIRST)});
    let doubts_it =
        |offered: &Value| json!([against(offered, FIRST, &[]), doubts(offered, DOUBT, FIRST)]);
    for (again, answer) in [
        (FIRST.to_owned(), &names_it as Answer<'_>),
        (FIRST.to_owned(), &none),
        (format!("{FIRST} {DOUBT}"), &doubts_it),
    ] {
        let daemon = start().await;
        let opencode = (bind_opencode(&daemon).await, SECOND);
        offer_on(&daemon, opencode, ("waits", "user", FIRST)).await;
        store_the_second_first(&daemon, ("user", CORRECTION), no_links).await;
        extract_on(&daemon, PI_SESSION, replaces).await;
        assert_the_correction_stands(&daemon).await;
        let late = record_of(&daemon, FIRST).await;
        let row = memories_of(&daemon, "explicit_search", FIRST)
            .await
            .remove(0);
        extract_on(&daemon, opencode, names_it).await;
        assert_eq!(record_of(&daemon, FIRST).await, late);
        assert_the_correction_stands(&daemon).await;

        offer_on(&daemon, PI_SESSION, ("typed-3", "user", &again)).await;
        extract_on(&daemon, PI_SESSION, answer).await;
        let (newest, record) = record_of(&daemon, FIRST).await;
        let (_, rule) = record_of(&daemon, CORRECTION).await;
        let contest = &rule["contested_by"];
        assert_eq!(
            (
                record.get("typed_before"),
                record.get("contested_by").is_some(),
                &contest["memory"],
                contest.get("said_before")
            ),
            (None, again.contains(DOUBT), &newest, None),
            "{record} {rule}"
        );
        assert_eq!(record["stated_seq"], row["object"]["created_commit_seq"]);
        let block = next_block(&daemon).await;
        assert!(
            !block.contains("typed before") && !block.contains("said before"),
            "{block}"
        );
        daemon.shutdown().await;
    }
}

/// The late statement stands beside the correction. The user says its words again, and that message waits while two others
/// are read: an unrelated rule, and a report that contests it. The repeat was said behind the correction, whatever was
/// said behind the repeat, so the statement is the user's newest word. A daemon that asks whether any listed statement is
/// later than the repeat keeps the order that no longer holds.
#[tokio::test]
async fn a_repeat_of_late_words_is_dated_by_the_rule_that_they_name() {
    if ran_in_a_child("typed_early::a_repeat_of_late_words_is_dated_by_the_rule_that_they_name") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    store_the_second_first(&daemon, ("user", CORRECTION), no_links).await;
    extract_on(&daemon, PI_SESSION, replaces).await;
    assert_the_correction_stands(&daemon).await;
    offer_on(&daemon, opencode, ("again", "user", FIRST)).await;
    offer_on(&daemon, PI_SESSION, ("nightly", "user", NIGHTLY)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, PI_SESSION, ("doubt", "user", DOUBT)).await;
    extract_on(&daemon, PI_SESSION, |offered| {
        doubts(offered, DOUBT, NIGHTLY)
    })
    .await;
    extract_on(
        &daemon,
        opencode,
        |offered| json!({"duplicate_of": offered_id(offered, FIRST)}),
    )
    .await;
    let (newest, record) = record_of(&daemon, FIRST).await;
    let (_, rule) = record_of(&daemon, CORRECTION).await;
    let contest = &rule["contested_by"];
    assert_eq!(
        (
            record.get("typed_before"),
            &contest["memory"],
            contest.get("said_before")
        ),
        (None, &newest, None),
        "{record} {rule}"
    );
    daemon.shutdown().await;
}

/// The late statement contests the correction, and a later message states an unrelated rule again and doubts the late
/// statement, whose row that writes anew. The correction follows it to that row and still says that the words were said
/// before it. A daemon that takes each new row for a repeat drops the order.
#[tokio::test]
async fn a_doubt_of_late_words_leaves_their_order() {
    if ran_in_a_child("typed_early::a_doubt_of_late_words_leaves_their_order") {
        return;
    }
    let daemon = start().await;
    offer_on(&daemon, PI_SESSION, ("nightly", "user", NIGHTLY)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    store_the_second_first(&daemon, ("user", CORRECTION), no_links).await;
    extract_on(&daemon, PI_SESSION, replaces).await;
    let (late, _) = record_of(&daemon, FIRST).await;
    let both = format!("{NIGHTLY} {DOUBT}");
    offer_on(&daemon, PI_SESSION, ("both", "user", &both)).await;
    extract_on(&daemon, PI_SESSION, |offered| {
        json!([
            against(offered, NIGHTLY, &[]),
            doubts(offered, DOUBT, FIRST)
        ])
    })
    .await;
    assert_ne!(record_of(&daemon, FIRST).await.0, late);
    let (doubted, record) = record_of(&daemon, FIRST).await;
    let (correction, rule) = record_of(&daemon, CORRECTION).await;
    let contest = &rule["contested_by"];
    assert_eq!(
        (&contest["memory"], &contest["said_before"]),
        (&doubted, &json!(true)),
        "{rule}"
    );
    assert_eq!(
        newest(&daemon, &record["typed_before"]),
        correction,
        "{record}"
    );
    daemon.shutdown().await;
}

/// The user typed the first statement twice ahead of the correction, and a message of an observed route waits between the
/// two. Both are read behind the correction. The second is recorded as the newest message of the statement, which stays
/// older than the correction, on both lines. A daemon that takes each recorded repeat for the user's newest word drops
/// the order.
#[tokio::test]
async fn late_words_said_twice_ahead_of_the_correction_stay_older_than_it() {
    if ran_in_a_child(
        "typed_early::late_words_said_twice_ahead_of_the_correction_stay_older_than_it",
    ) {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    let observed = RouteHandle {
        channel: 13,
        epoch: 1,
    };
    let identity = route_identity(daemon.project(), daemon::OBSERVATIONAL_HARNESS, "observed");
    assert!(matches!(
        daemon.handler().bind(observed, identity).await,
        BindOutcome::Accept
    ));
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    fail_the_next_call(&daemon).await;
    offer_on(&daemon, (observed, "observed"), ("waits", "user", OTHER)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", FIRST)).await;
    kernel::test_clock::step(-MINUTE_MS);
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", CORRECTION)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    kernel::test_clock::step(MINUTE_MS + PAST_THE_BACKOFF_MS);
    extract_on(&daemon, PI_SESSION, replaces).await;
    extract_on(
        &daemon,
        opencode,
        |offered| json!({"duplicate_of": offered_id(offered, FIRST)}),
    )
    .await;
    let (_, record) = record_of(&daemon, FIRST).await;
    assert_eq!(record["stated_again"]["message"], "typed-2", "{record}");
    assert_the_correction_stands(&daemon).await;
    daemon.shutdown().await;
}

/// The user corrects the rule once more behind the late reading, and then marks that correction stale. The late
/// statement's line names the rule that stands by now, and none once none stands. A daemon that names the rule of the
/// record alone says nothing behind the second correction, and one that does not ask whether the rule stands names a rule
/// that the user took back. One that looks for the word `ended_by` in the record takes the rule's message id for an end.
#[tokio::test]
async fn a_late_statements_line_names_the_rule_that_stands_by_now() {
    if ran_in_a_child("typed_early::a_late_statements_line_names_the_rule_that_stands_by_now") {
        return;
    }
    let daemon = start().await;
    store_the_second_first(&daemon, ("user", CORRECTION), no_links).await;
    extract_on(&daemon, PI_SESSION, replaces).await;
    assert_the_correction_stands(&daemon).await;
    offer_on(&daemon, PI_SESSION, ("ended_by", "user", THIRD)).await;
    extract_on(
        &daemon,
        PI_SESSION,
        |offered| json!({"replaces": offered_id(offered, CORRECTION)}),
    )
    .await;
    let (late, _) = record_of(&daemon, FIRST).await;
    let (third, _) = record_of(&daemon, THIRD).await;
    let line = |order: &str| format!(r"\n{}{order}: User stated: {FIRST}", late.as_str().unwrap());
    let order = format!(" (typed before {}, which stands)", third.as_str().unwrap());
    let block = next_block(&daemon).await;
    assert!(block.contains(&line(&order)), "{block}");
    mark(&daemon, "mark_stale", &third).await;
    let block = next_block(&daemon).await;
    assert!(block.contains(&line("")), "{block}");
    daemon.shutdown().await;
}

/// A batch holds the first statement and a further correction of the rule that both name. A reading gives the late words
/// too, under another category, and stores them no more than the extraction does. What else stands in their message is
/// delivered. A daemon that asks the extractor's memories alone stores the reading's.
#[tokio::test]
async fn a_reading_writes_no_late_words_beside_a_rule_that_the_batch_replaces() {
    let readings = json!({"statement_reading": {"enabled": true}});
    if ran_in_a_child_with(
        "typed_early::a_reading_writes_no_late_words_beside_a_rule_that_the_batch_replaces",
        readings,
    ) {
        return;
    }
    let nothing = |_: &Value, _: &Value| json!({"statements": []});
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    let typed = format!("{FIRST} {OTHER}");
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", &typed)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    answer_on(&daemon, opencode, nothing).await;
    extract_on(&daemon, opencode, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", THIRD)).await;
    let said = |quote: &str| json!({"quote": quote, "holds": "lasting", "speaker": "user", "category": "CONFIG_VALUES"});
    let both = json!({"statements": [said(FIRST), said(OTHER)]});
    answer_on(&daemon, PI_SESSION, |_, _| both.clone()).await;
    answer_on(&daemon, PI_SESSION, nothing).await;
    answer_on(&daemon, PI_SESSION, |work, prompt| {
        let correction = offered_id(&prompt["existing_memories"], CORRECTION);
        let mut answer: Value = serde_json::from_str(&whole_answer(work)).unwrap();
        for decision in answer["decisions"].as_array_mut().unwrap() {
            decision["memories"][0]["replaces"] = correction.clone();
        }
        answer["decisions"][0]["memories"][0]["quote"] = json!(FIRST);
        answer
    })
    .await;
    assert_eq!(
        (
            stored_of(&daemon, FIRST).await,
            delivered_of(&daemon, OTHER).await,
            delivered_of(&daemon, THIRD).await,
            stored_of(&daemon, CORRECTION).await
        ),
        (0, 1, 1, 0)
    );
    daemon.shutdown().await;
}

/// The same batch, where the late words contest an older rule as well, which stands. They are not withheld, since no
/// other row holds that contest. The batch moved the rule that they name, so their message is read again, and names the
/// further correction. A daemon that withholds each late statement beside a replaced rule drops the contest.
#[tokio::test]
async fn late_words_that_contest_a_standing_rule_too_are_read_again_behind_the_batch() {
    if ran_in_a_child(
        "typed_early::late_words_that_contest_a_standing_rule_too_are_read_again_behind_the_batch",
    ) {
        return;
    }
    const NIGHTLY: &str = "The staging server restarts nightly.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, opencode, ("typed-0", "user", NIGHTLY)).await;
    extract_on(&daemon, opencode, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", FIRST)).await;
    offer_on(&daemon, opencode, ("typed-2", "user", CORRECTION)).await;
    extract_on(&daemon, opencode, no_links).await;
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", THIRD)).await;
    for rule in [CORRECTION, THIRD] {
        answer_on(&daemon, PI_SESSION, |work, prompt| {
            let offered = &prompt["existing_memories"];
            let mut answer: Value = serde_json::from_str(&whole_answer(work)).unwrap();
            for decision in answer["decisions"].as_array_mut().unwrap() {
                decision["memories"][0]["replaces"] = offered_id(offered, rule);
            }
            answer["decisions"][0]["memories"][0]["contests"] =
                json!([offered_id(offered, NIGHTLY)]);
            answer
        })
        .await;
        kernel::test_clock::step(PAST_THE_BACKOFF_MS);
    }
    assert_kept_in_order(&daemon, THIRD, FIRST).await;
    let (late, _) = record_of(&daemon, FIRST).await;
    let (_, nightly) = record_of(&daemon, NIGHTLY).await;
    assert_eq!(nightly["contested_by"]["memory"], late, "{nightly}");
    daemon.shutdown().await;
}

/// A plan stands, contested by an older plan that was read late, and the user states it again while another message
/// waits. The repeat is recorded as its newest statement, as of a plan that nothing contests, and the contest stays: work
/// in progress settles none. A daemon that takes the plan for a doubted one records no repeat, and a plan typed between
/// the two then ends the plan that she stated last. One that settles lifts the contest.
#[tokio::test]
async fn a_plan_that_older_words_contest_is_stated_again() {
    if ran_in_a_child("typed_early::a_plan_that_older_words_contest_is_stated_again") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, opencode, ("typed-1", "user", OTHER_PLAN)).await;
    offer_on(&daemon, PI_SESSION, ("typed-2", "user", PLAN)).await;
    extract_on(&daemon, PI_SESSION, a_plan).await;
    extract_on(
        &daemon,
        opencode,
        |offered| json!({"lifetime": "current_work", "replaces": offered_id(offered, PLAN)}),
    )
    .await;
    let (_, contested) = record_of(&daemon, PLAN).await;
    assert_eq!(
        contested["contested_by"]["said_before"], true,
        "{contested}"
    );
    offer_on(&daemon, opencode, ("typed-3", "user", OTHER)).await;
    offer_on(&daemon, PI_SESSION, ("typed-4", "user", PLAN)).await;
    extract_on(&daemon, PI_SESSION, a_copy_of_the_plan).await;
    let (_, again) = record_of(&daemon, PLAN).await;
    assert_eq!(
        (&again["stated_again"]["message"], &again["contested_by"]),
        (&json!("typed-4"), &contested["contested_by"]),
        "{again}"
    );
    daemon.shutdown().await;
}
