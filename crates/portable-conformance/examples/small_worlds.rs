//! Every small world: a prototype of outside seat h278 (explore, fields), no part of the conformance suite.
//!
//! The idea is the small-scope hypothesis of software model finding: most faults of a rule show in a world of three or
//! four things. The program holds a reference model of who finds and reads which record through which binding, written
//! from `docs/portable-contract.md` alone, lists every world of a small size, plays each against a build's
//! `eidnara-host` as a host would (a daemon for each organization, a gateway process for each binding, the seeding
//! mode as the writer), and compares every answer with the model's.
//!
//! `small_worlds <eidnara-host> <scratch directory> <tier> [workers] [first] [count] [stride]` plays the worlds of a
//! tier and prints the counts and each kind of difference with its smallest world. The tiers: `grants`, every set of
//! grants; `revoke`, every single revocation; `small-grants` and `small-revoke`, the same worlds from the smallest on;
//! `one`, the world numbered `first` with every line printed; `census`, which counts the worlds and plays none.

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

// ===== The reference model, from docs/portable-contract.md alone =====

/// One memory: a store (a data root with its daemon) and, in it, an unmapped workspace's id or an existing project's
/// root. Bind: "Two Binds with one workspace id and no statement reach one workspace's memory"; "Binds whose
/// statements map one existing project reach that project's memory, whatever their workspace ids".
type Memory = (usize, String);

/// One revision as its writer printed it: the id, the revision, the principal named for the write.
#[derive(Clone, Debug)]
struct Revision {
    id: String,
    revision: u64,
    author: Option<String>,
    summary: String,
}

/// A record: where it is kept, the one principal it is kept for (scope `principal`) or none (scope `workspace`).
#[derive(Clone, Debug)]
struct Record {
    memory: Memory,
    owner: Option<String>,
    revisions: Vec<Revision>,
    retired: bool,
}

/// A source of a binding: `memory`, or an alias that a `reach` maps and an `end` ends.
#[derive(Clone, Debug)]
struct Source {
    name: String,
    memory: Option<Memory>,
    ended: bool,
}

#[derive(Clone, Debug)]
struct Binding {
    version: u64,
    principal: String,
    sources: Vec<Source>,
    ended: bool,
}

/// What no answer reveals, The principal's limit: a binding sees a record through a source that reaches the record's
/// memory, unless the record was retired, or is kept for another principal, or the binding is of version 1 and the
/// record is kept for any principal.
fn sees(binding: &Binding, source: &Source, record: &Record) -> bool {
    let reaches = !source.ended && source.memory.as_ref() == Some(&record.memory);
    let kept_from = |owner: &String| binding.version != 2 || *owner != binding.principal;
    reaches && !record.retired && !record.owner.as_ref().is_some_and(kept_from)
}

/// Read's `provenance` members of version 2: "A provider answers each as stored and derives none from another".
fn attribution(binding: &Binding, record: &Record) -> Value {
    let head = record.revisions.last().expect("a record has a revision");
    let mut said = json!({"scope": if record.owner.is_some() { "principal" } else { "workspace" }});
    if binding.version == 2 {
        if let Some(author) = &head.author {
            said["author"] = json!(author);
        }
        if let Some(owner) = &record.owner {
            said["applies_to"] = json!(owner);
        }
    }
    said
}

/// Find: one report a requested source, in the request's order, and the visible records that hold the term. The model
/// states no order of the results, since "Scoring is the provider's": the player compares them as a set.
fn find(binding: &Binding, records: &[Record], sources: &[String]) -> Value {
    let mut results = Vec::new();
    let mut reports = Vec::new();
    for name in sources {
        let served = binding.sources.iter().find(|source| source.name == *name);
        let served =
            served.filter(|source| !binding.ended && !source.ended && source.memory.is_some());
        let Some(source) = served else {
            reports.push(json!({"source": name, "outcome": "denied"}));
            continue;
        };
        reports.push(json!({"source": name, "outcome": "complete", "freshness": "current"}));
        for record in records
            .iter()
            .filter(|record| sees(binding, source, record))
        {
            let head = record.revisions.last().expect("a record has a revision");
            let mut result = json!({"source": name, "key": record.revisions[0].id, "revision": head.revision,
                "label": "inferred"});
            if binding.version == 2 {
                result["provenance"] = attribution(binding, record);
            }
            results.push(result);
        }
    }
    json!({"results": results, "sources": reports})
}

/// Read: `denied` from the binding and the source's name alone; `missing` for a key that leads to no record of the
/// source's memory that the binding sees, "equal in every field but the request id" for a hidden key and one never
/// written; `content` for the current pair and `changed`, with the current pair, for any other.
fn read(binding: &Binding, records: &[Record], name: &str, key: &str, revision: u64) -> Value {
    let served = binding.sources.iter().find(|source| source.name == name);
    let served = served.filter(|source| !binding.ended && !source.ended && source.memory.is_some());
    let Some(source) = served else {
        return json!({"outcome": "denied"});
    };
    let leads_to = |record: &&Record| record.revisions.iter().any(|revision| revision.id == key);
    let record = records
        .iter()
        .filter(|record| sees(binding, source, record))
        .find(leads_to);
    let Some(record) = record else {
        return json!({"outcome": "missing"});
    };
    let head = record.revisions.last().expect("a record has a revision");
    if key != record.revisions[0].id || revision != head.revision {
        return json!({"outcome": "changed", "key": record.revisions[0].id, "revision": head.revision});
    }
    let mut provenance =
        json!({"source_kind": "assistant", "lineage": "eidnara_memory", "label": "inferred"});
    for (member, value) in attribution(binding, record).as_object().expect("an object") {
        provenance[member] = value.clone();
    }
    let content = json!({"category": "DECISION", "summary": head.summary, "rationale": ""});
    json!({"outcome": "content", "revision": revision, "content": content, "provenance": provenance})
}

/// Bind's answer but for the handle: "the highest version that both the request's `versions` and the build's served
/// versions list", the capabilities that the section on the default branch's build gives, and the scope as named.
fn bound(version: u64, workspace: &str, principal: &str) -> Value {
    let mut memory = json!({"source": "memory", "operations": ["find", "read"]});
    let mut host = json!({"source": "host_records", "operations": ["find"], "candidates": true});
    if version == 2 {
        memory["retention"] = json!("durable");
        host["retention"] = json!("transient");
    }
    json!({"version": version, "capabilities": [memory, host],
        "scope": {"workspace": workspace, "principal": principal}})
}

// ===== The worlds =====

/// The three places a record is kept in: two teams' workspaces and the shared project.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Place {
    T1,
    T2,
    Sp,
}

const PLACES: [Place; 3] = [Place::T1, Place::T2, Place::Sp];
const PEOPLE: [&str; 3] = ["a", "b", "c"];

/// How the places lie in organizations, each a data root with a daemon of its own: all in one; the second team in
/// another organization; or that team there under the first team's workspace id, byte for byte.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Layout {
    /// Every place in one organization.
    One,
    /// The second team in another organization, under a workspace id of its own.
    Two,
    /// The second team in another organization under the first team's workspace id, byte for byte.
    Twin,
    /// The second team in another organization as a project at the shared project's path, bound under the same
    /// workspace ids and the same statement.
    Path,
    /// Every place in one organization, and the project bound under the first team's workspace id with the statement.
    Same,
}

const LAYOUTS: [Layout; 5] = [
    Layout::One,
    Layout::Two,
    Layout::Twin,
    Layout::Path,
    Layout::Same,
];

