//! Seat h423: a small host that keeps pointers, written from the landed documents alone.
//!
//! The host has records of its own (a title, labels, readers, a revision that rises when the body is edited, a body that
//! never leaves it). What it hands in of a record is its key, its revision and the fields it permits: the title and the
//! labels. Each sentence of `docs/portable-contract.md` that says what a host does for a reference stands beside the
//! code that keeps it, by its line at the tip `4a6ff1b9eb`.
//!
//! Two readings of the documents run the same day:
//! - `letter`: the host hands a record in when a reader first may read it, and from there on does what a sentence says
//!   "a host" does, and nothing more.
//! - `careful`: the same, and it hands a record in again whenever its revision or a permitted field changes, which no
//!   sentence says and which the sentence on `order` ("rises with each new hand-in, also where the revision stays",
//!   line 1017) lets a reader infer.

use crate::bridge::Bridge;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct Record {
    pub title: String,
    pub labels: Vec<String>,
    pub readers: BTreeSet<String>,
    pub revision: u64,
    pub body: String,
    pub deleted: bool,
}

impl Record {
    /// What the host permits a provider to keep of the record: the title and the labels, and nothing of the body
    /// (line 1632: "A host hands in no field that holds content of the record or text made from it").
    pub fn fields(&self) -> Vec<String> {
        let mut fields = vec![self.title.clone()];
        fields.extend(self.labels.iter().cloned());
        fields
    }
}

/// What the host's own fetch of a record gives one reader.
pub enum Fetched<'a> {
    Open(&'a Record),
    Deleted,
    Closed,
    Unknown,
}

/// What one reader's question gave, and what it cost.
#[derive(Debug, Default, Clone)]
pub struct Asked {
    /// The key and the record's present revision of each result shown, in the order shown.
    pub shown: Vec<(String, u64)>,
    /// The revision that the provider's result carried, by key, where it is not the record's present one.
    pub other_revision: Vec<(String, u64, u64)>,
    pub finds: u64,
    pub fetches: u64,
    pub retires: u64,
    /// The source's report of the last Find, as it stood on the line.
    pub report: String,
}

pub struct Host {
    pub workspace: String,
    pub careful: bool,
    pub records: BTreeMap<String, Record>,
    /// The host's count of its hand-ins, by principal and key (line 1017: "`order` is the host's own count of its
    /// hand-ins of the key for that workspace identity and principal").
    pub orders: BTreeMap<(String, String), u64>,
    /// What the host holds as standing at the provider: the revision it handed in last, by principal and key.
    pub ledger: BTreeMap<(String, String), u64>,
    /// The gateway and the handle of each principal's binding.
    pub bindings: BTreeMap<String, (String, String)>,
    /// Every answer to a `write` that was not `written`, and every place where no sentence told the host what to do.
    pub notes: Vec<String>,
    sent: u64,
    /// The most Finds that one question sends where the host asks again behind its retires: the host's own bound.
    pub most_finds: u64,
    /// Whether the host hands a record in again where a Find names it at another revision than the record's: the second
    /// of the seat's candidate sentences, read alone. No landed sentence says so.
    pub hand_in_at_find: bool,
}

impl Host {
    pub fn new(workspace: &str, careful: bool) -> Self {
        Self {
            workspace: workspace.to_owned(),
            careful,
            records: BTreeMap::new(),
            orders: BTreeMap::new(),
            ledger: BTreeMap::new(),
            bindings: BTreeMap::new(),
            notes: Vec::new(),
            sent: 0,
            most_finds: 16,
            hand_in_at_find: false,
        }
    }

    fn id(&mut self, kind: &str) -> String {
        self.sent += 1;
        format!("{kind}-{}", self.sent)
    }

    /// One binding for one principal: a gateway of its own, since a gateway process holds one binding (line 441).
    pub fn bind(&mut self, bridge: &mut Bridge, principal: &str) {
        let gateway = self.id(&format!("gw-{principal}"));
        let line = json!({"bind": {"request_id": self.id("b"), "versions": [2], "workspace": self.workspace,
            "principal": principal, "host_session": "h423-day", "sources": ["host_references"],
            "operations": ["find", "write", "end"]}});
        let answer = bridge.send(&gateway, &line.to_string());
        match answer["handle"].as_str() {
            Some(handle) => {
                let binding = (gateway, handle.to_owned());
                self.bindings.insert(principal.to_owned(), binding);
            }
            None => self.notes.push(format!("bind for {principal}: {answer}")),
        }
    }

