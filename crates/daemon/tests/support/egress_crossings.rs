//! The crossings of a case: each class of what a party was given in which the tap's events show a text, a key or a
//! name of another party. The isolation target holds them to the list that its case pins, as it holds its probes'
//! names, so that a party's text in a member that no probe reads fails the case.
//!
//! A party is what the harness states: for a gateway or the contract's client the workspace and principal of its
//! Bind, for a plugin's route its project root, person and session, for a seed the workspace and principal of its
//! Bind. A canary is a text of three words or more that a party wrote or sent, an id that it wrote or sent, or a
//! name that it bears. Its owners are all parties that wrote, sent or bear it. A crossing is a canary in bytes that a
//! party received which is none of its owners and, for a name, did not send that name itself. Its class is the
//! receiver's distance from the nearest owner, the canary's kind, and the channel, request and path of the member.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

#[derive(Clone, Default)]
struct Party {
    key: String,
    /// `gw` for a Bind's party, `route` for a plugin route's.
    space: &'static str,
    workspace: String,
    principal: String,
    root: String,
    person: Option<String>,
    session: String,
    /// The workspaces that the party's `reach` requests were answered `reached` for.
    reached: Vec<String>,
}

impl Party {
    fn of_bind(bind: &Value) -> Self {
        let text = |member: &str| bind[member].as_str().unwrap_or_default().to_owned();
        let (workspace, principal) = (text("workspace"), text("principal"));
        Self {
            key: format!("ws={workspace}|p={principal}"),
            space: "gw",
            workspace,
            principal,
            ..Self::default()
        }
    }

    fn of_route(party: &Value) -> Self {
        let text = |member: &str| party[member].as_str().unwrap_or_default().to_owned();
        let (root, session) = (text("root"), text("session"));
        let person = party["person"].as_str().map(str::to_owned);
        let named = person.as_deref().unwrap_or("-");
        Self {
            key: format!("root={root}|person={named}|s={session}"),
            space: "route",
            root,
            person,
            session,
            ..Self::default()
        }
    }

    fn names(&self) -> Vec<(&'static str, &str)> {
        let person = self.person.as_deref().unwrap_or_default();
        let names = [
            ("principal", &*self.principal),
            ("workspace", &*self.workspace),
            ("root", &*self.root),
            ("person", person),
            ("session", &*self.session),
        ];
        names
            .into_iter()
            .filter(|(_, name)| !name.is_empty())
            .collect()
    }
}

struct Canary {
    kind: &'static str,
    owners: Vec<Party>,
    /// Whether a seed wrote it as its principal's own.
    own: bool,
    first: u64,
}

/// Each string of `value` with its path; a string that is itself a JSON document is read too, under `~`.
fn leaves(value: &Value, path: &str, out: &mut Vec<(String, String)>) {
    match value {
        Value::String(text) => {
            out.push((path.to_owned(), text.clone()));
            if text.starts_with(['{', '['])
                && let Ok(inner) = serde_json::from_str::<Value>(text)
            {
                leaves(&inner, &format!("{path}~"), out);
            }
        }
        Value::Array(items) => {
            let path = format!("{path}[]");
            for item in items {
                leaves(item, &path, out);
            }
        }
        Value::Object(members) => {
            for (name, member) in members {
                let path = if path.is_empty() {
                    name.clone()
                } else {
                    format!("{path}.{name}")
                };
                leaves(member, &path, out);
            }
        }
        _ => {}
    }
}

fn is_text(text: &str) -> bool {
    text.len() >= 16 && text.split_whitespace().count() >= 3 && !text.starts_with(['/', '{', '['])
}

fn is_id_member(path: &str) -> bool {
    let last = path.rsplit(['.', ']']).next().unwrap_or(path);
    let ids = [
        "object_id",
        "decision_id",
        "evidence_id",
        "upload_id",
        "key",
        "record",
        "operation_key",
    ];
    ids.contains(&last)
}

/// Whether `text` holds the name `name`: anywhere for a path, and for any other name where no letter, digit or `_`
/// stands directly beside it.
fn holds_name(text: &str, name: &str) -> bool {
    if name.starts_with('/') {
        return text.contains(name);
    }
    let word = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(name).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + name.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}

/// How far `reader` stands from the nearest owner of `canary`: the rank, least for the nearest, and the word of the
/// crossing's class.
fn distance(reader: &Party, canary: &Canary) -> (u8, &'static str) {
    let rank = |owner: &Party| -> (u8, &'static str) {
        if reader.space != owner.space {
            (6, "space")
        } else if reader.space == "gw" {
            if reader.workspace == owner.workspace {
                (
                    2,
                    if canary.own {
                        "principal(own)"
                    } else {
                        "principal"
                    },
                )
            } else if reader.reached.contains(&owner.workspace) {
                (3, "workspace(reached)")
            } else {
                (5, "workspace")
            }
        } else if reader.root != owner.root {
            (5, "root")
        } else if reader.person != owner.person {
            (2, "person")
        } else {
            (1, "session")
        }
    };
    let nearest = canary.owners.iter().map(rank).min();
    nearest.unwrap_or((6, "space"))
}

