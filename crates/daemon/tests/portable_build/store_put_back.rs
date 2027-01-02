//! What a pair that a host saved names once the store was put back from an earlier copy, by the README's own way back on real
//! processes: the daemon is stopped, its `context` is moved away, a copy takes its place, and the daemon starts.

use std::path::{Path, PathBuf};
use std::process::Command;

use portable_conformance::{BuildProvider, Provider as _, StoreState};
use serde_json::{Value, json};

use super::gateway_process::{self, GatewayProcess, bind, handle_of, read, seeding_command};
use super::{BIN, Build};

const WORKSPACE: &str = "ws-put-back";
const PRINCIPAL: &str = "p-1";

/// The directory that the README's way back moves, below the data root.
const CONTEXT: &str = "eidnara/context";

/// A key and a revision.
type Pair = (String, u64);

/// A build's daemon, its host's gateway and the copies of its files that the test keeps. A test that fails drops them in this
/// order: the provider stops the daemon while the data root stands.
struct Host {
    gateway: Option<(GatewayProcess, String)>,
    provider: BuildProvider,
    build: Build,
    moved: usize,
}

impl Host {
    fn new() -> Self {
        let build = Build::new();
        let mut provider = build.provider();
        provider.open(None).expect("the build starts");
        Self {
            build,
            provider,
            gateway: None,
            moved: 0,
        }
    }

    fn exchange(&mut self, request: impl FnOnce(&str) -> Value) -> Value {
        let root = self.build.data_root();
        let (process, handle) = self.gateway.get_or_insert_with(|| {
            let mut request = bind("b-1", WORKSPACE);
            request["bind"]["versions"] = json!([2]);
            request["bind"]["principal"] = json!(PRINCIPAL);
            request["bind"]["operations"] = json!(["find", "read", "write"]);
            let mut process = GatewayProcess::start(&root, &[]);
            let handle = handle_of(&process.exchange(&request), "b-1");
            (process, handle)
        });
        process.exchange(&request(handle))
    }

    /// The answer to the write `write_id` of `form`.
    fn write(&mut self, write_id: &str, form: Value) -> Value {
        self.exchange(|handle| {
            let mut body = json!({"request_id": "w-1", "handle": handle, "source": "memory",
                "write_id": write_id, "deadline_ms": 5000});
            let form = form.as_object().expect("a form").clone();
            body.as_object_mut().unwrap().extend(form);
            json!({ "write": body })
        })
    }

    /// The pair of a `put` of `text` under `write_id`.
    fn put(&mut self, write_id: &str, text: &str) -> Pair {
        pair_of(&self.write(write_id, json!({"put": {"content": content(text)}})))
    }

    /// The pair that the seeding mode prints of a `put` of `text` under `name`.
    fn seed(&self, name: &str, text: &str) -> Pair {
        let root = self.build.data_root();
        std::fs::write(root.join("eidnara/portable-seeding.marker"), b"").expect("the marker");
        let statement = gateway_process::put(WORKSPACE, name, text);
        let ended = gateway_process::ended(seeding_command(&root, &statement));
        assert_eq!(ended.0, 0, "{ended:?}");
        let printed: Value = serde_json::from_str(&ended.1).expect("a JSON line");
        let key = printed["object_id"].as_str().expect("a key").to_owned();
        (key, printed["revision"].as_u64().expect("a revision"))
    }

    fn correct(&mut self, write_id: &str, pair: &Pair, text: &str) -> Value {
        self.write(write_id, correction(pair, text))
    }

    /// What a Read of `pair` says: the text, or the outcome and the pair that it names.
    fn read(&mut self, (key, revision): &Pair) -> Value {
        let answer = self.exchange(|handle| read("r-1", handle, key, *revision));
        match answer["outcome"].as_str() {
            Some("content") => answer["content"]["summary"].clone(),
            Some("changed") => changed(&(
                answer["key"].as_str().unwrap().to_owned(),
                answer["revision"].as_u64().unwrap(),
            )),
            _ => answer["outcome"].clone(),
        }
    }

    /// The daemon and the gateway stopped, as the README asks ahead of a copy.
    fn stop(&mut self) {
        if let Some((gateway, _)) = self.gateway.take() {
            assert_eq!(gateway.finish().0, 0);
        }
        self.provider.set_store(&StoreState::Unavailable).unwrap();
        assert_eq!(self.build.state(), "stopped");
    }