    fn write(&mut self, bridge: &mut Bridge, principal: &str, form: Value) -> Value {
        let Some((gateway, handle)) = self.bindings.get(principal).cloned() else {
            self.notes.push(format!("no binding for {principal}"));
            return Value::Null;
        };
        let mut request = json!({"request_id": self.id("w"), "handle": handle, "source": "host_references",
            "write_id": self.id("h423-write"), "deadline_ms": 1000});
        let members = form.as_object().expect("a form").clone();
        request.as_object_mut().expect("a request").extend(members);
        bridge.send(&gateway, &json!({"write": request}).to_string())
    }

    /// A hand-in of the record as it stands, at the host's next count for the principal and the key (line 1017).
    pub fn refer(&mut self, bridge: &mut Bridge, principal: &str, key: &str) {
        let record = self.records[key].clone();
        let of = (principal.to_owned(), key.to_owned());
        let order = self.orders.get(&of).copied().unwrap_or(0) + 1;
        self.orders.insert(of.clone(), order);
        let form = json!({"refer": {"key": key, "revision": record.revision, "order": order, "fields": record.fields()}});
        let answer = self.write(bridge, principal, form);
        if answer["outcome"] == "written" {
            // Line 1228: "for a `refer` the caller has nothing to do".
            self.ledger.insert(of, record.revision);
        } else {
            self.notes.push(format!(
                "refer {key} for {principal} at order {order}: {answer}"
            ));
        }
    }

    /// A retire of one pair (line 1069: "A `retire` of a standing pair takes out the reference and answers `written`; at
    /// another revision of that key it answers `changed` with the standing pair").
    pub fn retire_pair(&mut self, bridge: &mut Bridge, principal: &str, key: &str, revision: u64) {
        let of = (principal.to_owned(), key.to_owned());
        let answer = self.write(
            bridge,
            principal,
            json!({"retire": {"key": key, "revision": revision}}),
        );
        match answer["outcome"].as_str() {
            Some("written") | Some("missing") => {
                self.ledger.remove(&of);
            }
            Some("changed") => {
                // Line 1225: "compare the pair it names with the host's own record and decide again under the rules for
                // references". The record is gone or closed either way, so the host retires the pair that stands.
                let standing = answer["revision"].as_u64().unwrap_or(revision);
                let again = self.write(
                    bridge,
                    principal,
                    json!({"retire": {"key": key, "revision": standing}}),
                );
                if again["outcome"] == "written" {
                    self.ledger.remove(&of);
                }
                self.notes.push(format!(
                    "retire {key}@{revision} for {principal}: changed to @{standing}, then {again}"
                ));
            }
            _ => self
                .notes
                .push(format!("retire {key}@{revision} for {principal}: {answer}")),
        }
    }

    /// A retire of what the host holds as standing for the principal and the key.
    pub fn retire(&mut self, bridge: &mut Bridge, principal: &str, key: &str) {
        let of = (principal.to_owned(), key.to_owned());
        if let Some(revision) = self.ledger.get(&of).copied() {
            self.retire_pair(bridge, principal, key, revision);
        }
    }

