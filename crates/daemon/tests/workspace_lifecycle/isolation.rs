//! What an act on one workspace, the subject, leaves for each reader of another one, by the shipped command.
//!
//! The first three tests share a scene: two fixture daemons at once, each on a data root of its own, and thirteen readers.
//! Each of them is a gateway process whose one binding stands from the scene's last write to the test's end. A reader's
//! look is the answer lines to one fixed list of Finds and Reads, the same list for each of the thirteen, so each is
//! asked for every record of the scene. An act is an entry of `ACTS` with what the subject's three readers are served
//! behind it. The fourth test sends statements again behind a delete, on one daemon of its own.

use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};

use daemon::kernel_route_fixtures::read_request;
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::command::printed;
use super::files::{send, start};
use super::scene::{OPERATOR, done};
use super::support::direct_host::FixtureProcess;
use super::support::gateway_process::{
    GatewayProcess, bind, delete_command, ended, find, gateway_command, handle_of, read,
    show_command, text, workspace_command,
};
use super::workspaces::{answers, missing, parsed, rows};

const SUBJECT: &str = "workspace-a";
const ALICE: &str = "alice";
const BOB: &str = "bob";

/// The word that every record of the scene holds.
const COMMON: &str = "lantern";

/// The limits of a look's Finds of [`COMMON`]: one above what any reader is served, and one below what each is, whose
/// cut a record of another workspace could move.
const LIMITS: [usize; 2] = [32, 2];

/// A record's key and revision.
type Key = (String, u64);

/// What a reader is served: the text of each record.
type Served = BTreeMap<Key, String>;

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
}

const OURS: Place = Place::new(0, SUBJECT, By::Id);
const SECOND: Place = Place::new(0, "workspace-b", By::Id);
const THIRD: Place = Place::new(0, "workspace-c", By::Id);
const DESK: Place = Place::new(0, "desk", By::Directory);
const SHOP: Place = Place::new(0, "shop", By::Directory);
/// The subject's id under the second data root.
const NAMESAKE: Place = Place::new(1, SUBJECT, By::Id);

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
const RECORDS: [(Place, Option<&str>, usize); 11] = [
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
];

