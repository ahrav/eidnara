//! A host that owns its records and hands references to them in, on real processes: this crate's `eidnara-host` as the
//! daemon and as the gateway, over a data root of the test's own. The host's records are made up.

use std::collections::BTreeMap;
use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use portable_conformance::{BuildProvider, Memory, Provider as _, Statement, StoreState, Stored};
use serde_json::{Value, json};
use sha2::Digest as _;

use super::Build;
use super::data_files::{holding, scan};
use super::gateway_process::{
    GatewayProcess, bind, ended, erase_command, find, handle_of, read, workspace_command,
};

const WORKSPACE: &str = "ws-pointed";
const SOURCE: &str = "host_references";

/// The words that every record's body holds and nothing that the host hands in does.
const OF_BODIES: &str = "saffron heron";

/// The kernel's store, below the data root, and what the names of its log and its copies begin with.
const STORE: &str = "eidnara/context/kernel/kernel.sqlite";

const KEYS: [&str; 4] = ["quarry-1", "quarry-2", "quarry-3", "quarry-4"];

/// A record as its owner keeps it.
struct Record {
    revision: u64,
    title: &'static str,
    /// Whether the reader of these tests may read it.
    is_open: bool,
}

/// The body of the record `key` at `revision`.
fn body(key: &str, revision: u64) -> String {
    format!("{key} at {revision}: a made up {OF_BODIES} waits by the lock until the evening boat")
}

/// The base64 and the lower-case hexadecimal of `text`.
fn encoded(text: &str) -> [String; 2] {
    let digits = text.bytes().map(|byte| format!("{byte:02x}"));
    [STANDARD.encode(text), digits.collect()]
}

/// Each place under `root` that holds a word of a body, or a whole body at revision 1 or 2 as its SHA-256, its base64 or
/// its hexadecimal.
fn of_bodies(root: &Path) -> Vec<String> {
    let bodies = KEYS
        .iter()
        .flat_map(|key| [1, 2].map(|revision| body(key, revision)));
    let bodies: Vec<String> = bodies.collect();
    let whole: Vec<&str> = bodies.iter().map(String::as_str).collect();
    let mut found = scan(root, OF_BODIES, &whole);
    let encoded: Vec<String> = bodies.iter().flat_map(|body| encoded(body)).collect();
    let encoded: Vec<&str> = encoded.iter().map(String::as_str).collect();
    found.extend(holding(root, &encoded).into_iter().flatten());
    found
}

/// Checks that each of `words` stands under `root`, in the kernel's store or its log and in no other file, or that none does.
fn assert_stand(root: &Path, words: &[&str], stand: bool) {
    for word in words {
        let places = scan(root, word, &[]);
        assert_eq!(!places.is_empty(), stand, "{word}: {places:?}");
        assert!(places.iter().all(|it| it.starts_with(STORE)), "{places:?}");
    }
}

/// A bound gateway of the host for one reader.
struct Gateway {
    process: GatewayProcess,
    handle: String,
}

impl Gateway {
    fn bound(root: &Path) -> Self {
        let mut request = bind("b-1", WORKSPACE);
        request["bind"]["versions"] = json!([3]);
        request["bind"]["sources"] = json!(["memory", SOURCE]);
        request["bind"]["operations"] = json!(["find", "read", "write"]);
        let mut process = GatewayProcess::start(root, &[]);
        let handle = handle_of(&process.exchange(&request), "b-1");
        Self { process, handle }
    }

    /// The outcome of a `write` of `form`.
    fn write(&mut self, form: (&str, Value)) -> String {
        let answer = self.told(form);
        answer["outcome"]
            .as_str()
            .unwrap_or_else(|| panic!("{answer}"))
            .to_owned()
    }

    /// The answer to a `write` of `form`.
    fn told(&mut self, form: (&str, Value)) -> Value {
        let mut request = json!({"request_id": "w-1", "handle": self.handle, "source": SOURCE, "write_id": "a-lamp",
            "deadline_ms": 5000});
        request[form.0] = form.1;
        self.process.exchange(&json!({ "write": request }))
    }

