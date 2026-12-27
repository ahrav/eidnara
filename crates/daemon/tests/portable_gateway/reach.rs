//! Version 2 of the contract on the gateway: one binding that a `reach` gives the memory of further workspaces. The
//! tests against [`Workspaces`], a double of the seam that keeps a store by root and each call it gets by its route,
//! hold what costs no call, what a refused `reach` leaves open, the end of one route and the one ranking. The tests
//! against the fixture daemon take its count of connections and its own store as their witnesses.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use portable_contract::{BindRequest, Candidate, FindRequest, ReachRequest, ReachSource, Request};
use portable_gateway::{
    CallFailed, Cause, Daemon as Seam, Gateway, GatewayConfig, Received, Rows, Served, Unreachable,
    serve, unmapped_root,
};
use serde_json::{Value, json};

use super::memory_off::{OFF, ON, checkout, project_tier, switch_memory};
use super::scripted::{find_request, json_lines, memory, page, read_request, resolved_entry};
use super::sequences::Rng;
use super::{
    BETA_ROOT, Daemon, ScriptedHost, bind_request, decoded, handle_of, put, seeded, start,
};

/// A route of the double: the root it was opened at, and whether the workspace's memory was off then.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Opened {
    root: PathBuf,
    is_off: bool,
}

/// A memory of the double: its commit, its object id, which is its key, and its summary.
type Stored = (i64, String, String);

/// What runs once, right behind the answer to a call.
type Behind = Box<dyn FnOnce(&mut Store) + Send>;

/// How a call fails; `None` is an answer that refuses the route's root.
type Fails = Option<CallFailed>;

/// What a further route's open meets: it fails, or it succeeds while something appears at the path, which refuses an
/// unmapped workspace.
enum AtOpen {
    Fail,
    Reserve(PathBuf),
}

#[derive(Default)]
struct Store {
    memories: BTreeMap<PathBuf, Vec<Stored>>,
    tip: i64,
    /// The workspaces whose memory is off, which a route reads as it opens.
    off: BTreeSet<PathBuf>,
    /// The routes that stand, in the order of their opens.
    open: Vec<Opened>,
    /// The connections a gateway took: one for each route that no other stood beside.
    connects: usize,
    /// What happens at a further route's open once as many as the count have opened.
    at_open: Option<(usize, AtOpen)>,
    /// Each call by its route's root and its kind, `page`, `heads` or `chain`.
    calls: Vec<(PathBuf, &'static str)>,
    /// How a call of the kind is answered on the route at the root.
    failing: Option<(PathBuf, &'static str, Fails)>,
    behind_next: Option<Behind>,
    /// The time a call takes on the clock, by its route's root.
    takes: BTreeMap<PathBuf, Duration>,
    elapsed: Duration,
}

/// A daemon that holds the memory of several workspaces, each under its root.
#[derive(Clone, Default)]
struct Workspaces(Arc<Mutex<Store>>);

impl Workspaces {
    fn store(&self) -> MutexGuard<'_, Store> {
        self.0.lock().unwrap()
    }

    /// Writes a memory of the unmapped `workspace` at the commit `seq`.
    fn write(&self, workspace: &str, seq: i64, id: &str, summary: &str) {
        self.store().write(workspace, seq, id, summary);
    }

    /// Records a call of `kind` and lets its time pass; what the store orders for it in place of its answer.
    fn called(
        &self,
        route: &Opened,
        kind: &'static str,
    ) -> Result<(), Result<Vec<u8>, CallFailed>> {
        let mut store = self.store();
        assert!(
            store.open.contains(route),
            "a call on a closed route: {route:?}"
        );
        store.calls.push((route.root.clone(), kind));
        let takes = store.takes.get(&route.root).copied().unwrap_or_default();
        store.elapsed += takes;
        match &store.failing {
            Some((root, failing, fails)) if *root == route.root && *failing == kind => {
                let refused = json!({"kind": "invalid", "reason": "project_mismatch"});
                let refused = json!({ "state": refused }).to_string().into_bytes();
                Err(fails.map_or(Ok(refused), Err))
            }
            _ => Ok(()),
        }
    }

    /// `answer` as the daemon sends it, with what is to run behind it run.
    fn answered(&self, answer: &Value) -> Vec<u8> {
        let behind = self.store().behind_next.take();
        if let Some(behind) = behind {
            behind(&mut self.store());
        }
        serde_json::to_vec(answer).unwrap()
    }
}

impl Store {
    fn write(&mut self, workspace: &str, seq: i64, id: &str, summary: &str) {
        let memories = self.memories.entry(unmapped_root(workspace)).or_default();
        memories.push((seq, id.to_owned(), summary.to_owned()));
        self.tip = self.tip.max(seq);
    }

    /// The memories the route is served, in serving order: none where its workspace's memory was off at its open.
    fn served(&self, route: &Opened) -> Vec<Stored> {
        let memories = (self.memories.get(&route.root)).filter(|_| !route.is_off);
        let mut memories = memories.cloned().unwrap_or_default();
        memories.sort_by(|one, next| (next.0, &one.1).cmp(&(one.0, &next.1)));
        memories
    }

    fn take(&mut self, root: &Path) -> Opened {
        let opened = Opened {
            root: root.to_owned(),
            is_off: self.off.contains(root),
        };
        self.open.push(opened.clone());
        opened
    }
}

impl Seam for Workspaces {
    type Route = Opened;

