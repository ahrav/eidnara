//! Version 2's `write` on the gateway, which this build denies: the test against [`Workspaces`], the double of the
//! seam, holds that no `write` calls the daemon and that nothing of one reaches the log.

use portable_contract::{Request, decode_request};
use portable_gateway::Served;
use serde_json::json;

use super::reach::{Bound, Workspaces, bind_of};
use super::scripted::read_request;

/// The four forms of a `write` of the source, those with a pair for the key.
pub(super) fn writes(handle: &str, source: &str, key: &str) -> [Request; 4] {
    let pair = format!(r#""key":"{key}","revision":1"#);
    let content = r#""content":{"category":"DECISION","summary":"a velvet harbor","rationale":"a copper lantern"}"#;
    [
        format!(r#""put":{{{content}}}"#),
        format!(r#""correct":{{{pair},{content}}}"#),
        format!(r#""retire":{{{pair}}}"#),
        format!(r#""refer":{{{pair},"order":1,"fields":["a velvet harbor"]}}"#),
    ]
    .map(|form| {
        let line = format!(
            r#"{{"write":{{"request_id":"w-1","handle":"{handle}","source":"{source}","write_id":"a-lamp","deadline_ms":1000,{form}}}}}"#
        );
        decode_request(line.as_bytes()).expect("a `write`")
    })
}

/// The binding is of version 2, its Bind listed `write`, `memory` and `host_references`, and the key is a stored one or none
/// that was written: every `write` is `denied`, with no call, as one of an alias, one of `host_references` and one under another
/// handle are. The Read behind them is the control of the calls. The log holds the outcome and nothing else of a `write`.
#[tokio::test]
async fn every_write_is_denied_with_no_call_and_its_text_reaches_no_log() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    double.write("w-a", 1, "in-a", "alpha");
    let mut bind = bind_of("ws-own", &["a", "host_references"]);
    bind.operations.push("write".to_owned());
    let mut bound = Bound::reached_by(&double, &bind, &[("a", "w-a")]).await;
    let handle = bound.handle.clone();
    let requests = [
        writes(&handle, "memory", "own"),
        writes(&handle, "memory", "unwritten"),
        writes(&handle, "a", "in-a"),
        writes(&handle, "host_references", "own"),
        writes("another-handle", "memory", "own"),
    ]
    .concat();
    let count = requests.len();
    let before = double.store().seam_calls;
    let (served, answers, mut log) = bound.serve(&requests).await;
    assert_eq!(served, Served::Ended);
    let denied = json!({"request_id": "w-1", "outcome": "denied"});
    assert_eq!(answers, vec![denied; count]);
    assert_eq!(double.store().seam_calls, before);
    for line in &mut log[..count] {
        assert!(line["duration_us"].take().is_u64(), "{line}");
    }
    let noted = json!({"event": "answered", "request_id": "w-1", "outcome": "denied", "duration_us": null, "wait_us": 0});
    let ended = json!({"event": "input_ended"});
    assert_eq!(log, [vec![noted; count], vec![ended]].concat());
    let [Request::Write(mut put), ..] = writes(&handle, "memory", "own") else {
        panic!("a `put` decodes as a `write`");
    };
    put.request_id.clone_from(&put.write_id);
    let (_, _, log) = bound.serve(&[Request::Write(put)]).await;
    assert_eq!(log[0]["request_id"], "a-lamp");
    assert_eq!(json!(log).to_string().matches("a-lamp").count(), 1);
    let read = Request::Read(read_request(&handle, "own", 1, 1000));
    let (_, answers, _) = bound.serve(&[read]).await;
    assert_eq!(answers[0]["outcome"], "content");
    assert!(double.store().seam_calls > before);
}