    /// Begins the pass `name`, or closes it with `count`: the outcome, and how many references it retired.
    fn pass(&mut self, name: &str, count: Option<usize>) -> (String, Option<u64>) {
        let mut pass = json!({ "name": name });
        if let Some(count) = count {
            pass["count"] = json!(count);
        }
        let told = self.told(("pass", pass));
        let outcome = told["outcome"].as_str().unwrap_or_else(|| panic!("{told}"));
        (outcome.to_owned(), told["retired"].as_u64())
    }

    /// Hands `key` in as [`Self::refer`] at 1 and 1 does, by a `refer` of the pass `name`.
    fn name(&mut self, name: &str, key: &str) {
        let form =
            json!({"key": key, "revision": 1, "order": 1, "fields": ["harbor"], "pass": name});
        assert_eq!(self.write(("refer", form)), "written", "{key}");
    }

    fn refer(&mut self, key: &str, revision: u64, order: u64, fields: &[&str]) -> String {
        let form = json!({"key": key, "revision": revision, "order": order, "fields": fields});
        self.write(("refer", form))
    }

    fn retire(&mut self, key: &str, revision: u64, order: u64) -> String {
        let form = json!({"key": key, "revision": revision, "order": order});
        self.write(("retire", form))
    }

    /// The pairs that a Find of `query` names. Each Find searches a term here, so its report is `stale`.
    fn find(&mut self, query: &str) -> Vec<(String, u64)> {
        let mut request = find("f-1", &self.handle, query);
        request["find"]["sources"] = json!([SOURCE]);
        let answer = self.process.exchange(&request);
        let stale = json!([{"source": SOURCE, "outcome": "complete", "freshness": "stale"}]);
        assert_eq!(answer["sources"], stale, "{answer}");
        let results = answer["results"].as_array().expect("results").iter();
        let named = results.map(|result| {
            let (key, revision) = (&result["key"], &result["revision"]);
            assert_eq!(
                *result,
                json!({"source": SOURCE, "key": key, "revision": revision})
            );
            (key.as_str().unwrap().to_owned(), revision.as_u64().unwrap())
        });
        named.collect()
    }
}

/// The host: its records, what it handed in of them, and its count of the hand-ins.
struct Host {
    root: PathBuf,
    records: BTreeMap<&'static str, Record>,
    /// The revision and the order of each key's newest hand-in.
    handed_in: BTreeMap<&'static str, (u64, u64)>,
    order: u64,
    /// `None` between two gateways.
    gateway: Option<Gateway>,
}

impl Host {
    /// The host of `build` with four open records of one title, each handed in once.
    fn of(build: &Build) -> Self {
        let records = KEYS.map(|key| {
            let title = "the harbor gate";
            (
                key,
                Record {
                    revision: 1,
                    title,
                    is_open: true,
                },
            )
        });
        let mut host = Self {
            root: build.data_root(),
            records: records.into(),
            handed_in: BTreeMap::new(),
            order: 0,
            gateway: None,
        };
        for key in KEYS {
            host.hand_in(key);
        }
        host
    }

    /// The line that answers a Find of `harbor` over the source, as it was written.
    fn line(&mut self) -> String {
        let gateway = self.gateway();
        let mut request = find("f-1", &gateway.handle, "harbor");
        request["find"]["sources"] = json!([SOURCE]);
        gateway.process.send(request.to_string().as_bytes());
        gateway.process.answer_line()
    }

    /// What the host's own access gives the reader of the record `key` now.
    fn fetch(&self, key: &str) -> Option<(u64, String)> {
        let record = self.records.get(key).filter(|record| record.is_open)?;
        Some((record.revision, body(key, record.revision)))
    }

    fn gateway(&mut self) -> &mut Gateway {
        self.gateway
            .get_or_insert_with(|| Gateway::bound(&self.root))
    }

    /// Ends the gateway, whose log holds no key and no body. The next call starts another.
    fn end_gateway(&mut self) {
        let gateway = self.gateway.take().expect("a gateway");
        let (status, left, log) = gateway.process.finish();
        assert_eq!((status, left), (0, Vec::<String>::new()));
        for word in KEYS.iter().chain([&OF_BODIES, &"harbor"]) {
            assert!(!log.contains(word), "{log}");
        }
    }

