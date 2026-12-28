//! Version 2's `write` on the gateway, which this build denies: the test against [`Workspaces`], the double of the
//! seam, holds that no `write` calls the daemon and that nothing of one reaches the log.

use portable_contract::{
    BindRequest, CorrectForm, MemoryContent, PutForm, Request, RetireForm, WriteForm, WriteRequest,
};
use portable_gateway::Served;
use serde_json::json;

use super::reach::{Bound, Workspaces, bind_of};
use super::scripted::read_request;

/// [`bind_of`] whose `operations` list `write` as well.
fn bind_with_write() -> BindRequest {
    let mut bind = bind_of("ws-own", &["a"]);
    bind.operations.push("write".to_owned());
    bind
}

fn write(handle: &str, source: &str, form: WriteForm) -> Request {
    Request::Write(WriteRequest {
        request_id: "w-1".to_owned(),
        handle: handle.to_owned(),
        source: source.to_owned(),
        write_id: "a-lamp".to_owned(),
        deadline_ms: 1000,
        form,
    })
}

/// The three forms, those with a pair for the key.
fn forms(key: &str) -> [WriteForm; 3] {
    let content = || MemoryContent {
        category: "DECISION".to_owned(),
        summary: "a velvet harbor".to_owned(),
        rationale: "a copper lantern".to_owned(),
    };
    let (key, revision) = (key.to_owned(), 1);
    [
        WriteForm::Put(PutForm { content: content() }),
        WriteForm::Correct(CorrectForm {
            key: key.clone(),
            revision,
            content: content(),
        }),
        WriteForm::Retire(RetireForm { key, revision }),
    ]
}

/// The binding is of version 2, its Bind listed `write` and `memory`, and the key is a stored one or none that was
/// written: every `write` is `denied`, with no call, as one of an alias and one under another handle are. The Read
/// behind them is the control of the calls. The log holds the outcome and nothing else of a `write`.
#[tokio::test]
async fn every_write_is_denied_with_no_call_and_its_text_reaches_no_log() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    double.write("w-a", 1, "in-a", "alpha");
    let mut bound = Bound::reached_by(&double, &bind_with_write(), &[("a", "w-a")]).await;
    let handle = bound.handle.clone();
    let mut requests: Vec<Request> = ["own", "unwritten"]
        .into_iter()
        .flat_map(forms)
        .map(|form| write(&handle, "memory", form))
        .collect();
    requests.extend(forms("in-a").map(|form| write(&handle, "a", form)));
    requests.extend(forms("own").map(|form| write("another-handle", "memory", form)));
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
