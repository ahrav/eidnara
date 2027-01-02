//! What an act of the shipped command on one workspace leaves for each reader of another one. The subject is the workspace
//! that the two hand-overs and the delete are on; the first write goes to a workspace that held nothing.
//!
//! The first three tests share a scene: two fixture daemons at once, each on a data root of its own, and thirteen readers.
//! Each of them is a gateway process that binds once, when every record of the scene is written, and holds that binding
//! to the test's end. A reader's look is the answer lines to one fixed list of Finds and Reads, the same list for each of
//! the thirteen, so each is asked for every record of the scene. An act is an entry of `ACTS` with what the subject's
//! three readers are served behind it. The fourth test sends statements again behind a delete, on one daemon of its own.

use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};

use daemon::kernel_route_fixtures::read_request;
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::archive::{archive, restore};
use super::command::printed;
use super::export::{export_of, term_of};
use super::files::{send, start};
use super::import::{import_of, new_id};
use super::scene::{OPERATOR, done};
use super::support::direct_host::FixtureProcess;
use super::support::gateway_process::{
    GatewayProcess, bind, delete_command, ended, find, gateway_command, handle_of, private_dir,
    read, show_command, text,
};
use super::workspaces::{answers, missing, parsed, rows};

const SUBJECT: &str = "workspace-a";
const ALICE: &str = "alice";
const BOB: &str = "bob";

/// The word that every record of the scene holds.
const COMMON: &str = "lantern";

/// The limits of a look's Finds of [`COMMON`]: one above what any reader is served, and one below what each of the
/// thirteen is at its first look, whose cut a record of another workspace could move.
const LIMITS: [usize; 2] = [32, 2];

/// A record's key and revision.
type Key = (String, u64);

/// What a reader is served: the text and the provenance of each record.
type Served = BTreeMap<Key, (String, Value)>;

/// How a Bind or a statement names the memory it reaches.
#[derive(Clone, Copy, Debug, PartialEq)]
enum By {
    Id,
    /// By the scene's project directory, whatever the workspace id.
    Directory,
    /// By an alias of the Bind that a `reach` maps to the subject.
    Alias,
}

#[derive(Clone, Copy, Debug)]
struct Place {
    /// The data root, by its index.
    root: usize,
    workspace: &'static str,
    by: By,
}

impl Place {
    const fn new(root: usize, workspace: &'static str, by: By) -> Self {
        Self {
            root,
            workspace,
            by,
        }
    }

    /// The memory that the place reaches; two places reach one memory where these are equal.
    fn memory(self) -> (usize, &'static str) {
        let name = match self.by {
            By::Id => self.workspace,
            By::Directory => "the project",
            By::Alias => SUBJECT,
        };
        (self.root, name)
    }

    /// Names `project` in `named`, a Bind or a statement, where the place is by directory.
    fn locate(self, project: &Path, named: &mut Value) {
        if self.by == By::Directory {
            named["directory"] = json!(project);
            named["existing_project"] = json!(true);
        }
    }
}

const OURS: Place = Place::new(0, SUBJECT, By::Id);
const SECOND: Place = Place::new(0, "workspace-b", By::Id);
const THIRD: Place = Place::new(0, "workspace-c", By::Id);
const DESK: Place = Place::new(0, "desk", By::Directory);
const SHOP: Place = Place::new(0, "shop", By::Directory);
const NEW: Place = Place::new(0, "workspace-new", By::Id);
/// The subject's id under the second data root.
const NAMESAKE: Place = Place::new(1, SUBJECT, By::Id);
const NEW_NAMESAKE: Place = Place::new(1, NEW.workspace, By::Id);
/// The workspace under the second data root that the import stores in, which held nothing.
const RECEIVER: Place = Place::new(1, "workspace-in", By::Id);