    fn hand_in(&mut self, key: &'static str) {
        self.order += 1;
        let Record {
            revision, title, ..
        } = self.records[key];
        let order = self.order;
        let told = self.gateway().refer(key, revision, order, &[title]);
        assert_eq!(told, "written", "{key}");
        self.handed_in.insert(key, (revision, order));
        self.assert_no_body();
    }

    fn retire(&mut self, key: &'static str) {
        let (revision, order) = self.handed_in.remove(key).expect("a key that stands");
        assert!(self.names(key), "{key} ahead of its `retire`");
        let told = self.gateway().retire(key, revision, order);
        assert_eq!(told, "written", "{key}");
        assert!(!self.names(key), "{key} behind its `retire`");
        self.assert_no_body();
    }

    fn names(&mut self, key: &str) -> bool {
        let found = self.gateway().find("harbor");
        found.iter().any(|(found, _)| found == key)
    }

    /// Rereads each record that was handed in and tells the store what differs.
    fn reconcile(&mut self) {
        for (key, (revision, _)) in self.handed_in.clone() {
            match self.fetch(key) {
                None => self.retire(key),
                Some((current, _)) if current != revision => self.hand_in(key),
                Some(_) => {}
            }
        }
    }

    fn assert_no_body(&self) {
        assert_eq!(of_bodies(&self.root), Vec::<String>::new());
    }
}

fn pairs(pairs: &[(&str, u64)]) -> Vec<(String, u64)> {
    let pairs = pairs.iter();
    pairs
        .map(|(key, revision)| ((*key).to_owned(), *revision))
        .collect()
}

/// A provider that runs the build's daemon and stops it at the end of a test.
fn opened(build: &Build) -> BuildProvider {
    let mut provider = build.provider();
    provider.open(None).expect("the build starts");
    provider
}

fn set(provider: &mut BuildProvider, state: StoreState) {
    provider.set_store(&state).expect("the daemon's state");
}

