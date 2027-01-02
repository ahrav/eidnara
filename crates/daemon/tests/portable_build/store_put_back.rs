//! What a pair that a host saved names once the store was put back from an earlier copy, by the README's own way back on real
//! processes: the daemon is stopped, its `context` is moved away, a copy takes its place, and the daemon starts.

use std::path::{Path, PathBuf};
use std::process::Command;

use daemon::kernel_route_fixtures::{commit_request, route_identity, sha256_hex};
use host_runtime::{Client, RequestOptions, RouteTarget, TargetKind};
use portable_conformance::{BuildProvider, Provider as _, StoreState};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::Build;
use super::gateway_process::{self, GatewayProcess, bind, handle_of, read, seeding_command};

const WORKSPACE: &str = "ws-put-back";
const PRINCIPAL: &str = "p-1";

/// The directory that the README's way back moves, below the data root.
const CONTEXT: &str = "eidnara/context";

/// A key and a revision.
type Pair = (String, u64);

/// A build's daemon, its host's gateway and the copies of its files that the test keeps.
struct Host {
    build: Build,
    provider: BuildProvider,
    gateway: Option<(GatewayProcess, String)>,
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
        let output = seeding_command(&root, &statement).output();
        let output = output.expect("the test seeder runs");
        assert!(output.status.success(), "{output:?}");
        let printed: Value = serde_json::from_slice(&output.stdout).expect("a JSON line");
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

    /// Sends one commit as the gateway of another build would, on a route of the principal.
    fn commit(&self, request: &Value) {
        let root = unmapped_root(WORKSPACE);
        let runtime_dir = host_runtime::runtime_dir_path(Some(&self.build.data_root())).unwrap();
        let publication = runtime_dir.join(host_runtime::CONNECTION_FILE_NAME);
        let exchange = async {
            let client = Client::connect(&publication).await.expect("a connection");
            let target = RouteTarget {
                module_id: "context".to_owned(),
                kind: TargetKind::ToolProvider,
            };
            let mut identity = route_identity(&root, "cli", "earlier");
            identity.principal = Some(PRINCIPAL.to_owned());
            let route = client.open_route(target, identity).await.expect("a route");
            let body = request.to_string().into_bytes();
            let answer = client.request(route, body, RequestOptions::default()).await;
            serde_json::from_slice::<Value>(&answer.expect("an answer").body).unwrap()
        };
        let runtime = tokio::runtime::Runtime::new().expect("a runtime");
        let answer = runtime.block_on(exchange);
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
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

/// The README's way back twice, and then to a copy of the whole data root: of each pair that was given in a lost time, a
/// Read names the record's current pair and never a text, also once the record was corrected anew as often, and under the
/// `write_id`s of the lost time with other texts. A `correct` that was decided on a lost text writes nothing. A `put` whose
/// `write_id` the caller gave to another text in the lost time starts another key, and so does a seeding `put` of a name.
///
/// Rejects the next number as a correction's revision, a number that is counted from a place outside the directory that is
/// put back, and ids and numbers that rest on the `write_id` or the name alone.
#[test]
fn a_pair_of_a_lost_time_names_no_text_that_was_written_behind_it() {
    let mut host = Host::new();
    let first = host.put("the record", "one");
    let context = host.copied(CONTEXT);
    let whole = host.copied("");
    let mut lost: Vec<Pair> = Vec::new();
    let mut lost_puts: Vec<Pair> = Vec::new();
    for (round, (place, copy)) in [(CONTEXT, &context), (CONTEXT, &context), ("", &whole)]
        .into_iter()
        .enumerate()
    {
        let mut current = first.clone();
        for step in ["a step", "a later step"] {
            let text = format!("{step} of round {round}");
            let written = host.correct(step, &current, &text);
            current = pair_of(&written);
            assert_eq!(host.read(&current), json!(text));
            assert_eq!(host.correct(step, &first, "another"), refused(), "{step}");
            for pair in &lost {
                assert_eq!(host.read(pair), changed(&current), "{step} of {round}");
            }
            lost.push(current.clone());
        }
        let text = format!("a note of round {round}");
        let puts = [host.put("a note", &text), host.seed("a note", &text)];
        assert_eq!(puts.each_ref().map(|put| host.read(put)), [&*text; 2]);
        for pair in &lost_puts {
            assert_eq!(host.read(pair), json!("missing"), "{round}");
        }
        lost_puts.extend(puts);

        host.put_back(place, copy);
        for pair in &lost {
            assert_eq!(host.read(pair), changed(&first), "behind round {round}");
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

/// Over a store that a build before this one corrected, at the next number and with that build's ids: the same write sent
/// again is answered with the number that it stored, and its pair is read. Behind the way back to a copy from ahead of that
/// correction, the record corrected anew by this build has another number, and the saved pair reads `changed`.
///
/// Rejects an answer with the number that this build would draw, and a correction at the next number.
#[test]
fn a_pair_that_an_earlier_build_gave_is_answered_as_it_was_and_named_by_no_later_text() {
    let mut host = Host::new();
    let first = host.put("the record", "one");
    let context = host.copied(CONTEXT);

    let digest = |tag: &str, parts: &[&str]| {
        let mut bytes = tag.as_bytes().to_vec();
        for part in parts {
            bytes.extend((part.len() as u64).to_be_bytes());
            bytes.extend(part.as_bytes());
        }
        sha256_hex(&bytes)
    };
    let root = unmapped_root(WORKSPACE);
    let key = digest(
        "eidnara.portable.write.v1",
        &[root.to_str().unwrap(), PRINCIPAL, "a step"],
    );
    let request = digest(
        "eidnara.portable.write.request.v1",
        &["correct", &first.0, "1", "DECISION", "seven", ""],
    );
    let operation = json!({"op": "supersede_decision", "replaced_object_id": first.0, "spec": {
        "decision_id": format!("dec_{}", &key[..32]), "object_id": format!("mem_{}", &key[..32]),
        "domain_id": "memory", "decision_kind": "DECISION",
        "payload": {"summary": "seven", "rationale": ""},
        "source_id": "eidnara_memory", "source_revision": 2}});
    let mut commit = commit_request(&root, "earlier", &key, vec![operation], vec![]);
    commit["intent"]["request_digest"] = json!(request);
    host.commit(&commit);

    let saved = (first.0.clone(), 2);
    assert_eq!(host.read(&saved), json!("seven"));
    let again = host.correct("a step", &first, "seven");
    assert_eq!(pair_of(&again), saved);

    host.put_back(CONTEXT, &context);
    assert_eq!(host.read(&saved), changed(&first));
    let anew = pair_of(&host.correct("a step", &first, "nine"));
    assert_eq!(host.read(&saved), changed(&anew));
    assert_eq!(host.read(&anew), json!("nine"));
    host.stop();
}