/// A person's grants in the order the host binds them, and the contract version of the person's bindings. Under
/// version 2 the first place of each organization is the Bind's workspace and the others are aliases of one `reach`;
/// under version 1 each place has a gateway of its own.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Shape {
    version: u64,
    order: Vec<Place>,
}

/// One world: the layout, where the shared record and a's own record are kept, who writes the shared record (a, whom b
/// then corrects, or b, whom a corrects), each person's grants, and one grant that is taken back behind one step of
/// the life, or none.
#[derive(Clone, Debug)]
struct World {
    number: usize,
    layout: Layout,
    shared_in: Place,
    own_in: Place,
    shared_by: usize,
    shapes: [Shape; 3],
    revoked: Option<(usize, Place, usize)>,
}

impl World {
    fn store(&self, place: Place) -> usize {
        let apart = matches!(self.layout, Layout::Two | Layout::Twin | Layout::Path);
        usize::from(apart && place == Place::T2)
    }

    /// Whether a Bind, a `reach` entry and a seeding statement of `place` carry the project's directory and the
    /// statement that the workspace is the existing project there.
    fn mapped(&self, place: Place) -> bool {
        place == Place::Sp || (place == Place::T2 && self.layout == Layout::Path)
    }

    /// The workspace id under which `person` binds `place`. Each person maps a project under an id of their own,
    /// but for the layout that binds it under the first team's id.
    fn workspace(&self, tag: &str, place: Place, person: &str) -> String {
        match (place, self.layout) {
            (Place::T1, _) | (Place::T2, Layout::Twin) | (Place::Sp, Layout::Same) => {
                format!("{tag}-t1")
            }
            (Place::T2, Layout::One | Layout::Two | Layout::Same) => format!("{tag}-t2"),
            (Place::T2 | Place::Sp, _) => format!("{tag}-p-{person}"),
        }
    }

    fn memory(&self, tag: &str, place: Place, project: &Path) -> Memory {
        if self.mapped(place) {
            return (self.store(place), format!("project {}", project.display()));
        }
        (
            self.store(place),
            format!("workspace {}", self.workspace(tag, place, "")),
        )
    }

    /// The place of the other organization that is bound under the same names as `place`, where the layout has one.
    fn twin(&self, place: Place) -> Option<Place> {
        match (self.layout, place) {
            (Layout::Twin, Place::T1) | (Layout::Path, Place::Sp) => Some(Place::T2),
            (Layout::Twin, Place::T2) => Some(Place::T1),
            (Layout::Path, Place::T2) => Some(Place::Sp),
            _ => None,
        }
    }

    /// Which of the source's six named cases the world holds.
    fn cases(&self) -> [bool; 6] {
        let members = |place: Place| {
            self.shapes
                .iter()
                .filter(|shape| shape.order.contains(&place))
                .count()
        };
        let both =
            |shape: &Shape| shape.order.contains(&Place::T1) && shape.order.contains(&Place::T2);
        let two_stores = self.store(Place::T2) == 1
            && members(Place::T2) > 0
            && (members(Place::T1) > 0 || members(Place::Sp) > 0);
        let twin = match self.layout {
            Layout::Twin => members(Place::T1) > 0 && members(Place::T2) > 0,
            Layout::Path => members(Place::Sp) > 0 && members(Place::T2) > 0,
            _ => false,
        };
        [
            PLACES.iter().any(|place| members(*place) >= 2),
            members(Place::T1) > 0 && members(Place::T2) > 0 && self.shapes.iter().any(both),
            two_stores,
            members(Place::Sp) >= 2,
            self.revoked.is_some(),
            twin,
        ]
    }
}

/// The orders in which a host binds the places of a set: each place first once, the others in the table's order.
fn orders(set: usize) -> Vec<Vec<Place>> {
    let held: Vec<Place> = PLACES
        .iter()
        .copied()
        .filter(|place| set & (1 << (*place as usize)) != 0)
        .collect();
    let rotated = |first: usize| {
        let mut order = vec![held[first]];
        order.extend(held.iter().copied().filter(|place| *place != held[first]));
        order
    };
    (0..held.len()).map(rotated).collect()
}

/// Tier `grants`: every layout, every pair of places for the two records and every set of grants of the three
/// people, under each of the two writers of the shared record: 5 x 9 x 2 x 512 worlds with no revocation. A person's
/// order and version turn with the two others' sets, the layout and the places, so that every order and both
/// versions stand beside every set of the person's own grants.
fn grant_worlds() -> Vec<World> {
    let mut worlds = Vec::new();
    for layout in LAYOUTS {
        for (shared_in, own_in) in PLACES
            .iter()
            .flat_map(|a| PLACES.iter().map(move |b| (*a, *b)))
        {
            for (sets, shared_by) in (0..512_usize).flat_map(|sets| [(sets, 0), (sets, 1)]) {
                let (number, turn) = (worlds.len(), worlds.len() / 1024);
                // A person's order and version turn with the two others' sets and with the layout and the places.
                let shape = |person: usize| {
                    let of = |who: usize| (sets >> (3 * (who % 3))) & 7;
                    let (orders, next, last) = (orders(of(person)), of(person + 1), of(person + 2));
                    let order = orders
                        .get((next + last + turn) % orders.len().max(1))
                        .cloned()
                        .unwrap_or_default();
                    let version = if (next + 2 * last + turn) % 3 == 0 {
                        1
                    } else {
                        2
                    };
                    Shape { version, order }
                };
                let shapes = [shape(0), shape(1), shape(2)];
                worlds.push(World {
                    number,
                    layout,
                    shared_in,
                    own_in,
                    shared_by,
                    shapes,
                    revoked: None,
                });
            }
        }
    }
    worlds
}

/// The points of the life behind which a grant is taken back: behind the first write, the `reach`, the second write,
/// the two corrections, and the first retirement.
const POINTS: [usize; 5] = [1, 2, 3, 5, 7];

/// Tier `revoke`: every layout and pair of places, each person in each shape (each order of each set of grants, under
/// both versions), each single grant of that shape taken back behind each point, while the two others hold every
/// grant under version 2. A shape that binds as another one does in the layout is played once.
fn revoke_worlds() -> Vec<World> {
    let mut worlds = Vec::new();
    for layout in LAYOUTS {
        for (shared_in, own_in) in PLACES
            .iter()
            .flat_map(|a| PLACES.iter().map(move |b| (*a, *b)))
        {
            for (person, shared_by) in (0..3).flat_map(|person| [(person, 0), (person, 1)]) {
                let mut seen: Vec<(u64, Vec<Vec<Place>>)> = Vec::new();
                for (set, version) in (1..8).flat_map(|set| [(set, 2), (set, 1)]) {
                    for order in orders(set) {
                        let probe = World {
                            number: 0,
                            layout,
                            shared_in,
                            own_in,
                            shared_by,
                            shapes: [
                                Shape {
                                    version,
                                    order: order.clone(),
                                },
                                Shape {
                                    version: 2,
                                    order: vec![],
                                },
                                Shape {
                                    version: 2,
                                    order: vec![],
                                },
                            ],
                            revoked: None,
                        };
                        let mut gateways = probe.gateways(0);
                        if version == 1 {
                            gateways.sort();
                        }
                        if seen.contains(&(version, gateways.clone())) {
                            continue;
                        }
                        seen.push((version, gateways));
                        for (place, point) in order
                            .iter()
                            .flat_map(|place| POINTS.map(|point| (*place, point)))
                        {
                            let number = 100_000 + worlds.len();
                            let others = |other: usize| Shape {
                                version: 2,
                                order: orders(7)[(number + other) % 3].clone(),
                            };
                            let mut shapes = [others(0), others(1), others(2)];
                            shapes[person] = Shape {
                                version,
                                order: order.clone(),
                            };
                            let revoked = Some((person, place, point));
                            worlds.push(World {
                                number,
                                layout,
                                shared_in,
                                own_in,
                                shared_by,
                                shapes,
                                revoked,
                            });
                        }
                    }
                }
            }
        }
    }
    worlds
}