/// O3.2, O4.2, R3 to R6: the host hands each of four records in once and finds them at each later Find, by a word of
/// their titles and never by one of their bodies, behind a new gateway and behind a restart of the daemon. While the
/// daemon is down it changes one record, deletes one and closes one to the reader. The next Find still names the old pairs,
/// `stale`, and what the reader is shown comes from the host's fetch: the current revision, or nothing. The host rereads
/// its records and tells the store, and no Find names an old pair. Then it retires every reference and hands each in again,
/// and the answers are equal. No body stands under the data root behind any act or at rest, and the scan finds a sentence of
/// one, its digest, its base64 and its hexadecimal once the host hands them in as fields.
///
/// Rejects an index in the gateway or in the daemon's memory, `current` behind a searched term, a hand-in that is lost or
/// doubled at a restart, a kept body or digest, and a scan that sees nothing.
#[test]
fn a_host_hands_each_record_in_once_and_shows_what_its_own_fetch_gives() {
    let build = Build::new();
    let mut provider = opened(&build);
    let mut host = Host::of(&build);
    let all = pairs(&KEYS.map(|key| (key, 1)));
    for restarts in [false, true, false] {
        assert_eq!(host.gateway().find("harbor"), all);
        assert_stand(&host.root, &KEYS, true);
        // Neither a word of a body nor one of a key is a word of a field.
        assert_eq!(host.gateway().find(OF_BODIES), []);
        assert_eq!(host.gateway().find("quarry"), []);
        host.end_gateway();
        if restarts {
            set(&mut provider, StoreState::Restarted);
        }
    }

    set(&mut provider, StoreState::Unavailable);
    host.assert_no_body();
    let [changed, deleted, closed, kept] = KEYS;
    let title = "the harbor lantern";
    let later = Record {
        revision: 2,
        title,
        is_open: true,
    };
    host.records.insert(changed, later);
    host.records.remove(deleted);
    host.records.get_mut(closed).unwrap().is_open = false;
    set(&mut provider, StoreState::Restarted);
    let found = host.gateway().find("harbor");
    assert_eq!(found, all);
    let shown: Vec<_> = found.iter().map(|(key, _)| host.fetch(key)).collect();
    let (of_changed, of_kept) = ((2, body(changed, 2)), (1, body(kept, 1)));
    assert_eq!(shown, [Some(of_changed), None, None, Some(of_kept)]);
    host.reconcile();
    let answers =
        |host: &mut Host| ["harbor", "lantern", "gate"].map(|term| host.gateway().find(term));
    let current = [
        &[(changed, 2), (kept, 1)][..],
        &[(changed, 2)],
        &[(kept, 1)],
    ]
    .map(pairs);
    assert_eq!(answers(&mut host), current);
    host.end_gateway();
    set(&mut provider, StoreState::Restarted);
    assert_eq!(answers(&mut host), current);

    for key in [changed, kept] {
        host.retire(key);
    }
    assert_eq!(answers(&mut host), [&[][..]; 3].map(pairs));
    assert_stand(&host.root, &KEYS, false);
    for key in [kept, changed] {
        host.hand_in(key);
    }
    assert_eq!(answers(&mut host), current);

    // The host's own fault: a sentence of a body in a field, and what is made of it.
    let sentence = body(kept, 1);
    let [base64, hexadecimal] = encoded(&sentence);
    let digest = format!("{:x}", sha2::Sha256::digest(&sentence));
    for field in [&sentence, &digest, &base64, &hexadecimal] {
        host.order += 1;
        let order = host.order;
        assert_eq!(
            host.gateway().refer("a-fault", 1, order, &[field]),
            "written",
            "{field}"
        );
        assert_ne!(of_bodies(&host.root), Vec::<String>::new(), "{field}");
        assert_eq!(host.gateway().retire("a-fault", 1, order), "written");
        host.assert_no_body();
    }
    host.end_gateway();
    provider.stop().expect("the daemon stops");
    host.assert_no_body();
}

/// A host that lost its list at a restart of its own, its count of the orders kept, hands each record that the reader may
/// read in again above every order it used. A Find still names what was deleted and what was closed meanwhile. The host
/// retires each pair that its fetch refuses, as the Find named it and above its count, and the next Find names its records
/// and no other. Rejects a build that takes a reference out at the order of its hand-in alone, and a host that asks again
/// with no `retire`.
#[test]
fn a_host_that_lost_its_list_retires_what_a_find_names_and_its_fetch_refuses() {
    let build = Build::new();
    let _provider = opened(&build);
    let mut host = Host::of(&build);
    host.end_gateway();
    let [deleted, closed, changed, kept] = KEYS;
    host.handed_in.clear();
    host.records.remove(deleted);
    host.records.get_mut(closed).unwrap().is_open = false;
    host.records.get_mut(changed).unwrap().revision = 2;
    for key in [changed, kept] {
        host.hand_in(key);
    }
    let named = [(deleted, 1), (closed, 1), (changed, 2), (kept, 1)];
    let found = host.gateway().find("harbor");
    assert_eq!(found, pairs(&named));
    for (key, revision) in found {
        if host.fetch(&key).is_none() {
            host.order += 1;
            let order = host.order;
            let told = host.gateway().retire(&key, revision, order);
            assert_eq!(told, "written", "{key}");
        }
    }
    assert_eq!(host.gateway().find("harbor"), pairs(&named[2..]));
    host.end_gateway();
}

