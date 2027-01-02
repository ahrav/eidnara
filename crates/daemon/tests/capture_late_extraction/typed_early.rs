//! What one message says of a rule that it states again, while another message waits ahead of it.

use super::*;

/// A sentence that contests the rule in the message that states it again.
const DOUBT: &str = "The staging server answered on port 6000 today.";

/// An answer that holds `text` as a passing remark which contests the offered memory of `rule`.
fn doubts(offered: &Value, text: &str, rule: &str) -> Value {
    json!({"category": "PROJECT_RULES", "speaker": "user", "content": text, "quote": text, "lifetime": "status",
        "contests": [offered_id(offered, rule)]})
}

/// One message states a rule again, while another message waits ahead of it, and says what speaks against the rule. One
/// row of the rule holds both: the repeat as its newest statement, and the contest. A daemon that passes the rule over
/// for the contest once the repeat wrote its row anew drops the contest, and one that records the contest alone drops
/// the repeat.
#[tokio::test]
async fn a_rule_stated_again_in_a_message_that_doubts_it_holds_the_repeat_and_the_contest() {
    if ran_in_a_child(
        "typed_early::a_rule_stated_again_in_a_message_that_doubts_it_holds_the_repeat_and_the_contest",
    ) {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    offer_on(&daemon, PI_SESSION, ("typed-1", "user", RULE)).await;
    extract_on(&daemon, PI_SESSION, no_links).await;
    offer_on(&daemon, opencode, ("typed-2", "user", OTHER)).await;
    let both = format!("{RULE} {DOUBT}");
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", &both)).await;
    extract_on(&daemon, PI_SESSION, |offered| {
        json!([copy(offered), doubts(offered, DOUBT, RULE)])
    })
    .await;
    let (doubt, _) = record_of(&daemon, DOUBT).await;
    let (_, rule) = record_of(&daemon, RULE).await;
    assert_eq!(
        (
            &rule["stated_again"]["message"],
            &rule["contested_by"],
            memories_of(&daemon, "auto_inject", RULE).await[0]["object"]["source_revision"]
                .as_i64()
        ),
        (
            &json!("typed-3"),
            &json!({"memory": doubt, "stated_seq": 1, "session": SESSION}),
            Some(2)
        ),
        "{rule}"
    );
    daemon.shutdown().await;
}

/// One message states two rules again, while another message waits ahead of it, and its answer has each contest the
/// other. Such contests have no order and are not recorded. The repeats are. A daemon that leaves a repeat to the
/// contest of its row loses both.
#[tokio::test]
async fn two_rules_stated_again_against_each_other_hold_their_repeats() {
    if ran_in_a_child("typed_early::two_rules_stated_again_against_each_other_hold_their_repeats") {
        return;
    }
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    for (id, rule) in [("typed-0", FIRST), ("typed-1", RULE)] {
        offer_on(&daemon, PI_SESSION, (id, "user", rule)).await;
        extract_on(&daemon, PI_SESSION, no_links).await;
    }
    offer_on(&daemon, opencode, ("typed-2", "user", OTHER)).await;
    let both = format!("{FIRST} {RULE}");
    offer_on(&daemon, PI_SESSION, ("typed-3", "user", &both)).await;
    extract_on(&daemon, PI_SESSION, |offered| {
        let against = |words: &str, other: &str| {
            json!({"content": words, "quote": words, "duplicate_of": offered_id(offered, words),
                "contests": [offered_id(offered, other)]})
        };
        json!([against(FIRST, RULE), against(RULE, FIRST)])
    })
    .await;
    for rule in [FIRST, RULE] {
        let (_, record) = record_of(&daemon, rule).await;
        assert_eq!(
            (
                &record["stated_again"]["message"],
                record.get("contested_by")
            ),
            (&json!("typed-3"), None),
            "{record}"
        );
    }
    daemon.shutdown().await;
}

/// One message states a rule again, contests another rule with it, and repeats a remark that the user marked stale while
/// the model answered, as what speaks against the first. A marked observation contests nothing. The repeat is recorded
/// on the first rule, and the other one names the row that the repeat wrote as what contests it. A daemon that waits for
/// the contest which the commit then leaves out writes the repeat behind the other contest, which names a row that is gone.
#[tokio::test]
async fn a_rule_stated_again_beside_a_doubt_that_was_marked_stale_contests_by_its_new_row() {
    if ran_in_a_child(
        "typed_early::a_rule_stated_again_beside_a_doubt_that_was_marked_stale_contests_by_its_new_row",
    ) {
        return;
    }
    const NIGHTLY: &str = "The staging server restarts nightly.";
    let daemon = start().await;
    let opencode = (bind_opencode(&daemon).await, SECOND);
    for (id, text) in [("typed-0", RULE), ("typed-1", NIGHTLY), ("typed-2", DOUBT)] {
        offer_on(&daemon, PI_SESSION, (id, "user", text)).await;
        extract_on(&daemon, PI_SESSION, no_links).await;
    }
    offer_on(&daemon, opencode, ("typed-3", "user", OTHER)).await;
    let both = format!("{RULE} {DOUBT}");
    offer_on(&daemon, PI_SESSION, ("typed-4", "user", &both)).await;
    let work = next(&daemon).await;
    let (remark, _) = record_of(&daemon, DOUBT).await;
    mark(&daemon, "mark_stale", &remark).await;
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let offered = &prompt["existing_memories"];
    let mut answer: Value = serde_json::from_str(&whole_answer(&work)).unwrap();
    let mut repeat = copy(offered);
    repeat["category"] = json!("PROJECT_RULES");
    repeat["speaker"] = json!("user");
    repeat["contests"] = json!([offered_id(offered, NIGHTLY)]);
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
        (
            &record["stated_again"]["message"],
            record.get("contested_by")
        ),
        (&json!("typed-4"), None),
        "{record}"
    );
    let (_, nightly) = record_of(&daemon, NIGHTLY).await;
    assert_eq!(nightly["contested_by"]["memory"], rule, "{nightly}");
    daemon.shutdown().await;
}