    async fn open(&self, root: &Path, _session: &str) -> Result<Opened, Unreachable> {
        let mut store = self.store();
        store.connects += 1;
        Ok(store.take(root))
    }

    async fn open_beside(
        &self,
        first: &Opened,
        root: &Path,
        _session: &str,
    ) -> Result<Opened, Unreachable> {
        let mut store = self.store();
        assert!(store.open.contains(first), "the binding's own route stands");
        match store.at_open.take() {
            Some((0, AtOpen::Fail)) => return Err(Unreachable::Down(Cause::RouteNotOpened)),
            Some((0, AtOpen::Reserve(path))) => std::fs::create_dir(path).unwrap(),
            Some((left, at_open)) => store.at_open = Some((left - 1, at_open)),
            None => {}
        }
        Ok(store.take(root))
    }

    async fn close_beside(&self, route: Opened) {
        let mut store = self.store();
        let position = store.open.iter().position(|open| *open == route);
        store.open.remove(position.expect("the route stands"));
    }

    async fn read(
        &self,
        route: &Opened,
        rows: Rows<'_>,
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let is_heads = matches!(rows, Rows::Objects { .. });
        if let Err(instead) = self.called(route, if is_heads { "heads" } else { "page" }) {
            return instead;
        }
        let store = self.store();
        let served = store.served(route).into_iter();
        let (as_of, served): (i64, Vec<Stored>) = match rows {
            Rows::Tip(_) => (store.tip, served.collect()),
            Rows::Next(next, _) => {
                let as_of = i64::try_from(next.as_of).unwrap();
                assert_eq!(
                    (next.created_commit_seq, next.object_id.as_str()),
                    (next.as_of + 1, ""),
                    "a page is whole, so none is read behind another"
                );
                (as_of, served.filter(|(seq, ..)| *seq <= as_of).collect())
            }
            Rows::Objects { ids, .. } => {
                let asked = |id: &str| ids.contains(&id);
                (store.tip, served.filter(|(_, id, _)| asked(id)).collect())
            }
        };
        drop(store);
        let rows = served
            .iter()
            .map(|(seq, id, summary)| memory(*seq, id, summary));
        let mut answer = page(rows.collect(), false).unwrap();
        // The daemon answers a route whose memory is off at 0, whatever the store's tip and whatever it is asked.
        answer["known_as_of"] = json!(if route.is_off { 0 } else { as_of });
        Ok(self.answered(&answer))
    }

    async fn chain(
        &self,
        route: &Opened,
        ids: &[&str],
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        if let Err(instead) = self.called(route, "chain") {
            return instead;
        }
        let served = self.store().served(route);
        let chains = ids.iter().map(|id| {
            if served.iter().any(|(_, served, _)| served == id) {
                resolved_entry(id, id, id, 1, true)
            } else {
                json!({"state": "absent"})
            }
        });
        let chains: Vec<Value> = chains.collect();
        Ok(self.answered(&json!({"chains": chains, "state": {"kind": "available"}})))
    }
}

/// The source of the candidates a Find carries.
const HOST: &str = "host_records";

fn candidate(key: &str, text: &str) -> Candidate {
    Candidate {
        source: HOST.to_owned(),
        key: key.to_owned(),
        revision: 1,
        fields: vec![text.to_owned()],
    }
}

/// A Bind of the workspace `own` at version 2 that allows Find, Read and a `reach` of `aliases`, and `host_records`.
fn bind_of(own: &str, aliases: &[&str]) -> BindRequest {
    let sources = ["memory", HOST].iter().chain(aliases);
    BindRequest {
        sources: sources.map(|source| (*source).to_owned()).collect(),
        operations: ["find", "read", "reach"].map(str::to_owned).to_vec(),
        ..bind_request("b-1", &[1, 2], own, "p-1")
    }
}

/// A `reach` that maps each alias to the unmapped workspace beside it.
fn reach_of(handle: &str, entries: &[(&str, &str)]) -> ReachRequest {
    let entries = entries.iter().map(|(source, workspace)| ReachSource {
        source: (*source).to_owned(),
        workspace: (*workspace).to_owned(),
        directory: None,
        existing_project: false,
    });
    ReachRequest {
        request_id: "h-1".to_owned(),
        handle: handle.to_owned(),
        sources: entries.collect(),
    }
}

/// A Find of `query` over `sources`.
fn find_over(handle: &str, sources: &[&str], query: &str, limit: u32) -> FindRequest {
    FindRequest {
        sources: sources.iter().map(|source| (*source).to_owned()).collect(),
        ..find_request(handle, query, limit, 1000)
    }
}

/// A gateway on the double, bound to `ws-own`, with the binding's handle.
struct Bound {
    gateway: Gateway<Workspaces>,
    double: Workspaces,
    handle: String,
    /// What a Find of `host_records` carries.
    candidates: Vec<Candidate>,
    began: Instant,
    scratch: tempfile::TempDir,
}

impl Bound {
    async fn new(double: &Workspaces, bind: &BindRequest) -> Self {
        let scratch = tempfile::tempdir().unwrap();
        let config = GatewayConfig::new(scratch.path().join("connection.json"))
            .with_home(None)
            .with_reserved_probe(scratch.path().join("reserved"));
        let (began, clock) = (Instant::now(), double.clone());
        let mut gateway = Gateway::with_daemon(config, double.clone())
            .with_clock(move || began + clock.store().elapsed);
        let handle = handle_of(&gateway.bind(bind).await);
        Self {
            gateway,
            double: double.clone(),
            handle,
            candidates: Vec::new(),
            began,
            scratch,
        }
    }

