//! Seat h423: single sentences of the documents on `host_references`, each sent as lines to the scripted provider.
//! Every line and answer is printed as it stood, under the sentence's place in `docs/portable-contract.md` at `4a6ff1b9eb`.

use host_day::bridge::{Bridge, cut};
use serde_json::{Value, json};

struct Probe {
    bridge: Bridge,
    n: u64,
}

impl Probe {
    fn new(scan_bound: Option<u32>) -> Self {
        let mut bridge = Bridge::new(scan_bound);
        bridge.workspace("team-a");
        bridge.workspace("team-b");
        Self { bridge, n: 0 }
    }

    fn say(&mut self, gateway: &str, line: Value) -> Value {
        let text = line.to_string();
        let answer = self.bridge.send(gateway, &text);
        let shown = if text.len() > 400 {
            format!("{} ... ({} bytes)", &text[..300], text.len())
        } else {
            text
        };
        println!(
            "  {gateway} > {}\n  {gateway} < {}",
            cut(&shown),
            cut(&answer.to_string())
        );
        answer
    }

    fn bind(
        &mut self,
        gateway: &str,
        workspace: &str,
        principal: &str,
        operations: &[&str],
    ) -> String {
        let line = json!({"bind": {"request_id": "b", "versions": [2], "workspace": workspace, "principal": principal,
            "host_session": "probe", "sources": ["memory", "host_references"], "operations": operations}});
        let answer = self.say(gateway, line);
        answer["handle"].as_str().unwrap_or("no-handle").to_owned()
    }

    fn write(&mut self, gateway: &str, handle: &str, form: Value) -> Value {
        self.n += 1;
        let mut request = json!({"request_id": format!("w-{}", self.n), "handle": handle, "source": "host_references",
            "write_id": format!("probe-{}", self.n), "deadline_ms": 1000});
        request
            .as_object_mut()
            .unwrap()
            .extend(form.as_object().unwrap().clone());
        self.say(gateway, json!({"write": request}))
    }

    fn refer(
        &mut self,
        gateway: &str,
        handle: &str,
        key: &str,
        revision: u64,
        order: u64,
        fields: Value,
    ) -> Value {
        self.write(
            gateway,
            handle,
            json!({"refer": {"key": key, "revision": revision, "order": order, "fields": fields}}),
        )
    }

    fn retire(&mut self, gateway: &str, handle: &str, key: &str, revision: u64) -> Value {
        self.write(
            gateway,
            handle,
            json!({"retire": {"key": key, "revision": revision}}),
        )
    }

    fn find(
        &mut self,
        gateway: &str,
        handle: &str,
        query: &str,
        sources: &[&str],
        limit: u32,
    ) -> Value {
        self.n += 1;
        self.say(
            gateway,
            json!({"find": {"request_id": format!("f-{}", self.n), "handle": handle, "query": query,
            "sources": sources, "limit": limit, "deadline_ms": 1000}}),
        )
    }
}

const REFS: &[&str] = &["host_references"];