    /// The host's own fetch of a record for one reader: its own access check and the record as it stands now.
    pub fn fetch(&self, principal: &str, key: &str) -> Fetched<'_> {
        match self.records.get(key) {
            None => Fetched::Unknown,
            Some(record) if record.deleted => Fetched::Deleted,
            Some(record) if !record.readers.contains(principal) => Fetched::Closed,
            Some(record) => Fetched::Open(record),
        }
    }

    /// One reader's question. With `again`, the host asks again behind each Find that made it retire something.
    pub fn ask(
        &mut self,
        bridge: &mut Bridge,
        principal: &str,
        query: &str,
        limit: u32,
        again: bool,
    ) -> Asked {
        let mut asked = Asked::default();
        let mut rebound = false;
        loop {
            let Some((gateway, handle)) = self.bindings.get(principal).cloned() else {
                return asked;
            };
            let line = json!({"find": {"request_id": self.id("f"), "handle": handle, "query": query,
                "sources": ["host_references"], "limit": limit, "deadline_ms": 1000}});
            let answer = bridge.send(&gateway, &line.to_string());
            asked.finds += 1;
            asked.report = answer["sources"].to_string();
            if answer["sources"][0]["outcome"] == "unavailable" && !rebound {
                // The row `unavailable` of the action table: "After the gateway's output ends, start a new gateway and
                // bind again". The scripted store is lost to a gateway bound ahead of its restart until that gateway closes.
                bridge.close(&gateway);
                self.bind(bridge, principal);
                rebound = true;
                continue;
            }
            asked.shown.clear();
            asked.other_revision.clear();
            let mut dead = Vec::new();
            for result in answer["results"].as_array().cloned().unwrap_or_default() {
                let key = result["key"].as_str().expect("a key").to_owned();
                let revision = result["revision"].as_u64().expect("a revision");
                asked.fetches += 1;
                // Line 668: "A host shows a reader no result of a `reference` source before its own fetch of the record
                // has passed for that reader."
                match self.fetch(principal, &key) {
                    Fetched::Open(record) => {
                        if record.revision != revision {
                            asked
                                .other_revision
                                .push((key.clone(), revision, record.revision));
                        }
                        asked.shown.push((key, record.revision));
                    }
                    // Line 669: "It retires the reference when the record is deleted or the principal's access ends, and
                    // also where its fetch shows either, before it asks again."
                    Fetched::Deleted | Fetched::Closed | Fetched::Unknown => {
                        dead.push((key, revision))
                    }
                }
            }
            if self.hand_in_at_find {
                let behind: Vec<String> = (asked.other_revision.iter())
                    .map(|(key, _, _)| key.clone())
                    .collect();
                for key in behind {
                    self.refer(bridge, principal, &key);
                }
            }
            for (key, revision) in &dead {
                self.retire_pair(bridge, principal, key, *revision);
            }
            asked.retires += dead.len() as u64;
            if dead.is_empty() || !again || asked.finds >= self.most_finds {
                return asked;
            }
        }
    }
}

/// What happens to the host's records. Each act changes the record first and then sends what the reading has it send.
impl Host {
    /// A new record, handed in for each reader. No sentence says when a host hands in: the seat chose "when a reader
    /// first may read the record", the least that lets the reader find it at all.
    pub fn create(
        &mut self,
        bridge: &mut Bridge,
        key: &str,
        title: &str,
        labels: &[&str],
        readers: &[&str],
    ) {
        let record = Record {
            title: title.to_owned(),
            labels: labels.iter().map(|label| (*label).to_owned()).collect(),
            readers: readers.iter().map(|reader| (*reader).to_owned()).collect(),
            revision: 1,
            body: format!("the body of {key}, which never leaves the host"),
            deleted: false,
        };
        self.records.insert(key.to_owned(), record);
        for reader in readers {
            self.refer(bridge, reader, key);
        }
    }

    fn again_for_each_reader(&mut self, bridge: &mut Bridge, key: &str) {
        if self.careful {
            let readers: Vec<String> = self.records[key].readers.iter().cloned().collect();
            for reader in readers {
                self.refer(bridge, &reader, key);
            }
        }
    }

    /// The body is edited: the revision rises, no field changes.
    pub fn edit_body(&mut self, bridge: &mut Bridge, key: &str) {
        let record = self.records.get_mut(key).expect("a record");
        record.revision += 1;
        record.body.push_str(", edited");
        self.again_for_each_reader(bridge, key);
    }

    /// The title changes and the revision stays.
    pub fn rename(&mut self, bridge: &mut Bridge, key: &str, title: &str) {
        self.records.get_mut(key).expect("a record").title = title.to_owned();
        self.again_for_each_reader(bridge, key);
    }