    /// [`Bound::new`] behind a `reach` that maps each alias to the workspace beside it.
    async fn reached(double: &Workspaces, entries: &[(&str, &str)]) -> Self {
        let aliases: Vec<&str> = entries.iter().map(|(alias, _)| *alias).collect();
        let mut bound = Self::new(double, &bind_of("ws-own", &aliases)).await;
        assert_eq!(bound.reach(entries).await, json!({"outcome": "reached"}));
        bound.double.store().calls.clear();
        bound
    }

    /// The answer to a `reach` under the binding's handle, without its request id.
    async fn reach(&mut self, entries: &[(&str, &str)]) -> Value {
        let answer = self.gateway.reach(&reach_of(&self.handle, entries)).await;
        without_id(serde_json::to_value(answer).unwrap(), "h-1")
    }

    async fn find(&self, sources: &[&str], query: &str, limit: u32) -> Value {
        let received = Received {
            at: self.began + self.double.store().elapsed,
            unix_ms: 1_000_000,
        };
        let mut request = find_over(&self.handle, sources, query, limit);
        let is_host = sources.contains(&HOST);
        request.candidates = is_host.then(|| self.candidates.clone());
        let answer = self.gateway.find(&request, received).await;
        without_id(serde_json::to_value(answer).unwrap(), "f-1")
    }

    async fn read(&self, source: &str, key: &str) -> Value {
        let mut request = read_request(&self.handle, key, 1, 1000);
        request.source = source.to_owned();
        let received = self.began + self.double.store().elapsed;
        let answer = self.gateway.read(&request, received).await;
        without_id(serde_json::to_value(answer).unwrap(), "r-1")
    }