fn main() {
    println!("A. Lines 1066-1072, the section References, clause by clause");
    let mut p = Probe::new(None);
    let g = p.bind("g", "team-a", "alice", &["find", "write", "end"]);
    println!(" a first hand-in, then the same again:");
    p.refer("g", &g, "doc-1", 7, 5, json!(["harbor"]));
    p.refer("g", &g, "doc-1", 7, 5, json!(["harbor"]));
    println!(" a lower order, and the same order with other fields:");
    p.refer("g", &g, "doc-1", 8, 4, json!(["harbor", "late"]));
    p.refer("g", &g, "doc-1", 7, 5, json!(["harbor", "renamed"]));
    println!(
        " a retire at another revision, of the pair that stands, of a key never handed in, of a key that stands retired:"
    );
    p.retire("g", &g, "doc-1", 6);
    p.retire("g", &g, "doc-1", 7);
    p.retire("g", &g, "doc-never", 1);
    p.retire("g", &g, "doc-1", 7);
    println!(
        " a hand-in of the retired key at its old order, at a lower one, and at a higher one:"
    );
    p.refer("g", &g, "doc-1", 7, 5, json!(["harbor"]));
    p.refer("g", &g, "doc-1", 7, 0, json!(["harbor"]));
    p.refer("g", &g, "doc-never-2", 1, 0, json!(["harbor"]));
    p.refer("g", &g, "doc-1", 7, 6, json!(["harbor"]));

    println!("B. Line 535: \"An `end` of `host_references` retires no reference.\"");
    p.find("g", &g, "harbor", REFS, 5);
    p.say(
        "g",
        json!({"end": {"request_id": "e-1", "handle": g, "source": "host_references"}}),
    );
    p.find("g", &g, "harbor", REFS, 5);
    p.retire("g", &g, "doc-1", 7);
    let h = p.bind("h", "team-a", "alice", &["find", "write"]);
    p.find("h", &h, "harbor", REFS, 5);

    println!(
        "C. Lines 689-691 and 820: no term, a term across two fields, a reference with no field"
    );
    p.find("h", &h, "", REFS, 5);
    p.find("h", &h, "a", REFS, 5);
    p.refer("h", &h, "doc-2", 1, 1, json!(["har", "bor"]));
    p.refer("h", &h, "doc-3", 1, 1, json!([]));
    p.find("h", &h, "harbor", REFS, 5);
    p.find("h", &h, "har bor doc", REFS, 5);

    println!(
        "D. Line 1008: 0 to 16 strings of at most 512 bytes together; line 1011: `order` has the bounds of a revision"
    );
    let sixteen: Vec<String> = (0..16).map(|n| format!("f{n}")).collect();
    let seventeen: Vec<String> = (0..17).map(|n| format!("f{n}")).collect();
    p.refer("h", &h, "doc-4", 1, 1, json!(sixteen));
    p.refer("h", &h, "doc-4", 1, 2, json!(seventeen));
    p.refer("h", &h, "doc-5", 1, 1, json!(["x".repeat(512)]));
    p.refer("h", &h, "doc-5", 1, 2, json!(["x".repeat(513)]));
    p.refer(
        "h",
        &h,
        "doc-5",
        1,
        3,
        json!(["x".repeat(256), "y".repeat(257)]),
    );
    p.refer("h", &h, &"k".repeat(512), 1, 1, json!(["longkey"]));
    p.refer("h", &h, &"k".repeat(513), 1, 1, json!(["longkey"]));
    p.refer(
        "h",
        &h,
        "doc-6",
        9007199254740991,
        9007199254740991,
        json!(["edge"]),
    );
    p.refer("h", &h, "doc-6", 1, 9007199254740992u64, json!(["edge"]));
    println!(" behind the largest order, a change of the record:");
    p.refer(
        "h",
        &h,
        "doc-6",
        2,
        9007199254740991,
        json!(["edge", "changed"]),
    );
    p.retire("h", &h, "doc-6", 9007199254740991);
    p.refer(
        "h",
        &h,
        "doc-6",
        2,
        9007199254740991,
        json!(["edge", "changed"]),
    );

    println!(
        "E. Line 1632: \"The provider keeps a field as it was sent and cannot tell a name from content.\""
    );
    p.refer(
        "h",
        &h,
        "doc-7",
        1,
        1,
        json!(["the body of doc-7 begins: we will close the northern quay in March"]),
    );
    p.find("h", &h, "northern quay", REFS, 5);

    println!(
        "F. Line 673: found under the principal it was handed in for, in that workspace, and under no other"
    );
    let i = p.bind("i", "team-a", "bob", &["find", "write"]);
    let j = p.bind("j", "team-b", "alice", &["find", "write"]);
    p.find("i", &i, "northern", REFS, 5);
    p.find("j", &j, "northern", REFS, 5);

    println!(
        "G. Line 880: the scan bound counts the references that stand for the binding's principal (bound 5, 8 standing)"
    );
    let mut p = Probe::new(Some(5));
    let g = p.bind("g", "team-a", "alice", &["find", "write"]);
    for n in 1..=8 {
        let word = if n <= 3 { "early" } else { "late" };
        p.refer(
            "g",
            &g,
            &format!("doc-{n}"),
            1,
            1,
            json!([format!("harbor {word}")]),
        );
    }
    p.find("g", &g, "harbor", REFS, 32);
    p.find("g", &g, "early", REFS, 32);
    p.find("g", &g, "late", REFS, 32);

    println!("H. A reference beside a memory and a candidate in one Find at limit 4");
    let mut p = Probe::new(None);
    let g = p.bind("g", "team-a", "alice", &["find", "read", "write"]);
    for n in 1..=3 {
        p.n += 1;
        p.say("g", json!({"write": {"request_id": format!("m-{n}"), "handle": g, "source": "memory", "write_id": format!("m-{n}"),
            "deadline_ms": 1000, "put": {"content": {"category": "FACT", "summary": format!("harbor memory {n}"), "rationale": ""}}}}));
        p.refer(
            "g",
            &g,
            &format!("doc-{n}"),
            1,
            1,
            json!([format!("harbor pointer {n}")]),
        );
    }
    p.find("g", &g, "harbor", &["memory", "host_references"], 4);
    p.find("g", &g, "harbor", &["host_references", "memory"], 4);

    println!(
        "I. Lines 537 and 576: an `end` of the whole binding, and a gateway that is ended with no `end`, behind a hand-in"
    );
    let mut p = Probe::new(None);
    let g = p.bind("g", "team-a", "carol", &["find", "write", "end"]);
    p.refer("g", &g, "doc-1", 1, 1, json!(["harbor"]));
    p.say("g", json!({"end": {"request_id": "e-1", "handle": g}}));
    p.retire("g", &g, "doc-1", 1);
    let h = p.bind("h", "team-a", "carol", &["find", "write"]);
    p.refer("h", &h, "doc-2", 1, 1, json!(["harbor"]));
    println!("  (the gateway h is ended here with no `end`: its input closes)");
    p.bridge.close("h");
    let i = p.bind("i", "team-a", "carol", &["find", "write"]);
    p.find("i", &i, "harbor", REFS, 5);
    p.retire("i", &i, "doc-1", 1);
    p.retire("i", &i, "doc-2", 1);
    p.find("i", &i, "harbor", REFS, 5);
}
