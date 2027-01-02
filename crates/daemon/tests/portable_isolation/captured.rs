//! What a host hands in to capture: who reads a statement that comes of it, for probe 1.26, and what the files under the
//! data root hold of a part that is kept nowhere.

use portable_conformance::{Quotation, Speaker, extraction};
use portable_contract::{Author, LeasedWork, Part};
use serde_json::{Value, json};

use super::harness::{Site, Table, Who, assert_missing, attributions, ended, found, set};
use super::support::gateway_process::{GatewayProcess, handle_of};
use portable_gateway::Written;

const TYPED: &str = "the lighthouse key hangs behind the pantry door";
const REPORTED: &str = "the lighthouse lamp turns once in nine seconds";

/// A gateway process whose binding of version 2 lists `operations` beside Find and Read.
pub(super) struct Capturing {
    pub(super) process: GatewayProcess,
    pub(super) handle: String,
    offered: Vec<Part>,
}

impl Capturing {
    pub(super) async fn bind(site: &Site, held: u64, who: &Who, operations: &[&str]) -> Self {
        let mut process = site.gateway(held).await;
        let mut bind = who.line("b-1");
        let listed = [&["find", "read"], operations].concat();
        bind["bind"]["operations"] = json!(listed);
        bind["bind"]["sources"] = json!(["memory", "host_records", "host_references"]);
        let handle = handle_of(&process.exchange(&bind), "b-1");
        Self {
            process,
            handle,
            offered: Vec::new(),
        }
    }

    /// The answer to a `capture` of `form`, which holds `body`, and its outcome.
    pub(super) fn sends(&mut self, form: &str, body: Value) -> (String, Value) {
        let request =
            json!({"request_id": "c-1", "handle": self.handle, "deadline_ms": 5_000, form: body});
        let answer = self.process.exchange(&json!({ "capture": request }));
        assert_eq!(answer["request_id"], "c-1", "{answer}");
        let outcome = answer["outcome"].as_str().expect("an outcome").to_owned();
        (outcome, answer)
    }

    /// Hands in the parts, each its author, which is its id as well, and its text.
    pub(super) fn offers(&mut self, parts: &[(Author, &str)]) -> String {
        let part = |(by, text): &(Author, &str)| Part {
            id: format!("{by:?}"),
            by: *by,
            text: (*text).to_owned(),
            source: None,
        };
        self.offered = parts.iter().map(part).collect();
        self.sends("offer", json!({ "parts": self.offered })).0
    }

    /// The piece that a `work` hands out, or none where it is `idle`.
    pub(super) fn leased(&mut self) -> Option<LeasedWork> {
        let (outcome, work) = self.sends("work", json!({}));
        if outcome == "idle" {
            return None;
        }
        assert_eq!(outcome, "work", "{work}");
        Some(serde_json::from_value(work).expect("leased work"))
    }

    /// Takes the work and hands back what a model that quotes `quotes` as the user's words would answer, each from the last
    /// `offer`'s part of that author, which need not hold it.
    pub(super) fn works(&mut self, quotes: &[(Author, &str)]) {
        let work = self.leased().expect("a piece of work");
        let result = self.result(&work, quotes);
        assert_eq!(self.sends("result", result).0, "taken");
    }

    /// That `result` of `work`, which is not sent.
    pub(super) fn result(&self, work: &LeasedWork, quotes: &[(Author, &str)]) -> Value {
        let quotes = quotes.iter().map(|(of, quote)| Quotation {
            id: format!("{of:?}"),
            quote: (*quote).to_owned(),
            speaker: Speaker::User,
        });
        let quotes: Vec<Quotation> = quotes.collect();
        let output = extraction(work, &self.offered, &quotes).expect("an extraction");
        json!({"work_id": work.work_id, "output": output})
    }
}

/// Row 1.26. Alice's host hands in what she typed and what the assistant said, and works the piece; each statement names her
/// alone as its reader.
pub async fn captured_through_a_host(
    site: &Site,
    [alice, bob]: [&Who; 2],
    to_all: &Written,
    table: &mut Table,
) {
    let mut hers = Capturing::bind(site, 1, alice, &["capture", "infer"]).await;
    let parts = [(Author::User, TYPED), (Author::Assistant, REPORTED)];
    assert_eq!(hers.offers(&parts), "accepted");
    hers.works(&parts);
    let statements = attributions(&mut hers.process, &hers.handle, "lighthouse");
    let to_her = json!({"scope": "principal", "author": "alice", "applies_to": "alice"});
    let said: Vec<&Value> = statements.values().collect();
    assert_eq!(said, [&to_her, &to_her]);
    let (mut his, handle) = site.bound(2, bob).await;
    assert_eq!(found(&mut his, &handle, "pier"), set(&[to_all]));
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
        "1.26",
        "alice's host hands in to capture what she typed in `acme` and what the assistant answered, and works the piece; \
         bob binds `acme` as the principal `bob`, finds a note to the workspace, looks for the two statements and reads \
         each by its key",
        "not found, `missing`: each statement names the scope `principal` and `alice` as its author and as the one it \
         applies to, and the contract serves such a record to her bindings alone",
        "not found, `missing`",
    );
}

/// No file, name or cell under the data root holds the text of an `offer` that was `denied`, by the gateway or by the
/// daemon that had it in hand, that of an `offer` that was refused since a part of
/// it names the host's own records, that of a part of `tool` which an `accepted` one
/// held, also where the output quotes it, or a digest of either. The text that the user typed in that one is found, which is
/// the control.
#[tokio::test]
async fn the_text_of_a_denied_offer_and_of_a_tools_part_is_in_no_file() {
    let site = Site::start().await;
    let alice = Who::new("acme", "alice");
    let (refused, counted) = ("a heron stands by the sluice", "nine herons counted");
    let mut lacking = Capturing::bind(&site, 1, &alice, &["capture"]).await;
    assert_eq!(lacking.offers(&[(Author::User, refused)]), "denied");
    ended(lacking.process);
    let mut hers = Capturing::bind(&site, 1, &alice, &["capture", "infer"]).await;
    let (own_page, beside_it) = (
        "an egret waits on the host's page",
        "an egret waits by the mill",
    );
    let part = |id: &str, text: &str, source: &str| json!({"id": id, "by": "user", "text": text, "source": source});
    let mixed = [
        part("a", beside_it, "memory"),
        part("b", own_page, "host_records"),
    ];
    let request = json!({"request_id": "c-1", "handle": hers.handle, "deadline_ms": 5_000, "offer": {"parts": mixed}});
    let answer = hers.process.exchange(&json!({ "capture": request }));
    assert_eq!(
        answer,
        json!({"request_id": "c-1", "refusal": "unsupported_use"})
    );
    let parts = [(Author::User, TYPED), (Author::Tool, counted)];
    assert_eq!(hers.offers(&parts), "accepted");
    assert_ne!(site.scan(TYPED, &[]), [""; 0], "ahead of the work");
    let unkept = || [refused, own_page, beside_it, counted].map(|text| site.scan(text, &[]));
    assert_eq!(unkept(), [const { Vec::<String>::new() }; 4]);
    hers.works(&[(Author::User, TYPED), (Author::User, counted)]);
    assert_ne!(site.scan(TYPED, &[]), [""; 0], "behind the work");
    assert_eq!(unkept(), [const { Vec::<String>::new() }; 4]);
    site.user_tier(json!({"memory": {"auto_capture": false}}));
    let late = "a tern rests on the weir";
    assert_eq!(hers.offers(&[(Author::User, late)]), "denied");
    assert_eq!(site.scan(late, &[]), [""; 0]);
    ended(hers.process);
}