    /// Serves `requests` as lines, and answers how the serving ended, the answers and the log.
    async fn serve(&mut self, requests: &[Request]) -> (Served, Vec<Value>, Vec<Value>) {
        let lines = requests
            .iter()
            .map(|request| json!(request).to_string() + "\n");
        let input: String = lines.collect();
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let served = serve(&mut self.gateway, input.as_bytes(), &mut output, &mut log);
        (served.await.unwrap(), json_lines(output), json_lines(log))
    }
}

fn without_id(mut answer: Value, id: &str) -> Value {
    assert_eq!(
        answer.as_object_mut().unwrap().remove("request_id"),
        Some(json!(id))
    );
    answer
}

fn found(results: &[(&str, &str)], reports: Vec<Value>) -> Value {
    let results = results.iter().map(|(source, key)| {
        let mut result = json!({"source": source, "key": key, "revision": 1});
        if *source != HOST {
            result["label"] = json!("inferred");
        }
        result
    });
    json!({"results": results.collect::<Vec<_>>(), "sources": reports})
}

fn complete(source: &str) -> Value {
    json!({"source": source, "outcome": "complete", "freshness": "current"})
}

fn late(source: &str) -> Value {
    json!({"source": source, "outcome": "partial", "gap": "deadline", "freshness": "current"})
}

fn word(source: &str, outcome: &str) -> Value {
    json!({"source": source, "outcome": outcome})
}

/// AU2, I4: a `reach` refused at its ninth entry, by an open that fails and by an identity that no longer stands behind
/// its open, closes each route it opened, maps nothing and leaves the binding open to a later one. That one maps all
/// nine on the binding's one connection, and a second behind it is `denied` and changes nothing.
#[tokio::test]
async fn a_reach_refused_at_its_ninth_entry_leaves_no_route_open_and_a_later_one_maps() {
    let double = Workspaces::default();
    double.write("w-9", 1, "in-9", "alpha");
    let aliases = ["s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9"];
    let workspaces = [
        "w-1", "w-2", "w-3", "w-4", "w-5", "w-6", "w-7", "w-8", "w-9",
    ];
    let entries: Vec<(&str, &str)> = aliases.into_iter().zip(workspaces).collect();
    let mut bound = Bound::new(&double, &bind_of("ws-own", &aliases)).await;
    let own = double.store().open.clone();
    let reserved = bound.scratch.path().join("reserved");
    for (at_open, refusal) in [
        (AtOpen::Fail, "daemon_unreachable"),
        (AtOpen::Reserve(reserved.clone()), "reserved_path_present"),
    ] {
        double.store().at_open = Some((8, at_open));
        assert_eq!(bound.reach(&entries).await, json!({"refusal": refusal}));
        assert!(
            double.store().at_open.is_none(),
            "the ninth route was asked for"
        );
        assert_eq!(double.store().open, own, "{refusal}");
        let denied = aliases.map(|alias| word(alias, "denied")).to_vec();
        assert_eq!(bound.find(&aliases, "alpha", 8).await, found(&[], denied));
        assert!(double.store().calls.is_empty());
    }
    std::fs::remove_dir(reserved).unwrap();
    assert_eq!(bound.reach(&entries).await, json!({"outcome": "reached"}));
    let open = double.store().open.clone();
    assert_eq!((open.len(), double.store().connects), (10, 1));
    let ninth = bound.find(&["s9"], "alpha", 8).await;
    assert_eq!(ninth, found(&[("s9", "in-9")], vec![complete("s9")]));
    assert_eq!(
        bound.reach(&[("s1", "w-9")]).await,
        json!({"outcome": "denied"})
    );
    assert_eq!(double.store().open, open);
    assert_eq!(bound.find(&["s9"], "alpha", 8).await, ninth);
}

/// AU2: each check of a `reach` that needs no daemon runs for all of its entries ahead of the first open. The entry at
/// fault stands last here, and no route opens for the ones ahead of it.
#[tokio::test]
async fn a_reach_that_fails_a_check_of_its_last_entry_opens_no_route() {
    let double = Workspaces::default();
    let aliases = ["a", "b"];
    let bind = bind_of("ws-own", &aliases);
    let mut bound = Bound::new(&double, &bind).await;
    let last = |source: &str, workspace: &str, directory: Option<&str>| {
        let mut request = reach_of(&bound.handle, &[("a", "w-a"), (source, workspace)]);
        request.sources[1].directory = directory.map(str::to_owned);
        request.sources[1].existing_project = directory.is_some();
        request
    };
    let mut unresolved = last("unlisted", "w-b", None);
    unresolved.sources[0].directory = Some("/absent-directory".to_owned());
    unresolved.sources[0].existing_project = true;
    let another = reach_of("another-handle", &[("a", "w-a")]);
    let (malformed, absent) = ("malformed_request", Some("/absent-directory"));
    let cases = [
        // `denied` is decided ahead of any workspace, that of the first entry too.
        (unresolved, "outcome", "denied"),
        (another, "outcome", "denied"),
        (last("unlisted", "w-b", None), "outcome", "denied"),
        (last("b", "w-a", None), "refusal", malformed),
        (last("b", "ws-own", None), "refusal", malformed),
        (last("b", "w-b", Some("relative")), "refusal", malformed),
        (last("b", "w-b", absent), "refusal", "directory_unresolved"),
    ];
    for (request, member, word) in cases {
        let answer = bound.gateway.reach(&request).await;
        let answer = without_id(serde_json::to_value(answer).unwrap(), "h-1");
        assert_eq!(answer, json!({ member: word }), "{request:?}");
        assert_eq!(double.store().open.len(), 1, "{request:?}");
    }
    let no_word = BindRequest {
        operations: vec!["find".to_owned(), "read".to_owned()],
        ..bind.clone()
    };
    let version_1 = BindRequest {
        versions: vec![1],
        ..bind
    };
    for bind in [no_word, version_1] {
        let double = Workspaces::default();
        let mut bound = Bound::new(&double, &bind).await;
        assert_eq!(
            bound.reach(&[("a", "w-a")]).await,
            json!({"outcome": "denied"}),
            "{bind:?}"
        );
        assert_eq!(double.store().open.len(), 1);
    }
}

/// SC1, I2: a source the binding does not reach answers `denied` with no call to the daemon, for a key that stands in
/// the workspace a later `reach` could map and for one never written alike: an alias Bind did not list, one that no
/// `reach` mapped, and each alias of a binding whose Bind lists no `memory`. The alias that is mapped is the control.
#[tokio::test]
async fn a_source_not_reached_is_denied_with_no_call() {
    let double = Workspaces::default();
    double.write("w-a", 1, "in-a", "alpha");
    double.write("w-b", 2, "in-b", "alpha");
    double.write("ws-own", 3, "own", "alpha");
    let bind = BindRequest {
        sources: vec!["a".to_owned(), "b".to_owned()],
        ..bind_of("ws-own", &[])
    };
    let mut bound = Bound::new(&double, &bind).await;
    assert_eq!(
        bound.reach(&[("a", "w-a")]).await,
        json!({"outcome": "reached"})
    );
    let sources = ["memory", "b", "unlisted"];
    let denied = sources.map(|source| word(source, "denied")).to_vec();
    assert_eq!(bound.find(&sources, "alpha", 4).await, found(&[], denied));
    for source in sources {
        for key in ["in-a", "in-b", "own", "never-written"] {
            assert_eq!(
                bound.read(source, key).await,
                json!({"outcome": "denied"}),
                "{source} {key}"
            );
        }
    }
    assert!(double.store().calls.is_empty());
    let beside = bound.find(&["b", "a"], "alpha", 4).await;
    assert_eq!(
        beside,
        found(&[("a", "in-a")], vec![word("b", "denied"), complete("a")])
    );
    let calls = std::mem::take(&mut double.store().calls);
    assert!(
        calls.iter().all(|(root, _)| *root == unmapped_root("w-a")),
        "{calls:?}"
    );
}

/// SC1: the end of an alias's own route at whichever call shows it, and the daemon's refusal of its root, make that
/// source `unavailable` alone: the others
/// answer, no record takes the place of one it had in the cut, and the gateway serves on. The end of the connection
/// at a call on that route, and the end of the Bind's own route, answer every source `unavailable` and end the gateway.
#[tokio::test]
async fn a_route_lost_alone_is_its_sources_loss_and_a_lost_connection_the_gateways() {
    let double = Workspaces::default();
    double.write("w-b", 4, "in-b", "alpha bravo");
    double.write("w-a", 3, "in-a", "alpha");
    double.write("ws-own", 2, "own", "alpha");
    double.write("ws-own", 1, "below", "alpha");
    let entries = [("a", "w-a"), ("b", "w-b")];
    let sources = ["memory", "a", "b", HOST];
    let candidates = vec![candidate("two", "bravo alpha"), candidate("one", "alpha")];
    let (own, alias) = (unmapped_root("ws-own"), unmapped_root("w-b"));
    let ended = Some(CallFailed::RouteEnded);
    for (kind, fails) in [
        ("page", ended),
        ("chain", ended),
        ("heads", ended),
        ("page", None),
    ] {
        double.store().failing = None;
        let mut bound = Bound::reached(&double, &entries).await;
        bound.candidates.clone_from(&candidates);
        double.store().failing = Some((alias.clone(), kind, fails));
        // Ahead of the cut a lost source leaves its place to the next record, and behind it to none.
        let mut results = vec![(HOST, "two"), ("a", "in-a"), ("memory", "own")];
        results.extend((kind == "page").then_some(("memory", "below")));
        let reports = vec![
            complete("memory"),
            complete("a"),
            word("b", "unavailable"),
            complete(HOST),
        ];
        assert_eq!(
            bound.find(&sources, "alpha bravo", 4).await,
            found(&results, reports),
            "{kind} {fails:?}"
        );
    }
    for (root, kind, failed, ended) in [
        (&alias, "chain", CallFailed::RouteEnded, Served::Ended),
        (&alias, "page", CallFailed::Unanswered, Served::Lost),
        (&alias, "chain", CallFailed::Unanswered, Served::Lost),
        (&own, "chain", CallFailed::RouteEnded, Served::Lost),
    ] {
        double.store().failing = None;
        let mut bound = Bound::reached(&double, &entries).await;
        let mut find = find_over(&bound.handle, &sources, "alpha bravo", 4);
        find.candidates = Some(candidates.clone());
        let mut read = read_request(&bound.handle, "in-a", 1, 1000);
        read.source = "a".to_owned();
        double.store().failing = Some((root.clone(), kind, Some(failed)));
        let (served, answers, _) = bound
            .serve(&[Request::Find(find), Request::Read(read)])
            .await;
        assert_eq!(served, ended, "{failed:?} on {root:?}");
        if ended == Served::Lost {
            let unavailable = sources.map(|source| word(source, "unavailable")).to_vec();
            assert_eq!(
                without_id(answers[0].clone(), "f-1"),
                found(&[], unavailable)
            );
            assert_eq!(answers.len(), 1, "no line is answered behind the loss");
        } else {
            assert_eq!(answers[1]["outcome"], "content", "{}", answers[1]);
            assert_eq!(
                bound.read("b", "in-b").await,
                json!({"outcome": "unavailable"})
            );
        }
    }
}

/// SC2: one Find over four reached workspaces answers one list, cut once: by the count of terms, then the recency, then
/// the source's place in the Find, which the ids here run against. At limit 1 the best record stands in the last source.
/// A record that is written behind the first source's scan, and that would stand first, is no result: every source is
/// read at the state the first was.
#[tokio::test]
async fn one_find_over_four_workspaces_ranks_them_at_one_state_and_cuts_once() {
    let double = Workspaces::default();
    for (workspace, id) in [("w-a", "z"), ("w-b", "y"), ("w-c", "x"), ("w-d", "w")] {
        double.write(workspace, 7, id, "alpha");
    }
    double.write("w-d", 3, "best", "alpha bravo");
    let entries = [("a", "w-a"), ("b", "w-b"), ("c", "w-c"), ("d", "w-d")];
    let bound = Bound::reached(&double, &entries).await;
    let order = ["a", "b", "c", "d"];
    let ranked = [
        ("d", "best"),
        ("a", "z"),
        ("b", "y"),
        ("c", "x"),
        ("d", "w"),
    ];
    let reports = order.map(complete).to_vec();
    for limit in [5, 4, 2, 1] {
        double.store().behind_next = Some(Box::new(|store| {
            store.write("w-b", 8, "written-behind", "alpha bravo");
        }));
        let answer = bound.find(&order, "alpha bravo", limit).await;
        assert_eq!(
            answer,
            found(&ranked[..limit as usize], reports.clone()),
            "limit {limit}"
        );
        let mut store = double.store();
        assert_eq!(store.tip, 8, "the record was written");
        store.memories.get_mut(&unmapped_root("w-b")).unwrap().pop();
        store.tip = 7;
    }
    let turned = ["d", "c", "b", "a"];
    let ranked = [
        ("d", "best"),
        ("d", "w"),
        ("c", "x"),
        ("b", "y"),
        ("a", "z"),
    ];
    let answer = bound.find(&turned, "alpha bravo", 5).await;
    assert_eq!(answer, found(&ranked, turned.map(complete).to_vec()));
}

/// SC2 over drawn stores: a Find of sources in a drawn order, the host's candidates among them, answers what one sort
/// of all their records gives, by the
/// count of terms, the commit, the source's place and the id. A candidate has no commit and stands behind each memory
/// that holds as many terms. Commits are drawn from a few, so equal ranks are common.
#[tokio::test]
async fn a_find_over_drawn_workspaces_answers_the_one_sort_of_their_records() {
    const WORDS: [&str; 4] = ["alpha", "bravo", "charlie", "delta"];
    let entries = [("a", "w-a"), ("b", "w-b"), ("c", "w-c"), ("d", "w-d")];
    let mut ties = 0;
    for seed in 0..300 {
        let mut rng = Rng(seed);
        let double = Workspaces::default();
        let mut order: Vec<&str> = Vec::new();
        for source in ["a", "b", "c", "d", HOST] {
            order.insert(rng.below(order.len() + 1), source);
        }
        order.truncate(1 + rng.below(5));
        let mut candidates = Vec::new();
        let mut expected = Vec::new();
        for number in 0..rng.below(20) {
            let words = WORDS.into_iter().filter(|_| rng.chance(50));
            let words: Vec<&str> = words.collect();
            let text = format!("{} noted", words.join(" "));
            let id = format!("{:02x}-{number}", rng.below(256));
            let mut seq = 1 + rng.below(3) as i64;
            let source = if rng.chance(25) {
                candidates.push(candidate(&id, &text));
                // Behind each memory that holds as many terms.
                seq = 0;
                HOST
            } else {
                let (alias, workspace) = rng.pick(&entries);
                double.write(workspace, seq, &id, &text);
                alias
            };
            let matched = words.iter().filter(|word| **word != "delta").count();
            if let Some(place) = order.iter().position(|asked| *asked == source)
                && matched > 0
            {
                expected.push((3 - matched, 3 - seq, place, id));
            }
        }
        expected.sort();
        let ranks = |one: &(usize, i64, usize, String)| (one.0, one.1);
        ties += expected
            .windows(2)
            .filter(|pair| ranks(&pair[0]) == ranks(&pair[1]))
            .count();
        let limit = 1 + rng.below(8);
        let results = expected.iter().take(limit);
        let results: Vec<(&str, &str)> = results
            .map(|(_, _, place, id)| (order[*place], id.as_str()))
            .collect();
        let mut bound = Bound::reached(&double, &entries).await;
        bound.candidates = candidates;
        let answer = bound
            .find(&order, "alpha bravo charlie", limit as u32)
            .await;
        let reports = order.iter().map(|source| complete(source)).collect();
        assert_eq!(answer, found(&results, reports), "seed {seed}");
    }
    assert!(ties > 100, "{ties} equal ranks were drawn");
}

/// The sources of a Find share its one budget. A source that was decided ahead of the deadline keeps its report; one
/// with a record that waits for its key at the deadline is `partial`, and no memory is a result; one whose turn comes on
/// a spent budget is `unavailable`, since no page of it was read.
#[tokio::test]
async fn the_sources_of_a_find_share_one_deadline() {
    let double = Workspaces::default();
    double.write("w-a", 1, "in-a", "no term of the query");
    double.write("w-b", 2, "in-b", "alpha");
    double.write("w-c", 3, "in-c", "alpha");
    double.write("w-d", 4, "in-d", "alpha");
    let entries = [("a", "w-a"), ("b", "w-b"), ("c", "w-c"), ("d", "w-d")];
    let unread = |source: &str| word(source, "unavailable");
    let cases = [
        (
            1000,
            4,
            vec![complete("a"), late("b"), unread("c"), unread("d")],
        ),
        // The page of `c` is read in time and its key is not.
        (600, 4, vec![complete("a"), late("b"), late("c")]),
        (600, 1, vec![complete("a"), complete("b"), late("c")]),
        (600, 1, vec![complete("a"), late("c"), complete("b")]),
        // The candidate was decided ahead of the scans, and stands in the cut behind `c`.
        (600, 2, vec![late("c"), complete(HOST), complete("a")]),
    ];
    for (takes_ms, limit, reports) in cases {
        double.store().takes.clear();
        let mut bound = Bound::reached(&double, &entries).await;
        bound.candidates = vec![candidate("mine", "alpha")];
        let takes = Duration::from_millis(takes_ms);
        double.store().takes.insert(unmapped_root("w-c"), takes);
        let sources = reports
            .iter()
            .map(|report| report["source"].as_str().unwrap().to_owned());
        let sources: Vec<String> = sources.collect();
        let sources: Vec<&str> = sources.iter().map(String::as_str).collect();
        let results: &[(&str, &str)] = if sources.contains(&HOST) {
            &[(HOST, "mine")]
        } else {
            &[]
        };
        let answer = bound.find(&sources, "alpha", limit).await;
        assert_eq!(
            answer,
            found(results, reports),
            "{takes_ms} ms at limit {limit} over {sources:?}"
        );
    }
}

/// An alias whose memory is off when the `reach` maps it answers as Bind's own workspace does whose memory was off at
/// the Bind, and both keep that until the binding ends. Beside a source whose memory is on, in either order, it hides
/// none of that one's records. A `reach` behind the change is the control.
#[tokio::test]
async fn an_alias_whose_memory_is_off_answers_as_binds_own_workspace_does() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    double.write("w-a", 2, "in-a", "alpha");
    let off = ["ws-own", "w-a"].map(unmapped_root);
    double.store().off = off.into();
    let bound = Bound::reached(&double, &[("a", "w-a")]).await;
    double.store().off.clear();
    for (source, key) in [("memory", "own"), ("a", "in-a")] {
        assert_eq!(
            bound.find(&[source], "alpha", 4).await,
            found(&[], vec![complete(source)])
        );
        assert_eq!(bound.read(source, key).await, json!({"outcome": "missing"}));
    }
    let on = Bound::reached(&double, &[("a", "w-a")]).await;
    double.store().off = [unmapped_root("w-a")].into();
    let one_off = Bound::reached(&double, &[("a", "w-a")]).await;
    let own = ("memory", "own");
    for order in [["memory", "a"], ["a", "memory"]] {
        let reports = order.map(complete).to_vec();
        let answer = one_off.find(&order, "alpha", 4).await;
        assert_eq!(answer, found(&[own], reports.clone()));
        let answer = on.find(&order, "alpha", 4).await;
        assert_eq!(answer, found(&[("a", "in-a"), own], reports));
    }
    // The source that is off has read a page when it is asked once more behind the first snapshot, so a failure there is a
    // gap in it, and the deadline there changes none of its report.
    let interrupted = json!({"source": "a", "outcome": "partial", "gap": "read_interrupted", "freshness": "current"});
    let fails: Behind = Box::new(|store| {
        store.failing = Some((unmapped_root("w-a"), "page", Some(CallFailed::Answered)));
    });
    let outlasts: Behind = Box::new(|store| {
        let takes = Duration::from_millis(1000);
        store.takes.insert(unmapped_root("w-a"), takes);
    });
    for (behind, results, reports) in [
        (fails, &[own][..], vec![interrupted, complete("memory")]),
        (outlasts, &[], vec![complete("a"), late("memory")]),
    ] {
        double.store().failing = None;
        double.store().behind_next = Some(behind);
        let answer = one_off.find(&["a", "memory"], "alpha", 4).await;
        assert_eq!(answer, found(results, reports));
    }
}