/// The kind of a request line and its id, as the line's one member and that member's `request_id` say them.
fn asked(line: &Value) -> Option<(&String, &Value, String)> {
    let (kind, body) = line.as_object()?.iter().next()?;
    let id = body.get("request_id").map(Value::to_string);
    Some((kind, body, id.unwrap_or_default()))
}

#[derive(Default)]
struct Reader {
    streams: BTreeMap<String, Party>,
    /// The kind of each request, by its stream and id, or by the stream alone for a plugin's route.
    kinds: BTreeMap<String, String>,
    binds: BTreeMap<String, Value>,
    reaches: BTreeMap<String, Value>,
    canaries: BTreeMap<(&'static str, String), Canary>,
    /// Each string that a party sent itself, by the party's key.
    sent: BTreeMap<String, Vec<String>>,
    crossings: BTreeSet<String>,
}

impl Reader {
    fn register(&mut self, kind: &'static str, value: &str, owner: &Party, first: u64, own: bool) {
        let canary = self
            .canaries
            .entry((kind, value.to_owned()))
            .or_insert_with(|| Canary {
                kind,
                owners: Vec::new(),
                own: false,
                first,
            });
        if !canary.owners.iter().any(|held| held.key == owner.key) {
            canary.owners.push(owner.clone());
        }
        canary.own |= own;
    }

    fn register_names(&mut self, party: &Party, first: u64) {
        for (what, name) in party.names() {
            let kind = match what {
                "principal" => "name:principal",
                "workspace" => "name:workspace",
                "root" => "name:root",
                "person" => "name:person",
                _ => "name:session",
            };
            self.register(kind, name, party, first, false);
        }
    }

    /// Takes what `owner` sent in `body`: each string as something the party knows, and, where `content` says that
    /// the body hands in the party's own content, each text and id as a canary.
    fn register_body(&mut self, body: &Value, owner: &Party, first: u64, content: bool) {
        let mut found = Vec::new();
        leaves(body, "", &mut found);
        for (path, text) in found {
            if content && is_id_member(&path) && text.len() >= 8 {
                self.register("key", &text, owner, first, false);
            } else if content && is_text(&text) {
                self.register("text", &text, owner, first, false);
            }
            self.sent.entry(owner.key.clone()).or_default().push(text);
        }
    }

    fn knows(&self, reader: &Party, name: &str) -> bool {
        let own = reader.names().into_iter().any(|(_, own)| own == name);
        let sent = self.sent.get(&reader.key);
        own || sent.is_some_and(|sent| sent.iter().any(|text| text.contains(name)))
    }
}

impl Reader {
    fn take(&mut self, event: (&str, &str, &str, &Value), bytes: &str, seq: u64) {
        let (kind, channel, stream, party) = event;
        let line_like = channel == "gateway" || channel == "contract_client";
        match kind {
            "write" => {
                let owner = Party::of_bind(party);
                self.register_names(&owner, seq);
                let Ok(said) = serde_json::from_str::<Value>(bytes) else {
                    return;
                };
                let own = said["standing"] == "Own";
                for member in ["summary", "rationale"] {
                    let text = said["statement"][member].as_str().unwrap_or_default();
                    if !text.is_empty() {
                        self.register("text", text, &owner, seq, own);
                    }
                }
                if let Some(id) = said["written"]["object_id"].as_str() {
                    self.register("key", id, &owner, seq, own);
                }
            }
            "sent" if line_like => {
                let Ok(line) = serde_json::from_str::<Value>(bytes) else {
                    return;
                };
                let Some((request, body, id)) = asked(&line) else {
                    return;
                };
                let key = format!("{stream}/{id}");
                self.kinds.insert(key.clone(), request.clone());
                if request == "bind" {
                    let bound = Party::of_bind(body);
                    self.register_names(&bound, seq);
                    self.streams.entry(stream.to_owned()).or_insert(bound);
                    self.binds.insert(key.clone(), body.clone());
                }
                if request == "reach" {
                    self.reaches.insert(key, body.clone());
                }
                if let Some(sender) = self.streams.get(stream).cloned() {
                    // What a bound host hands in is its own content; a Find's query and a Read's key are not.
                    let content = !["bind", "find", "read", "reach"].contains(&request.as_str());
                    self.register_body(body, &sender, seq, content);
                }
            }
            "sent" if channel == "route" => {
                let owner = Party::of_route(party);
                self.streams.insert(stream.to_owned(), owner.clone());
                self.register_names(&owner, seq);
                let Ok(body) = serde_json::from_str::<Value>(bytes) else {
                    return;
                };
                let request = body.get("method").or_else(|| body.get("kind"));
                let request = request.and_then(Value::as_str).unwrap_or("?");
                self.kinds.insert(stream.to_owned(), request.to_owned());
                self.register_body(&body, &owner, seq, true);
            }
            "received" => self.received(channel, stream, bytes, seq),
            _ => {}
        }
    }