/// A binding's place and its principal.
type Who = (Place, &'static str);

/// The scene's readers, the subject's three first.
const READERS: [Who; 13] = [
    (OURS, ALICE),
    (OURS, BOB),
    (OURS, "carol"),
    (SECOND, ALICE),
    (SECOND, "dana"),
    (SECOND, "erin"),
    (THIRD, "frank"),
    (THIRD, "grace"),
    (DESK, "heidi"),
    (SHOP, "ivan"),
    (NAMESAKE, ALICE),
    (NAMESAKE, "judy"),
    (NAMESAKE, "karl"),
];

/// The scene's records: how many each place holds for the whole workspace, or for one person alone. A record's key is
/// derived from its workspace, its person and its number, so each one of [`NAMESAKE`] has the key of one of the subject.
/// The last row stands under the second root alone and gives the key of the first write to [`NEW`] ahead of that act.
const RECORDS: [(Place, Option<&str>, usize); 12] = [
    (OURS, None, 7),
    (OURS, Some(ALICE), 4),
    (OURS, Some(BOB), 4),
    (SECOND, None, 3),
    (SECOND, Some(ALICE), 2),
    (THIRD, None, 3),
    (THIRD, Some("frank"), 1),
    (DESK, None, 3),
    (SHOP, Some("ivan"), 1),
    (NAMESAKE, None, 3),
    (NAMESAKE, Some(ALICE), 2),
    (NEW_NAMESAKE, None, 1),
];

struct Record {
    memory: (usize, &'static str),
    person: Option<&'static str>,
    key: Key,
    text: String,
}

struct Scene {
    daemons: [FixtureProcess; 2],
    project: PathBuf,
    records: Vec<Record>,
    _state: tempfile::TempDir,
}

/// The fixture daemon on `root` with an open store and the seeding mode's marker.
pub async fn start_for_seeding(root: &Path) -> FixtureProcess {
    let daemon = start(root);
    let project = unmapped_root(SUBJECT);
    // The read waits until the store is open.
    let request = read_request(&project, "operator", "explicit_search", None);
    send(&daemon, &project, request).await;
    std::fs::write(root.join("eidnara/portable-seeding.marker"), b"").expect("the marker");
    daemon
}

fn seed(root: &Path, statement: &Value) -> (i32, String, String) {
    ended(gateway_command(root, &["--seed", &statement.to_string()]))
}

fn put(name: &str, words: &str) -> Value {
    json!({"put": {"name": name, "memory": text(words)}})
}

/// The provenance of a record that a statement of these tests wrote, kept for `person` alone where one is given.
fn provenance(person: Option<&str>) -> Value {
    let mut stated = json!({"source_kind": "assistant", "lineage": "eidnara_memory", "label": "inferred",
        "scope": "workspace"});
    if let Some(person) = person {
        stated["scope"] = json!("principal");
        stated["author"] = json!(person);
        stated["applies_to"] = json!(person);
    }
    stated
}

/// Deletes the memory that `named` names to the command under `root`.
fn delete(root: &Path, named: &[&str]) {
    let args = [named, &["--operator", OPERATOR]].concat();
    let (status, stdout, stderr) = ended(delete_command(root, &args));
    assert_eq!(
        (status, printed(&stdout)),
        (0, done()),
        "{named:?}: {stderr}"
    );
}

/// Archives `workspace` of the first root, writes its memory to a file of its name and ends the archive. Returns the
/// records and the revisions of the file. The scene corrected two of the subject's records once each.
fn export(scene: &Scene, workspace: &str) -> [Value; 2] {
    let root = scene.daemons[OURS.root].root();
    archive(root, workspace);
    let to = scene.project.join(workspace);
    let (status, stdout, stderr) = export_of(root, &["--workspace", workspace], &to);
    assert_eq!(status, 0, "{stderr}");
    restore(root, workspace);
    let told = printed(&stdout);
    ["records", "revisions"].map(|count| told[count].clone())
}

/// Imports the file of the first root's workspace `file` into [`RECEIVER`], with each of its persons named.
fn import(scene: &Scene, file: &str) -> (i32, String, String) {
    let root = scene.daemons[RECEIVER.root].root();
    let named = ["--workspace", RECEIVER.workspace];
    let persons = ["alice=alice", "bob=bob"];
    import_of(root, &named, &scene.project.join(file), &persons)
}

impl Scene {
    async fn lay() -> Self {
        let state = private_dir();
        let path = std::fs::canonicalize(state.path()).expect("the root resolves");
        // Short names: a data root of the fixture daemon has at most 82 bytes.
        let roots = ["a", "b"].map(|name| path.join(name));
        for root in &roots {
            let mut owner_only = std::fs::DirBuilder::new();
            owner_only.mode(0o700).create(root).expect("a data root");
        }
        let project = path.join("project");
        std::fs::create_dir_all(project.join(".git")).expect("the project");
        let mut scene = Self {
            daemons: [
                start_for_seeding(&roots[0]).await,
                start_for_seeding(&roots[1]).await,
            ],
            project,
            records: Vec::new(),
            _state: state,
        };
        for (place, person, count) in RECORDS {
            for number in 0..count {
                let memory = place.memory();
                let words_of = |memory| format!("{COMMON} {number} of {memory:?} for {person:?}");
                let text = words_of(memory);
                // A note of one name has one key under both roots where it is put with one text. The namesake's is put
                // with the subject's, and its own text then stands under that key.
                let put_as = match memory {
                    (1, SUBJECT) => words_of(OURS.memory()),
                    _ => text.clone(),
                };
                let written = scene.write(place, person, put(&number.to_string(), &put_as));
                let mut key = printed_pair(&written);
                if put_as != text {
                    key.1 = scene.correct(place, person, &key, &text);
                }
                scene.records.push(Record {
                    memory,
                    person,
                    key,
                    text,
                });
            }
        }
        // One shared record of the subject and one kept for alice stand at a second revision, each under the key of its
        // first. Each is the last of its kind, whose key no record of the namesake has.
        for person in [None, Some(ALICE)] {
            let of = |record: &Record| record.memory == OURS.memory() && record.person == person;
            let last = scene.records.iter().rposition(of);
            let last = last.expect("a record of the kind");
            let words = format!("{}, corrected", scene.records[last].text);
            let later = scene.correct(OURS, person, &scene.records[last].key, &words);
            scene.records[last].key.1 = later;
            scene.records[last].text = words;
        }
        let keys = |memory| -> BTreeSet<&str> {
            let records = scene.records.iter();
            let records = records.filter(|record| record.memory == memory);
            records.map(|record| &*record.key.0).collect()
        };
        let (ours, namesakes) = (keys((0, SUBJECT)), keys((1, SUBJECT)));
        assert!(
            !namesakes.is_empty() && namesakes.is_subset(&ours),
            "{namesakes:?}"
        );
        scene
    }

    /// Corrects the record of `key` at `place` to `words`, and answers the revision at which its key is read then.
    fn correct(&self, place: Place, person: Option<&str>, key: &Key, words: &str) -> u64 {
        let predecessor = json!({"object_id": key.0, "revision": key.1});
        let correct = json!({"predecessor": predecessor, "memory": text(words)});
        printed_pair(&self.write(place, person, json!({"correct": correct}))).1
    }

    /// What the command prints for one statement at `place`, for `person` alone where one is given.
    fn write(&self, place: Place, person: Option<&str>, write: Value) -> Value {
        let mut statement = json!({"workspace": place.workspace, "write": write});
        place.locate(&self.project, &mut statement);
        if let Some(person) = person {
            statement["author"] = json!(person);
            statement["own"] = json!(true);
        }
        let (status, stdout, stderr) = seed(self.daemons[place.root].root(), &statement);
        assert_eq!(status, 0, "{stderr}");
        printed(&stdout)
    }

    /// The key and the revision that each record is read under, each pair once, though two roots can share it.
    fn keys(&self) -> Vec<Key> {
        let keys: BTreeSet<&Key> = self.records.iter().map(|record| &record.key).collect();
        keys.into_iter().cloned().collect()
    }

    /// What `who` is to be served: the records of its memory, less those kept for another person.
    fn expected(&self, (place, name): Who) -> Served {
        let records = self.records.iter().filter(|record| {
            record.memory == place.memory() && record.person.is_none_or(|person| person == name)
        });
        records
            .map(|record| {
                let record_of = (record.text.clone(), provenance(record.person));
                (record.key.clone(), record_of)
            })
            .collect()
    }

    fn bound(&self, who: Who) -> Reader {
        Reader::bound(self.daemons[who.0.root].root(), &self.project, who)
    }

    /// A reader for `who` with its first look, which serves it its own records and no other.
    fn first_look(&self, who: Who) -> (Reader, Vec<String>) {
        let mut reader = self.bound(who);
        let look = reader.look(&self.keys());
        let served = reader.served(&self.keys(), &look);
        assert_eq!(served, self.expected(who), "{who:?}");
        (reader, look)
    }

    fn readers(&self) -> Vec<(Reader, Vec<String>)> {
        READERS.map(|who| self.first_look(who)).into()
    }

    fn end(self, readers: Vec<(Reader, Vec<String>)>) {
        for (reader, _) in readers {
            reader.end();
        }
        for daemon in self.daemons {
            daemon.shutdown();
        }
    }
}

/// The object id and the revision that a statement printed. A Put's id is the key that its record is read under; a
/// Correct's is not.
fn printed_pair(written: &Value) -> Key {
    let key = written["object_id"].as_str().expect("an object id");
    let revision = written["revision"].as_u64().expect("a revision");
    (key.to_owned(), revision)
}

struct Reader {
    who: Who,
    gateway: GatewayProcess,
    handle: String,
    source: &'static str,
    /// How many Finds and Reads were sent; a client uses no request id twice.
    asked: usize,
}

impl Reader {
    /// A gateway process under `root` with the binding of `who`, whose directory is `project` where its place is by one.
    fn bound(root: &Path, project: &Path, who: Who) -> Self {
        let (place, name) = who;
        let mut gateway = GatewayProcess::start(root, &[]);
        let mut request = bind("b-1", place.workspace);
        let members = &mut request["bind"];
        // Version 1 serves no record that is kept for one person.
        members["versions"] = json!([2]);
        members["principal"] = json!(name);
        place.locate(project, members);
        let mut source = "memory";
        if place.by == By::Alias {
            source = "team";
            members["sources"] = json!(["memory", source]);
            members["operations"] = json!(["find", "read", "reach"]);
        }
        let handle = handle_of(&gateway.exchange(&request), "b-1");
        if place.by == By::Alias {
            let sources = json!([{"source": source, "workspace": SUBJECT}]);
            let reach = json!({"request_id": "h-1", "handle": handle, "sources": sources});
            let answer = gateway.exchange(&json!({"reach": reach}));
            assert_eq!(answer, json!({"request_id": "h-1", "outcome": "reached"}));
        }
        Self {
            who,
            gateway,
            handle,
            source,
            asked: 0,
        }
    }

    /// The answer lines to the Finds of [`LIMITS`] and to a Read of each of `keys`, each less its own request id, which
    /// it repeats.
    fn look(&mut self, keys: &[Key]) -> Vec<String> {
        let finds = LIMITS.iter().map(|limit| {
            let mut find = find("", &self.handle, COMMON);
            find["find"]["limit"] = json!(limit);
            find["find"]["sources"] = json!([self.source]);
            ("find", find)
        });
        let reads = keys.iter().map(|(key, revision)| {
            let mut read = read("", &self.handle, key, *revision);
            read["read"]["source"] = json!(self.source);
            ("read", read)
        });
        let answer = |(operation, mut request): (&str, Value)| {
            self.asked += 1;
            let id = json!(format!("q-{}", self.asked));
            request[operation]["request_id"] = id.clone();
            self.gateway.send(request.to_string().as_bytes());
            let line = self.gateway.answer_line();
            assert_eq!(
                parsed(std::slice::from_ref(&line))[0]["request_id"],
                id,
                "{line}"
            );
            line.replacen(&id.to_string(), "\"\"", 1)
        };
        finds.chain(reads).map(answer).collect()
    }

    /// The report of a Find that searched the whole of the current source.
    fn whole(&self) -> Value {
        json!([{"source": self.source, "outcome": "complete", "freshness": "current"}])
    }

    /// What `look`, a look at `keys`, serves. Its Reads and its wide Find serve the same records, its narrow Find serves
    /// as many of them as it may, a Find's result says of its record's label and readers what the record's Read says,
    /// and a Read of any other key is `missing`.
    fn served(&self, keys: &[Key], look: &[String]) -> Served {
        let who = self.who;
        let answers = parsed(look);
        for answer in &answers {
            assert!(answer.get("refusal").is_none(), "{who:?}: {answer}");
        }
        let (finds, reads) = answers.split_at(LIMITS.len());
        let (mut served, mut named) = (Served::new(), Vec::new());
        for (key, answer) in keys.iter().zip(reads) {
            if missing(answer) {
                continue;
            }
            // The key stands under the other root too, at a revision of its own: this one names its own pair and no text.
            if answer["outcome"] == "changed" {
                named.push((answer["key"].clone(), answer["revision"].clone()));
                continue;
            }
            let summary = answer["content"]["summary"].as_str().unwrap_or_default();
            let content = json!({"category": "FACT", "summary": summary, "rationale": ""});
            let stated = (&answer["outcome"], &answer["revision"], &answer["content"]);
            assert_eq!(
                stated,
                (&json!("content"), &json!(key.1), &content),
                "{who:?}: {answer}"
            );
            let provenance = answer["provenance"].clone();
            served.insert(key.clone(), (summary.to_owned(), provenance));
        }
        for (key, revision) in named {
            let own = served.keys().any(|it| key == it.0 && revision == it.1);
            assert!(own, "{who:?}: {key} {revision}");
        }
        for (limit, find) in LIMITS.into_iter().zip(finds) {
            assert_eq!(find["sources"], self.whole(), "{who:?}: {find}");
            let results = find["results"].as_array().expect("results");
            assert_eq!(results.len(), served.len().min(limit), "{who:?}: {find}");
            let mut found = BTreeSet::new();
            for result in results {
                assert_eq!(result["source"], self.source, "{who:?}: {find}");
                let key = result["key"].as_str().expect("a key").to_owned();
                let key = (key, result["revision"].as_u64().expect("a revision"));
                let Some((_, read)) = served.get(&key) else {
                    panic!("{who:?}: {find}");
                };
                // A result states its record's label beside its provenance, and neither the kind nor the lineage.
                let mut said = result["provenance"].clone();
                if let Some(label) = result.get("label") {
                    said["label"] = label.clone();
                }
                for member in ["source_kind", "lineage"] {
                    said[member] = read[member].clone();
                }
                assert_eq!(*read, said, "{who:?}: {find}");
                assert!(found.insert(key), "{who:?}: {find}");
            }
        }
        served
    }

    /// The first line of `look` that is not the answer of a memory that holds nothing.
    fn left<'a>(&self, look: &'a [String]) -> Option<&'a String> {
        let find = json!({"request_id": "", "results": [], "sources": self.whole()});
        let read = json!({"request_id": "", "outcome": "missing"});
        let nothing = LIMITS.iter().map(|_| &find).chain(std::iter::repeat(&read));
        let mut answers = look.iter().zip(parsed(look)).zip(nothing);
        answers.find_map(|((line, answer), nothing)| (answer != *nothing).then_some(line))
    }

    fn end(self) {
        let (status, left, _) = self.gateway.finish();
        assert_eq!((status, left), (0, Vec::<String>::new()));
    }
}