/// The first commit a store ever has lands between two scans of one Find. The store had none when the Find began, so
/// that is the one state it answers from: no record of the commit is a result, whichever source is read behind it. A
/// Find behind the commit is the control.
#[tokio::test]
async fn a_find_that_the_stores_first_commit_races_answers_from_the_store_without_it() {
    for order in [["a", "b"], ["b", "a"]] {
        let double = Workspaces::default();
        let mut bound = Bound::reached(&double, &[("a", "w-a"), ("b", "w-b")]).await;
        bound.candidates = vec![candidate("mine", "alpha")];
        double.store().behind_next = Some(Box::new(|store| {
            store.write("w-a", 1, "in-a", "alpha");
            store.write("w-b", 1, "in-b", "alpha");
        }));
        // At limit 1 a memory of the commit would take the candidate's place.
        let answer = bound.find(&[order[0], order[1], HOST], "alpha", 1).await;
        let with_host = [order[0], order[1], HOST].map(complete).to_vec();
        assert_eq!(answer, found(&[(HOST, "mine")], with_host));
        let reports = order.map(complete).to_vec();
        let behind = order.map(|source| (source, ["in-a", "in-b"][usize::from(source == "b")]));
        assert_eq!(
            bound.find(&order, "alpha", 4).await,
            found(&behind, reports)
        );
    }
}

