//! Seat h423: one scripted day of a host that keeps pointers, under two readings of the documents.
//!
//! `day letter` and `day careful` run the same acts. After each act the program writes one row: the lines the act cost,
//! what stands at the provider (seen from outside, by one Find for each word that a field ever held, under each
//! principal), and what each reader is shown for the word that every title holds, beside what the host's own records
//! say that reader may read.

use host_day::bridge::Bridge;
use host_day::host::Host;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

const TEAM: [&str; 3] = ["alice", "bob", "carol"];
const WORKSPACE: &str = "team-a";

struct Day {
    bridge: Bridge,
    host: Host,
    /// Each word that a field ever held and that no other field holds, with its record's key.
    tokens: Vec<(String, String)>,
    rows: Vec<String>,
    lines_then: BTreeMap<String, u64>,
    gateways_then: u64,
    watches: u64,
}

impl Day {
    fn new(careful: bool) -> Self {
        let mut bridge = Bridge::new(None);
        bridge.workspace(WORKSPACE);
        Self {
            bridge,
            host: Host::new(WORKSPACE, careful),
            tokens: Vec::new(),
            rows: Vec::new(),
            lines_then: BTreeMap::new(),
            gateways_then: 0,
            watches: 0,
        }
    }

    /// A word of six letters that no other field holds and that lies inside no other such word.
    fn token(&mut self, key: &str) -> String {
        let n = self.tokens.len() as u32;
        let letter = |place: u32| char::from(b'a' + ((n / 26u32.pow(place)) % 26) as u8);
        let token: String = ['z', 'q', letter(3), letter(2), letter(1), letter(0)]
            .iter()
            .collect();
        self.tokens.push((token.clone(), key.to_owned()));
        token
    }

    /// What stands at the provider, seen from outside: principal, key and the word that found it.
    fn standing(&mut self) -> BTreeSet<(String, String, String)> {
        self.bridge.quiet = true;
        let mut found = BTreeSet::new();
        for principal in TEAM {
            self.watches += 1;
            let gateway = format!("watch-{principal}-{}", self.watches);
            let bind = json!({"bind": {"request_id": "watch", "versions": [2], "workspace": WORKSPACE,
                "principal": principal, "host_session": "watch", "sources": ["host_references"],
                "operations": ["find"]}});
            let bound = self.bridge.send(&gateway, &bind.to_string());
            let handle = bound["handle"]
                .as_str()
                .expect("the watch binds")
                .to_owned();
            for (token, _) in &self.tokens {
                let find = json!({"find": {"request_id": "watch", "handle": handle, "query": token,
                    "sources": ["host_references"], "limit": 32, "deadline_ms": 1000}});
                let answer = self.bridge.send(&gateway, &find.to_string());
                for result in answer["results"].as_array().expect("results") {
                    let key = result["key"].as_str().expect("a key").to_owned();
                    found.insert((principal.to_owned(), key, token.clone()));
                }
            }
            self.bridge.close(&gateway);
        }
        self.bridge.quiet = false;
        found
    }

    /// The lines sent since the last call, as `binds refers retires finds`.
    fn spent(&mut self) -> String {
        let of = |lines: &BTreeMap<String, u64>, word: &str| lines.get(word).copied().unwrap_or(0);
        let now = self.bridge.lines.clone();
        let words = ["bind", "refer", "retire", "find"];
        let spent: Vec<String> = (words.iter())
            .map(|word| (of(&now, word) - of(&self.lines_then, word)).to_string())
            .collect();
        let gateways = self.bridge.gateways - self.gateways_then;
        self.lines_then = now;
        self.gateways_then = self.bridge.gateways;
        format!("{}\t{gateways}", spent.join("\t"))
    }

    /// The keys that the host's records open to the principal and whose present fields hold the word.
    fn truth(&self, principal: &str, word: &str) -> BTreeSet<String> {
        (self.host.records.iter())
            .filter(|(_, record)| !record.deleted && record.readers.contains(principal))
            .filter(|(_, record)| record.fields().iter().any(|field| field.contains(word)))
            .map(|(key, _)| key.clone())
            .collect()
    }