/// What the subject's three readers are served behind an act.
enum Behind {
    TheFirstLook,
    Nothing,
}

struct Act {
    name: &'static str,
    /// Acts, and returns the reader that it opened, if any, which stays bound until the thirteen looked.
    run: fn(&Scene) -> Option<Reader>,
    subject: Behind,
}

/// A name that no record is kept for, which binds the subject's id.
const NEWCOMER: Who = (OURS, "liam");
/// The same name in another workspace, whose alias reaches the subject.
const THROUGH_AN_ALIAS: Who = (Place::new(0, "workspace-b", By::Alias), "liam");

const SHOW: Act = Act {
    name: "a look at what the subject holds",
    run: |scene| {
        let shown = ended(show_command(
            scene.daemons[OURS.root].root(),
            &["--workspace", SUBJECT],
        ));
        let line = "{\"memories\":15,\"kept_for_one_person\":8,\"state\":\"open\"}\n";
        assert_eq!((shown.0, shown.1.as_str()), (0, line), "{}", shown.2);
        None
    },
    subject: Behind::TheFirstLook,
};
const ARCHIVE: Act = Act {
    name: "an archive of the subject",
    run: |scene| {
        archive(scene.daemons[OURS.root].root(), SUBJECT);
        None
    },
    subject: Behind::Nothing,
};
const RESTORE: Act = Act {
    name: "a restore of the subject",
    run: |scene| {
        restore(scene.daemons[OURS.root].root(), SUBJECT);
        None
    },
    subject: Behind::TheFirstLook,
};