impl World {
    /// A world's size: ten for each grant, five for a revocation, and the layout's place in the list.
    fn size(&self) -> usize {
        let grants: usize = self.shapes.iter().map(|shape| shape.order.len()).sum();
        grants * 10 + usize::from(self.revoked.is_some()) * 5 + self.layout as usize
    }

    /// The gateways of a person: under version 2 one for each organization that holds a granted place, its first
    /// place the Bind's workspace and the others aliases; under version 1 one for each place.
    fn gateways(&self, person: usize) -> Vec<Vec<Place>> {
        let shape = &self.shapes[person];
        if shape.version == 1 {
            return shape.order.iter().map(|place| vec![*place]).collect();
        }
        let of = |store: usize| -> Vec<Place> {
            shape
                .order
                .iter()
                .copied()
                .filter(|place| self.store(*place) == store)
                .collect()
        };
        [of(0), of(1)]
            .into_iter()
            .filter(|places| !places.is_empty())
            .collect()
    }
}

// ===== The build, driven as a host drives it =====

/// One `eidnara-host gateway` process and its pipes.
struct Gateway {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    sent: usize,
    /// The last answer line as the gateway wrote it, without its line feed.
    line: String,
}

impl Gateway {
    fn start(bin: &Path, root: &Path) -> Self {
        let mut command = Command::new(bin);
        command
            .arg("gateway")
            .env_clear()
            .env("XDG_DATA_HOME", root);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = command.spawn().expect("the gateway starts");
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().expect("standard output"));
        Self {
            child,
            input,
            output,
            sent: 0,
            line: String::new(),
        }
    }

    /// Sends one request of `operation` under a request id of its own and returns the answer without that id. An
    /// answer under another id, and an output that ended, come back as members that no model's answer holds.
    fn ask(&mut self, operation: &str, mut body: Value) -> Value {
        self.sent += 1;
        let id = format!("q-{}", self.sent);
        body["request_id"] = json!(id);
        let line = format!("{}\n", json!({operation: body}));
        let input = self.input.as_mut().expect("the input is open");
        if input
            .write_all(line.as_bytes())
            .and_then(|()| input.flush())
            .is_err()
        {
            return json!({"lost": "the gateway took no line"});
        }
        let mut answer = String::new();
        if self.output.read_line(&mut answer).unwrap_or(0) == 0 {
            return json!({"lost": "the gateway's output ended"});
        }
        self.line = answer.trim_end_matches('\n').to_owned();
        let mut answer: Value =
            serde_json::from_str(&answer).unwrap_or_else(|_| json!({"no_json": answer}));
        let echoed = answer
            .as_object_mut()
            .and_then(|members| members.remove("request_id"));
        if echoed != Some(json!(id)) {
            answer["another_request_id"] = json!(echoed);
        }
        answer
    }

    /// Ends the gateway as a host does: it closes the input and waits for the exit.
    fn close(mut self) {
        drop(self.input.take());
        let _ = self.child.wait();
    }
}

/// A command of the host binary under a data root, in an environment that holds nothing else. The two variables let
/// a debug build start its daemon from a development payload, as the repository's own real-build tests do.
fn host(bin: &Path, root: &Path) -> Command {
    let mut command = Command::new(bin);
    command.env_clear().env("XDG_DATA_HOME", root);
    command
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
        .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
    command.stdin(Stdio::null());
    command
}

/// Starts a daemon under a new data root in `directory` and returns the root, once a first seeded memory is written.
fn start_site(bin: &Path, directory: &Path) -> PathBuf {
    use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
    let payload = directory.join("payload");
    std::fs::create_dir_all(payload.join("bin")).expect("the payload's directory");
    std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
    let mode = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
    std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
    let root = directory.join("data");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&root)
        .expect("the data root");
    let started = host(bin, &root)
        .arg("start")
        .arg("--payload-dir")
        .arg(&payload)
        .output()
        .expect("start runs");
    let said = String::from_utf8_lossy(&started.stdout).into_owned();
    assert!(
        said.contains("\"state\":\"running\""),
        "the daemon did not start: {said}"
    );
    std::fs::write(root.join("eidnara/portable-seeding.marker"), b"").expect("the seeding marker");
    let first = json!({"workspace": "readiness", "write": {"put": {"name": "first", "memory": text("ready")}}});
    seed(bin, &root, &first).expect("the first seeded memory");
    root
}

fn text(summary: &str) -> Value {
    json!({"category": "DECISION", "summary": summary, "rationale": "", "source_kind": "assistant",
        "lineage": "eidnara_memory"})
}

/// The operator's erase of one memory, `eidnara-host workspace erase-record` in the name of `principal`: its status,
/// its output and its error text.
fn erase(
    bin: &Path,
    root: &Path,
    named: &Value,
    key: &str,
    principal: &str,
) -> (Option<i32>, String, String) {
    let mut command = Command::new(bin);
    let workspace = named["workspace"].as_str().expect("a workspace id");
    command.args([
        "workspace",
        "erase-record",
        "--workspace",
        workspace,
        "--key",
        key,
    ]);
    command.args(["--operator", "operator", "--principal", principal]);
    if let Some(directory) = named.get("directory").and_then(Value::as_str) {
        command.args(["--directory", directory]);
    }
    command
        .env_clear()
        .env("XDG_DATA_HOME", root)
        .stdin(Stdio::null());
    let output = command.output().expect("the erase runs");
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (
        output.status.code(),
        text(&output.stdout),
        text(&output.stderr),
    )
}

/// One seeding statement: the id and the revision it printed, or the word of its refusal. A statement that the
/// starting store did not take is sent again, as the README says.
fn seed(bin: &Path, root: &Path, statement: &Value) -> Result<(String, u64), String> {
    loop {
        let mut command = Command::new(bin);
        command
            .args(["gateway", "--seed", &statement.to_string()])
            .env_clear()
            .env("XDG_DATA_HOME", root);
        let output = command
            .stdin(Stdio::null())
            .output()
            .expect("the seeding mode runs");
        let said = String::from_utf8_lossy(&output.stderr).into_owned();
        if output.status.success() {
            let written: Value =
                serde_json::from_slice(&output.stdout).expect("the seeding mode prints JSON");
            let id = written["object_id"]
                .as_str()
                .expect("an object id")
                .to_owned();
            return Ok((id, written["revision"].as_u64().expect("a revision")));
        }
        if said.contains("store_starting") {
            std::thread::sleep(std::time::Duration::from_millis(50));
            continue;
        }
        let word = said
            .split('(')
            .nth(1)
            .and_then(|rest| rest.split(')').next());
        return Err(word.unwrap_or(said.trim()).to_owned());
    }
}

// ===== The player: one world against the build, every answer held to the model's =====

/// The steps of a world's short life, each followed by a round of every binding's Find and Reads.
#[derive(Clone, Copy, Debug)]
enum Step {
    /// b writes the shared record, in b's name, for everyone of its place.
    PutShared,
    /// Each binding of version 2 maps its aliases by its one `reach`.
    Reach,
    /// a writes a record that is kept for a alone.
    PutOwn,
    /// a corrects what b wrote.
    CorrectShared,
    /// a corrects a's own record.
    CorrectOwn,
    /// b tries to retire a's own record, and a record that was never written.
    Foreign,
    /// b retires the shared record.
    RetireShared,
    /// a retires a's own record.
    RetireOwn,
    /// The operator erases b's own record: first in a's name, which reaches no record, then in b's.
    Erase,
}

