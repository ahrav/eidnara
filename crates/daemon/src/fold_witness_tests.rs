//! Same-session fold witness (roadmap, campaign owner queue row 103 (2)).
//!
//! On a 1,000,000-token model window, Pi's own compaction waits until about 984k tokens.
//! Eidnara folds the head of a session as soon as the messages after its last history segment
//! reach the window cap of 800 blocks, whatever the session's token use
//! (`history_summarizer_archive::WINDOW_CAP_BLOCKS`; `TriggerReason::WindowCap`). Its cut keeps
//! the newest suffix that fits within half the cap, so an answer the agent gave early in a long,
//! tool-heavy session goes to the history summarizer, and the raw message leaves the served
//! array once that fold is applied.
//!
//! The producer here is the test stub, so this pins the trigger and the cut only. It decides
//! nothing about what a real summary keeps of the answer.

use super::*;
use crate::history_summarizer_archive::{HALF_CAP_BLOCKS, WINDOW_CAP_BLOCKS};

/// The model window of Opus 5.5 in Pi, in tokens.
const ONE_MILLION: u64 = 1_000_000;
/// The input token use the pass reports: a tenth of a percent of the window.
const LOW_USE: u64 = 1_000;
/// The ordinal of the agent's early answer.
const ANSWER_AT: u64 = 20;
const ANSWER: &str = "We told them three things: the cutover is Friday at 18:00 UTC, the rollback is plan B, and the replica listens on port 5433.";

/// A session of `last` small messages whose message `ANSWER_AT` is the agent's answer.
fn session_with_an_early_answer(last: u64) -> Vec<IngressMessage> {
    (1..=last)
        .map(|ordinal| {
            if ordinal == ANSWER_AT {
                wire_with_role(&format!("m{ordinal}"), ordinal, "assistant", ANSWER)
            } else {
                ck(
                    &format!("m{ordinal}"),
                    ordinal,
                    &format!("message {ordinal}"),
                )
            }
        })
        .collect()
}

async fn low_use_pass(handler: &Handler, messages: &[IngressMessage]) -> Value {
    call_transform_request(
        handler,
        request_with_usage(messages.to_vec(), LOW_USE, ONE_MILLION),
    )
    .await
}

/// Below the cap, at the same token use on the same window, nothing folds: the block count, not
/// token pressure, is what folds the session in the next test.
#[tokio::test(flavor = "current_thread")]
async fn below_the_block_cap_a_low_use_session_on_a_million_token_window_does_not_fold() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let _ = low_use_pass(&handler, &session_with_an_early_answer(10)).await;
    let below = session_with_an_early_answer(WINDOW_CAP_BLOCKS as u64 - 10);
    let response = low_use_pass(&handler, &below).await;
    assert_eq!(response["history_summarizer"]["fired"], false, "{response}");
    assert_eq!(producer.starts.load(Ordering::SeqCst), 0);
    assert!(store.load_history_segments("ses").unwrap().is_empty());
}

/// At the cap, the same session folds at a tenth of a percent of its window, and the early
/// answer is inside the cut: the summarizer receives it, and the published segment covers it.
#[tokio::test(flavor = "current_thread")]
async fn at_the_block_cap_an_early_answer_folds_out_at_low_token_use() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let _ = low_use_pass(&handler, &session_with_an_early_answer(10)).await;
    let messages = session_with_an_early_answer(WINDOW_CAP_BLOCKS as u64 + 20);

    let response = low_use_pass(&handler, &messages).await;
    assert_eq!(response["history_summarizer"]["fired"], true, "{response}");
    assert_eq!(
        response["history_summarizer"]["reason"], "window_cap",
        "{response}"
    );
    wait_for_count(&producer.starts, 1).await;
    wait_for_history_summarizer_state(&store, |state| {
        state.firing_seq >= 1 && state.state == HistorySummarizerPhase::Idle
    })
    .await;

    // The cut ends before the newest suffix that fits within half the cap.
    let cut_end = messages.len() as u64 - HALF_CAP_BLOCKS as u64;
    assert!(
        ANSWER_AT < cut_end,
        "the answer is older than the kept suffix"
    );

    let prompts = producer.prompts.lock().unwrap().clone();
    let prompt = prompts.first().expect("the summarizer was started");
    let (first, last) = prompt_ordinal_range(prompt).expect("the prompt names its ordinals");
    assert!(
        first <= ANSWER_AT && ANSWER_AT <= last,
        "the summarizer's chunk {first}..={last} holds the answer"
    );
    assert!(
        prompt.contains("5433") && prompt.contains("plan B"),
        "the summarizer reads the answer's values: {prompt}"
    );

    let segments = store.load_history_segments("ses").unwrap();
    assert!(
        segments.iter().any(|segment| {
            segment.start_message <= ANSWER_AT as i64 && ANSWER_AT as i64 <= segment.end_message
        }),
        "a published segment covers the answer: {segments:?}"
    );
}