/// A further act is one more entry. They run in this order on one scene, so one that takes the subject's records for
/// good stands last.
const ACTS: [Act; 9] = [
    Act {
        name: "a first write to a workspace that held nothing",
        run: |scene| {
            let mut records = scene.records.iter();
            let twin = records.find(|record| record.memory == NEW_NAMESAKE.memory());
            let twin = twin.expect("its namesake's record");
            // Its reader binds and looks ahead of the write. It rejects a route that keeps what its first request
            // found, which serves this reader nothing behind the write.
            let mut reader = scene.first_look((NEW, "liam")).0;
            let mut pair = printed_pair(&scene.write(NEW, None, put("0", &twin.text)));
            assert_eq!(pair, twin.key);
            let words = format!("{COMMON} of a first write");
            pair.1 = scene.correct(NEW, None, &pair, &words);
            let keys = [scene.keys(), vec![pair.clone()]].concat();
            let look = reader.look(&keys);
            let served = reader.served(&keys, &look);
            assert_eq!(served, Served::from([(pair, (words, provenance(None)))]));
            Some(reader)
        },
        subject: Behind::TheFirstLook,
    },
    Act {
        name: "a hand-over by a new binding",
        run: |scene| Some(scene.first_look(NEWCOMER).0),
        subject: Behind::TheFirstLook,
    },
    Act {
        name: "a hand-over by an alias",
        run: |scene| Some(scene.first_look(THROUGH_AN_ALIAS).0),
        subject: Behind::TheFirstLook,
    },
    SHOW,
    ARCHIVE,
    RESTORE,
    Act {
        name: "an archive, an export and a restore of the subject",
        run: |scene| {
            assert_eq!(export(scene, SUBJECT), [15, 17]);
            None
        },
        subject: Behind::TheFirstLook,
    },
    Act {
        name: "an import of two workspaces' files under the second root",
        run: |scene| {
            // The namesake holds the subject's first key, and its person reads none of what is stored here: an alice keeps
            // memories in each file, so a build that serves an imported memory by its person's name alone is rejected.
            assert_eq!(export(scene, SECOND.workspace), [5, 5]);
            let here = term_of(&unmapped_root(RECEIVER.workspace));
            let anew = |(key, revision): &Key| (new_id("mem", &here, key), *revision);
            let mut keys = scene.keys();
            for (from, records) in [(OURS, 15), (SECOND, 5)] {
                let (status, stdout, stderr) = import(scene, from.workspace);
                let told = printed(&stdout);
                assert_eq!((status, &told["records"]), (0, &json!(records)), "{stderr}");
                let moved = scene.records.iter();
                let moved = moved.filter(|record| record.memory == from.memory());
                keys.extend(moved.map(|record| anew(&record.key)));
            }
            // Each is asked for every key, also for those of the other person.
            let look = |who: Who, expected: Served| {
                let mut reader = scene.bound(who);
                let look = reader.look(&keys);
                assert_eq!(reader.served(&keys, &look), expected);
                reader
            };
            let moved = |person| {
                let served = [OURS, SECOND].map(|from| scene.expected((from, person)));
                let served = served.into_iter().flatten();
                served.map(|(key, record)| (anew(&key), record)).collect()
            };
            look((NAMESAKE, ALICE), scene.expected((NAMESAKE, ALICE))).end();
            look((RECEIVER, BOB), moved(BOB)).end();
            Some(look((RECEIVER, ALICE), moved(ALICE)))
        },
        subject: Behind::TheFirstLook,
    },
    Act {
        name: "a delete of the subject's memory",
        run: |scene| {
            delete(scene.daemons[OURS.root].root(), &["--workspace", SUBJECT]);
            None
        },
        subject: Behind::Nothing,
    },
];