/// The line loop answers each `reach`, and its log names the answer's word, why a well-formed one is malformed and the
/// step that failed behind `daemon_unreachable`, and no alias, workspace or handle. A Find is logged by the
/// least report among the sources it searched, an alias's among them, and as `denied` where it searched none.
#[tokio::test]
async fn serve_answers_a_reach_and_logs_its_word_and_no_name() {
    let double = Workspaces::default();
    let aliases = ["alias_one", "alias_two"];
    let mut bound = Bound::new(&double, &bind_of("ws-own", &aliases)).await;
    double.store().at_open = Some((1, AtOpen::Fail));
    let handle = bound.handle.clone();
    let reach = |entries: &[(&str, &str)]| Request::Reach(reach_of(&handle, entries));
    let both = reach(&[("alias_one", "w-one"), ("alias_two", "w-two")]);
    let find = |sources: &[&str]| Request::Find(find_over(&handle, sources, "alpha", 4));
    let requests = [
        reach(&[("alias_one", "w-one"), ("alias_two", "w-one")]),
        both.clone(),
        both.clone(),
        both,
        find(&["unlisted", "alias_two"]),
        find(&["unlisted"]),
        find(&["unlisted", "memory"]),
    ];
    let (served, answers, log) = bound.serve(&requests).await;
    assert_eq!(served, Served::Ended);
    let words = ["refusal", "refusal", "outcome", "outcome"];
    for ((answer, note), member) in answers.iter().zip(&log).zip(words) {
        assert_eq!(answer[member], note["outcome"]);
        assert_eq!(answer.as_object().unwrap().len(), 2, "{answer}");
    }
    let mut notes = log.clone();
    for note in &mut notes {
        let note = note.as_object_mut().unwrap();
        note.retain(|member, _| ["outcome", "fault", "cause"].contains(&member.as_str()));
    }
    let fault = json!({"what": "out_of_range", "member": "sources"});
    assert_eq!(
        notes,
        [
            json!({"outcome": "malformed_request", "fault": fault}),
            json!({"outcome": "daemon_unreachable", "cause": "route_not_opened"}),
            json!({"outcome": "reached"}),
            json!({"outcome": "denied"}),
            json!({"outcome": "complete"}),
            json!({"outcome": "denied"}),
            json!({"outcome": "complete"}),
            json!({}),
        ]
    );
    let log = json!(log).to_string();
    for name in ["alias_", "w-one", "w-two", "ws-own", &handle] {
        assert!(!log.contains(name), "the log holds {name}");
    }
}

