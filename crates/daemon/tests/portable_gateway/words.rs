//! The words that version 2 names and this build serves none of, on the gateway over [`Workspaces`], the double of the
//! seam: `capture`, `select`, `summarize`, `edit` and `infer`.

use portable_contract::{BindAnswer, BindBody};
use portable_gateway::{Served, serve};
use serde_json::json;

use super::reach::{Bound, Workspaces, bind_of};
use super::scripted::json_lines;

const WORDS: [&str; 5] = ["capture", "select", "summarize", "edit", "infer"];

/// With `infer` and without it. The handle alone, which each Bind draws, is left out of the comparison.
#[tokio::test]
async fn a_bind_that_lists_the_words_is_answered_as_one_that_lists_none() {
    let double = Workspaces::default();
    let answered = async |words: &[&str]| {
        let mut bind = bind_of("ws-own", &[]);
        bind.operations
            .extend(words.iter().map(|word| (*word).to_owned()));
        let mut answer: BindAnswer = Bound::new(&double, &bind).await.answer;
        let BindBody::Bound {
            version, handle, ..
        } = &mut answer.body
        else {
            panic!("the Bind is refused: {answer:?}");
        };
        assert_eq!(*version, 2);
        handle.clear();
        json!(answer)
    };
    let plain = answered(&[]).await;
    assert_eq!(plain.get("unsupported"), None);
    assert_eq!(answered(&WORDS).await, plain);
    assert_eq!(answered(&WORDS[..4]).await, plain);
}

#[tokio::test]
async fn a_line_named_for_a_word_is_refused_under_its_id_with_no_call() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    let mut bind = bind_of("ws-own", &[]);
    bind.operations.extend(WORDS.map(str::to_owned));
    let mut bound = Bound::new(&double, &bind).await;
    let before = double.store().seam_calls;
    let line = |word: &str| {
        let request = json!({"request_id": word, "handle": bound.handle, "query": "alpha", "sources": ["memory"],
            "limit": 5, "deadline_ms": 1000});
        json!({ word: request }).to_string() + "\n"
    };
    let input: String = WORDS.into_iter().map(line).collect();
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve(&mut bound.gateway, input.as_bytes(), &mut output, &mut log).await;
    assert_eq!(served.unwrap(), Served::Ended);
    let refused = |word| json!({"request_id": word, "refusal": "malformed_request"});
    assert_eq!(json_lines(output), WORDS.map(refused));
    assert_eq!(double.store().seam_calls, before);
    // Each line holds the members of a whole Find, so it is refused for its name: one that lacked a member of a request it
    // named would be refused with another fault.
    for line in &json_lines(log)[..WORDS.len()] {
        assert_eq!(line["fault"], json!({"what": "no_operation"}), "{line}");
    }
    // The control: a Find of the same binding calls the daemon and finds the memory.
    let found = bound.find(&["memory"], "alpha", 5).await;
    assert_eq!(found["results"][0]["key"], "own", "{found}");
    assert!(double.store().seam_calls > before);
}