    /// One reader's question held against the host's records: `shown of open`, what differs, and what it cost.
    fn asked(&mut self, principal: &str, word: &str, again: bool) -> String {
        if !self.host.bindings.contains_key(principal) {
            return "no binding".into();
        }
        let asked = self.host.ask(&mut self.bridge, principal, word, 32, again);
        let truth = self.truth(principal, word);
        let shown: BTreeSet<String> = asked.shown.iter().map(|(key, _)| key.clone()).collect();
        let list = |keys: Vec<&String>| {
            keys.iter()
                .map(|key| key.as_str())
                .collect::<Vec<_>>()
                .join(",")
        };
        let mut cell = format!("{} of {}", shown.intersection(&truth).count(), truth.len());
        let missing: Vec<&String> = truth.difference(&shown).collect();
        if !missing.is_empty() {
            cell += &format!("; not shown: {}", list(missing));
        }
        let beyond: Vec<&String> = shown.difference(&truth).collect();
        if !beyond.is_empty() {
            cell += &format!(
                "; shown though no present field holds the word: {}",
                list(beyond)
            );
        }
        if !asked.other_revision.is_empty() {
            let pairs: Vec<String> = (asked.other_revision.iter())
                .map(|(key, result, present)| format!("{key} result@{result} record@{present}"))
                .collect();
            cell += &format!(
                "; result at another revision than the record's: {}",
                pairs.join(",")
            );
        }
        cell + &format!(
            " [{} find, {} fetch, {} retire]",
            asked.finds, asked.fetches, asked.retires
        )
    }

    /// One row: the act's lines, what stands at the provider behind it, and each reader's question.
    fn row(&mut self, step: &str, extra: &[(&str, &str, bool)]) {
        let acts = self.spent();
        let standing = self.standing();
        let (mut ok, mut stale) = (0, Vec::new());
        let mut dead = BTreeSet::new();
        for (principal, key, token) in &standing {
            let record = &self.host.records[key];
            if record.deleted || !record.readers.contains(principal) {
                dead.insert(format!("{principal}:{key}"));
            } else if !record
                .fields()
                .iter()
                .any(|field| field.contains(token.as_str()))
            {
                stale.push(format!("{principal}:{key}:{token}"));
            } else {
                ok += 1;
            }
        }
        let mut absent = Vec::new();
        for principal in TEAM {
            for (token, key) in &self.tokens {
                let record = &self.host.records[key];
                let open = !record.deleted && record.readers.contains(principal);
                let present = record
                    .fields()
                    .iter()
                    .any(|field| field.contains(token.as_str()));
                let stands = standing.contains(&(principal.to_owned(), key.clone(), token.clone()));
                if open && present && !stands {
                    absent.push(format!("{principal}:{key}:{token}"));
                }
            }
        }
        let mut cells: Vec<String> = TEAM
            .iter()
            .map(|principal| self.asked(principal, "harbor", true))
            .collect();
        let asks: Vec<String> = (extra.iter())
            .map(|(principal, word, again)| {
                format!(
                    "{principal} asks {word}: {}",
                    self.asked(principal, word, *again)
                )
            })
            .collect();
        cells.push(asks.join(" | "));
        let cost = self.spent();
        let brief = |list: &[String]| match list.len() {
            0..=9 => list.join(" "),
            n => format!("{} ... ({n} in all)", list[..6].join(" ")),
        };
        let dead: Vec<String> = dead.into_iter().collect();
        self.rows.push(format!(
            "{step}\t{acts}\t{ok}\t{}\t{}\t{}\t{}\t{cost}\t{}\t{}\t{}",
            stale.len(),
            dead.len(),
            absent.len(),
            cells.join("\t"),
            brief(&stale),
            brief(&dead),
            brief(&absent)
        ));
    }
}

