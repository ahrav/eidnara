//! What one message says of a rule that it states again, while another message waits ahead of it.

use super::*;

/// A sentence that contests the rule in the message that states it again.
const DOUBT: &str = "The staging server answered on port 6000 today.";
/// A rule that another rule can contest.
const NIGHTLY: &str = "The staging server restarts nightly.";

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