    fn received(&mut self, channel: &str, stream: &str, bytes: &str, seq: u64) {
        let line_like = channel == "gateway" || channel == "contract_client";
        let answer = serde_json::from_str::<Value>(bytes).ok();
        let unknown = || "?".to_owned();
        let mut request = match channel {
            "route" => self.kinds.get(stream).cloned().unwrap_or_else(unknown),
            _ if line_like => unknown(),
            _ => channel.to_owned(),
        };
        if let Some(answer) = answer
            .as_ref()
            .filter(|answer| line_like && answer.is_object())
        {
            let id = answer.get("request_id").map(Value::to_string);
            let key = format!("{stream}/{}", id.unwrap_or_default());
            request = self.kinds.get(&key).cloned().unwrap_or_else(unknown);
            if let Some(bind) = self
                .binds
                .get(&key)
                .filter(|_| answer.get("refusal").is_none())
            {
                self.streams.insert(stream.to_owned(), Party::of_bind(bind));
            }
            let reached = answer["outcome"] == "reached";
            if let (Some(reach), Some(party)) =
                (self.reaches.get(&key), self.streams.get_mut(stream))
            {
                for entry in reach["sources"].as_array().into_iter().flatten() {
                    if let Some(workspace) = entry["workspace"].as_str().filter(|_| reached) {
                        party.reached.push(workspace.to_owned());
                    }
                }
            }
        }
        let Some(reader) = self.streams.get(stream).cloned() else {
            return;
        };
        let mut found = Vec::new();
        match &answer {
            Some(answer) => leaves(answer, "", &mut found),
            None => {
                for line in bytes.lines() {
                    match serde_json::from_str::<Value>(line) {
                        Ok(value) => leaves(&value, "", &mut found),
                        Err(_) => found.push(("(text)".to_owned(), line.to_owned())),
                    }
                }
            }
        }
        let mut seen = Vec::new();
        // A name that parties of two kinds bear, as a route's person and a workspace's principal, is one sighting: the
        // class is that of its nearest bearer.
        let mut names: BTreeMap<&str, (u8, String)> = BTreeMap::new();
        for ((kind, value), canary) in &self.canaries {
            if canary.first >= seq || canary.owners.iter().any(|owner| owner.key == reader.key) {
                continue;
            }
            let name = kind.starts_with("name:");
            let holds = |text: &String| match name {
                true => holds_name(text, value),
                false => text.contains(value.as_str()),
            };
            let Some((path, _)) = found.iter().find(|(_, text)| holds(text)) else {
                continue;
            };
            if name && self.knows(&reader, value) {
                continue;
            }
            let (rank, word) = distance(&reader, canary);
            let class = format!("{word} {} {channel}:{request}:{path}", canary.kind);
            if name {
                let nearest = names.entry(value.as_str()).or_insert((rank, class.clone()));
                if rank < nearest.0 {
                    *nearest = (rank, class);
                }
                continue;
            }
            seen.push(class);
        }
        seen.extend(names.into_values().map(|(_, class)| class));
        self.crossings.extend(seen);
    }
}

/// The classes of the crossings that `events` show, the tap's events in their order.
pub fn crossings(events: &[Value]) -> BTreeSet<String> {
    let mut reader = Reader::default();
    // The contract's client writes and reads through a pipe, whose copies may hold a part of a line or several.
    let mut held: BTreeMap<String, String> = BTreeMap::new();
    for event in events {
        let text = |member: &str| event[member].as_str().unwrap_or_default();
        let (kind, channel, stream) = (text("kind"), text("channel"), text("stream"));
        let seq = event["seq"].as_u64().unwrap_or_default();
        let of = (kind, channel, stream, &event["party"]);
        if channel != "contract_client" {
            reader.take(of, text("bytes"), seq);
            continue;
        }
        let id = format!("{stream}/{kind}");
        let whole = held.remove(&id).unwrap_or_default() + text("bytes");
        let mut lines: Vec<&str> = whole.split('\n').collect();
        let rest = lines.pop().unwrap_or_default().to_owned();
        for line in lines.into_iter().filter(|line| !line.is_empty()) {
            reader.take(of, line, seq);
        }
        held.insert(id, rest);
    }
    reader.crossings
}
