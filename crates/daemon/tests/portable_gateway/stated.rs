//! Outside seat h484's prototype, and no test of the repository's: a statement that a person hands in through the
//! tool mode's prompt `remember` and the mark that the person sets through its prompt `mark_stale`, over the fixture
//! daemon, and what the next session of the harness `pi` is given. On the default branch the first reply is `Method
//! not found`. With the gateway's half alone the statement is stored under the kind `user` and the next session is
//! given no block. With the daemon's half it stands there as a rule that the person typed in Pi stands.

use serde_json::{Value, json};

use super::Daemon;
use super::process::started;
use super::write_effects::{
    WORKSPACE, Writer, correct, first_pass, first_pass_whole, pair_of, put, refused, retire,
};

const STATEMENT: &str = "Always run the unit tests before a commit.";

/// The principal that the launch names, as a session of the harness `pi` names the person it is of.
const PERSON: Option<&str> = Some("p-1");

/// `<bind>` of a launch whose binding may write, under version 2.
fn launch() -> String {
    json!({"request_id": "launch", "versions": [1, 2], "workspace": WORKSPACE, "principal": "p-1",
        "host_session": "tools-1", "sources": ["memory"], "operations": ["find", "read", "write"]})
    .to_string()
}

fn line(id: u64, method: &str, params: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

/// The person's statement stands in the block of that person's next session, word for word behind the user's label,
/// and in no session of nobody's or of another person's. The model's
/// road, the contract's `write`, can neither correct nor retire it, and a `put` of its own in a category that the
/// block shows stays out of the session, as the repository's own test of a typed rule holds it. The person's mark
/// takes the statement out of the session after that, and the same words handed in again are a new statement. A tool
/// call under either prompt's name reaches nothing, and a
/// statement of one word stores nothing.
#[tokio::test]
async fn a_statement_handed_in_through_the_prompt_stands_in_the_next_sessions_block() {
    let daemon = Daemon::start().await;
    let mut server = started(&daemon, &["--tools", &launch()]).await;

    let arguments = json!({"text": STATEMENT});
    let get = json!({"name": "remember", "arguments": arguments});
    server.send(line(1, "prompts/get", get).as_bytes());
    let reply = server.answer();
    assert!(reply["error"].is_null(), "{reply}");
    let said = reply["result"]["messages"][0]["content"]["text"].as_str();
    let said = said.expect("a message of the user's").to_owned();
    assert!(said.starts_with(STATEMENT), "{said}");
    let key = said.split('`').nth(3).expect("the key").to_owned();

    // A client that splits at spaces hands in one word of an unquoted statement, and one that fills the prompt's
    // text itself its placeholder: nothing is stored of either.
    let tip = daemon.tip().await;
    for (id, text) in [(2, "Always"), (6, "$1")] {
        let unsaid = json!({"name": "remember", "arguments": {"text": text}});
        server.send(line(id, "prompts/get", unsaid).as_bytes());
        let refused_word = server.answer();
        assert_eq!(refused_word["error"]["code"], -32602, "{refused_word}");
    }
    let call = json!({"name": "remember", "arguments": arguments});
    server.send(line(3, "tools/call", call).as_bytes());
    assert_eq!(server.answer()["error"]["message"], "Unknown tool");
    assert_eq!(daemon.tip().await, tip);

    let writer = Writer::bound(&daemon, "p-1", "s-1").await;
    let stated = (key, 1);
    for form in [correct(&stated, "a velvet harbor"), retire(&stated)] {
        let answer = writer.write("new", form).await;
        assert_eq!(answer, refused("record_protected"));
    }
    let mut unasked = put("a velvet harbor");
    unasked["put"]["content"]["category"] = json!("CONSTRAINTS");
    pair_of(&writer.write("unasked", unasked).await);

    // The statement is kept for the launch's principal: that person's next session is given it, a session that
    // names nobody or another person is not.
    let (pass, block) = first_pass(&daemon, "the-next-session", PERSON).await;
    assert!(
        block.contains(&format!("User stated: {STATEMENT}")),
        "{block}"
    );
    assert!(!pass.contains("velvet"), "{pass}");
    for (session, other) in [
        ("a-session-of-nobody", None),
        ("another-persons", Some("p-2")),
    ] {
        let pass = first_pass_whole(&daemon, session, other).await;
        assert!(!pass.contains(STATEMENT), "{pass}");
    }

    // The person takes the statement back by a mark of their own: a later session is not given it.
    let pair = json!({"key": stated.0, "revision": "1"});
    let call = json!({"name": "mark_stale", "arguments": pair});
    server.send(line(4, "tools/call", call).as_bytes());
    assert_eq!(server.answer()["error"]["message"], "Unknown tool");
    let unmarked = first_pass(&daemon, "a-session-behind-the-tool-call", PERSON).await;
    assert!(unmarked.1.contains(STATEMENT), "{}", unmarked.1);
    let mark = json!({"name": "mark_stale", "arguments": pair});
    server.send(line(5, "prompts/get", mark).as_bytes());
    let reply = server.answer();
    assert!(reply["error"].is_null(), "{reply}");
    let later = first_pass_whole(&daemon, "a-later-session", PERSON).await;
    assert!(!later.contains(STATEMENT), "{later}");

    // The same words handed in again behind the mark are a new statement, which the person's next session is given.
    let again = json!({"name": "remember", "arguments": arguments});
    server.send(line(7, "prompts/get", again).as_bytes());
    let reply = server.answer();
    let said = reply["result"]["messages"][0]["content"]["text"].as_str();
    let restated = said.and_then(|said| said.split('`').nth(3));
    assert!(restated.is_some_and(|key| key != stated.0), "{reply}");
    let (_, block) = first_pass(&daemon, "a-session-behind-the-restatement", PERSON).await;
    assert!(
        block.contains(&format!("User stated: {STATEMENT}")),
        "{block}"
    );

    let (status, _, log) = server.finish();
    assert_eq!(status, 0, "{log}");
}