/// The ten readers of other memories are answered the same bytes, but for the request's own id, behind each act as ahead
/// of the first. It rejects a build whose delete, first write, hand-over or import reaches a record, a rank or a `missing` of
/// another workspace, which a count of results can miss. The readers under the second root ask for the subject's own id
/// and keys, so they differ where a command on the subject acts on another data root than it was given, or where state
/// that both roots share is kept by that id or key alone.
#[tokio::test]
async fn every_other_reader_reads_the_same_bytes_behind_each_act_on_one_workspace() {
    let scene = Scene::lay().await;
    let keys = scene.keys();
    let mut readers = scene.readers();
    // Named apart from `NAMESAKE`, so that no edit of that constant moves both.
    let under_the_second_root = |(reader, _): &&(Reader, _)| reader.who.0.memory() == (1, SUBJECT);
    assert_eq!(readers.iter().filter(under_the_second_root).count(), 3);
    let mut differing = Vec::new();
    for act in &ACTS {
        let opened = (act.run)(&scene);
        for (reader, first) in &mut readers {
            let look = reader.look(&keys);
            let line = match act.subject {
                Behind::Nothing if reader.who.0.memory() == OURS.memory() => {
                    reader.left(&look).map(|line| format!("still {line}"))
                }
                Behind::Nothing | Behind::TheFirstLook => {
                    let mut pairs = first.iter().zip(&look);
                    pairs
                        .find(|(was, is)| was != is)
                        .map(|(was, is)| format!("{was} is now {is}"))
                }
            };
            let of = |line| format!("{:?} behind {}: {line}", reader.who, act.name);
            differing.extend(line.map(of));
        }
        if let Some(reader) = opened {
            reader.end();
        }
    }
    assert_eq!(differing, Vec::<String>::new());
    scene.end(readers);
}

