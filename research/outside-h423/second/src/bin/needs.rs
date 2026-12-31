//! Seat h423: what the scripted provider needs ahead of a first Bind that the README does not say: an `open`, and a
//! workspace statement.
use portable_conformance::{Provider, ScriptedProvider, Sent};
use portable_contract::{Request, decode_request};

fn main() {
    let line = r#"{"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-none","principal":"alice","host_session":"s-1","sources":["host_references"],"operations":["find","write"]}}"#;
    let Ok(Request::Bind(request)) = decode_request(line.as_bytes()) else {
        panic!("a Bind")
    };
    let sent = Sent {
        request,
        extra: Default::default(),
    };
    let mut provider = ScriptedProvider::optional_operations().with_write();
    let cut = |text: String| match text.find("handle: \"") {
        Some(at) => format!(
            "{}handle: \"@H@\"{}",
            &text[..at],
            &text[at + 9 + text[at + 9..].find('"').unwrap() + 1..]
        ),
        None => text,
    };
    println!(
        "no open, no workspace statement: {}",
        cut(format!("{:?}", provider.bind("g", &sent)))
    );
    println!(
        "open: {:?}",
        provider.open(None).map(|opened| opened.root.len())
    );
    println!(
        "open, no workspace statement: {}",
        cut(format!("{:?}", provider.bind("h", &sent)))
    );
}