/// A host that kept no list is level at the close of its pass, in each state that it can come back to. Two of its records
/// were deleted while it was away, and its `retire` of a third was lost: a pass that it breaks off ends none of them, and
/// the next one, with a restart of the daemon between two of its `refer`s, ends the three. What a second writer of the
/// scope handed in since the begin stays. No word of an ended key stands under the data root. Where the store is emptied in
/// the middle of a pass its close is `missing`, and a pass from the start is level. Rejects the build of today, on which the
/// three stay until a Find names them, and a pass that the gateway or the daemon's memory keeps.
#[test]
fn a_host_that_kept_no_list_is_level_at_the_close_of_its_pass() {
    let build = Build::new();
    let mut provider = opened(&build);
    let root = build.data_root();
    let (gone, kept) = (["quarry-1", "quarry-2", "quarry-3"], ["slate-1", "slate-2"]);
    let answers = |outcome: &str, retired| (outcome.to_owned(), retired);
    let (begun, missing) = (answers("begun", None), answers("missing", None));
    let ones = |keys: &[&str]| pairs(&keys.iter().map(|key| (*key, 1)).collect::<Vec<_>>());
    let mut all = [&gone[..], &kept].concat();
    let mut gateway = Gateway::bound(&root);
    for key in &all {
        assert_eq!(gateway.refer(key, 1, 1, &["harbor"]), "written");
    }
    assert_eq!(gateway.pass("broken-off", None), begun);
    gateway.name("broken-off", kept[0]);
    gateway.process.finish();
    set(&mut provider, StoreState::Restarted);

    let mut gateway = Gateway::bound(&root);
    assert_eq!(gateway.find("harbor"), ones(&all));
    assert_eq!(gateway.pass("whole", None), begun);
    gateway.name("whole", kept[0]);
    let mut second = Gateway::bound(&root);
    assert_eq!(second.refer("theirs", 1, 1, &["harbor"]), "written");
    all.push("theirs");
    for gateway in [gateway, second] {
        gateway.process.finish();
    }
    set(&mut provider, StoreState::Restarted);
    let mut gateway = Gateway::bound(&root);
    assert_eq!(gateway.pass("whole", Some(2)), answers("miscounted", None));
    gateway.name("whole", kept[1]);
    assert_eq!(gateway.find("harbor"), ones(&all));
    assert_stand(&root, &gone, true);
    assert_eq!(gateway.pass("whole", Some(2)), answers("closed", Some(3)));
    assert_eq!(gateway.find("harbor"), ones(&all[3..]));
    assert_stand(&root, &gone, false);

    assert_eq!(gateway.pass("emptied", None), begun);
    gateway.name("emptied", kept[0]);
    gateway.process.finish();
    set(&mut provider, StoreState::Unavailable);
    empty(&root);
    set(&mut provider, StoreState::Restarted);
    let mut gateway = Gateway::bound(&root);
    gateway.name("emptied", kept[1]);
    assert_eq!(gateway.pass("emptied", Some(2)), missing);
    assert_eq!(gateway.pass("anew", None), begun);
    for key in kept {
        gateway.name("anew", key);
    }
    assert_eq!(gateway.pass("anew", Some(2)), answers("closed", Some(0)));
    assert_eq!(gateway.find("harbor"), ones(&kept));
    gateway.process.finish();
}

/// Takes the files of the kernel's store away, while no daemon runs.
fn empty(root: &Path) {
    let store = root.join(STORE);
    let files = std::fs::read_dir(store.parent().unwrap()).unwrap();
    let files = files.map(|entry| entry.unwrap().path());
    (files.filter(|file| file.is_file())).for_each(|file| std::fs::remove_file(file).unwrap());
}

/// A store that was emptied, its files lost while the daemon was down, names no reference. The host hands every record in
/// again, the last one first, and the line of its Find is the one from before, byte for byte, the request id being the
/// same. Rejects a second place that tells the two stores apart, and an answer that tells when a record was handed in.
#[test]
fn behind_an_emptied_store_the_host_hands_every_record_in_again_and_the_line_is_equal() {
    let build = Build::new();
    let mut provider = opened(&build);
    let mut host = Host::of(&build);
    let before = host.line();
    assert!(KEYS.iter().all(|key| before.contains(key)), "{before}");
    host.end_gateway();
    set(&mut provider, StoreState::Unavailable);
    empty(&build.data_root());
    set(&mut provider, StoreState::Restarted);
    assert_eq!(host.gateway().find("harbor"), []);
    for key in KEYS.into_iter().rev() {
        host.hand_in(key);
    }
    assert_eq!(host.line(), before);
    host.end_gateway();
}