/// KTD11 on the daemon: a binding that reached 16 workspaces holds one connection by the daemon's own count, serves the
/// memory of each, and gives that connection back when it closes.
#[tokio::test]
async fn a_binding_that_reached_sixteen_workspaces_holds_one_connection() {
    let daemon = Daemon::start().await;
    let names: Vec<(String, String)> = (1..=16)
        .map(|number| (format!("s{number:02}"), format!("ws-{number:02}")))
        .collect();
    let mut keys = BTreeSet::new();
    for (alias, workspace) in &names {
        let written = seeded(&daemon, workspace, &put("note", "the lantern is lit")).await;
        keys.insert((alias.clone(), written.object_id));
    }
    let entries = names
        .iter()
        .map(|(alias, workspace)| (alias.as_str(), workspace.as_str()));
    let entries: Vec<(&str, &str)> = entries.collect();
    let aliases: Vec<&str> = entries.iter().map(|(alias, _)| *alias).collect();
    let bind = BindRequest {
        sources: aliases.iter().map(|alias| (*alias).to_owned()).collect(),
        ..bind_of("ws-own", &[])
    };
    let (activated, ended) = (
        daemon.activated_connections().await,
        daemon.ended_connections().await,
    );
    let mut gateway = daemon.gateway().with_clock(start);
    let handle = handle_of(&gateway.bind(&bind).await);
    let answer = gateway.reach(&reach_of(&handle, &entries)).await;
    let answer = serde_json::to_value(answer).unwrap();
    assert_eq!(answer, json!({"request_id": "h-1", "outcome": "reached"}));
    let request = FindRequest {
        deadline_ms: 5000,
        ..find_over(&handle, &aliases, "lantern", 32)
    };
    let answer = decoded(&super::find(&gateway, &request).await);
    let results = answer["results"].as_array().unwrap().iter().map(|result| {
        let text = |member: &str| result[member].as_str().unwrap().to_owned();
        (text("source"), text("key"))
    });
    assert_eq!(results.collect::<BTreeSet<_>>(), keys, "{answer}");
    assert_eq!(daemon.activated_connections().await, activated + 1);
    assert_eq!(daemon.ended_connections().await, ended);
    gateway.close().await;
    daemon.await_ended_connections(ended + 1).await;
}

