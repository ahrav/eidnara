//! Version 2's `write` on the gateway, which this build denies: the test against [`Workspaces`], the double of the
//! seam, holds that no `write` calls the daemon and that nothing of one reaches the log.

use portable_contract::{Request, decode_request};
use portable_gateway::Served;
use serde_json::json;

use super::reach::{Bound, Workspaces, bind_of};
use super::scripted::read_request;

/// The three forms of a `write` of the source, those with a pair for the key.
fn writes(handle: &str, source: &str, key: &str) -> [Request; 3] {
    let pair = format!(r#""key":"{key}","revision":1"#);
    let content = r#""content":{"category":"DECISION","summary":"a velvet harbor","rationale":"a copper lantern"}"#;
    [
        format!(r#""put":{{{content}}}"#),
        format!(r#""correct":{{{pair},{content}}}"#),
        format!(r#""retire":{{{pair}}}"#),
    ]
    .map(|form| {
        let line = format!(
            r#"{{"write":{{"request_id":"w-1","handle":"{handle}","source":"{source}","write_id":"a-lamp","deadline_ms":1000,{form}}}}}"#
        );
        decode_request(line.as_bytes()).expect("a `write`")
    })
}

/// The binding is of version 2, its Bind listed `write` and `memory`, and the key is a stored one or none that was
/// written: every `write` is `denied`, with no call, as one of an alias and one under another handle are. The Read
/// behind them is the control of the calls. The log holds the outcome and nothing else of a `write`.
#[tokio::test]
async fn every_write_is_denied_with_no_call_and_its_text_reaches_no_log() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    double.write("w-a", 1, "in-a", "alpha");
    let mut bind = bind_of("ws-own", &["a"]);
    bind.operations.push("write".to_owned());
    let mut bound = Bound::reached_by(&double, &bind, &[("a", "w-a")]).await;
    let handle = bound.handle.clone();
    let requests = [
        writes(&handle, "memory", "own"),
        writes(&handle, "memory", "unwritten"),
        writes(&handle, "a", "in-a"),
        writes("another-handle", "memory", "own"),
    ]
    .concat();
    let count = requests.len();
    double.store().calls.clear();
    let (served, answers, log) = bound.serve(&requests).await;
    assert_eq!(served, Served::Ended);
    let denied = json!({"request_id": "w-1", "outcome": "denied"});
    assert_eq!(answers, vec![denied; count]);
    assert_eq!(double.store().calls, []);
    for line in &log[..count] {
        assert_eq!(line["outcome"], "denied", "{line}");
    }
    let log = json!(log).to_string();
    for held in ["a-lamp", "own", "in-a", "velvet", "copper", handle.as_str()] {
        assert!(!log.contains(held), "{held}: {log}");
    }
    let read = Request::Read(read_request(&handle, "own", 1, 1000));
    let (_, answers, _) = bound.serve(&[read]).await;
    assert_eq!(answers[0]["outcome"], "content");
    assert!(!double.store().calls.is_empty());
}