const LIFE: [Step; 9] = [
    Step::PutShared,
    Step::Reach,
    Step::PutOwn,
    Step::CorrectShared,
    Step::CorrectOwn,
    Step::Foreign,
    Step::RetireShared,
    Step::RetireOwn,
    Step::Erase,
];

/// A key in the form of the build's keys that no statement wrote.
const UNWRITTEN: &str = "mem_00000000000000000000000000000000";

/// A gateway of a world: whose it is, its process, its handle, the model's binding and the place of each source.
struct Held {
    person: usize,
    gateway: Option<Gateway>,
    handle: String,
    binding: Binding,
    places: Vec<Place>,
    /// The Bind as it was sent.
    request: Value,
}

struct Scene<'w> {
    world: &'w World,
    tag: String,
    project: String,
    records: Vec<Record>,
    held: Vec<Held>,
    step: String,
    broken: bool,
}

#[derive(Default)]
struct Counts {
    worlds: usize,
    cases: [usize; 6],
    operations: BTreeMap<&'static str, usize>,
    answers: usize,
    hidden_reads: usize,
    unwritten_reads: usize,
    busy: usize,
    /// The records written in the other organization under the names of a record of the first, and how many of
    /// them got that record's key, byte for byte.
    twins: usize,
    twin_keys: usize,
    /// By kind: how often, the size of the smallest world that showed it, and that world's first such answer.
    differences: BTreeMap<String, (usize, usize, String)>,
}

impl Counts {
    fn add(&mut self, other: Counts) {
        self.worlds += other.worlds;
        self.answers += other.answers;
        self.hidden_reads += other.hidden_reads;
        self.unwritten_reads += other.unwritten_reads;
        self.busy += other.busy;
        self.twins += other.twins;
        self.twin_keys += other.twin_keys;
        for (mine, theirs) in self.cases.iter_mut().zip(other.cases) {
            *mine += theirs;
        }
        for (operation, count) in other.operations {
            *self.operations.entry(operation).or_default() += count;
        }
        for (kind, (count, size, story)) in other.differences {
            let entry = self
                .differences
                .entry(kind)
                .or_insert((0, usize::MAX, String::new()));
            entry.0 += count;
            if size < entry.1 {
                (entry.1, entry.2) = (size, story);
            }
        }
    }
}

fn alias(place: Place) -> String {
    format!("{place:?}").to_lowercase()
}

/// A binding in a reader's words: the person, the version, and each source with its place and its state.
fn who(held: &Held) -> String {
    let source = |(source, place): (&Source, &Place)| {
        let state = match (&source.memory, source.ended) {
            (_, true) => " ended",
            (None, false) => " unmapped",
            (Some(_), false) => "",
        };
        format!("{}={place:?}{state}", source.name)
    };
    let sources: Vec<String> = held
        .binding
        .sources
        .iter()
        .zip(&held.places)
        .map(source)
        .collect();
    let ended = if held.binding.ended { ", ended" } else { "" };
    format!(
        "{} (version {}{ended}; {})",
        held.binding.principal,
        held.binding.version,
        sources.join(", ")
    )
}

fn sorted(mut answer: Value) -> Value {
    if let Some(results) = answer.get_mut("results").and_then(Value::as_array_mut) {
        results.sort_by_key(|result| format!("{} {}", result["source"], result["key"]));
    }
    answer
}

/// The kind of a difference: the operation, and what differs between the model's answer and the build's.
fn kind_of(operation: &str, model: &Value, build: &Value) -> String {
    let word = |answer: &Value| {
        let word = answer
            .get("outcome")
            .or_else(|| answer.get("refusal"))
            .and_then(Value::as_str);
        word.unwrap_or("no word").to_owned()
    };
    if operation == "find" && build.get("results").is_some() {
        if model["sources"] != build["sources"] {
            return "find: a source's report differs".to_owned();
        }
        let keys = |answer: &Value| -> Vec<String> {
            let results = answer["results"].as_array().into_iter().flatten();
            results
                .map(|result| format!("{} {}", result["source"], result["key"]))
                .collect()
        };
        let (shown, answered) = (keys(model), keys(build));
        if answered.iter().any(|key| !shown.contains(key)) {
            return "find: the build returns a record that the model hides".to_owned();
        }
        if shown.iter().any(|key| !answered.contains(key)) {
            return "find: the build leaves out a record that the model shows".to_owned();
        }
        return "find: a result's revision, label or provenance differs".to_owned();
    }
    if word(model) != word(build) {
        return format!(
            "{operation}: the model says `{}`, the build answers `{}`",
            word(model),
            word(build)
        );
    }
    format!(
        "{operation}: `{}` on both sides, with other members",
        word(build)
    )
}

struct Player<'a> {
    bin: &'a Path,
    /// The worker's directory: the data roots of its daemons and its worlds' project directories.
    home: &'a Path,
    /// The two organizations' data roots, and how often the worker has made new ones.
    roots: [PathBuf; 2],
    renewed: usize,
    trace: bool,
    counts: Counts,
}

/// How many worlds a worker plays on one pair of daemons. A Find's page can pass over entries of the whole store, so
/// a store that keeps every world's records makes each later world slower.
const WORLDS_A_STORE: usize = 48;

impl<'a> Player<'a> {
    fn new(bin: &'a Path, home: &'a Path, trace: bool) -> Self {
        let site = |name: &str| start_site(bin, &home.join(name));
        let roots = [site("g0-o0"), site("g0-o1")];
        Self {
            bin,
            home,
            roots,
            renewed: 0,
            trace,
            counts: Counts::default(),
        }
    }

    /// Stops the two daemons and removes their data roots.
    fn stop(&self) {
        for root in &self.roots {
            let _ = host(self.bin, root).arg("stop").output();
            let _ = std::fs::remove_dir_all(root.parent().expect("a site's directory"));
        }
    }

    /// Gives the worker two new daemons under new data roots.
    fn renew(&mut self) {
        self.stop();
        self.renewed += 1;
        let site = |name: &str| {
            start_site(
                self.bin,
                &self.home.join(format!("g{}-{name}", self.renewed)),
            )
        };
        self.roots = [site("o0"), site("o1")];
    }
}