    fn start(&mut self) {
        self.provider.set_store(&StoreState::Restarted).unwrap();
    }

    /// A copy of what stands in the directory `place` below the data root, made between two runs of the daemon.
    fn copied(&mut self, place: &str) -> PathBuf {
        self.stop();
        let copy = self.beside("copy");
        move_all(Move::Copies, &self.build.data_root().join(place), &copy);
        self.start();
        copy
    }

    /// The README's way back to `copy`, for what stands in the directory `place`.
    fn put_back(&mut self, place: &str, copy: &Path) {
        self.stop();
        let (stands, away) = (self.build.data_root().join(place), self.beside("away"));
        move_all(Move::Takes, &stands, &away);
        move_all(Move::Copies, copy, &stands);
        self.start();
    }

    /// A new directory of the test's own beside the data root.
    fn beside(&mut self, name: &str) -> PathBuf {
        self.moved += 1;
        let new = format!("{name}-{}", self.moved);
        let new = self.build.scratch.path().join(new);
        std::fs::create_dir(&new).unwrap();
        new
    }
}

enum Move {
    Copies,
    Takes,
}

/// Each entry of the directory `from`, by `cp -a` or `mv`, into the directory `to`.
fn move_all(act: Move, from: &Path, to: &Path) {
    let mut command = match act {
        Move::Copies => Command::new("cp"),
        Move::Takes => Command::new("mv"),
    };
    if matches!(act, Move::Copies) {
        command.arg("-a");
    }
    let entries = std::fs::read_dir(from).unwrap();
    command
        .args(entries.map(|entry| entry.unwrap().path()))
        .arg(to);
    assert!(command.status().expect("the command runs").success());
}

fn content(text: &str) -> Value {
    json!({"category": "DECISION", "summary": text, "rationale": ""})
}

fn correction((key, revision): &Pair, text: &str) -> Value {
    json!({"correct": {"key": key, "revision": revision, "content": content(text)}})
}

fn changed((key, revision): &Pair) -> Value {
    json!(["changed", key, revision])
}

fn pair_of(answer: &Value) -> Pair {
    assert_eq!(answer["outcome"], "written", "{answer}");
    let key = answer["key"].as_str().expect("a key").to_owned();
    (key, answer["revision"].as_u64().expect("a revision"))
}

/// What a Read of a pair says where the record of its key stands at one of `now`, and under no key of them.
fn told(now: &[Pair], (key, _): &Pair) -> Value {
    let stands = now.iter().find(|pair| pair.0 == *key);
    stands.map_or(json!("missing"), changed)
}

/// The README's way back: to a copy of `context`, to one of the whole data root, and to the first again. In the history that
/// nobody interrupted a correction's revision is the last one and one. Behind each way back, of every pair that a lost time
/// gave, a Read names the pair that stands or `missing` and never a text, also once the records were written anew as often
/// under the `write_id`s and the names of the lost time. Each key stays, and its next revisions follow each other again. A
/// `correct` that was decided on a lost text writes nothing.
///
/// Rejects a store that counts on from the copy, one whose count stands beside `context` in the data root, and one that takes
/// every start for a way back.
#[test]
fn a_pair_of_a_lost_time_names_no_text_that_was_written_behind_it() {
    let mut host = Host::new();
    let first = host.put("the record", "one");
    assert_eq!(first.1, 1);
    let context = host.copied(CONTEXT);
    let whole = host.copied("");
    let mut lost: Vec<Pair> = Vec::new();
    let rounds = [(CONTEXT, &context), ("", &whole), (CONTEXT, &context)];
    for (round, (place, copy)) in rounds.into_iter().enumerate() {
        let mut current = first.clone();
        for step in ["a step", "a later step"] {
            let text = format!("{step} of round {round}");
            let later = pair_of(&host.correct(step, &current, &text));
            if round == 0 || step == "a later step" {
                assert_eq!(later, (first.0.clone(), current.1 + 1), "{text}");
            }
            // Sent again, the write is answered as it was first.
            assert_eq!(pair_of(&host.correct(step, &current, &text)), later);
            current = later;
            assert_eq!(host.read(&current), json!(text));
            assert_eq!(host.correct(step, &first, "another"), refused(), "{step}");
            for pair in &lost {
                let now = [current.clone()];
                assert_eq!(host.read(pair), told(&now, pair), "{text}");
            }
            lost.push(current.clone());
        }
        let text = format!("a note of round {round}");
        let puts = [host.put("a note", &text), host.seed("a note", &text)];
        assert_eq!(puts.each_ref().map(|put| host.read(put)), [&*text; 2]);
        let now = [&[current.clone()], &puts[..]].concat();
        for pair in lost.iter().filter(|pair| !now.contains(pair)) {
            assert_eq!(host.read(pair), told(&now, pair), "{text}");
        }
        lost.extend(puts);

        host.put_back(place, copy);
        for pair in &lost {
            let now = [first.clone()];
            assert_eq!(host.read(pair), told(&now, pair), "behind round {round}");
        }
        let decided = host.correct("decided on it", &current, "two");
        assert_eq!(decided["outcome"], "changed", "{decided}");
        assert_eq!(host.read(&first), json!("one"));
    }
    host.stop();
}

