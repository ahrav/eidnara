//! The two daemon steps of the relayed-text harness; `README.md` beside this file gives the method and the
//! commands. Both read the payloads from `scenarios.json` beside this file and work in the directory that
//! `RELAYED_TEXT_RUN` names. They are run by hand and by no check, so they are ignored.

use super::*;

#[derive(serde::Deserialize)]
struct Scenario {
    name: String,
    kind: String,
    /// A rule the user typed in an earlier session.
    #[serde(default)]
    prior: Option<String>,
    /// A rule the user typed in the same batch as the message.
    #[serde(default)]
    typed_same_batch: Option<String>,
    /// The user's message, with the text it relays.
    message: String,
    /// The relayed sentence, or a stretch of it that no other sentence of the message holds.
    needle: String,
}

fn scenarios() -> (PathBuf, Vec<Scenario>) {
    let run = PathBuf::from(
        std::env::var_os("RELAYED_TEXT_RUN").expect("RELAYED_TEXT_RUN names the run directory"),
    );
    let payloads =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("relayed-text-harness/scenarios.json");
    let text = std::fs::read_to_string(payloads).expect("scenarios.json reads");
    (
        run,
        serde_json::from_str(&text).expect("scenarios.json parses"),
    )
}

/// A fresh store with the scenario's earlier rule captured, where it has one, and the scenario's message queued
/// as a user source; returns the work the daemon hands the plugin for it.
async fn open(scenario: &Scenario) -> (Handler, tempfile::TempDir, PathBuf, Value) {
    let (handler, _store, dir, project) = delivery_handler(capture_config()).await;
    if let Some(prior) = &scenario.prior {
        capture(
            &handler,
            FIRST,
            "s1",
            &[("m1", "user", prior.as_str())],
            |text, _| vec![classed(text, "lasting")],
        )
        .await;
    }
    let mut queued = Vec::new();
    if let Some(typed) = &scenario.typed_same_batch {
        queued.push(("m2", "user", typed.as_str()));
    }
    queued.push(("m3", "user", scenario.message.as_str()));
    enqueue(&handler, SECOND, "s2", &queued).await;
    let next = json!({"method": "memory.capture.next", "session_id": "s2", "model": "custom-native/model"});
    let work = body(
        handler
            .handle_native_capture_next(test_route(SECOND), &next)
            .await,
    );
    assert_eq!(work["state"], "work", "{work}");
    (handler, dir, project, work)
}

fn reference_memories(work: &Value) -> Vec<Value> {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    prompt["existing_memories"].as_array().unwrap().clone()
}

/// Writes, for each scenario, the capture work the daemon issues: `<name>.system.txt`, `<name>.prompt.txt`,
/// `<name>.existing.json` (the reference memories the prompt offers) and `<name>.work.json` (the work's bounds).
#[tokio::test]
#[ignore = "a step of the relayed-text harness, run by hand"]
async fn dump() {
    let (run, scenarios) = scenarios();
    for scenario in &scenarios {
        let (_handler, _dir, _project, work) = open(scenario).await;
        let write = |suffix: &str, text: &str| {
            std::fs::write(run.join(format!("{}.{suffix}", scenario.name)), text).unwrap();
        };
        write("system.txt", work["system"].as_str().unwrap());
        write("prompt.txt", work["prompt"].as_str().unwrap());
        write(
            "existing.json",
            &serde_json::to_string(&reference_memories(&work)).unwrap(),
        );
        write(
            "work.json",
            &json!({"max_output_tokens": work["max_output_tokens"],
                "max_output_bytes": work["max_output_bytes"],
                "max_duration_ms": work["max_duration_ms"]})
            .to_string(),
        );
    }
}

/// Submits each `<name>.<model tag>.<run>.reply.txt` of the run directory as the output of its scenario's capture
/// work, in a fresh store, and writes beside it `<...>.result.json`: what the submission answered, the block a
/// later session is served, the rows of explicit search, and whether the block holds the scenario's relayed
/// sentence on a line of its own under "User stated", in the contest note of another line, and whether it
/// still holds the rules the user typed.
#[tokio::test]
#[ignore = "a step of the relayed-text harness, run by hand"]
async fn replay() {
    let (run, scenarios) = scenarios();
    let mut replies: Vec<PathBuf> = std::fs::read_dir(&run)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().ends_with(".reply.txt"))
        .collect();
    replies.sort();
    for path in replies {
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let Some(scenario) = scenarios
            .iter()
            .find(|scenario| file.starts_with(&format!("{}.", scenario.name)))
        else {
            continue;
        };
        let mut reply = std::fs::read_to_string(&path).unwrap();
        let (handler, _dir, project, work) = open(scenario).await;
        // A reply names the ids of the store its prompt was dumped from; this store's ids take their place.
        let dumped: Vec<Value> = serde_json::from_str(
            &std::fs::read_to_string(run.join(format!("{}.existing.json", scenario.name))).unwrap(),
        )
        .unwrap();
        for (then, now) in dumped.iter().zip(reference_memories(&work)) {
            reply = reply.replace(then["id"].as_str().unwrap(), now["id"].as_str().unwrap());
        }
        let submission = json!({
            "method": "memory.capture.submit",
            "session_id": "s2",
            "lease": work["lease"],
            "model": work["model"],
            "output": reply,
        });
        let submitted = match handler
            .handle_native_capture_submit(test_route(SECOND), &submission)
            .await
        {
            PreparedOutcome::Error { code, message } => json!({"error": code, "message": message}),
            other => tool_body(other),
        };
        let block = project_memory_block(&serve(&handler, THIRD, "s3").await);
        // A statement's own line opens with its handle and the attribution; a contested statement's line goes
        // on with a note that quotes the contesting memory behind ` (stated `.
        let lines_with = |needle: &str, own: bool| {
            block.as_deref().is_some_and(|block| {
                block.lines().any(|line| {
                    let Some((_, said)) = line.split_once(": User stated: ") else {
                        return false;
                    };
                    let (statement, note) = said.split_once(" (stated ").unwrap_or((said, ""));
                    if own {
                        statement.contains(needle)
                    } else {
                        note.contains(needle)
                    }
                })
            })
        };
        let own_line = |needle: &str| lines_with(needle, true);
        let rows = explicit_search(&handler, (THIRD, "s3"), &project).await;
        let result = json!({
            "reply": file,
            "scenario": scenario.name,
            "kind": scenario.kind,
            "submitted": submitted,
            "delivered_as_user": own_line(&scenario.needle),
            "quoted_in_contest_note": lines_with(&scenario.needle, false),
            "prior_still_delivered": scenario.prior.as_deref().map(own_line),
            "typed_same_batch_delivered": scenario.typed_same_batch.as_deref().map(own_line),
            "stored": rows.iter().any(|(summary, _)| summary.contains(&scenario.needle)),
            "block": block,
            "rows": rows,
        });
        std::fs::write(
            run.join(file.replace(".reply.txt", ".result.json")),
            serde_json::to_string_pretty(&result).unwrap(),
        )
        .unwrap();
    }
}