struct Record {
    memory: (usize, &'static str),
    person: Option<&'static str>,
    key: Key,
    text: String,
}

struct Scene {
    daemons: [FixtureProcess; 2],
    roots: [PathBuf; 2],
    project: PathBuf,
    records: Vec<Record>,
    _state: tempfile::TempDir,
}

/// The fixture daemon on `root` with an open store and the seeding mode's marker.
async fn start_for_seeding(root: &Path) -> FixtureProcess {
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

fn delete_subject(root: &Path) {
    let args = ["--workspace", SUBJECT, "--operator", OPERATOR];
    let (status, stdout, stderr) = ended(delete_command(root, &args));
    assert_eq!((status, printed(&stdout)), (0, done()), "{stderr}");
}

/// Archives the subject, writes its memory to a file and ends the archive. The scene corrected one of its records once.
fn export_subject(scene: &Scene) {
    let root = &scene.roots[0];
    order_subject(root, "archive");
    let to = scene.project.join("memories");
    let args = ["--workspace", SUBJECT, "--operator", OPERATOR, "--to"];
    let args = [&args[..], &[to.to_str().unwrap()]].concat();
    let (status, stdout, stderr) = ended(workspace_command(root, "export", &args));
    let told = (
        status,
        &printed(&stdout)["records"],
        &printed(&stdout)["revisions"],
    );
    assert_eq!(told, (0, &json!(15), &json!(16)), "{stderr}");
    order_subject(root, "restore");
}

/// Archives the subject, or ends its archive.
fn order_subject(root: &Path, act: &str) {
    let args = ["--workspace", SUBJECT, "--operator", OPERATOR];
    let (status, stdout, stderr) = ended(workspace_command(root, act, &args));
    assert_eq!(status, 0, "{act}: {stdout}{stderr}");
}

impl Scene {
    async fn lay() -> Self {
        let state = tempfile::tempdir().expect("a state root");
        let path = std::fs::canonicalize(state.path()).expect("the root resolves");
        let roots = ["one", "two"].map(|name| path.join(name));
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
            roots,
            project,
            records: Vec::new(),
            _state: state,
        };
        for (place, person, count) in RECORDS {
            for number in 0..count {
                let memory = place.memory();
                let words = format!("{COMMON} {number} of {memory:?} for {person:?}");
                let written = scene.write(place, person, put(&number.to_string(), &words));
                scene.records.push(Record {
                    memory,
                    person,
                    key: key_of(&written),
                    text: words,
                });
            }
        }
        // The last of the seven that the subject's workspace holds stands at a second revision, under the key of its first.
        let last = &scene.records[6];
        let (key, revision) = &last.key;
        let words = format!("{}, corrected", last.text);
        let correct = json!({
            "predecessor": {"object_id": key, "revision": revision},
            "memory": text(&words),
        });
        let corrected = scene.write(OURS, None, json!({"correct": correct}));
        scene.records[6].key.1 = key_of(&corrected).1;
        scene.records[6].text = words;
        let namesakes = scene.records.iter().filter(|record| record.memory.0 == 1);
        let ours = scene.records.iter().filter(|record| record.memory.0 == 0);
        let ours: Vec<&str> = ours.map(|record| &*record.key.0).collect();
        for namesake in namesakes {
            assert!(ours.contains(&&*namesake.key.0), "a key of one root alone");
        }
        scene
    }

    /// What the command prints for one statement at `place`, for `person` alone where one is given.
    fn write(&self, place: Place, person: Option<&str>, write: Value) -> Value {
        let mut statement = json!({"workspace": place.workspace, "write": write});
        self.locate(place, &mut statement);
        if let Some(person) = person {
            statement["author"] = json!(person);
            statement["own"] = json!(true);
        }
        let (status, stdout, stderr) = seed(&self.roots[place.root], &statement);
        assert_eq!(status, 0, "{stderr}");
        printed(&stdout)
    }

    /// Names the scene's project in `named`, a Bind or a statement, where `place` is by directory.
    fn locate(&self, place: Place, named: &mut Value) {
        if place.by == By::Directory {
            named["directory"] = json!(self.project);
            named["existing_project"] = json!(true);
        }
    }

    /// The key and the revision that each record is read under.
    fn keys(&self) -> Vec<Key> {
        (self.records.iter())
            .map(|record| record.key.clone())
            .collect()
    }

    /// What `who` is to be served: the records of its memory, less those kept for another person.
    fn expected(&self, (place, name): Who) -> Served {
        let records = self.records.iter().filter(|record| {
            record.memory == place.memory() && record.person.is_none_or(|person| person == name)
        });
        records
            .map(|record| (record.key.clone(), record.text.clone()))
            .collect()
    }

    fn bound(&self, who: Who) -> Reader {
        let (place, name) = who;
        let mut gateway = GatewayProcess::start(&self.roots[place.root], &[]);
        let mut request = bind("b-1", place.workspace);
        let members = &mut request["bind"];
        // Version 1 serves no record that is kept for one person.
        members["versions"] = json!([2]);
        members["principal"] = json!(name);
        self.locate(place, members);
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
        Reader {
            who,
            gateway,
            handle,
            source,
        }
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

/// The key and the revision that a statement printed.
fn key_of(written: &Value) -> Key {
    let key = written["object_id"].as_str().expect("an object id");
    let revision = written["revision"].as_u64().expect("a revision");
    (key.to_owned(), revision)
}

struct Reader {
    who: Who,
    gateway: GatewayProcess,
    handle: String,
    source: &'static str,
}

impl Reader {
    /// The answer lines to the Finds of [`LIMITS`] and to a Read of each of `keys`.
    fn look(&mut self, keys: &[Key]) -> Vec<String> {
        let finds = LIMITS.iter().map(|limit| {
            let mut find = find(&format!("f-{limit}"), &self.handle, COMMON);
            find["find"]["limit"] = json!(limit);
            find["find"]["sources"] = json!([self.source]);
            find
        });
        let reads = keys.iter().enumerate().map(|(at, (key, revision))| {
            let mut read = read(&format!("r-{at}"), &self.handle, key, *revision);
            read["read"]["source"] = json!(self.source);
            read
        });
        let requests: Vec<Value> = finds.chain(reads).collect();
        let answer = |request: Value| {
            self.gateway.send(request.to_string().as_bytes());
            self.gateway.answer_line()
        };
        requests.into_iter().map(answer).collect()
    }

    /// What `look`, a look at `keys`, serves. Its Reads and its wide Find serve the same records, its narrow Find serves
    /// as many of them as it may, and a Read of any other key is `missing`.
    fn served(&self, keys: &[Key], look: &[String]) -> Served {
        let answers = parsed(look);
        let (finds, reads) = answers.split_at(LIMITS.len());
        let mut served = Served::new();
        for (key, answer) in keys.iter().zip(reads) {
            if answer["outcome"] == "content" {
                assert_eq!(answer["revision"], key.1, "{answer}");
                let summary = answer["content"]["summary"].as_str().expect("a text");
                // Two roots share a key, and the list then holds it twice.
                served.insert(key.clone(), summary.to_owned());
            } else {
                assert!(missing(answer), "{:?}: {answer}", self.who);
            }
        }
        let complete =
            json!([{"source": self.source, "outcome": "complete", "freshness": "current"}]);
        for (limit, find) in LIMITS.into_iter().zip(finds) {
            assert_eq!(find["sources"], complete, "{:?}: {find}", self.who);
            let results = find["results"].as_array().expect("results");
            assert_eq!(results.len(), served.len().min(limit), "{find}");
            let mut found = BTreeSet::new();
            for result in results {
                assert_eq!(result["source"], self.source, "{find}");
                let key = result["key"].as_str().expect("a key").to_owned();
                let key = (key, result["revision"].as_u64().expect("a revision"));
                assert!(served.contains_key(&key) && found.insert(key), "{find}");
            }
        }
        served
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
    run: fn(&Scene),
    subject: Behind,
}

/// A name that no record is kept for, which binds the subject's id.
const NEWCOMER: Who = (OURS, "liam");
/// The same name in another workspace, whose alias reaches the subject.
const THROUGH_AN_ALIAS: Who = (Place::new(0, "workspace-b", By::Alias), "liam");

const SHOW: Act = Act {
    name: "a look at what the subject holds",
    run: |scene| {
        let shown = ended(show_command(&scene.roots[0], &["--workspace", SUBJECT]));
        let line = "{\"memories\":15,\"kept_for_one_person\":8,\"state\":\"open\"}\n";
        assert_eq!((shown.0, shown.1.as_str()), (0, line), "{}", shown.2);
    },
    subject: Behind::TheFirstLook,
};
const ARCHIVE: Act = Act {
    name: "an archive of the subject",
    run: |scene| order_subject(&scene.roots[0], "archive"),
    subject: Behind::Nothing,
};
const RESTORE: Act = Act {
    name: "a restore of the subject",
    run: |scene| order_subject(&scene.roots[0], "restore"),
    subject: Behind::TheFirstLook,
};

/// A further act is one more entry. They run in this order on one scene, so one that takes the subject's records for
/// good stands last.
const ACTS: [Act; 8] = [
    Act {
        name: "a first write to a workspace that held nothing",
        run: |scene| {
            let place = Place::new(0, "workspace-new", By::Id);
            let words = format!("{COMMON} of a first write");
            let key = key_of(&scene.write(place, None, put("first", &words)));
            let mut reader = scene.bound((place, "liam"));
            let look = reader.look(std::slice::from_ref(&key));
            let served = reader.served(std::slice::from_ref(&key), &look);
            assert_eq!(served, Served::from([(key, words)]));
            reader.end();
        },
        subject: Behind::TheFirstLook,
    },
    Act {
        name: "a hand-over by a new binding",
        run: |scene| scene.first_look(NEWCOMER).0.end(),
        subject: Behind::TheFirstLook,
    },
    Act {
        name: "a hand-over by an alias",
        run: |scene| scene.first_look(THROUGH_AN_ALIAS).0.end(),
        subject: Behind::TheFirstLook,
    },
    SHOW,
    ARCHIVE,
    RESTORE,
    Act {
        name: "an archive, an export and a restore of the subject",
        run: export_subject,
        subject: Behind::TheFirstLook,
    },
    Act {
        name: "a delete of the subject's memory",
        run: |scene| delete_subject(&scene.roots[0]),
        subject: Behind::Nothing,
    },
];

/// The ten readers of other memories are answered the same bytes behind each act as ahead of the first. It rejects a
/// build whose delete, first write or hand-over reaches a record, a rank or a `missing` of another workspace, which a
/// count of results can miss. The readers under the second root ask for the subject's own id and keys, so they differ
/// where a command acts on another data root than it was given, or where state that both roots share is kept by that id
/// or key alone.
#[tokio::test]
async fn every_other_reader_reads_the_same_bytes_behind_each_act_on_one_workspace() {
    let scene = Scene::lay().await;
    let keys = scene.keys();
    let mut readers = scene.readers();
    let mut differing = Vec::new();
    for act in &ACTS {
        (act.run)(&scene);
        for (reader, first) in &mut readers {
            let look = reader.look(&keys);
            let stands = match act.subject {
                Behind::Nothing if reader.who.0.memory() == OURS.memory() => {
                    reader.served(&keys, &look).is_empty()
                }
                Behind::Nothing | Behind::TheFirstLook => look == *first,
            };
            if !stands {
                let line = first.iter().zip(&look).find(|(was, is)| was != is);
                differing.push(format!("{:?} behind {}: {line:?}", reader.who, act.name));
            }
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
        (act.run)(&scene);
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

/// Behind the delete a Put and the Correct of it are refused as reused keys, a Retire is answered from its receipt, and
/// no row changes. The same words under a new name are stored and served. It rejects a build that prints the first key
/// for a Put sent again, whose sender then takes the memory for stored, and one that refuses every statement behind a
/// delete.
#[tokio::test]
async fn a_statement_sent_again_behind_delete_memory_stores_nothing() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_for_seeding(&root).await;
    let send = |write: &Value| seed(&root, &json!({"workspace": SUBJECT, "write": write}));
    let stored = |write: &Value| {
        let (status, stdout, stderr) = send(write);
        assert_eq!(status, 0, "{stderr}");
        printed(&stdout)
    };
    let words = format!("{COMMON} of a kept record");
    let first = put("kept", &words);
    let correct = json!({"correct": {"predecessor": stored(&first), "memory": text("corrected")}});
    stored(&correct);
    let key = stored(&put("retired", "a record that is retired"));
    let retire = json!({"retire": {"memory": key}});
    let retired = send(&retire);
    assert_eq!((retired.0, printed(&retired.1)), (0, key));
    delete_subject(&root);

    let behind = rows(&root);
    let refused = "eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written\n";
    let refused = (1, String::new(), refused.to_owned());
    for (write, answer) in [
        (&first, &refused),
        (&correct, &refused),
        (&retire, &retired),
    ] {
        assert_eq!(send(write), *answer, "{write}");
        assert_eq!(rows(&root), behind, "{write}");
    }

    let anew = key_of(&stored(&put("kept again", &words)));
    let served = parsed(&answers(&root, SUBJECT, &[COMMON], &[(&anew.0, anew.1)]));
    assert_eq!(
        served[0]["results"].as_array().map(Vec::len),
        Some(1),
        "{served:?}"
    );
    assert_eq!(served[0]["results"][0]["key"], anew.0, "{served:?}");
    assert_eq!(served[1]["content"]["summary"], words, "{served:?}");
    daemon.shutdown();
}