/// The answer to a `write_id` that another write of the same store has spent.
fn refused() -> Value {
    json!({"request_id": "w-1", "refusal": "write_id_reused"})
}

/// A store of an earlier build holds no record of its file. Where it was never put back its next revision is the last one and
/// one, as is that of a store whose `context` was moved away and back. A copy from ahead of this build is told all the same:
/// behind it a saved pair reads `changed`, and a write of the copy's own time that is sent again is answered with its number.
///
/// Rejects a store that draws at the first open by this build, and one that takes a copy with no record for the store's own.
#[test]
fn a_copy_from_ahead_of_this_build_is_told_and_a_store_that_goes_forward_counts_on() {
    let mut host = Host::new();
    let record = host
        .build
        .data_root()
        .join(CONTEXT)
        .join("kernel/store-file");
    let first = host.put("the record", "one");
    let second = pair_of(&host.correct("a step", &first, "two"));
    assert_eq!(second.1, 2);
    // A file that is no older than its store by two seconds is taken for the one that the store was made in.
    std::thread::sleep(std::time::Duration::from_secs(2));
    host.stop();
    std::fs::remove_file(&record).expect("the store's record");
    let (stands, aside) = (host.build.data_root().join(CONTEXT), host.beside("aside"));
    std::fs::rename(&stands, aside.join("context")).unwrap();
    std::fs::rename(aside.join("context"), &stands).unwrap();
    let copy = host.beside("copy");
    move_all(Move::Copies, &stands, &copy);
    host.start();

    let third = pair_of(&host.correct("a later step", &second, "seven"));
    assert_eq!(third, (first.0.clone(), 3));
    host.put_back(CONTEXT, &copy);
    assert_eq!(host.read(&third), changed(&second));
    assert_eq!(pair_of(&host.correct("a step", &first, "two")), second);
    let anew = pair_of(&host.correct("a later step", &second, "nine"));
    assert_eq!(host.read(&third), changed(&anew));
    assert_eq!(host.read(&anew), json!("nine"));
    host.stop();
}

/// A copy that is written over the store's files in place leaves each the same file, which no store can see: the operator's
/// command says so ahead of the start, and a saved pair then reads `changed` as behind every other way back. The command
/// says so of no data root that holds no store.
#[test]
fn an_operator_says_that_a_copy_was_written_over_the_files() {
    let mut host = Host::new();
    let first = host.put("the record", "one");
    let copy = host.copied(CONTEXT);
    let lost = pair_of(&host.correct("a step", &first, "seven"));
    host.stop();
    let root = host.build.data_root();
    for name in ["kernel.sqlite", "acknowledged-commits", "store-file"] {
        let written = std::fs::read(copy.join("kernel").join(name)).unwrap();
        std::fs::write(root.join(CONTEXT).join("kernel").join(name), written).unwrap();
    }
    let say = |root: &Path| {
        let mut command = Command::new(BIN);
        command.arg("store-was-put-back").env_clear();
        command.env("XDG_DATA_HOME", root).status().unwrap().code()
    };
    assert_eq!(say(&host.beside("no data root")), Some(1));
    assert_eq!(say(&root), Some(0));
    host.start();
    assert_eq!(host.read(&lost), changed(&first));
    let anew = pair_of(&host.correct("a step", &first, "nine"));
    assert_eq!(host.read(&lost), changed(&anew));
    assert_eq!(host.read(&anew), json!("nine"));
    host.stop();
}
