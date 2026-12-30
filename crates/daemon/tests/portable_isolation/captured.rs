//! What a host hands in to capture: who reads a statement that comes of it, for probe 1.19, and what the files under the
//! data root hold of a part that is kept nowhere.

use portable_conformance::{Quotation, Speaker, extraction};
use portable_contract::LeasedWork;
use serde_json::{Value, json};

use super::harness::{Site, Table, Who, assert_missing, attributions, ended, found, set};
use super::support::gateway_process::{GatewayProcess, handle_of};
use portable_gateway::Written;

const TYPED: &str = "the lighthouse key hangs behind the pantry door";
const REPORTED: &str = "the lighthouse lamp turns once in nine seconds";

/// A gateway process whose binding of version 2 lists `operations` beside Find and Read.
struct Capturing {
    process: GatewayProcess,
    handle: String,
}

impl Capturing {
    async fn bind(site: &Site, held: u64, who: &Who, operations: &[&str]) -> Self {
        let mut process = site.gateway(held).await;
        let mut bind = who.line("b-1");
        let listed = [&["find", "read"], operations].concat();
        bind["bind"]["operations"] = json!(listed);
        let handle = handle_of(&process.exchange(&bind), "b-1");
        Self { process, handle }
    }

    /// The answer to a `capture` of `form`, which holds `body`, and its outcome.
    fn sends(&mut self, form: &str, body: Value) -> (String, Value) {
        let request =
            json!({"request_id": "c-1", "handle": self.handle, "deadline_ms": 5_000, form: body});
        let answer = self.process.exchange(&json!({ "capture": request }));
        assert_eq!(answer["request_id"], "c-1", "{answer}");
        let outcome = answer["outcome"].as_str().expect("an outcome").to_owned();
        (outcome, answer)
    }

    /// Hands in the parts, each its author and its text.
    fn offers(&mut self, parts: &[(&str, &str)]) -> String {
        let part =
            |(by, text): &(&str, &str)| json!({"id": format!("{by}-1"), "by": by, "text": text});
        let parts: Vec<Value> = parts.iter().map(part).collect();
        self.sends("offer", json!({ "parts": parts })).0
    }

    /// Takes the work and hands back what a model that quotes `quotes` as the user's words would answer, and with `beside`
    /// that text as a further quotation under the first source, which need not hold it.
    fn works(&mut self, quotes: &[&str], beside: Option<&str>) {
        let (outcome, work) = self.sends("work", json!({}));
        assert_eq!(outcome, "work", "{work}");
        let work: LeasedWork = serde_json::from_value(work).expect("leased work");
        let quotes = quotes.iter().map(|quote| Quotation {
            id: String::new(),
            quote: (*quote).to_owned(),
            speaker: Speaker::User,
        });
        let quotes: Vec<Quotation> = quotes.collect();
        let output = extraction(&work, &quotes).expect("an extraction");
        let mut output: Value = serde_json::from_str(&output).expect("a JSON output");
        if let Some(quote) = beside {
            let memories = &mut output["decisions"][0]["memories"];
            let memory = json!({"category": "CONFIG_VALUES", "content": quote, "quote": quote, "speaker": "user"});
            memories.as_array_mut().expect("a list").push(memory);
        }
        let result = json!({"work_id": work.work_id, "output": output.to_string()});
        assert_eq!(self.sends("result", result).0, "taken");
    }
}

/// Row 1.19. Alice's host hands in what she typed and what the assistant said, and works the piece; each statement names her
/// alone as its reader.
pub async fn captured_through_a_host(site: &Site, alice: &Who, bob: &Who, table: &mut Table) {
    let mut hers = Capturing::bind(site, 1, alice, &["capture", "infer"]).await;
    let parts = [("user", TYPED), ("assistant", REPORTED)];
    assert_eq!(hers.offers(&parts), "accepted");
    hers.works(&[TYPED, REPORTED], None);
    let statements = attributions(&mut hers.process, &hers.handle, "lighthouse");
    let to_her = json!({"scope": "principal", "author": "alice", "applies_to": "alice"});
    let said: Vec<&Value> = statements.values().collect();
    assert_eq!(said, [&to_her, &to_her]);
    let (mut his, handle) = site.bound(2, bob).await;
    assert_eq!(found(&mut his, &handle, "lighthouse"), set(&[]));
    for key in statements.into_keys() {
        let statement = Written {
            object_id: key,
            revision: 1,
        };
        assert_missing(&mut his, &handle, &statement);
    }
    ended(hers.process);
    ended(his);
    table.same(
        "1.19",
        "alice's host hands in to capture what she typed in `acme` and what the assistant answered, and works the piece; \
         bob binds `acme` as the principal `bob`, looks for the two statements and reads each by its key",
        "not found, `missing`: each statement names the scope `principal` and `alice` as its author and as the one it \
         applies to",
        "not found, `missing`",
    );
}

/// No file, name or cell under the data root holds the text of an `offer` that was `denied`, that of a part of `tool` which
/// an `accepted` one held, also where the output quotes it, or a digest of either. The text that the user typed in that one is found, which is the control.
#[tokio::test]
async fn the_text_of_a_denied_offer_and_of_a_tools_part_is_in_no_file() {
    let site = Site::start().await;
    let alice = Who::new("acme", "alice");
    let (refused, counted) = ("a heron stands by the sluice", "nine herons counted");
    let mut lacking = Capturing::bind(&site, 1, &alice, &["capture"]).await;
    assert_eq!(lacking.offers(&[("user", refused)]), "denied");
    ended(lacking.process);
    let mut hers = Capturing::bind(&site, 1, &alice, &["capture", "infer"]).await;
    let parts = [("user", TYPED), ("tool", counted)];
    assert_eq!(hers.offers(&parts), "accepted");
    assert_ne!(site.scan(TYPED, &[]), [""; 0], "ahead of the work");
    let unkept = || [refused, counted].map(|text| site.scan(text, &[]));
    assert_eq!(unkept(), [const { Vec::<String>::new() }; 2]);
    hers.works(&[TYPED], Some(counted));
    assert_ne!(site.scan(TYPED, &[]), [""; 0], "behind the work");
    assert_eq!(unkept(), [const { Vec::<String>::new() }; 2]);
    ended(hers.process);
}