/// Under an archive the subject's three readers, each bound ahead of it, are answered the bytes that a reader of a
/// workspace which holds nothing is, and the ten others their first; behind a `show` and behind the restore all thirteen
/// are answered their first. It rejects a build that carries the state in the user's file, which turns memory off for each workspace of the
/// data root, and one whose answers tell an archived workspace from an empty one.
#[tokio::test]
async fn an_archived_workspace_is_served_as_with_memory_off_and_no_other_reader_changes() {
    let scene = Scene::lay().await;
    let keys = scene.keys();
    let mut readers = scene.readers();
    let nobody = Place::new(0, "workspace-empty", By::Id);
    let mut empty = scene.bound((nobody, "liam"));
    let nothing = empty.look(&keys);
    assert_eq!(empty.served(&keys, &nothing), Served::new());
    empty.end();
    for act in [&SHOW, &ARCHIVE, &RESTORE] {
        assert!((act.run)(&scene).is_none(), "{} opens no reader", act.name);
        for (reader, first) in &mut readers {
            let ours = reader.who.0.memory() == OURS.memory();
            let expected = match act.subject {
                Behind::Nothing if ours => &nothing,
                Behind::Nothing | Behind::TheFirstLook => &*first,
            };
            let who = reader.who;
            assert_eq!(&reader.look(&keys), expected, "{who:?} behind {}", act.name);
        }
    }
    scene.end(readers);
}