/// R4, R7, I3: behind a newer hand-in no word of the earlier one stands under the data root, and behind a `retire` and
/// behind an operator's delete of the workspace's memory neither the key nor a field does, with the daemon running and
/// stopped. The order stands: a hand-in at the last order is told `missing` and one above it is taken. An operator's erase
/// of the one record under the key finds no memory, and the reference stands behind it. Rejects a delete
/// that passes the references over, and an audit text that holds the key or a field.
#[test]
fn behind_a_retire_and_behind_a_delete_no_key_and_no_field_stands() {
    let build = Build::new();
    let mut provider = opened(&build);
    let root = build.data_root();
    let stated = Statement::workspace(WORKSPACE);
    provider.seed(&stated).expect("the workspace is stated");
    let mut gateway = Gateway::bound(&root);
    let (key, earlier, later) = ("quarrylark", "heliotrope", "saxifrage");
    for ends_by_delete in [false, true] {
        let order = if ends_by_delete { 3 } else { 1 };
        assert_eq!(gateway.refer(key, 1, order, &[earlier]), "written");
        assert_stand(&root, &[key, earlier], true);
        assert_eq!(gateway.refer(key, 2, order + 1, &[later]), "written");
        assert_stand(&root, &[earlier], false);
        assert_stand(&root, &[key, later], true);
        let erase = [
            "--workspace",
            WORKSPACE,
            "--key",
            key,
            "--operator",
            "o-1",
            "--principal",
            "p-1",
        ];
        let (status, line, said) = ended(erase_command(&root, &erase));
        assert_eq!((status, &*line), (1, ""), "{said}");
        assert_eq!(gateway.find(later), pairs(&[(key, 2)]), "{said}");
        if ends_by_delete {
            assert_eq!(gateway.process.finish().0, 0);
            let workspace = WORKSPACE.to_owned();
            let delete = Statement::Delete { workspace };
            provider.seed(&delete).expect("the memory is deleted");
            gateway = Gateway::bound(&root);
        } else {
            assert_eq!(gateway.retire(key, 2, order + 1), "written");
        }
        assert_stand(&root, &[key, earlier, later], false);
        assert_eq!(gateway.find(&format!("{earlier} {later}")), []);
        assert_eq!(gateway.refer(key, 2, order + 1, &[later]), "missing");
    }
    assert_stand(&root, &[key, earlier, later], false);
    assert_eq!(gateway.refer(key, 2, 5, &[later]), "written");
    assert_eq!(gateway.find(later), pairs(&[(key, 2)]));
    assert_eq!(gateway.retire(key, 2, 5), "written");
    assert_eq!(gateway.process.finish().0, 0);
    provider.stop().expect("the daemon stops");
    assert_stand(&root, &[key, earlier, later], false);
}