    /// A label is taken off the record, because the host no longer permits it as metadata.
    pub fn unlabel(&mut self, bridge: &mut Bridge, key: &str, label: &str) {
        let record = self.records.get_mut(key).expect("a record");
        record.labels.retain(|held| held != label);
        self.again_for_each_reader(bridge, key);
    }

    /// The record is opened to one more reader: handed in for that principal (the seat's choice, as at `create`).
    pub fn share(&mut self, bridge: &mut Bridge, key: &str, principal: &str) {
        let record = self.records.get_mut(key).expect("a record");
        record.readers.insert(principal.to_owned());
        self.refer(bridge, principal, key);
    }

    /// The record is closed to one reader (line 669: "It retires the reference when ... the principal's access ends").
    pub fn unshare(&mut self, bridge: &mut Bridge, key: &str, principal: &str) {
        self.records
            .get_mut(key)
            .expect("a record")
            .readers
            .remove(principal);
        self.retire(bridge, principal, key);
    }

    /// The record is deleted (line 669: "It retires the reference when the record is deleted").
    pub fn delete(&mut self, bridge: &mut Bridge, key: &str) {
        let record = self.records.get_mut(key).expect("a record");
        record.deleted = true;
        let readers: Vec<String> = record.readers.iter().cloned().collect();
        for reader in readers {
            self.retire(bridge, &reader, key);
        }
    }

    /// The record is put back: handed in again for each reader (the seat's choice, as at `create`).
    pub fn restore(&mut self, bridge: &mut Bridge, key: &str) {
        let record = self.records.get_mut(key).expect("a record");
        record.deleted = false;
        let readers: Vec<String> = record.readers.iter().cloned().collect();
        for reader in readers {
            self.refer(bridge, &reader, key);
        }
    }

    /// A reader leaves: every record is closed to that principal, and each pointer the host holds as standing for it
    /// is retired, one line a key, on that principal's own binding.
    pub fn leave(&mut self, bridge: &mut Bridge, principal: &str) {
        for record in self.records.values_mut() {
            record.readers.remove(principal);
        }
        let held: Vec<String> = (self.ledger.keys())
            .filter(|(of, _)| of == principal)
            .map(|(_, key)| key.clone())
            .collect();
        for key in held {
            self.retire(bridge, principal, &key);
        }
    }

    /// A job that removes records and knows nothing of the pointers: no line is sent.
    pub fn purge_behind_the_hosts_back(&mut self, key: &str) {
        self.records.get_mut(key).expect("a record").deleted = true;
    }
}

impl Host {
    /// A reader leaves, and the host reads the section End first: it ends the source for that principal's binding
    /// (line 522: "`end` is version 2's request by which the host ends a binding, or one source of it"), and then does
    /// what line 669 says of an access end. Each answer that is not `written` is kept in the notes.
    pub fn leave_by_end(&mut self, bridge: &mut Bridge, principal: &str) {
        for record in self.records.values_mut() {
            record.readers.remove(principal);
        }
        if let Some((gateway, handle)) = self.bindings.get(principal).cloned() {
            let line = json!({"end": {"request_id": self.id("e"), "handle": handle, "source": "host_references"}});
            let answer = bridge.send(&gateway, &line.to_string());
            self.notes
                .push(format!("end of host_references for {principal}: {answer}"));
        }
        let held: Vec<String> = (self.ledger.keys())
            .filter(|(of, _)| of == principal)
            .map(|(_, key)| key.clone())
            .collect();
        for key in held {
            self.retire(bridge, principal, &key);
        }
    }

    /// The cure behind `leave_by_end`: a new gateway bound for the reader who left, and one retire a key that the host
    /// still lists for that principal.
    pub fn retire_all_on_a_new_binding(&mut self, bridge: &mut Bridge, principal: &str) {
        if let Some((gateway, _)) = self.bindings.remove(principal) {
            bridge.close(&gateway);
        }
        self.bind(bridge, principal);
        let held: Vec<String> = (self.ledger.keys())
            .filter(|(of, _)| of == principal)
            .map(|(_, key)| key.clone())
            .collect();
        for key in held {
            self.retire(bridge, principal, &key);
        }
        if let Some((gateway, _)) = self.bindings.remove(principal) {
            bridge.close(&gateway);
        }
    }
}