fn run(careful: bool, end_first: bool, at_find: bool) -> Day {
    let mut day = Day::new(careful);
    day.host.hand_in_at_find = at_find;
    for principal in TEAM {
        day.host.bind(&mut day.bridge, principal);
    }
    day.row("00 three readers bound, nothing handed in", &[]);

    let nouns = [
        "timetable",
        "ledger",
        "board notes",
        "tariff",
        "pilot roster",
        "dredging plan",
        "crane log",
        "berth map",
        "customs list",
        "payroll",
        "audit",
        "lease",
    ];
    let mut first_title = BTreeMap::new();
    let mut merger = String::new();
    for (n, noun) in nouns.iter().enumerate() {
        let key = format!("doc-{:02}", n + 1);
        let title = day.token(&key);
        let label = day.token(&key);
        first_title.insert(key.clone(), title.clone());
        let readers: &[&str] = match n {
            0..=5 => &["alice", "bob", "carol"],
            6..=8 => &["alice", "bob"],
            _ => &["alice"],
        };
        let label = if n == 2 {
            merger = label.clone();
            format!("merger {label}")
        } else {
            format!("ops {label}")
        };
        day.host.create(
            &mut day.bridge,
            &key,
            &format!("harbor {noun} {title}"),
            &[label.as_str()],
            readers,
        );
    }
    day.row(
        "01 twelve records made: six open to three readers, three to two, three to one",
        &[],
    );

    day.host.edit_body(&mut day.bridge, "doc-01");
    day.row(
        "02 the body of doc-01 is edited: revision 1 to 2, no field changes",
        &[],
    );

    let renamed = day.token("doc-02");
    day.host.rename(
        &mut day.bridge,
        "doc-02",
        &format!("wharf accounts {renamed}"),
    );
    let old = first_title["doc-02"].clone();
    day.row(
        "03 doc-02 gets another title, its revision stays",
        &[
            ("alice", &renamed, true),
            ("alice", &old, true),
            ("alice", "wharf", true),
        ],
    );

    day.host
        .unlabel(&mut day.bridge, "doc-03", &format!("merger {merger}"));
    day.row(
        "04 the label of doc-03 is taken off: the host no longer permits it as metadata",
        &[("bob", "merger", true), ("carol", &merger, true)],
    );

    day.host.share(&mut day.bridge, "doc-10", "bob");
    day.row("05 doc-10 is opened to bob", &[]);

    day.host.unshare(&mut day.bridge, "doc-07", "bob");
    day.row("06 doc-07 is closed to bob", &[]);

    day.host.delete(&mut day.bridge, "doc-04");
    day.row("07 doc-04 is deleted", &[]);

    day.host.restore(&mut day.bridge, "doc-04");
    day.row("08 doc-04 is put back", &[]);

    if end_first {
        day.host.leave_by_end(&mut day.bridge, "carol");
    } else {
        day.host.leave(&mut day.bridge, "carol");
    }
    day.row("09 carol leaves the team", &[]);

    let bound: Vec<String> = day
        .host
        .bindings
        .values()
        .map(|(gateway, _)| gateway.clone())
        .collect();
    for gateway in bound {
        day.bridge.close(&gateway);
    }
    day.host.bindings.clear();
    for principal in ["alice", "bob"] {
        day.host.bind(&mut day.bridge, principal);
    }
    day.row(
        "10 the host is started anew, with its counts and its list of hand-ins kept",
        &[],
    );

    day.bridge.restart();
    day.row(
        "11 the provider's store is restarted under the host's gateways",
        &[],
    );

    for pile in ["q", "r"] {
        for n in 1..=45 {
            let key = format!("{pile}-{n:02}");
            let token = day.token(&key);
            let word = if pile == "q" { "quarterly" } else { "roster" };
            day.host.create(
                &mut day.bridge,
                &key,
                &format!("{word} report {token}"),
                &[],
                &["bob"],
            );
        }
    }
    day.row(
        "12 ninety more records are made for bob alone, in two piles of 45",
        &[],
    );

    for pile in ["q", "r"] {
        for n in 1..=40 {
            day.host
                .purge_behind_the_hosts_back(&format!("{pile}-{n:02}"));
        }
    }
    day.row("13 a job removes 40 of each pile and sends no line; bob asks the first pile's word three times, one Find each",
        &[("bob", "quarterly", false), ("bob", "quarterly", false), ("bob", "quarterly", false)]);
    day.row("14 bob asks the second pile's word once, and the host asks again behind each Find that made it retire",
        &[("bob", "roster", true)]);
    if end_first {
        day.host
            .retire_all_on_a_new_binding(&mut day.bridge, "carol");
        day.row("15 the cure: a new gateway is bound for carol, who left, and each pointer the host still lists for her is retired", &[]);
    }
    day
}