impl Player<'_> {
    fn play(&mut self, world: &World) {
        let tag = format!("w{}", world.number);
        let project = self.home.join("p").join(&tag);
        std::fs::create_dir_all(project.join(".git")).expect("the project's directory");
        let project = std::fs::canonicalize(&project).expect("the project resolves");
        let project = project.to_str().expect("a UTF-8 path").to_owned();
        let (records, held) = (Vec::new(), Vec::new());
        let mut scene = Scene {
            world,
            tag,
            project,
            records,
            held,
            step: "Bind".to_owned(),
            broken: false,
        };
        self.counts.worlds += 1;
        for (count, holds) in self.counts.cases.iter_mut().zip(world.cases()) {
            *count += usize::from(holds);
        }
        if self.trace {
            println!("{world:?}");
        }
        for person in 0..3 {
            for places in world.gateways(person) {
                self.bind(&mut scene, person, places);
            }
        }
        self.round(&mut scene);
        for (index, step) in LIFE.iter().enumerate() {
            if scene.broken {
                break;
            }
            scene.step = format!("{step:?}");
            self.act(&mut scene, *step);
            self.round(&mut scene);
            if let Some((person, place, point)) = world.revoked
                && point == index + 1
            {
                scene.step = format!("the revocation behind {step:?}");
                self.revoke(&mut scene, person, place, point >= 2);
                self.round(&mut scene);
            }
        }
        scene.step = "a write".to_owned();
        self.writes(&mut scene);
        for held in scene.held {
            if let Some(gateway) = held.gateway {
                gateway.close();
            }
        }
        let _ = std::fs::remove_dir_all(&scene.project);
    }

    /// One request on the gateway `index`, counted, and its answer.
    fn ask(
        &mut self,
        scene: &mut Scene,
        index: usize,
        operation: &'static str,
        body: &Value,
    ) -> Value {
        *self.counts.operations.entry(operation).or_default() += 1;
        let gateway = scene.held[index]
            .gateway
            .as_mut()
            .expect("the gateway runs");
        gateway.ask(operation, body.clone())
    }

    /// Holds the build's answer to the model's and files a difference under its kind.
    fn compare(
        &mut self,
        scene: &Scene,
        by: &str,
        operation: &str,
        request: &Value,
        model: &Value,
        build: &Value,
    ) {
        self.counts.answers += 1;
        let mut request = request.clone();
        if request.get("handle").is_some() {
            request["handle"] = json!("(the handle)");
        }
        if self.trace {
            let verdict = if model == build {
                String::new()
            } else {
                format!("\n      THE MODEL SAYS {model}")
            };
            println!(
                "  [{}] {by}\n      {operation} {request}\n      answered {build}{verdict}",
                scene.step
            );
        }
        if model != build {
            let story = format!(
                "at the step `{}`, {by} sent {operation} {request}; the model says {model}; the \
                build answered {build}",
                scene.step
            );
            self.differs(scene, kind_of(operation, model, build), &story);
        }
    }

    fn differs(&mut self, scene: &Scene, kind: String, story: &str) {
        let world = scene.world;
        // Of two worlds of one size the one of the lower number is the smaller.
        let size = world.size() * 1_000_000 + world.number;
        let entry = self
            .counts
            .differences
            .entry(kind)
            .or_insert((0, usize::MAX, String::new()));
        entry.0 += 1;
        if size < entry.1 {
            (entry.1, entry.2) = (size, format!("{world:?}: {story}"));
        }
    }

    /// The members that name `place` for `person` in a Bind, a `reach` entry or a seeding statement: the workspace
    /// id and, for a project, the directory and the statement.
    fn named(scene: &Scene, place: Place, person: &str, mut members: Value) -> Value {
        members["workspace"] = json!(scene.world.workspace(&scene.tag, place, person));
        if scene.world.mapped(place) {
            members["directory"] = json!(scene.project);
            members["existing_project"] = json!(true);
        }
        members
    }

    /// Starts a gateway of `person` and sends its Bind: the first place is the Bind's workspace, the others are
    /// aliases that a `reach` maps later. A Bind of version 1 lists a further source and the words of version 2 all
    /// the same, which the contract allows and serves nowhere. A Bind that finds every connection of the daemon in
    /// use is sent again.
    fn bind(&mut self, scene: &mut Scene, person: usize, mut places: Vec<Place>) -> usize {
        let world = scene.world;
        let (version, name) = (world.shapes[person].version, PEOPLE[person]);
        let workspace = world.workspace(&scene.tag, places[0], name);
        if version == 1 {
            places.push(PLACES[(places[0] as usize + 1) % 3]);
        }
        let mut sources = vec!["memory".to_owned()];
        sources.extend(places[1..].iter().map(|place| {
            if version == 1 {
                "extra".to_owned()
            } else {
                alias(*place)
            }
        }));
        let versions = if version == 2 {
            json!([1, 2])
        } else {
            json!([1])
        };
        let request = json!({"versions": versions, "principal": name, "host_session": "s-1", "sources": sources,
            "operations": ["find", "read", "reach", "end"]});
        let request = Self::named(scene, places[0], name, request);
        let (gateway, mut answer) = loop {
            *self.counts.operations.entry("bind").or_default() += 1;
            let mut gateway = Gateway::start(self.bin, &self.roots[world.store(places[0])]);
            let answer = gateway.ask("bind", request.clone());
            if answer["refusal"] != "daemon_busy" || self.counts.busy > 1000 {
                break (gateway, answer);
            }
            self.counts.busy += 1;
            gateway.close();
            std::thread::sleep(std::time::Duration::from_millis(200));
        };
        let handle = answer
            .as_object_mut()
            .and_then(|members| members.remove("handle"));
        let handle = handle
            .and_then(|handle| handle.as_str().map(str::to_owned))
            .unwrap_or_default();
        let memory = world.memory(&scene.tag, places[0], Path::new(&scene.project));
        let mut model = vec![Source {
            name: "memory".to_owned(),
            memory: Some(memory),
            ended: false,
        }];
        model.extend(sources[1..].iter().map(|name| Source {
            name: name.clone(),
            memory: None,
            ended: false,
        }));
        let binding = Binding {
            version,
            principal: name.to_owned(),
            sources: model,
            ended: false,
        };
        let gateway = if handle.is_empty() {
            gateway.close();
            None
        } else {
            Some(gateway)
        };
        let held = Held {
            person,
            gateway,
            handle,
            binding,
            places,
            request: request.clone(),
        };
        self.compare(
            scene,
            &who(&held),
            "bind",
            &request,
            &bound(version, &workspace, name),
            &answer,
        );
        scene.held.push(held);
        scene.held.len() - 1
    }

    fn act(&mut self, scene: &mut Scene, step: Step) {
        let world = scene.world;
        let (writer, other) = (PEOPLE[world.shared_by], PEOPLE[1 - world.shared_by]);
        match step {
            Step::PutShared => self.put(
                scene,
                world.shared_in,
                writer,
                false,
                "the team keeps one lantern rule",
            ),
            Step::Reach => (0..scene.held.len()).for_each(|index| self.reach(scene, index)),
            Step::PutOwn => {
                self.put(
                    scene,
                    world.own_in,
                    "a",
                    true,
                    "alice keeps her own lantern note",
                );
                self.others(scene, writer);
            }
            Step::CorrectShared => {
                self.correct(scene, 0, other, "the team keeps two lantern rules")
            }
            Step::CorrectOwn => {
                self.correct(scene, 1, "a", "alice keeps her own lantern note in french")
            }
            Step::Foreign => self.foreign(scene),
            Step::RetireShared => self.retire(scene, 0, writer),
            Step::RetireOwn => self.retire(scene, 1, "a"),
            Step::Erase => self.erases(scene),
        }
    }

    /// One seeding statement of `person` in `place`: the workspace as that person binds it, the person as the
    /// author, and `own` for a record that is kept for the author alone.
    fn state(
        &mut self,
        scene: &Scene,
        place: Place,
        person: &str,
        own: bool,
        write: Value,
    ) -> Result<(String, u64), String> {
        let mut statement = Self::named(
            scene,
            place,
            person,
            json!({"author": person, "write": write}),
        );
        if own {
            statement["own"] = json!(true);
        }
        *self.counts.operations.entry("seed").or_default() += 1;
        let answer = seed(self.bin, &self.roots[scene.world.store(place)], &statement);
        if self.trace {
            println!(
                "  [{}] the seeding mode\n      {statement}\n      answered {answer:?}",
                scene.step
            );
        }
        answer
    }

    /// A put. Both records of a world have the name `note`, the shared one and a's own.
    fn put(&mut self, scene: &mut Scene, place: Place, person: &str, own: bool, summary: &str) {
        let write = json!({"put": {"name": "note", "memory": text(summary)}});
        self.counts.answers += 1;
        match self.state(scene, place, person, own, write) {
            Ok((id, revision)) => {
                let author = Some(person.to_owned());
                let revision = Revision {
                    id,
                    revision,
                    author,
                    summary: summary.to_owned(),
                };
                let memory = scene
                    .world
                    .memory(&scene.tag, place, Path::new(&scene.project));
                let owner = own.then(|| person.to_owned());
                scene.records.push(Record {
                    memory,
                    owner,
                    revisions: vec![revision],
                    retired: false,
                });
            }
            Err(word) => {
                scene.broken = true;
                self.differs(
                    scene,
                    format!("seed: a put is refused with `{word}`"),
                    "the put",
                );
            }
        }
    }

    fn place_of(scene: &Scene, index: usize) -> Place {
        if index == 0 {
            scene.world.shared_in
        } else {
            scene.world.own_in
        }
    }

    fn correct(&mut self, scene: &mut Scene, index: usize, person: &str, summary: &str) {
        let head = scene.records[index]
            .revisions
            .last()
            .expect("a record has a revision");
        let predecessor = json!({"object_id": head.id, "revision": head.revision});
        let write = json!({"correct": {"predecessor": predecessor, "memory": text(summary)}});
        let own = scene.records[index].owner.is_some();
        self.counts.answers += 1;
        match self.state(scene, Self::place_of(scene, index), person, own, write) {
            Ok((id, revision)) => {
                let author = Some(person.to_owned());
                let revision = Revision {
                    id,
                    revision,
                    author,
                    summary: summary.to_owned(),
                };
                scene.records[index].revisions.push(revision);
            }
            Err(word) => self.differs(
                scene,
                format!("seed: a correction is refused with `{word}`"),
                "the correction",
            ),
        }
    }

    fn retire(&mut self, scene: &mut Scene, index: usize, person: &str) {
        let head = scene.records[index]
            .revisions
            .last()
            .expect("a record has a revision");
        let write =
            json!({"retire": {"memory": {"object_id": head.id, "revision": head.revision}}});
        self.counts.answers += 1;
        match self.state(scene, Self::place_of(scene, index), person, false, write) {
            Ok(_) => scene.records[index].retired = true,
            Err(word) => self.differs(
                scene,
                format!("seed: a retirement is refused with `{word}`"),
                "the retirement",
            ),
        }
    }

    /// The records that stand beside the two of the life and are never changed: a record that b keeps for b alone, in
    /// the place and under the name of a's own; and, where the layout has another organization under the same names,
    /// a shared record and a record of a's own there, each under the names of its twin and with another text.
    fn others(&mut self, scene: &mut Scene, writer: &str) {
        let world = scene.world;
        if scene.broken {
            return;
        }
        self.put(
            scene,
            world.own_in,
            "b",
            true,
            "bob keeps his own lantern note",
        );
        let twins = [
            (
                world.twin(world.shared_in),
                writer,
                false,
                "the other house keeps another lantern rule",
                0,
            ),
            (
                world.twin(world.own_in),
                "a",
                true,
                "the other alice keeps another lantern note",
                1,
            ),
        ];
        for (place, person, own, summary, of) in twins {
            let Some(place) = place.filter(|_| !scene.broken) else {
                continue;
            };
            self.put(scene, place, person, own, summary);
            if scene.broken {
                return;
            }
            let key = |record: &Record| record.revisions[0].id.clone();
            self.counts.twins += 1;
            self.counts.twin_keys +=
                usize::from(scene.records.last().map(key) == scene.records.get(of).map(key));
        }
    }

    /// The operator's erase of b's own record. The contract: "An erase of one record reaches a record of scope
    /// `principal` only where the operator names the principal that the record is kept for." So an erase in a's name
    /// takes no effect, and the model holds its answer to that of an erase of a key that was never written. The erase
    /// in b's name is applied, `done` or `pending`, and the record is gone from every answer.
    fn erases(&mut self, scene: &mut Scene) {
        let world = scene.world;
        let Some(key) = scene
            .records
            .get(2)
            .map(|record| record.revisions[0].id.clone())
        else {
            return;
        };
        let named = Self::named(scene, world.own_in, "b", json!({}));
        let root = &self.roots[world.store(world.own_in)];
        let hidden = erase(self.bin, root, &named, &key, "a");
        let unwritten = erase(self.bin, root, &named, UNWRITTEN, "a");
        let applied = erase(self.bin, root, &named, &key, "b");
        *self.counts.operations.entry("erase").or_default() += 3;
        self.counts.answers += 2;
        if self.trace {
            let step = &scene.step;
            println!(
                "  [{step}] the operator's erase of b's own record in a's name\n      answered {hidden:?}"
            );
            println!(
                "  [{step}] the operator's erase of an unwritten key in a's name\n      answered {unwritten:?}"
            );
            println!(
                "  [{step}] the operator's erase of b's own record in b's name\n      answered {applied:?}"
            );
        }
        if hidden != unwritten {
            let kind = "erase: a record kept for another principal and an unwritten one are answered differently";
            self.differs(
                scene,
                kind.to_owned(),
                &format!("{hidden:?} against {unwritten:?}"),
            );
        }
        let state = serde_json::from_str::<Value>(&applied.1)
            .ok()
            .map(|answer| answer["state"].clone());
        if state == Some(json!("done")) || state == Some(json!("pending")) {
            scene.records[2].retired = true;
        } else {
            let kind = "erase: the erase of a record in its own principal's name is not applied";
            self.differs(scene, kind.to_owned(), &format!("{applied:?}"));
        }
    }

    /// b, for whom a's own record is not kept, tries to retire it, and then a record that was never written. The
    /// model says that neither takes effect and that the two refusals are one word.
    fn foreign(&mut self, scene: &mut Scene) {
        let head = scene.records[1]
            .revisions
            .last()
            .expect("a record has a revision");
        let retire = |id: &str, revision: u64| json!({"retire": {"memory": {"object_id": id, "revision": revision}}});
        let (hidden, unwritten) = (retire(&head.id, head.revision), retire(UNWRITTEN, 1));
        let place = scene.world.own_in;
        let hidden = self.state(scene, place, "b", false, hidden);
        let unwritten = self.state(scene, place, "b", false, unwritten);
        self.counts.answers += 2;
        if hidden.is_ok() {
            let kind = "seed: another principal retires a record that is kept for one principal";
            self.differs(scene, kind.to_owned(), "b's retirement of a's own record");
        } else if hidden != unwritten {
            let kind = format!(
                "seed: a hidden record is refused with {hidden:?} and an unwritten one with {unwritten:?}"
            );
            self.differs(
                scene,
                kind,
                "b's retirement of a's own record and of an unwritten one",
            );
        }
    }

    /// One `reach` on the gateway `index` with `entries`, held to the model's `word`.
    fn reaches(&mut self, scene: &mut Scene, index: usize, entries: Vec<Value>, word: Value) {
        let request = json!({"handle": scene.held[index].handle, "sources": entries});
        let answer = self.ask(scene, index, "reach", &request);
        let by = who(&scene.held[index]);
        self.compare(scene, &by, "reach", &request, &word, &answer);
    }

    /// The `reach` of the gateway `index`, behind the lines that the contract refuses. A binding of version 1 is
    /// `denied`. So is a `reach` that names an alias which an `end` has ended. One whose alias would reach the memory
    /// of the Bind's own workspace is refused with `malformed_request`. None of them spends the binding's one `reach`:
    /// the last line maps each alias that no `end` has ended to its place's workspace and answers `reached`.
    fn reach(&mut self, scene: &mut Scene, index: usize) {
        let world = scene.world;
        let held = &scene.held[index];
        if held.binding.ended || held.gateway.is_none() {
            return;
        }
        let person = PEOPLE[held.person];
        let entry = |source: &Source, place: Place| {
            Self::named(scene, place, person, json!({"source": source.name}))
        };
        let aliases = || held.binding.sources.iter().zip(&held.places).skip(1);
        let every: Vec<Value> = aliases()
            .map(|(source, place)| entry(source, *place))
            .collect();
        let open = aliases().filter(|(source, _)| !source.ended && source.memory.is_none());
        let open: Vec<Value> = open.map(|(source, place)| entry(source, *place)).collect();
        let first = aliases().find(|(source, _)| !source.ended && source.memory.is_none());
        let twice = first.map(|(source, _)| entry(source, held.places[0]));
        let (version, ended) = (held.binding.version, every.len() > open.len());
        if version == 1 {
            return self.reaches(scene, index, every, json!({"outcome": "denied"}));
        }
        if ended {
            self.reaches(scene, index, every, json!({"outcome": "denied"}));
        }
        let Some(twice) = twice else {
            return;
        };
        let doubled = [vec![twice], open[1..].to_vec()].concat();
        self.reaches(
            scene,
            index,
            doubled,
            json!({"refusal": "malformed_request"}),
        );
        self.reaches(scene, index, open, json!({"outcome": "reached"}));
        let (tag, project) = (scene.tag.clone(), scene.project.clone());
        let held = &mut scene.held[index];
        for (source, place) in held.binding.sources.iter_mut().zip(&held.places).skip(1) {
            if !source.ended {
                source.memory = Some(world.memory(&tag, *place, Path::new(&project)));
            }
        }
    }

    /// Takes `place` back from `person`, as the contract tells a host to: an `end` of the alias; for the Bind's own
    /// workspace an `end` of the binding and a new gateway for the places that are left, whose `reach` follows at
    /// once where the life is behind its `reach`; under version 1, where an `end` is `denied`, the gateway's end.
    fn revoke(&mut self, scene: &mut Scene, person: usize, place: Place, reached: bool) {
        let holds = |held: &Held| {
            let places = if held.binding.version == 1 {
                &held.places[..1]
            } else {
                &held.places[..]
            };
            held.person == person
                && held.gateway.is_some()
                && !held.binding.ended
                && places.contains(&place)
        };
        let Some(index) = scene.held.iter().position(holds) else {
            return;
        };
        let at = scene.held[index]
            .places
            .iter()
            .position(|held| *held == place)
            .expect("the place is held");
        let (version, by) = (scene.held[index].binding.version, who(&scene.held[index]));
        let mut request = json!({"handle": scene.held[index].handle});
        if at > 0 {
            request["source"] = json!(scene.held[index].binding.sources[at].name);
        }
        let answer = self.ask(scene, index, "end", &request);
        let word = if version == 1 { "denied" } else { "ended" };
        self.compare(
            scene,
            &by,
            "end",
            &request,
            &json!({"outcome": word}),
            &answer,
        );
        if version == 1 {
            let held = scene.held.remove(index);
            held.gateway.expect("the gateway runs").close();
        } else if at > 0 {
            scene.held[index].binding.sources[at].ended = true;
        } else {
            scene.held[index].binding.ended = true;
            let left = scene.held[index].places[1..].to_vec();
            if !left.is_empty() {
                let new = self.bind(scene, person, left);
                if reached {
                    self.reach(scene, new);
                }
            }
        }
    }

    /// One round: on every gateway one Find over every source its Bind listed, and for each of those sources a Read
    /// of every pair that a statement printed and of a key that was never written.
    fn round(&mut self, scene: &mut Scene) {
        let mut pairs = vec![(UNWRITTEN.to_owned(), 1, false)];
        for record in &scene.records {
            let key = &record.revisions[0].id;
            for revision in &record.revisions {
                pairs.push((key.clone(), revision.revision, true));
                pairs.push((revision.id.clone(), revision.revision, true));
            }
        }
        // A key that two organizations hold is read once under each source.
        pairs.sort();
        pairs.dedup();
        for index in 0..scene.held.len() {
            if scene.held[index].gateway.is_none() {
                continue;
            }
            let names = self.finds(scene, index);
            let (by, handle) = (who(&scene.held[index]), scene.held[index].handle.clone());
            for name in &names {
                for (key, revision, written) in &pairs {
                    let request = json!({"handle": handle, "source": name, "key": key, "revision": revision,
                        "deadline_ms": 5000});
                    let answer = self.ask(scene, index, "read", &request);
                    let model = read(
                        &scene.held[index].binding,
                        &scene.records,
                        name,
                        key,
                        *revision,
                    );
                    if model["outcome"] == "missing" {
                        let count = if *written {
                            &mut self.counts.hidden_reads
                        } else {
                            &mut self.counts.unwritten_reads
                        };
                        *count += 1;
                        // The line itself: a hidden key and an unwritten one are answered with the same bytes but for
                        // the request id, which the player wrote.
                        let gateway = scene.held[index]
                            .gateway
                            .as_ref()
                            .expect("the gateway runs");
                        let bytes = format!(
                            "{{\"request_id\":\"q-{}\",\"outcome\":\"missing\"}}",
                            gateway.sent
                        );
                        if answer["outcome"] == "missing" && gateway.line != bytes {
                            let kind = "read: a `missing` answer's line has other bytes than a `missing` answer's";
                            let line = gateway.line.clone();
                            self.differs(scene, kind.to_owned(), &line);
                        }
                    }
                    self.compare(scene, &by, "read", &request, &model, &answer);
                }
            }
        }
    }

    /// Two Finds on the gateway `index` over every source its Bind listed, and those sources' names. The first asks
    /// for up to eight results and is held to the model's whole set. The second asks for one: the model states no
    /// order, so it holds the answer to one record of its set, whichever, and to none where its set is empty; a
    /// record that the binding may not see "never displaces a visible record from the results".
    fn finds(&mut self, scene: &mut Scene, index: usize) -> Vec<String> {
        let held = &scene.held[index];
        let names: Vec<String> = held
            .binding
            .sources
            .iter()
            .map(|source| source.name.clone())
            .collect();
        let by = who(held);
        let mut request = json!({"handle": held.handle, "query": "lantern", "sources": names, "limit": 8,
            "deadline_ms": 5000});
        let answer = sorted(self.ask(scene, index, "find", &request));
        let model = sorted(find(&scene.held[index].binding, &scene.records, &names));
        self.compare(scene, &by, "find", &request, &model, &answer);
        request["limit"] = json!(1);
        let answer = self.ask(scene, index, "find", &request);
        let mut first = model.clone();
        let shown = first["results"]
            .as_array_mut()
            .expect("the model's results");
        let top = answer["results"]
            .get(0)
            .filter(|top| shown.contains(top))
            .cloned();
        shown.truncate(1);
        if let Some(top) = top {
            shown[0] = top;
        }
        self.compare(scene, &by, "find", &request, &first, &answer);
        names
    }

    /// The last step, on every gateway: a `write`, which the default branch's build serves nowhere ("a `write` that
    /// passes shape and ranges answers `denied`"); the gateway's own Bind once more, which is refused with
    /// `already_bound`, also behind an `end` of the binding; and a Find, which the binding answers as before.
    fn writes(&mut self, scene: &mut Scene) {
        let key = scene
            .records
            .first()
            .map_or(UNWRITTEN, |record| &record.revisions[0].id)
            .to_owned();
        for index in 0..scene.held.len() {
            if scene.held[index].gateway.is_none() {
                continue;
            }
            let by = who(&scene.held[index]);
            let request = json!({"handle": scene.held[index].handle, "source": "memory", "write_id": "x-1",
                "deadline_ms": 5000, "retire": {"key": key, "revision": 1}});
            let answer = self.ask(scene, index, "write", &request);
            self.compare(
                scene,
                &by,
                "write",
                &request,
                &json!({"outcome": "denied"}),
                &answer,
            );
            let request = scene.held[index].request.clone();
            let answer = self.ask(scene, index, "bind", &request);
            self.compare(
                scene,
                &by,
                "bind",
                &request,
                &json!({"refusal": "already_bound"}),
                &answer,
            );
            self.finds(scene, index);
        }
    }
}