/// A new name under the subject's id and one whose alias reaches it are served the seven records of the workspace, each
/// under the key and the revision that the subject's own readers are given, and none of the eight that are kept for one
/// person. Each of those is served to its person's reader and to no other of the thirteen, one of the same name in
/// another workspace or under the other root among them. It rejects a build that hands a person's records to whoever
/// binds the workspace's id, or that keeps them by the person's name alone.
#[tokio::test]
async fn a_new_binding_and_an_alias_are_served_the_shared_records_alone() {
    let scene = Scene::lay().await;
    let readers = scene.readers();
    // What the scene's own table expects; `first_look` holds each reader to it.
    let [alices, bobs, shared] = [0, 1, 2].map(|at| scene.expected(READERS[at]));
    assert_eq!((alices.len(), bobs.len(), shared.len()), (11, 11, 7));
    for who in [NEWCOMER, THROUGH_AN_ALIAS] {
        assert_eq!(scene.expected(who), shared);
        scene.first_look(who).0.end();
    }
    scene.end(readers);
}

/// Behind the delete a Put, the Correct of it and a Put kept for one person are refused as reused keys, a Retire is
/// answered from its receipt, and no row changes. A Retire that was never sent is refused, so the answer is the first
/// one's receipt and no echo. The texts of the two Puts are put back under a new name, the one kept for a person with
/// its `author` and `own`, and another person is served the shared one alone. A memory that stood in a project is put
/// back with the project's `directory` and `existing_project`; sent without them it is served to the workspace of its
/// id, and the project's reader finds nothing. It rejects a build that prints the first key for a Put sent again, whose
/// sender then takes the memory for stored, one that refuses every statement behind a delete, and a delete that takes
/// the workspace of the id whatever directory it is given.
#[tokio::test]
async fn a_statement_sent_again_behind_delete_memory_stores_nothing() {
    let state = private_dir();
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_for_seeding(&root).await;
    let of = |write: Value| json!({"workspace": SUBJECT, "write": write});
    let send = |statement: &Value| seed(&root, statement);
    let stored = |statement: &Value| {
        let (status, stdout, stderr) = send(statement);
        assert_eq!(status, 0, "{stderr}");
        printed(&stdout)
    };
    let read_of = |pair: &Value| {
        let (key, revision) = printed_pair(pair);
        parsed(&answers(&root, SUBJECT, &[], &[(&key, revision)])).remove(0)
    };
    let words = format!("{COMMON} of a kept record");
    let first = of(put("kept", &words));
    let correct = json!({"predecessor": stored(&first), "memory": text("corrected")});
    let correct = of(json!({"correct": correct}));
    stored(&correct);
    let hers = format!("{COMMON} of a record kept for one person");
    let own_of = |name: &str| {
        let mut statement = of(put(name, &hers));
        statement["author"] = json!(ALICE);
        statement["own"] = json!(true);
        statement
    };
    let own = own_of("kept");
    stored(&own);
    let pair = stored(&of(put("retired", "a record that is retired")));
    let retire_of = |pair: &Value| of(json!({"retire": {"memory": pair}}));
    let retire = retire_of(&pair);
    let never_sent = retire_of(&json!({"object_id": pair["object_id"], "revision": 2}));
    assert_eq!(read_of(&pair)["outcome"], "content");
    let retired = send(&retire);
    assert_eq!((retired.0, printed(&retired.1)), (0, pair.clone()));
    assert!(missing(&read_of(&pair)));
    delete(&root, &["--workspace", SUBJECT]);

    let behind = rows(&root);
    let refused = |reason: &str| {
        let line = format!(
            "eidnara-host gateway: seeding rejected (invalid: {reason}); nothing was written\n"
        );
        (1, String::new(), line)
    };
    let reused = refused("operation_key_reused");
    for (statement, answer) in [
        (&first, &reused),
        (&correct, &reused),
        (&own, &reused),
        (&retire, &retired),
        (&never_sent, &refused("not_found")),
    ] {
        assert_eq!(send(statement), *answer, "{statement}");
        assert_eq!(rows(&root), behind, "{statement}");
    }

    let shared = printed_pair(&stored(&of(put("kept again", &words))));
    let own = printed_pair(&stored(&own_of("kept again")));
    let keys = [shared.clone(), own.clone()];
    let of_words = |key: &Key| Served::from([(key.clone(), (words.clone(), provenance(None)))]);
    let to_all = of_words(&shared);
    let mut to_her = to_all.clone();
    to_her.insert(own, (hers, provenance(Some(ALICE))));
    let scratch = private_dir();
    let project = std::fs::canonicalize(scratch.path()).expect("the project resolves");
    std::fs::create_dir(project.join(".git")).expect("the project");
    let served_to = |who: Who, keys: &[Key]| {
        let mut reader = Reader::bound(&root, &project, who);
        let look = reader.look(keys);
        let served = reader.served(keys, &look);
        reader.end();
        served
    };
    for (name, expected) in [(BOB, to_all), (ALICE, to_her)] {
        assert_eq!(served_to((OURS, name), &keys), expected, "{name}");
    }

    // The same text at two places of one id: the project, by its directory, and the id's own workspace.
    let by_its_id = Place::new(0, DESK.workspace, By::Id);
    let put_at = |place: Place, name: &str| {
        let mut statement = json!({"workspace": place.workspace, "write": put(name, &words)});
        place.locate(&project, &mut statement);
        printed_pair(&stored(&statement))
    };
    let stood = put_at(DESK, "kept");
    assert_eq!(
        served_to((DESK, BOB), std::slice::from_ref(&stood)),
        of_words(&stood)
    );
    let directory = project.to_str().expect("a UTF-8 path");
    delete(
        &root,
        &["--workspace", DESK.workspace, "--directory", directory],
    );
    let astray = put_at(by_its_id, "kept again");
    let keys = [stood.clone(), astray.clone()];
    assert_eq!(served_to((DESK, BOB), &keys), Served::new());
    assert_eq!(served_to((by_its_id, BOB), &keys), of_words(&astray));
    let back = put_at(DESK, "kept again");
    let keys = [stood, astray, back.clone()];
    assert_eq!(served_to((DESK, BOB), &keys), of_words(&back));
    daemon.shutdown();
}
