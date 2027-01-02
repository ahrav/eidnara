//! The five words that version 2 names for the optional capabilities, on the gateway over [`Workspaces`], the double of the
//! seam: `capture`, which this build serves where `infer` stands beside it, and `select`, `summarize` and `edit`, which it
//! does not.

use portable_contract::{BindAnswer, BindBody};
use portable_gateway::{Served, serve};
use serde_json::json;

use super::reach::{Bound, Workspaces, bind_of};
use super::scripted::json_lines;

const WORDS: [&str; 5] = ["capture", "select", "summarize", "edit", "infer"];

/// The words that name no request: a `capture` is one.
const UNREQUESTED: [&str; 4] = ["select", "summarize", "edit", "infer"];

/// A Bind that lists the words is answered as one that lists none, but where it is of version 3 and lists `capture` and no
/// `infer`: its answer names `capture` under `unsupported`, whatever its `sources` hold. The handle alone, which each Bind
/// draws, is left out of the comparison.
#[tokio::test]
async fn a_bind_lacks_capture_alone_of_the_words_and_only_for_want_of_infer() {
    let double = Workspaces::default();
    let answered = async |version: u32, sources: &[&str], words: &[&str]| {
        let mut bind = bind_of("ws-own", &[]);
        bind.versions = vec![version];
        bind.sources = sources.iter().map(|source| (*source).to_owned()).collect();
        bind.operations
            .extend(words.iter().map(|word| (*word).to_owned()));
        let mut answer: BindAnswer = Bound::new(&double, &bind).await.answer;
        let BindBody::Bound {
            version: bound,
            handle,
            ..
        } = &mut answer.body
        else {
            panic!("the Bind is refused: {answer:?}");
        };
        assert_eq!(*bound, version);
        handle.clear();
        json!(answer)
    };
    let lacking = json!([{"operation": "capture", "reason": "needs_inference"}]);
    for sources in [&["memory"][..], &["host_records"]] {
        let of_1 = answered(1, sources, &[]).await;
        let of_2 = answered(2, sources, &[]).await;
        let of_3 = answered(3, sources, &[]).await;
        for plain in [&of_1, &of_2, &of_3] {
            assert_eq!(plain.get("unsupported"), None);
        }
        assert_eq!(answered(1, sources, &WORDS).await, of_1);
        assert_eq!(answered(1, sources, &WORDS[..4]).await, of_1);
        assert_eq!(answered(2, sources, &WORDS).await, of_2);
        assert_eq!(answered(2, sources, &WORDS[..4]).await, of_2);
        assert_eq!(answered(3, sources, &WORDS).await, of_3);
        assert_eq!(answered(3, sources, &UNREQUESTED).await, of_3);
        assert_eq!(answered(3, sources, &UNREQUESTED[..3]).await, of_3);
        for words in [&WORDS[..1], &WORDS[..4]] {
            let mut answer = answered(3, sources, words).await;
            let named = answer.as_object_mut().unwrap().remove("unsupported");
            assert_eq!(named.as_ref(), Some(&lacking), "{words:?}");
            assert_eq!(answer, of_3, "{words:?}");
        }
    }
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
    let input: String = UNREQUESTED.into_iter().map(line).collect();
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve(&mut bound.gateway, input.as_bytes(), &mut output, &mut log).await;
    assert_eq!(served.unwrap(), Served::Ended);
    let refused = |word| json!({"request_id": word, "refusal": "malformed_request"});
    assert_eq!(json_lines(output), UNREQUESTED.map(refused));
    assert_eq!(double.store().seam_calls, before);
    // Each line holds the members of a whole Find, so it is refused for its name: one that lacked a member of a request it
    // named would be refused with another fault.
    for line in &json_lines(log)[..UNREQUESTED.len()] {
        assert_eq!(line["fault"], json!({"what": "no_operation"}), "{line}");
    }
    // The control: a Find of the same binding calls the daemon and finds the memory.
    let found = bound.find(&["memory"], "alpha", 5).await;
    assert_eq!(found["results"][0]["key"], "own", "{found}");
    assert!(double.store().seam_calls > before);
}