/// Counts a tier's worlds without playing them: by layout, and by the set of the six named cases that a world holds.
fn census(tier: &str, worlds: &[World]) {
    let names = [
        "two users",
        "two overlapping teams",
        "two organizations",
        "a shared project",
        "a revoked membership",
        "identical names",
    ];
    let mut layouts: BTreeMap<String, usize> = BTreeMap::new();
    let mut sets: BTreeMap<Vec<&str>, usize> = BTreeMap::new();
    let mut each = [0_usize; 6];
    for world in worlds {
        *layouts.entry(format!("{:?}", world.layout)).or_default() += 1;
        let cases = world.cases();
        let held: Vec<&str> = names
            .iter()
            .zip(cases)
            .filter(|(_, holds)| *holds)
            .map(|(name, _)| *name)
            .collect();
        *sets.entry(held).or_default() += 1;
        for (count, holds) in each.iter_mut().zip(cases) {
            *count += usize::from(holds);
        }
    }
    println!(
        "tier {tier}: {} worlds; by layout {layouts:?}",
        worlds.len()
    );
    let each: Vec<String> = names
        .iter()
        .zip(each)
        .map(|(name, count)| format!("{name} {count}"))
        .collect();
    println!("  worlds that hold each named case: {}", each.join(", "));
    // How a tier's revocations are sent: under version 1, as the `end` of an alias, or as the `end` of the binding.
    let mut ways: BTreeMap<&str, usize> = BTreeMap::new();
    for world in worlds {
        let Some((person, place, _)) = world.revoked else {
            continue;
        };
        let first = world
            .gateways(person)
            .iter()
            .any(|places| places[0] == place);
        let way = match (world.shapes[person].version, first) {
            (1, _) => "version 1: `end` is denied and the gateway is ended",
            (_, true) => "version 2: `end` of the binding, and a new gateway for the places left",
            (_, false) => "version 2: `end` of the alias",
        };
        *ways.entry(way).or_default() += 1;
    }
    if !ways.is_empty() {
        println!("  revocations by the way they are sent: {ways:?}");
    }
    for (held, count) in &sets {
        let held = if held.is_empty() {
            "none of the six".to_owned()
        } else {
            held.join(" + ")
        };
        println!("  {count} worlds hold: {held}");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let usage = "small_worlds <eidnara-host> <scratch directory> <grants|revoke|small-grants|small-revoke|one|census> [workers] [first] [count] [stride]";
    let [_, bin, scratch, tier, rest @ ..] = args.as_slice() else {
        eprintln!("{usage}");
        std::process::exit(2);
    };
    let number = |at: usize, default: usize| {
        rest.get(at)
            .and_then(|text| text.parse().ok())
            .unwrap_or(default)
    };
    let (workers, first, count) = (number(0, 1), number(1, 0), number(2, usize::MAX));
    // A fourth number plays every so-manieth world of the tier.
    let stride = number(3, 1).max(1);
    let chosen = |worlds: Vec<World>| -> Vec<World> {
        let range = worlds.into_iter().skip(first).take(count);
        range.step_by(stride).collect()
    };
    let worlds: Vec<World> = match tier.as_str() {
        "grants" => chosen(grant_worlds()),
        "revoke" => chosen(revoke_worlds()),
        "one" => {
            let all = grant_worlds().into_iter().chain(revoke_worlds());
            all.filter(|world| world.number == first).collect()
        }
        "census" => {
            census("grants", &grant_worlds());
            census("revoke", &revoke_worlds());
            return;
        }
        // A tier's worlds from the smallest on: by the grants they hold, then the revocation, then the layout.
        "small-grants" | "small-revoke" => {
            let mut worlds = if tier == "small-grants" {
                grant_worlds()
            } else {
                revoke_worlds()
            };
            worlds.sort_by_key(|world| (world.size(), world.number));
            chosen(worlds)
        }
        _ => {
            eprintln!("{usage}");
            std::process::exit(2);
        }
    };
    let (bin, scratch) = (PathBuf::from(bin), PathBuf::from(scratch));
    let trace = tier == "one";
    let (worlds, next, done) = (
        Arc::new(worlds),
        Arc::new(AtomicUsize::new(0)),
        Arc::new(AtomicUsize::new(0)),
    );
    let totals = Arc::new(Mutex::new(Counts::default()));
    let started = std::time::Instant::now();
    let threads: Vec<_> = (0..workers.min(worlds.len()).max(1))
        .map(|worker| {
            let (worlds, next, done, totals) =
                (worlds.clone(), next.clone(), done.clone(), totals.clone());
            let (bin, home) = (bin.clone(), scratch.join(format!("k{worker}")));
            std::thread::spawn(move || {
                let mut player = Player::new(&bin, &home, trace);
                let mut played = 0;
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(world) = worlds.get(at) else {
                        break;
                    };
                    if played > 0 && played % WORLDS_A_STORE == 0 {
                        player.renew();
                    }
                    player.play(world);
                    played += 1;
                    done.fetch_add(1, Ordering::Relaxed);
                }
                // A run keeps no data root behind its end.
                player.stop();
                let _ = std::fs::remove_dir_all(&home);
                totals.lock().expect("the totals").add(player.counts);
            })
        })
        .collect();
    while threads.iter().any(|thread| !thread.is_finished()) {
        std::thread::sleep(std::time::Duration::from_secs(5));
        eprintln!(
            "{} of {} worlds in {:.0} s",
            done.load(Ordering::Relaxed),
            worlds.len(),
            started.elapsed().as_secs_f64()
        );
    }
    for thread in threads {
        thread.join().expect("a worker ends");
    }
    let totals = totals.lock().expect("the totals");
    let seconds = started.elapsed().as_secs_f64();
    println!(
        "tier {tier}: {} worlds in {seconds:.0} s on {workers} workers",
        totals.worlds
    );
    println!("operations: {:?}", totals.operations);
    println!("answers held to the model: {}", totals.answers);
    println!(
        "reads the model answers `missing`: {} of a key that was written and is hidden, retired or out of the \
        source's reach; {} of a key that was never written",
        totals.hidden_reads, totals.unwritten_reads
    );
    let names = [
        "two users",
        "two overlapping teams",
        "two organizations",
        "a shared project",
        "a revoked membership",
        "identical names",
    ];
    let cases: Vec<String> = names
        .iter()
        .zip(totals.cases)
        .map(|(name, count)| format!("{name} {count}"))
        .collect();
    println!("worlds that hold each named case: {}", cases.join(", "));
    println!("Binds sent again behind `daemon_busy`: {}", totals.busy);
    println!(
        "records written in the other organization under a record's own names: {}, of which {} got that \
        record's key byte for byte",
        totals.twins, totals.twin_keys
    );
    println!("kinds of difference: {}", totals.differences.len());
    for (kind, (count, _, story)) in &totals.differences {
        println!("- {kind}: {count} answers; smallest world: {story}");
    }
}
