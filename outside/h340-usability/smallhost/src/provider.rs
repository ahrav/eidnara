//! The scripted provider of the small host, and the host's own account of it.

use std::time::Duration;

use serde_json::{Value, json};

use crate::{Meter, tokens};

/// Runs the piece `work` (an answer of `memory.capture.next`) by the script that `run` names, under the host's own
/// deadline. The answer is the output, where the call ended with one, and a report for the log.
pub async fn run(work: &Value, run: &Value, meter: &mut Meter) -> (Option<String>, Value) {
    let text = |name: &str| work.get(name).and_then(Value::as_str).unwrap_or("");
    let script = run.get("script").and_then(Value::as_str).unwrap_or("good");
    let delay = run.get("delay_ms").and_then(Value::as_u64).unwrap_or(0);
    let deadline = run
        .get("deadline_ms")
        .and_then(Value::as_u64)
        .unwrap_or(90_000);
    let input = tokens(text("system")) + tokens(text("prompt"));
    meter.calls += 1;
    meter.input_tokens += input;
    if delay > deadline {
        tokio::time::sleep(Duration::from_millis(deadline)).await;
        meter.cancelled_by_own_deadline += 1;
        return (
            None,
            json!({"ran": script, "ended": "own_deadline", "billed_input_tokens": input, "billed_output_tokens": 0}),
        );
    }
    tokio::time::sleep(Duration::from_millis(delay)).await;
    let output = scripted(script, text("prompt"), run);
    let billed = tokens(&output);
    meter.output_tokens += billed;
    let report = json!({"ran": script, "ended": "answered", "billed_input_tokens": input, "billed_output_tokens": billed,
        "output_bytes": output.len()});
    (Some(output), report)
}

/// The output of each script for a prompt.
fn scripted(script: &str, prompt: &str, run: &Value) -> String {
    let good = extraction(prompt);
    match script {
        "good" => good,
        "empty" => String::new(),
        "cut" => good[..good.len() / 2].to_owned(),
        "long" => {
            let bytes = run.get("bytes").and_then(Value::as_u64).unwrap_or(140_000) as usize;
            let mut long = good.clone();
            long.push_str(&" ".repeat(bytes.saturating_sub(good.len())));
            long
        }
        "prose" => "I am sorry, I cannot help with that.".to_owned(),
        "fenced" => format!("```json\n{good}\n```"),
        "prefixed" => format!("Here is the JSON you asked for:\n{good}"),
        "think" => format!("<think>The user states a rule. I will quote it.</think>\n{good}"),
        "trailing" => format!("{good}\nLet me know if you need anything else."),
        "fixed" => run
            .get("output")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        _ => good,
    }
}

/// A well-formed extraction for the prompt of an extraction: one decision for each source message, and for a user's
/// message one lasting rule that quotes the message whole. A prompt of another form (a reading) gets no memories.
fn extraction(prompt: &str) -> String {
    let parsed: Value = serde_json::from_str(prompt).unwrap_or(Value::Null);
    let messages = parsed
        .get("messages")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let decisions: Vec<Value> = messages
        .iter()
        .map(|message| {
            let text = message.get("text").and_then(Value::as_str).unwrap_or("");
            let user = message.get("role").and_then(Value::as_str) == Some("user");
            let memories = if user && !text.is_empty() && text.len() <= 2_048 {
                json!([{"category": "PROJECT_RULES", "content": text, "quote": text, "speaker": "user", "lifetime": "lasting"}])
            } else {
                json!([])
            };
            json!({"message_id": message.get("id"), "memories": memories})
        })
        .collect();
    json!({"version": 1, "decisions": decisions}).to_string()
}