/// The one place of a reference is the store: where that is put back from an earlier copy, a retired key is named again at its
/// old revision, a changed record by its old title alone and a later record not at all, and no report says so. The host
/// hands each record in again at a higher order and retires again what it retired since, and the Finds are those ahead of
/// the return. Rejects a second place that tells the two stores apart, and an order that a higher one does not pass there.
#[test]
fn a_store_put_back_from_a_copy_is_level_once_the_host_hands_in_and_retires_again() {
    let build = Build::new();
    let mut provider = opened(&build);
    let root = build.data_root();
    let store = root.join(STORE).parent().unwrap().to_owned();
    let files = || {
        let entries = std::fs::read_dir(&store).unwrap();
        let files = entries.map(|entry| entry.unwrap().path());
        files.filter(|file| file.is_file())
    };
    let [retired, changed, kept, later] = KEYS;
    let mut gateway = Gateway::bound(&root);
    for key in [retired, changed, kept] {
        assert_eq!(gateway.refer(key, 1, 1, &["harbor gate"]), "written");
    }
    assert_eq!(gateway.process.finish().0, 0);
    set(&mut provider, StoreState::Unavailable);
    let copy: BTreeMap<_, _> = files()
        .map(|file| (file.clone(), std::fs::read(file).unwrap()))
        .collect();
    set(&mut provider, StoreState::Restarted);
    let level = |gateway: &mut Gateway, order| {
        assert_eq!(gateway.retire(retired, 1, 1), "written");
        let handed_in = [(changed, 2, "harbor lantern"), (later, 1, "harbor gate")];
        for (key, revision, title) in handed_in {
            assert_eq!(gateway.refer(key, revision, order, &[title]), "written");
        }
        ["harbor", "gate", "lantern"].map(|term| gateway.find(term))
    };
    let mut gateway = Gateway::bound(&root);
    let ahead = level(&mut gateway, 2);
    let current = pairs(&[(changed, 2), (kept, 1), (later, 1)]);
    assert_eq!(ahead[0], current);
    assert_eq!(gateway.process.finish().0, 0);
    set(&mut provider, StoreState::Unavailable);
    files().for_each(|file| std::fs::remove_file(file).unwrap());
    for (file, bytes) in &copy {
        std::fs::write(file, bytes).unwrap();
        std::fs::set_permissions(file, Permissions::from_mode(0o600)).unwrap();
    }
    set(&mut provider, StoreState::Restarted);
    let mut gateway = Gateway::bound(&root);
    let old = pairs(&[(retired, 1), (changed, 1), (kept, 1)]);
    assert_eq!(gateway.find("gate"), old);
    assert_eq!(gateway.find("lantern"), []);
    assert_eq!(level(&mut gateway, 3), ahead);
    assert_eq!(gateway.process.finish().0, 0);
    provider.stop().expect("the daemon stops");
}

/// An export of a workspace that holds a memory, a reference and a retired one carries the memory alone, and its line counts
/// nothing left out. Under the other root a Find names none until the host hands one in. Rejects a file that holds a key.
#[test]
fn an_export_carries_no_reference_and_counts_none() {
    let builds = [Build::new(), Build::new()];
    let _daemons = [opened(&builds[0]), opened(&builds[1])];
    let [from, to] = [0, 1].map(|at: usize| builds[at].data_root());
    let file = builds[0].scratch.path().join("memories");
    let act = |root: &Path, act: &str, further: &[&str]| {
        let named = ["--workspace", WORKSPACE, "--operator", "o-1"];
        let (status, line, said) = ended(workspace_command(root, act, &[&named, further].concat()));
        assert_eq!(status, 0, "{act}: {said}");
        serde_json::from_str::<Value>(&line).expect("a line")
    };
    let mut gateway = Gateway::bound(&from);
    let content = json!({"category": "FACT", "summary": "harbor", "rationale": ""});
    let put = json!({"write": {"request_id": "w-1", "handle": gateway.handle, "source": "memory", "write_id": "a-lamp",
        "deadline_ms": 5000, "put": {"content": content}}});
    assert_eq!(gateway.process.exchange(&put)["outcome"], "written");
    for key in ["quarrylark", "saxifrage"] {
        assert_eq!(gateway.refer(key, 1, 1, &["heliotrope"]), "written");
    }
    assert_eq!(gateway.retire("saxifrage", 1, 1), "written");
    assert_eq!(gateway.process.finish().0, 0);
    act(&from, "archive", &[]);
    let told = act(&from, "export", &["--to", file.to_str().unwrap()]);
    let left_out = told["left_out"].as_object().unwrap();
    assert!(left_out.values().all(|count| *count == 0), "{told}");
    assert_eq!(told["records"], 1, "{told}");
    let text = std::fs::read_to_string(&file).unwrap();
    for word in ["quarrylark", "saxifrage", "heliotrope"] {
        assert!(!text.contains(word), "{word}");
    }
    let named = ["--from", file.to_str().unwrap(), "--principal", "p-1=p-1"];
    let told = act(&to, "import", &named);
    let carried = [&told["records"], &told["authors_dropped"]];
    assert_eq!(carried, [&json!(1), &json!(0)], "{told}");
    let mut gateway = Gateway::bound(&to);
    let found = gateway
        .process
        .exchange(&find("f-0", &gateway.handle, "harbor"));
    let whose = json!({"author": "p-1", "scope": "workspace"});
    assert_eq!(found["results"][0]["provenance"], whose, "{found}");
    assert_eq!(gateway.find("heliotrope"), []);
    assert_eq!(
        gateway.refer("quarrylark", 1, 1, &["heliotrope"]),
        "written"
    );
    assert_eq!(gateway.find("heliotrope"), pairs(&[("quarrylark", 1)]));
    assert_eq!(gateway.process.finish().0, 0);
}