fn main() {
    let reading = std::env::args().nth(1).expect("letter or careful");
    let out = std::env::args()
        .nth(2)
        .expect("a directory for the records");
    let mut day = run(
        reading == "careful",
        reading == "end-first",
        reading == "at-find",
    );
    let (asked, missing) = day.remembered();
    let head = "step\tbinds\trefers\tretires\tfinds\tgateways\tfields that stand and hold\tfields that stand and no longer hold\tpointers that stand for no reader\tpresent fields that do not stand\talice asks harbor\tbob asks harbor\tcarol asks harbor\tfurther questions\tbinds of the questions\trefers\tretires\tfinds\tgateways\twhich stale\twhich dead\twhich absent";
    let table = format!("{head}\n{}\n", day.rows.join("\n"));
    std::fs::write(format!("{out}/day-{reading}.tsv"), &table).expect("the table");
    std::fs::write(
        format!("{out}/day-{reading}.transcript"),
        day.bridge.transcript_text(),
    )
    .expect("the transcript");
    std::fs::write(
        format!("{out}/day-{reading}.notes"),
        day.host.notes.join("\n") + "\n",
    )
    .expect("the notes");
    let total: Vec<String> = day
        .bridge
        .lines
        .iter()
        .map(|(word, count)| format!("{word} {count}"))
        .collect();
    println!(
        "{reading}: {} rows; lines in all: {}; gateways bound: {}; notes: {}",
        day.rows.len(),
        total.join(", "),
        day.bridge.gateways,
        day.host.notes.len()
    );
    let census = format!(
        "keys handed in that stand no more: {asked}; of them the provider still answers `missing` to a hand-in at order 0 (it knows the key): {missing}"
    );
    println!("{reading}: {census}");
    std::fs::write(format!("{out}/day-{reading}.census"), census + "\n").expect("the census");
}

impl Day {
    /// How many keys that were handed in and stand no more the provider still knows. Line 1630: "Behind a `retire` a
    /// provider keeps the workspace, the principal, the key or a digest of it, and the order". Seen from outside: a hand-in
    /// at order 0 is `missing` for a key that stands retired and would be `written` for one the provider never knew. Only
    /// pairs that the host handed in and that stand no more are asked, so a `missing` changes nothing.
    fn remembered(&mut self) -> (u64, u64) {
        let standing = self.standing();
        self.bridge.quiet = true;
        let (mut asked, mut missing) = (0, 0);
        for principal in TEAM {
            self.watches += 1;
            let gateway = format!("census-{principal}-{}", self.watches);
            let bind = json!({"bind": {"request_id": "census", "versions": [2], "workspace": WORKSPACE,
                "principal": principal, "host_session": "census", "sources": ["host_references"],
                "operations": ["find", "write"]}});
            let bound = self.bridge.send(&gateway, &bind.to_string());
            let handle = bound["handle"]
                .as_str()
                .expect("the census binds")
                .to_owned();
            let handed_in: Vec<String> = (self.host.orders.keys())
                .filter(|(of, _)| of == principal)
                .map(|(_, key)| key.clone())
                .collect();
            for key in handed_in {
                if standing
                    .iter()
                    .any(|(of, held, _)| of == principal && *held == key)
                {
                    continue;
                }
                asked += 1;
                let refer = json!({"write": {"request_id": "census", "handle": handle, "source": "host_references",
                    "write_id": format!("census-{asked}"), "deadline_ms": 1000,
                    "refer": {"key": key, "revision": 1, "order": 0, "fields": []}}});
                let answer = self.bridge.send(&gateway, &refer.to_string());
                if answer["outcome"] == "missing" {
                    missing += 1;
                }
            }
            self.bridge.close(&gateway);
        }
        self.bridge.quiet = false;
        (asked, missing)
    }
}