/// The daemon reads the memory switch of an alias's project when the `reach` maps it: an alias mapped while the
/// project's own configuration turns memory off finds and reads nothing of it until its binding ends, while the source
/// beside it answers from its own memory in either order, and one mapped
/// behind the change back finds the memory that stood there all along.
#[tokio::test]
async fn an_alias_keeps_the_memory_switch_that_its_reach_read() {
    let daemon = Daemon::start().await;
    let project = checkout(&daemon, "checkout");
    daemon.plugin_put(&project, "kept").await;
    daemon.plugin_put(&unmapped_root("ws-own"), "own").await;
    let tier = project_tier(&daemon, &project);
    let mut gateways = Vec::new();
    for config in [OFF, ON] {
        switch_memory(&daemon, &project, &tier, config).await;
        let mut gateway = daemon.gateway().with_clock(start);
        let handle = handle_of(&gateway.bind(&bind_of("ws-own", &["team"])).await);
        let mut reach = reach_of(&handle, &[("team", "ws-team")]);
        reach.sources[0].directory = Some(project.to_str().unwrap().to_owned());
        reach.sources[0].existing_project = true;
        let answer = serde_json::to_value(gateway.reach(&reach).await).unwrap();
        assert_eq!(answer["outcome"], "reached", "{answer}");
        gateways.push((gateway, handle));
    }
    for ((gateway, handle), is_on) in gateways.iter().zip([false, true]) {
        let expected: &[(&str, &str)] = &[("memory", "own"), ("team", "kept")];
        let expected = if is_on { expected } else { &expected[..1] };
        for order in [["memory", "team"], ["team", "memory"]] {
            let mut find = find_over(handle, &order, "plugin", 4);
            find.deadline_ms = 5000;
            let answer = decoded(&super::find(gateway, &find).await);
            assert_eq!(
                without_id(answer, "f-1"),
                found(expected, order.map(complete).to_vec())
            );
        }
        let mut read = read_request(handle, "kept", 1, 5000);
        read.source = "team".to_owned();
        let answer = serde_json::to_value(gateway.read(&read, start()).await).unwrap();
        let expected = if is_on { "content" } else { "missing" };
        assert_eq!(answer["outcome"], expected, "{answer}");
    }
}

/// AU2 on the wire: a `reach` refused behind its last open closes each route it opened on the daemon's side and leaves
/// Bind's own standing. Each alias's route carries the root of its workspace and the session of
/// that workspace with Bind's principal and host session.
#[tokio::test]
async fn a_refused_reach_ends_its_routes_on_the_host_and_no_other() {
    // `printf` of the tag and the three parts, each behind its length as eight bytes, into `sha256sum`.
    const BETA_SESSION: &str =
        "gw-5b9d66f7a05d4e9dee2a614ced6c21653f376c6d71307f3714f20655c34c971c";
    let host = ScriptedHost::start();
    let mut gateway = Gateway::new(host.config());
    let handle = handle_of(&gateway.bind(&bind_of("ws-alpha", &["a", "b"])).await);
    let reserved = host.config().reserved_probe().to_owned();
    let (script, path) = (Arc::clone(&host.script), reserved.clone());
    *host.script.before_answer.lock().unwrap() = Some(Box::new(move || {
        if script.opens.lock().unwrap().len() == 3 {
            std::fs::create_dir(&path).unwrap();
        }
    }));
    let reach = reach_of(&handle, &[("a", "ws-beta"), ("b", "ws-gamma")]);
    let answer = serde_json::to_value(gateway.reach(&reach).await).unwrap();
    assert_eq!(answer["refusal"], "reserved_path_present", "{answer}");
    host.await_ended(2).await;
    let (_, alias) = host.opens().swap_remove(1);
    assert_eq!(alias.project_root.as_os_str(), BETA_ROOT);
    assert_eq!(alias.session, BETA_SESSION);
    std::fs::remove_dir(reserved).unwrap();
    let answer = serde_json::to_value(gateway.reach(&reach).await).unwrap();
    assert_eq!(answer["outcome"], "reached", "{answer}");
    // Bind's own route and the two that stand now end with the gateway.
    host.await_ended(2).await;
    gateway.close().await;
    host.await_ended(5).await;
}