/// An operator's erase of a memory takes no reference whose key has the same bytes. Rejects an erase that goes by the key
/// across sources.
#[test]
fn an_erase_of_a_memory_leaves_the_reference_under_the_same_key() {
    let build = Build::new();
    let mut provider = opened(&build);
    let stated = Statement::workspace(WORKSPACE);
    provider.seed(&stated).expect("the workspace is stated");
    let content = json!({"category": "FACT", "summary": "harbor", "rationale": ""});
    let memory = Memory {
        content: serde_json::from_value(content).unwrap(),
        writer: "assistant".to_owned(),
        lineage: "test".to_owned(),
        author: None,
        own: false,
    };
    let workspace = WORKSPACE.to_owned();
    let put = provider.seed(&Statement::Put { workspace, memory });
    let Stored { key, revision } = put.expect("the memory is seeded").expect("its pair");
    let mut gateway = Gateway::bound(&build.data_root());
    assert_eq!(gateway.refer(&key, 7, 1, &["harbor"]), "written");
    let asked = read("r-1", &gateway.handle, &key, revision);
    assert_eq!(gateway.process.exchange(&asked)["outcome"], "content");
    let erase = Statement::Erase {
        key: key.clone(),
        revision,
    };
    provider.seed(&erase).expect("the memory is erased");
    assert_eq!(gateway.process.exchange(&asked)["outcome"], "missing");
    assert_eq!(gateway.find("harbor"), pairs(&[(&key, 7)]));
    assert_eq!(gateway.process.finish().0, 0);
    provider.stop().expect("the daemon stops");
}

/// KTD12: a `refer` whose key or whose field the store's scan reads as a secret is `denied`, and nothing of it stands under
/// the data root. A reference that stands under the key stays as it was, and its order is not spent. The secret is made
/// up here. Rejects an answer `written` for what the store would mask, and an `unavailable`, which would have the host send
/// it again.
#[test]
fn a_reference_that_the_store_would_mask_is_denied_and_leaves_nothing() {
    let build = Build::new();
    let mut provider = opened(&build);
    let root = build.data_root();
    let secret = ["lantern", "!kq7-9"].concat();
    let shown = format!("GPG_PASSPHRASE={secret}");
    let link = format!("https://reader:{secret}@records.example/doc-1");
    let token = format!("https://records.example/doc-1?access_token={secret}");
    let mut gateway = Gateway::bound(&root);
    for (key, field) in [
        (&*shown, "harbor"),
        ("doc-1", &*shown),
        (&*link, "harbor"),
        (&*token, "harbor"),
    ] {
        assert_eq!(
            gateway.refer(key, 1, 1, &["harbor", field]),
            "denied",
            "{key}"
        );
    }
    assert_eq!(
        gateway.find("harbor lantern gpg_passphrase redacted secret"),
        []
    );
    for key in [&shown, &link, &token] {
        assert_eq!(gateway.retire(key, 1, 1), "missing");
    }
    assert_eq!(gateway.refer("doc-1", 1, 1, &["harbor"]), "written");
    assert_eq!(gateway.refer("doc-1", 2, 2, &["harbor", &shown]), "denied");
    assert_eq!(gateway.find("harbor"), pairs(&[("doc-1", 1)]));
    assert_eq!(gateway.retire("doc-1", 1, 1), "written");
    assert_eq!(gateway.find("harbor"), []);
    assert_eq!(gateway.refer("doc-1", 2, 2, &["harbor"]), "written");
    assert_eq!(gateway.process.finish().0, 0);
    provider.stop().expect("the daemon stops");
    assert_stand(&root, &[&secret], false);
    assert_stand(&root, &["doc-1"], true);
}
