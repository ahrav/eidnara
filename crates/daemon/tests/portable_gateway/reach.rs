//! Version 2 of the contract on the gateway: one binding that a `reach` gives the memory of further workspaces. The
//! tests against [`Workspaces`], a double of the seam that keeps a store by root and each call it gets by its route,
//! hold what costs no call, what a refused `reach` leaves open, the end of one route and the one ranking. The tests
//! against the fixture daemon take its count of connections and its own store as their witnesses.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use portable_contract::{
    BindAnswer, BindRequest, Candidate, FindRequest, Operation, ReachRequest, ReachSource, Request,
};
use portable_gateway::{
    CallFailed, CaptureStep, Cause, Daemon as Seam, Gateway, GatewayConfig, Received, Rows, Served,
    Unreachable, Wire, serve, unmapped_root,
};
use serde_json::{Value, json};

use super::config_faults::{Beside, assert_both_stored};
use super::memory_off::{
    KEPT, OFF, ON, UNMAPPED, checkout, end, off, project_tier, switch_memory, user_tier,
};
use super::scripted::{
    Fixture, find_request, json_lines, memory, page, read_request, resolved_entry,
};
use super::sequences::Rng;
use super::{
    ALPHA_ROOT, BETA_ROOT, Daemon, ScriptedHost, bind_request, decoded, handle_of, put, scope_of,
    seeded, start,
};
use crate::support::gateway_process::private_dir;

/// A route of the double: the root it was opened at, the principal it names, and whether the workspace's memory was off
/// then.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Opened {
    pub(super) root: PathBuf,
    principal: Option<String>,
    is_off: bool,
}

/// A memory of the double: its commit, its object id, which is its key where [`Store::keys`] holds no other, and its summary.
type Stored = (i64, String, String);

/// What runs once, right behind the answer to a call of the kind, with as many of the kind answered ahead of it.
type Behind = (usize, &'static str, Box<dyn FnOnce(&mut Store) + Send>);

/// How a call fails; `None` is an answer that refuses the route's root.
type Fails = Option<CallFailed>;

/// What a further route's open meets: it fails with the cause, it never ends, or it succeeds while something appears at
/// the path, which refuses an unmapped workspace.
pub(super) enum AtOpen {
    Fail(Cause),
    /// The connect finds no free connection, at this attempt and at each one behind it.
    Busy,
    Pend,
    Reserve(PathBuf),
}

/// What a close meets where it does not end its route alone.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AtClose {
    Pend,
    EndConnection,
}

#[derive(Default)]
pub(super) struct Store {
    memories: BTreeMap<PathBuf, Vec<Stored>>,
    tip: i64,
    /// The workspaces whose memory is off, which a route reads as it opens.
    off: BTreeSet<PathBuf>,
    /// The workspaces that an operator archived, which each answer of a standing route reads.
    archived: BTreeSet<PathBuf>,
    /// The routes that stand, in the order of their opens.
    pub(super) open: Vec<Opened>,
    /// The connections a gateway took: one for each route that no other stood beside.
    pub(super) connects: usize,
    pub(super) seam_calls: usize,
    /// What happens at a further route's open once as many as the count have opened.
    pub(super) at_open: Option<(usize, AtOpen)>,
    pub(super) at_close: Option<AtClose>,
    /// The roots of the routes that a close ended, in the order of the closes.
    pub(super) closed: Vec<PathBuf>,
    /// Each call by its route's root and its kind: `page`, `look` for a read of no object, `heads` or `chain`.
    pub(super) calls: Vec<(PathBuf, &'static str)>,
    /// How a call of the kind is answered on the route at the root.
    pub(super) failing: Vec<(PathBuf, &'static str, Fails)>,
    /// The members that take the place of its own in the next answer to a call of the kind on the route at the root.
    alters: Option<(PathBuf, &'static str, Value)>,
    /// The key of each object id that is a correction; every other memory's is its object id.
    keys: BTreeMap<String, String>,
    /// The commit that hid each object id.
    hidden: BTreeMap<String, i64>,
    /// The state each answered read was asked at, `None` for the tip.
    asked_at: Vec<Option<u64>>,
    behind: Option<Behind>,
    /// Each step of the capture queue, by its route's root and what it carries, and the limit it was given.
    pub(super) steps: Vec<(PathBuf, Value)>,
    pub(super) step_limits: Vec<Duration>,
    /// The answers to the next steps, the first one ahead.
    pub(super) step_answers: VecDeque<Result<Value, CallFailed>>,
    /// What stands behind the shared scope's id in each row's, or, with no colon ahead of it, in its place.
    scope_behind: Option<&'static str>,
    /// The name that the payload of the row `own` holds as `null`.
    null_name: Option<&'static str>,
    /// The time a call takes on the clock, by its route's root, but for a look, which takes none.
    pub(super) takes: BTreeMap<PathBuf, Duration>,
    pub(super) elapsed: Duration,
    /// The time that passes behind each reading of the clock.
    pub(super) tick: Duration,
}

/// A daemon that holds the memory of several workspaces, each under its root.
#[derive(Clone, Default)]
pub(super) struct Workspaces(Arc<Mutex<Store>>);

impl Workspaces {
    pub(super) fn store(&self) -> MutexGuard<'_, Store> {
        self.0.lock().unwrap()
    }

    /// Writes a memory of the unmapped `workspace` at the commit `seq`.
    pub(super) fn write(&self, workspace: &str, seq: i64, id: &str, summary: &str) {
        self.store().write(workspace, seq, id, summary);
    }

    /// Records a call of `kind` and lets its time pass, up to its `limit`; what the store orders for it in place of its
    /// answer.
    fn called(
        &self,
        route: &Opened,
        kind: &'static str,
        limit: Duration,
    ) -> Result<(), Result<Vec<u8>, CallFailed>> {
        let mut store = self.store();
        assert!(
            store.open.contains(route),
            "a call on a closed route: {route:?}"
        );
        store.seam_calls += 1;
        store.calls.push((route.root.clone(), kind));
        let takes = store.takes.get(&route.root).copied();
        let takes = takes.filter(|_| kind != "look").unwrap_or_default();
        store.elapsed += takes.min(limit);
        let mut failing = store.failing.iter();
        match failing.find(|(root, failing, _)| *root == route.root && *failing == kind) {
            Some((.., fails)) => {
                let refused = json!({"kind": "invalid", "reason": "project_mismatch"});
                let refused = json!({ "state": refused }).to_string().into_bytes();
                Err(fails.map_or(Ok(refused), Err))
            }
            None if takes >= limit => Err(Err(CallFailed::Answered)),
            None => Ok(()),
        }
    }

    /// `answer` to a call of `kind` as the daemon sends it, with what is to run behind it run.
    fn answered(&self, route: &Opened, kind: &'static str, mut answer: Value) -> Vec<u8> {
        let mut store = self.store();
        let altered = (store.alters).take_if(|(root, of, _)| *root == route.root && *of == kind);
        if let Some((.., Value::Object(members))) = altered {
            answer.as_object_mut().unwrap().extend(members);
        }
        let is_due = |(ahead, of, _): &mut Behind| {
            let is_due = *of == kind && *ahead == 0;
            *ahead = ahead.saturating_sub(usize::from(*of == kind));
            is_due
        };
        if let Some((.., behind)) = store.behind.take_if(is_due) {
            behind(&mut store);
        }
        serde_json::to_vec(&answer).unwrap()
    }
}

impl Store {
    fn write(&mut self, workspace: &str, seq: i64, id: &str, summary: &str) {
        let memories = self.memories.entry(unmapped_root(workspace)).or_default();
        memories.push((seq, id.to_owned(), summary.to_owned()));
        self.tip = self.tip.max(seq);
    }

    /// Whether the workspace's memory was off at the route's open or is archived now.
    fn is_off(&self, route: &Opened) -> bool {
        route.is_off || self.archived.contains(&route.root)
    }

    /// The memories the route is served at `as_of`, in serving order: none where its workspace's memory is off.
    fn served(&self, route: &Opened, as_of: i64) -> Vec<Stored> {
        let memories = (self.memories.get(&route.root)).filter(|_| !self.is_off(route));
        let mut memories = memories.cloned().unwrap_or_default();
        memories.retain(|(seq, id, _)| {
            *seq <= as_of && self.hidden.get(id).is_none_or(|hidden| *hidden > as_of)
        });
        memories.sort_by(|one, next| (next.0, &one.1).cmp(&(one.0, &next.1)));
        memories
    }

    fn take(&mut self, root: &Path, principal: Option<&str>) -> Opened {
        let opened = Opened {
            root: root.to_owned(),
            principal: principal.map(str::to_owned),
            is_off: self.off.contains(root),
        };
        self.open.push(opened.clone());
        opened
    }
}

impl Seam for Workspaces {
    type Route = Opened;

    async fn open(
        &self,
        root: &Path,
        _session: &str,
        principal: Option<&str>,
    ) -> Result<Opened, Unreachable> {
        let mut store = self.store();
        store.seam_calls += 1;
        store.connects += 1;
        Ok(store.take(root, principal))
    }

    async fn open_beside(
        &self,
        first: &Opened,
        root: &Path,
        _session: &str,
        principal: Option<&str>,
    ) -> Result<Opened, Unreachable> {
        self.store().seam_calls += 1;
        let pends = |at_open: &mut (usize, AtOpen)| matches!(at_open, (0, AtOpen::Pend));
        if self.store().at_open.take_if(pends).is_some() {
            return std::future::pending().await;
        }
        let mut store = self.store();
        assert!(store.open.contains(first), "the binding's own route stands");
        match store.at_open.take() {
            Some((0, AtOpen::Fail(cause))) => return Err(Unreachable::Down(cause)),
            Some((0, AtOpen::Busy)) => {
                store.at_open = Some((0, AtOpen::Busy));
                return Err(Unreachable::Busy);
            }
            Some((0, AtOpen::Reserve(path))) => std::fs::create_dir(path).unwrap(),
            Some((left, at_open)) => store.at_open = Some((left - 1, at_open)),
            None => {}
        }
        Ok(store.take(root, principal))
    }

    async fn close_beside(&self, route: &Opened) -> bool {
        let at_close = {
            let mut store = self.store();
            store.seam_calls += 1;
            // As the client does it: the route goes ahead of the wait, and a second close of it sends nothing.
            match store.open.iter().position(|open| open == route) {
                Some(position) => {
                    store.open.remove(position);
                    store.closed.push(route.root.clone());
                }
                None => assert!(store.closed.contains(&route.root), "{route:?} was opened"),
            }
            store.at_close.take()
        };
        if at_close == Some(AtClose::Pend) {
            std::future::pending::<()>().await;
        }
        at_close.is_none()
    }

    async fn read(
        &self,
        route: &Opened,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let kind = match rows {
            Rows::Objects { ids: [], .. } => "look",
            Rows::Objects { .. } => "heads",
            _ => "page",
        };
        if let Err(instead) = self.called(route, kind, limit) {
            return instead;
        }
        let mut store = self.store();
        let as_of = match rows {
            Rows::Tip(_) => None,
            Rows::Next(next, _) => {
                let (as_of, start) = [next.as_of, next.created_commit_seq]
                    .map(|seq| i64::try_from(seq).unwrap())
                    .into();
                assert_eq!(
                    (start, next.object_id.as_str()),
                    (as_of.saturating_add(1), ""),
                    "a page is whole, so none is read behind another"
                );
                Some(next.as_of)
            }
            Rows::Objects { as_of, .. } => as_of,
        };
        store.asked_at.push(as_of);
        let as_of = as_of.map_or(store.tip, |as_of| i64::try_from(as_of).unwrap());
        let mut served = store.served(route, as_of);
        if let Rows::Objects { ids, .. } = rows {
            served.retain(|(_, id, _)| ids.contains(&id.as_str()));
        }
        let scope = match store.scope_behind {
            Some(own) if own.starts_with(':') => scope_of(&route.root) + own,
            Some(other) => other.to_owned(),
            None => scope_of(&route.root),
        };
        let (null_name, is_off, tip) = (store.null_name, store.is_off(route), store.tip);
        drop(store);
        if as_of > tip && !is_off {
            let ahead = json!({"kind": "unavailable", "reason": "snapshot_diverged"});
            return Ok(self.answered(route, kind, json!({ "state": ahead })));
        }
        let rows = served.iter().map(|(seq, id, summary)| {
            let mut row = memory(*seq, id, summary);
            if let Some(name) = null_name.filter(|_| id == "own") {
                row["decision"]["payload"][name] = Value::Null;
            }
            row["scope_id"] = json!(if id == "own" {
                scope.clone()
            } else {
                scope_of(&route.root)
            });
            row
        });
        let mut answer = page(rows.collect(), false).unwrap();
        // The daemon answers a route whose memory is off at 0, whatever the store's tip and whatever it is asked.
        answer["known_as_of"] = json!(if is_off { 0 } else { as_of });
        answer["tip"] = json!(if is_off { 0 } else { tip });
        Ok(self.answered(route, kind, answer))
    }

    async fn chain(
        &self,
        route: &Opened,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        if let Err(instead) = self.called(route, "chain", limit) {
            return instead;
        }
        let store = self.store();
        let served = store.served(route, store.tip);
        let keys = store.keys.clone();
        drop(store);
        let chains = ids.iter().map(|id| {
            if served.iter().any(|(_, served, _)| served == id) {
                let key = keys.get(*id).map_or(*id, String::as_str);
                resolved_entry(key, id, key, 1, true)
            } else {
                json!({"state": "absent"})
            }
        });
        let chains: Vec<Value> = chains.collect();
        let answer = json!({"chains": chains, "state": {"kind": "available"}});
        Ok(self.answered(route, "chain", answer))
    }

    async fn capture(
        &self,
        route: &Opened,
        step: CaptureStep<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let mut store = self.store();
        store.seam_calls += 1;
        store.step_limits.push(limit);
        // The answer comes once the call's time has passed, also past its limit.
        let takes = store.takes.get(&route.root).copied();
        store.elapsed += takes.unwrap_or_default();
        let step = match step {
            CaptureStep::HandIn(messages) => json!({ "messages": messages }),
            CaptureStep::Next => json!("next"),
            CaptureStep::Submit { lease, result } => match result {
                Ok(output) => json!({"lease": lease, "output": output}),
                Err(error) => json!({"lease": lease, "error": error}),
            },
        };
        store.steps.push((route.root.clone(), step));
        let answer = store.step_answers.pop_front().expect("no step is expected");
        answer.map(|answer| answer.to_string().into_bytes())
    }
}

/// The source of the candidates a Find carries.
pub(super) const HOST: &str = "host_records";

fn candidate(key: &str, text: &str) -> Candidate {
    Candidate {
        source: HOST.to_owned(),
        key: key.to_owned(),
        revision: 1,
        fields: vec![text.to_owned()],
    }
}

/// A Bind of the workspace `own` at version 2 that allows Find, Read and a `reach` of `aliases`, and `host_records`.
pub(super) fn bind_of(own: &str, aliases: &[&str]) -> BindRequest {
    let sources = ["memory", HOST].iter().chain(aliases);
    BindRequest {
        sources: sources.map(|source| (*source).to_owned()).collect(),
        operations: ["find", "read", "reach"].map(str::to_owned).to_vec(),
        ..bind_request("b-1", &[1, 2], own, "p-1")
    }
}

/// A `reach` that maps each alias to the unmapped workspace beside it.
pub(super) fn reach_of(handle: &str, entries: &[(&str, &str)]) -> ReachRequest {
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
pub(super) fn find_over(handle: &str, sources: &[&str], query: &str, limit: u32) -> FindRequest {
    FindRequest {
        sources: sources.iter().map(|source| (*source).to_owned()).collect(),
        ..find_request(handle, query, limit, 1000)
    }
}

/// A gateway on the double, bound to `ws-own`, with the binding's handle.
pub(super) struct Bound {
    pub(super) gateway: Gateway<Workspaces>,
    double: Workspaces,
    pub(super) handle: String,
    pub(super) answer: BindAnswer,
    /// What a Find of `host_records` carries.
    candidates: Vec<Candidate>,
    pub(super) began: Instant,
    scratch: tempfile::TempDir,
}

impl Bound {
    pub(super) async fn new(double: &Workspaces, bind: &BindRequest) -> Self {
        let scratch = tempfile::tempdir().unwrap();
        let config = GatewayConfig::new(scratch.path().join("connection.json"))
            .with_home(None)
            .with_reserved_probe(scratch.path().join("reserved"));
        let (began, clock) = (Instant::now(), double.clone());
        let mut gateway = Gateway::with_daemon(config, double.clone()).with_clock(move || {
            let mut store = clock.store();
            let (now, tick) = (began + store.elapsed, store.tick);
            store.elapsed += tick;
            now
        });
        let answer = gateway.bind(bind).await;
        Self {
            gateway,
            double: double.clone(),
            handle: handle_of(&answer),
            answer,
            candidates: Vec::new(),
            began,
            scratch,
        }
    }

    /// [`Bound::new`] behind a `reach` that maps each alias to the workspace beside it.
    async fn reached(double: &Workspaces, entries: &[(&str, &str)]) -> Self {
        let aliases: Vec<&str> = entries.iter().map(|(alias, _)| *alias).collect();
        Self::reached_by(double, &bind_of("ws-own", &aliases), entries).await
    }

    /// [`Bound::reached`] with the Bind `bind`.
    pub(super) async fn reached_by(
        double: &Workspaces,
        bind: &BindRequest,
        entries: &[(&str, &str)],
    ) -> Self {
        let mut bound = Self::new(double, bind).await;
        assert_eq!(bound.reach(entries).await, json!({"outcome": "reached"}));
        bound.double.store().calls.clear();
        bound
    }

    /// The answer to a `reach` under the binding's handle, without its request id.
    pub(super) async fn reach(&mut self, entries: &[(&str, &str)]) -> Value {
        let answer = self.gateway.reach(&reach_of(&self.handle, entries)).await;
        without_id(serde_json::to_value(answer).unwrap(), "h-1")
    }

    pub(super) async fn find(&self, sources: &[&str], query: &str, limit: u32) -> Value {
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
    pub(super) async fn serve(&mut self, requests: &[Request]) -> (Served, Vec<Value>, Vec<Value>) {
        let input = lines(requests);
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let served = serve(&mut self.gateway, input.as_bytes(), &mut output, &mut log);
        (served.await.unwrap(), json_lines(output), json_lines(log))
    }
}

/// The requests as a host writes them, a line for each.
pub(super) fn lines(requests: &[Request]) -> String {
    let lines = requests.iter().map(|request| json!(request).to_string());
    lines.map(|line| line + "\n").collect()
}

pub(super) fn without_id(mut answer: Value, id: &str) -> Value {
    assert_eq!(
        answer.as_object_mut().unwrap().remove("request_id"),
        Some(json!(id))
    );
    answer
}

pub(super) fn found(results: &[(&str, &str)], reports: Vec<Value>) -> Value {
    let results = results.iter().map(|(source, key)| {
        let mut result = json!({"source": source, "key": key, "revision": 1});
        if *source != HOST {
            result["label"] = json!("inferred");
            result["provenance"] = json!({"scope": "workspace"});
        }
        result
    });
    json!({"results": results.collect::<Vec<_>>(), "sources": reports})
}

pub(super) fn complete(source: &str) -> Value {
    json!({"source": source, "outcome": "complete", "freshness": "current"})
}

fn late(source: &str) -> Value {
    json!({"source": source, "outcome": "partial", "gap": "deadline", "freshness": "current"})
}

fn interrupted(source: &str) -> Value {
    json!({"source": source, "outcome": "partial", "gap": "read_interrupted", "freshness": "current"})
}

pub(super) fn word(source: &str, outcome: &str) -> Value {
    json!({"source": source, "outcome": outcome})
}

/// AU2, I4: a `reach` refused at its ninth entry, by an open that fails and by an identity that no longer stands behind
/// its open, closes each route it opened, maps nothing and leaves the binding open to a later one. That one maps all
/// nine on the binding's one connection, each on a route that names the binding's principal as Bind's own does, and a
/// second behind it is `denied` and changes nothing.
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
        (AtOpen::Fail(Cause::RouteNotOpened), "daemon_unreachable"),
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
    let names = |route: &Opened| route.principal.as_deref() == Some("p-1");
    assert!(
        open.iter().all(names),
        "a route names no principal, or another: {open:?}"
    );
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
    let aliases = ["a", "b", "c"];
    let bind = bind_of("ws-own", &aliases);
    let mut bound = Bound::new(&double, &bind).await;
    let last = |source: &str, workspace: &str, directory: Option<&str>| {
        let mut request = reach_of(&bound.handle, &[("a", "w-a"), (source, workspace)]);
        request.sources[1].directory = directory.map(str::to_owned);
        request.sources[1].existing_project = directory.is_some();
        request
    };
    let absent = bound.scratch.path().join("absent");
    let absent = absent.to_str();
    let mut unresolved = last("unlisted", "w-b", None);
    unresolved.sources[0].directory = absent.map(str::to_owned);
    unresolved.sources[0].existing_project = true;
    let another = reach_of("another-handle", &[("a", "w-a")]);
    // The first entry's workspace once more, behind an entry of another.
    let third = reach_of(&bound.handle, &[("a", "w-a"), ("b", "w-b"), ("c", "w-a")]);
    let malformed = "malformed_request";
    let cases = [
        // `denied` is decided ahead of any workspace, that of the first entry too.
        (unresolved, "outcome", "denied"),
        (another, "outcome", "denied"),
        (last("unlisted", "w-b", None), "outcome", "denied"),
        (last("b", "w-a", None), "refusal", malformed),
        (third, "refusal", malformed),
        (last("b", "ws-own", None), "refusal", malformed),
        (last("b", "w-b", Some("relative")), "refusal", malformed),
        (last("b", "w-b", absent), "refusal", "directory_unresolved"),
    ];
    // An open ahead of the checks would take this failure.
    let armed = || Some((0, AtOpen::Fail(Cause::RouteNotOpened)));
    for (request, member, word) in cases {
        double.store().at_open = armed();
        let answer = bound.gateway.reach(&request).await;
        let answer = without_id(serde_json::to_value(answer).unwrap(), "h-1");
        assert_eq!(answer, json!({ member: word }), "{request:?}");
        assert_eq!(double.store().open.len(), 1, "{request:?}");
        assert!(double.store().at_open.is_some(), "{request:?}");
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
        double.store().at_open = armed();
        assert_eq!(
            bound.reach(&[("a", "w-a")]).await,
            json!({"outcome": "denied"}),
            "{bind:?}"
        );
        assert!(double.store().at_open.is_some());
    }
}

/// AU2: an entry that names `host_references` denies its `reach` ahead of each refusal that the entry beside it has alone,
/// or that the two have together, whichever stands first, and no route is asked for. That entry names an alias that begins
/// `host_`, which has each refusal as any other alias has and is mapped at last. Rejects a check of the name behind the
/// workspaces and one that denies each name that begins `host_`.
#[tokio::test]
async fn the_name_of_the_references_denies_a_reach_ahead_of_every_refusal_of_the_entry_beside_it() {
    let double = Workspaces::default();
    let aliases = ["host_team", "b", "host_references"];
    let mut bound = Bound::new(&double, &bind_of("ws-own", &aliases)).await;
    let reserved = bound.scratch.path().join("reserved");
    let absent = bound.scratch.path().join("absent");
    for refusal in [
        "directory_unresolved",
        "reserved_path_present",
        "daemon_unreachable",
        "daemon_busy",
        "malformed_request",
    ] {
        let own = [("host_team", "ws-own")];
        let other = [("host_team", "w-a")];
        let is_own = refusal == "malformed_request";
        let mut alone = reach_of(&bound.handle, if is_own { &own } else { &other });
        if refusal == "directory_unresolved" {
            alone.sources[0].directory = absent.to_str().map(str::to_owned);
            alone.sources[0].existing_project = true;
        }
        if refusal == "reserved_path_present" {
            std::fs::create_dir(&reserved).unwrap();
        }
        let named = reach_of(&bound.handle, &[("host_references", "w-h")])
            .sources
            .remove(0);
        let (mut ahead, mut behind) = (alone.clone(), alone.clone());
        ahead.sources.insert(0, named.clone());
        behind.sources.push(named);
        for (request, answer) in [
            (alone, json!({"refusal": refusal})),
            (ahead, json!({"outcome": "denied"})),
            (behind, json!({"outcome": "denied"})),
        ] {
            let at_open = match refusal {
                "daemon_busy" => AtOpen::Busy,
                _ => AtOpen::Fail(Cause::RouteNotOpened),
            };
            double.store().at_open = Some((0, at_open));
            let before = double.store().seam_calls;
            let given = bound.gateway.reach(&request).await;
            let given = without_id(serde_json::to_value(given).unwrap(), "h-1");
            assert_eq!(given, answer, "{refusal}: {request:?}");
            assert_eq!(double.store().open.len(), 1, "{refusal}");
            let asks = refusal.starts_with("daemon_") && answer["refusal"] == refusal;
            assert_eq!(
                double.store().seam_calls > before,
                asks,
                "{refusal}: {request:?}"
            );
        }
        if refusal == "reserved_path_present" {
            std::fs::remove_dir(&reserved).unwrap();
        }
    }
    double.store().at_open = None;
    // Two names of one memory: malformed for two aliases, denied where one of the two is the references.
    let before = double.store().seam_calls;
    for (entries, answer) in [
        (
            [("host_team", "w-a"), ("b", "w-a")],
            json!({"refusal": "malformed_request"}),
        ),
        (
            [("host_team", "w-a"), ("host_references", "w-a")],
            json!({"outcome": "denied"}),
        ),
        (
            [("host_references", "w-a"), ("host_team", "w-a")],
            json!({"outcome": "denied"}),
        ),
    ] {
        assert_eq!(bound.reach(&entries).await, answer, "{entries:?}");
    }
    assert_eq!(double.store().seam_calls, before);
    assert_eq!(
        bound.reach(&[("host_team", "w-a")]).await,
        json!({"outcome": "reached"})
    );
}

/// SC1, I2: a source the binding does not reach answers `denied` with no call to the daemon, for a key that stands in
/// the workspace a later `reach` could map and for one never written alike: an alias Bind did not list, a name that
/// begins with the mapped alias's, one that no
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
    let sources = ["memory", "b", "unlisted", "ab"];
    let binding = bound.gateway.binding(&bound.handle).unwrap();
    for operation in [Operation::Find, Operation::Read] {
        assert!(binding.allows("a", operation));
        assert!(
            !sources
                .iter()
                .any(|source| binding.allows(source, operation))
        );
    }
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
    let ended_route = Some(CallFailed::RouteEnded);
    for (kind, fails) in [
        ("page", ended_route),
        ("chain", ended_route),
        ("heads", ended_route),
        ("page", None),
    ] {
        double.store().failing.clear();
        let mut bound = Bound::reached(&double, &entries).await;
        bound.candidates.clone_from(&candidates);
        double.store().failing = vec![(alias.clone(), kind, fails)];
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
    // The first of these connections gives the code of an ended route ahead of its own.
    let first = Some((unmapped_root("w-a"), "page", Some(CallFailed::RouteEnded)));
    for (ahead, root, kind, failed, ended) in [
        (first, &alias, "page", CallFailed::Unanswered, Served::Lost),
        (None, &alias, "chain", CallFailed::RouteEnded, Served::Ended),
        (None, &alias, "page", CallFailed::Unanswered, Served::Lost),
        (None, &alias, "chain", CallFailed::Unanswered, Served::Lost),
        (None, &own, "chain", CallFailed::RouteEnded, Served::Lost),
    ] {
        double.store().failing.clear();
        let mut bound = Bound::reached(&double, &entries).await;
        let mut find = find_over(&bound.handle, &sources, "alpha bravo", 4);
        find.candidates = Some(candidates.clone());
        let mut read = read_request(&bound.handle, "in-a", 1, 1000);
        read.source = "a".to_owned();
        double.store().failing = vec![(root.clone(), kind, Some(failed))];
        double.store().failing.extend(ahead);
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
            let last = double.store().calls.last().cloned();
            assert_eq!(last, Some((root.clone(), kind)), "no call follows it");
        } else {
            assert_eq!(answers[1]["outcome"], "content", "{}", answers[1]);
        }
    }
    // A Read that meets the end of the alias's route ends nothing either.
    for kind in ["chain", "heads"] {
        double.store().failing.clear();
        let mut bound = Bound::reached(&double, &entries).await;
        double.store().failing = vec![(alias.clone(), kind, ended_route)];
        let reads = [("b", "in-b"), ("a", "in-a")].map(|(source, key)| {
            let mut read = read_request(&bound.handle, key, 1, 1000);
            read.source = source.to_owned();
            Request::Read(read)
        });
        let (served, answers, _) = bound.serve(&reads).await;
        assert_eq!(served, Served::Ended);
        let outcomes = [&answers[0]["outcome"], &answers[1]["outcome"]];
        assert_eq!(outcomes, ["unavailable", "content"], "{kind}");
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
        let write = |store: &mut Store| store.write("w-b", 8, "written-behind", "alpha bravo");
        double.store().behind = Some((0, "page", Box::new(write)));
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

/// A tie of more rows than one lookup takes is a cause at the cut alone. Where a later source's scan spent the budget
/// ahead of it, the gap is `deadline`, and with time left it is `read_interrupted`. No row is looked up either way.
#[tokio::test]
async fn a_deadline_ahead_of_the_cut_is_an_earlier_cause_than_a_tie_past_the_bound() {
    for (takes, reports) in [
        (0, vec![interrupted("a"), complete("b")]),
        (5_000, vec![late("a"), word("b", "unavailable")]),
    ] {
        let double = Workspaces::default();
        for number in 0..65 {
            double.write("w-a", 7, &format!("in-a-{number:02}"), "alpha");
        }
        double.write("w-b", 6, "in-b", "alpha");
        let bound = Bound::reached(&double, &[("a", "w-a"), ("b", "w-b")]).await;
        let takes = Duration::from_millis(takes);
        double.store().takes.insert(unmapped_root("w-b"), takes);
        let answer = bound.find(&["a", "b"], "alpha", 1).await;
        assert_eq!(answer, found(&[], reports), "{takes:?}");
        let calls = double.store().calls.clone();
        let kinds: Vec<_> = calls.iter().map(|(_, kind)| *kind).collect();
        assert_eq!(kinds, ["look", "page", "page"], "{calls:?}");
    }
}

/// A tie that lies whole within the cut is not parted by an equal record of the next source behind it: the record of the
/// first source that the gateway does not name is left out alone, and its equal is a result.
#[tokio::test]
async fn an_equal_record_of_the_next_source_parts_no_tie() {
    let double = Workspaces::default();
    double.write("w-a", 7, "in-a", "alpha");
    double.write("w-a", 7, &"z".repeat(513), "alpha");
    double.write("w-b", 7, "in-b", "alpha");
    let bound = Bound::reached(&double, &[("a", "w-a"), ("b", "w-b")]).await;
    let answer = bound.find(&["a", "b"], "alpha", 2).await;
    let reports = vec![interrupted("a"), complete("b")];
    assert_eq!(answer, found(&[("a", "in-a")], reports));
}

/// SC2 over drawn stores: a Find of sources in a drawn order, the host's candidates among them, answers what one sort
/// of all their records gives, by the
/// count of terms, the commit, the source's place and the key. A candidate has no commit and stands behind each memory
/// that holds as many terms. Commits are drawn from a few, so equal ranks are common, and a memory's key is drawn beside
/// its object id, so the two order equal memories of one source apart. The keys are looked up once for each source that
/// has a result, and for no other.
#[tokio::test]
async fn a_find_over_drawn_workspaces_answers_the_one_sort_of_their_records() {
    const WORDS: [&str; 4] = ["alpha", "bravo", "charlie", "delta"];
    let entries = [("a", "w-a"), ("b", "w-b"), ("c", "w-c"), ("d", "w-d")];
    let (mut ties, mut parted) = (0, 0);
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
            let mut id = format!("{:02x}-{number}", rng.below(256));
            let mut seq = 1 + rng.below(3) as i64;
            let source = if rng.chance(25) {
                candidates.push(candidate(&id, &text));
                // Behind each memory that holds as many terms.
                seq = 0;
                HOST
            } else {
                let (alias, workspace) = rng.pick(&entries);
                double.write(workspace, seq, &id, &text);
                let key = format!("{:02x}-k{number}", rng.below(256));
                double.store().keys.insert(id, key.clone());
                id = key;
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
        let place = |one: &(usize, i64, usize, String)| (ranks(one), one.2);
        let is_parted = |ends: &[(usize, i64, usize, String)]| place(&ends[0]) == place(&ends[1]);
        let ends = expected.get(limit - 1..=limit);
        parted += usize::from(ends.is_some_and(|ends| ends[0].1 < 3 && is_parted(ends)));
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
        let of_results = entries
            .iter()
            .filter(|(alias, _)| results.iter().any(|(it, _)| it == alias));
        let of_results: BTreeSet<_> = of_results
            .map(|(_, workspace)| unmapped_root(workspace))
            .collect();
        let mut looked_up = double.store().calls.clone();
        looked_up.retain(|(_, kind)| *kind == "chain");
        assert_eq!(looked_up.len(), of_results.len(), "seed {seed}");
        let looked_up: BTreeSet<_> = looked_up.into_iter().map(|(root, _)| root).collect();
        assert_eq!(looked_up, of_results, "seed {seed}");
    }
    assert!(ties > 100, "{ties} equal ranks were drawn");
    assert!(
        parted > 5,
        "{parted} cuts parted equal memories of one source"
    );
}

/// The sources of a Find share its one budget. A source that was decided ahead of the deadline keeps its report; one
/// with a record that waits for its key at the deadline is `partial`, with no result; one whose turn comes on
/// a spent budget is `unavailable`, since no page of it was read. No call outlasts the budget.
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
        // `c` spends the budget: the row of `d` takes no candidate's place, and `b`, below the cut, waits for nothing.
        (
            1000,
            1,
            vec![complete("b"), late("d"), unread("c"), complete(HOST)],
        ),
        // The page of `c` is read in time and its key is not. What `b` confirmed ahead of that stands.
        (600, 4, vec![complete("a"), complete("b"), late("c")]),
        // Both take their time: the page of `c` gets what `b` left of the budget.
        (600, 4, vec![late("b"), unread("c")]),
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
        if reports.len() == 2 {
            double.store().takes.insert(unmapped_root("w-b"), takes);
        }
        let began = double.store().elapsed;
        let sources = reports
            .iter()
            .map(|report| report["source"].as_str().unwrap().to_owned());
        let sources: Vec<String> = sources.collect();
        let sources: Vec<&str> = sources.iter().map(String::as_str).collect();
        let results: &[(&str, &str)] = match (takes_ms, limit, sources.len()) {
            (600, 2, _) | (1000, 1, _) => &[(HOST, "mine")],
            (600, 4, 3) => &[("b", "in-b")],
            _ => &[],
        };
        let answer = bound.find(&sources, "alpha", limit).await;
        assert_eq!(
            answer,
            found(results, reports),
            "{takes_ms} ms at limit {limit} over {sources:?}"
        );
        assert!(double.store().elapsed - began <= Duration::from_millis(1000));
    }
}

/// An alias whose memory is off when the `reach` maps it answers as Bind's own workspace does whose memory was off at
/// the Bind: each Find says that nothing of it was searched, and both keep that until the binding ends. Beside a source
/// whose memory is on, in either order, it hides none of that one's records. A `reach` behind the change is the control.
#[tokio::test]
async fn an_alias_whose_memory_is_off_answers_as_binds_own_workspace_does() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    double.write("w-a", 2, "in-a", "alpha");
    double.store().off = ["ws-own", "w-a"].map(unmapped_root).into();
    let bound = Bound::reached(&double, &[("a", "w-a")]).await;
    double.store().off.clear();
    for (source, key) in [("memory", "own"), ("a", "in-a")] {
        assert_eq!(
            bound.find(&[source], "alpha", 4).await,
            found(&[], vec![off(source)])
        );
        assert_eq!(bound.read(source, key).await, json!({"outcome": "missing"}));
    }
    let on = Bound::reached(&double, &[("a", "w-a")]).await;
    double.store().off = [unmapped_root("w-a")].into();
    let one_off = Bound::reached(&double, &[("a", "w-a")]).await;
    let own = ("memory", "own");
    // A gateway that knows of no commit asks for the memory ahead of a page, and one that does takes the page's word.
    for calls in [["look"], ["page"]] {
        let reports = vec![off("a"), complete("memory")];
        let answer = one_off.find(&["a", "memory"], "alpha", 4).await;
        assert_eq!(answer, found(&[own], reports));
        let made = std::mem::take(&mut double.store().calls).into_iter();
        let made = made.filter_map(|(root, kind)| (root == unmapped_root("w-a")).then_some(kind));
        assert_eq!(made.collect::<Vec<_>>(), calls);
    }
    for order in [["memory", "a"], ["a", "memory"]] {
        let told = |source| {
            if source == "a" {
                off("a")
            } else {
                complete(source)
            }
        };
        for (query, results) in [("alpha", &[own][..]), ("?", &[])] {
            let answer = one_off.find(&order, query, 4).await;
            assert_eq!(answer, found(results, order.map(told).to_vec()));
        }
        let answer = on.find(&order, "alpha", 4).await;
        let reports = order.map(complete).to_vec();
        assert_eq!(answer, found(&[("a", "in-a"), own], reports));
    }
}

/// The first commit a store ever has lands behind the first question of a Find, which is then of the store that held no
/// record: each source is `complete` with no result, whichever is asked behind it and whoever wrote, in the bytes of a Find
/// that no commit met. No page is read. A source whose own question fails, loses its route or has its root refused is
/// `unavailable`, one whose memory is off says so, and the end of the connection answers for every source, the candidates
/// among them. A Find behind the commit is the control. Rejects a gateway that reads a page first and asks then, whose
/// answer tells that another workspace wrote, and one that reads the later source above the state of the first.
#[tokio::test]
async fn a_find_that_the_stores_first_commit_races_is_of_the_store_without_it() {
    for [first, second] in [["a", "b"], ["b", "a"]] {
        let [own, other] = [first, second].map(|source| format!("w-{source}"));
        let beside = |of_second| vec![complete(first), of_second, complete(HOST)];
        let fails = |fails| (other.as_str(), Some(fails));
        let unread = || beside(word(second, "unavailable"));
        let lost = [first, second, HOST].map(|source| word(source, "unavailable"));
        let cases = [
            (vec![], None, false, beside(complete(second))),
            (vec!["w-elsewhere"], None, false, beside(complete(second))),
            (vec![&other], None, false, beside(complete(second))),
            (vec![&own, &other], None, false, beside(complete(second))),
            (vec![&own], None, true, beside(off(second))),
            (
                vec![&own],
                Some(fails(Some(CallFailed::Answered))),
                false,
                unread(),
            ),
            (
                vec![&own],
                Some(fails(Some(CallFailed::RouteEnded))),
                false,
                unread(),
            ),
            (vec![&own], Some(fails(None)), false, unread()),
            (
                vec![&own],
                Some(fails(Some(CallFailed::Unanswered))),
                false,
                lost.to_vec(),
            ),
        ];
        for (written, failing, is_off, reports) in cases {
            let double = Workspaces::default();
            double.store().off = is_off.then(|| unmapped_root(&other)).into_iter().collect();
            let mut bound = Bound::reached(&double, &[("a", "w-a"), ("b", "w-b")]).await;
            bound.candidates = vec![candidate("mine", "alpha")];
            let failing = failing.and_then(|(workspace, fails)| {
                fails.map(|fails| (unmapped_root(workspace), "look", fails))
            });
            double.store().failing.extend(failing);
            let in_order = written.clone().into_iter().map(str::to_owned);
            let in_order: Vec<String> = in_order.collect();
            let commit = move |store: &mut Store| {
                for workspace in in_order {
                    store.write(&workspace, 1, &format!("in-{workspace}"), "alpha");
                }
            };
            double.store().behind = Some((0, "page", Box::new(commit)));
            let answer = bound.find(&[first, second, HOST], "alpha", 1).await;
            let is_lost = reports[0] != complete(first);
            let results: &[_] = if is_lost { &[] } else { &[(HOST, "mine")] };
            assert_eq!(answer, found(results, reports), "{written:?}");
            let calls = double.store().calls.clone();
            let paged = calls.iter().filter(|(_, kind)| *kind == "page");
            assert_eq!(paged.count(), 1, "{calls:?}");
            if is_lost || is_off {
                continue;
            }
            double.store().failing.clear();
            let answer = bound.find(&[first, second], "alpha", 4).await;
            let keys = [first, second].map(|source| (source, format!("in-w-{source}")));
            let behind = keys.iter().map(|(source, key)| (*source, key.as_str()));
            let behind = behind.filter(|(source, _)| written.contains(&&*format!("w-{source}")));
            let behind: Vec<_> = behind.collect();
            let reports = vec![complete(first), complete(second)];
            assert_eq!(answer, found(&behind, reports), "{written:?}");
        }
    }
}

/// A restore that lands behind the daemon's word on the first source's workspace, the first that a gateway hears or a page
/// at 0 once it knows of a commit. That source says that nothing of it was searched, as it was not, and the record of the
/// second one, which was there throughout, is a result. A Find behind the restore is the control. Rejects a gateway that
/// says of the restored source that nothing in it matched.
#[tokio::test]
async fn a_restore_in_the_middle_of_a_find_leaves_its_source_unsearched() {
    for (is_known, kind) in [(false, "look"), (true, "page")] {
        let double = Workspaces::default();
        double.write("w-a", 3, "in-a", "alpha");
        double.write("w-b", 4, "in-b", "alpha");
        let bound = Bound::reached(&double, &[("a", "w-a"), ("b", "w-b")]).await;
        if is_known {
            bound.find(&["b"], "alpha", 4).await;
        }
        for (sources, results) in [(&["a"][..], &[][..]), (&["a", "b"], &[("b", "in-b")])] {
            double.store().archived = [unmapped_root("w-a")].into();
            let restore = |store: &mut Store| store.archived.clear();
            double.store().behind = Some((0, kind, Box::new(restore)));
            let answer = bound.find(sources, "alpha", 4).await;
            let reports = [off("a"), complete("b")][..sources.len()].to_vec();
            assert_eq!(answer, found(results, reports), "{kind}");
        }
        let answer = bound.find(&["a", "b"], "alpha", 4).await;
        let reports = vec![complete("a"), complete("b")];
        assert_eq!(answer, found(&[("b", "in-b"), ("a", "in-a")], reports));
    }
}

/// The binding's first record lands behind the question that the references ask, behind their page or behind the one of
/// `memory`, in a store that holds no commit and in one that holds another workspace's. A Find answers the same bytes of
/// both: a record that stands ahead of the first page is a result, and one that lands behind it is none, in neither source.
/// So it is of an archive that lands beside the record. Rejects a Find that takes its state from the question where the store
/// is empty, which tells of the other workspace, and one that reads the references of one state and the memory of another.
#[tokio::test]
async fn a_first_record_is_found_alike_beside_another_workspaces_commit_and_without_one() {
    let sources = ["memory", "host_references"];
    let mut of_references = complete("host_references");
    of_references["freshness"] = json!("stale");
    let reports = vec![complete("memory"), of_references];
    for (ahead, kind, is_result) in [(0, "look", true), (0, "page", false)] {
        for is_shared in [false, true] {
            let double = Workspaces::default();
            if is_shared {
                double.write("w-other", 1, "theirs", "alpha");
            }
            let bound = Bound::new(&double, &bind_of("ws-own", &sources[1..])).await;
            let lands = |store: &mut Store| store.write("ws-own", 2, "own", "alpha");
            double.store().behind = Some((ahead, kind, Box::new(lands)));
            let own: &[_] = if is_result { &[("memory", "own")] } else { &[] };
            let answer = bound.find(&sources, "alpha", 4).await;
            assert_eq!(answer, found(own, reports.clone()), "{kind}, {is_shared}");
            let answer = bound.find(&sources, "alpha", 4).await;
            assert_eq!(answer, found(&[("memory", "own")], reports.clone()));
        }
    }
    // An archive behind the references' page finds the store as they met it, and the next Find hears of it.
    let double = Workspaces::default();
    let bound = Bound::new(&double, &bind_of("ws-own", &sources[1..])).await;
    let lands = |store: &mut Store| {
        store.write("ws-own", 1, "own", "alpha");
        store.archived = [unmapped_root("ws-own")].into();
    };
    double.store().behind = Some((0, "page", Box::new(lands)));
    let answer = bound.find(&sources, "alpha", 4).await;
    assert_eq!(answer, found(&[], reports));
    let mut of_references = off("host_references");
    of_references["freshness"] = json!("stale");
    let answer = bound.find(&sources, "alpha", 4).await;
    assert_eq!(answer, found(&[], vec![off("memory"), of_references]));
}

/// The references and `memory` stand behind one route, so the Find hears once whether it is off: a restore that lands behind
/// the word that the references met leaves both unsearched, with a term and without one, in either order of the request. A
/// Find behind the restore is the control. Rejects a gateway that asks for each of the two, whose answer holds a record
/// beside references that it says were not searched.
#[tokio::test]
async fn a_restore_behind_the_references_leaves_the_memory_beside_them_unsearched() {
    const REFERENCES: &str = "host_references";
    for (query, is_known, kind) in [
        ("alpha", false, "look"),
        ("alpha", true, "page"),
        ("?", false, "look"),
        ("?", true, "look"),
    ] {
        for order in [["memory", REFERENCES], [REFERENCES, "memory"]] {
            let double = Workspaces::default();
            double.write("ws-own", 3, "own", "alpha");
            let bound = Bound::new(&double, &bind_of("ws-own", &[REFERENCES])).await;
            if is_known {
                bound.find(&["memory"], "alpha", 4).await;
            }
            let freshness = |source| match (source, query) {
                (REFERENCES, "alpha") => "stale",
                _ => "current",
            };
            let told = |report: fn(&str) -> Value| {
                let told = order.map(|source| {
                    let mut report = report(source);
                    report["freshness"] = json!(freshness(source));
                    report
                });
                told.to_vec()
            };
            double.store().archived = [unmapped_root("ws-own")].into();
            let restore = |store: &mut Store| store.archived.clear();
            double.store().behind = Some((0, kind, Box::new(restore)));
            let answer = bound.find(&order, query, 4).await;
            assert_eq!(answer, found(&[], told(off)), "{query} {kind} {order:?}");
            let answer = bound.find(&order, query, 4).await;
            let own: &[_] = if query == "alpha" {
                &[("memory", "own")]
            } else {
                &[]
            };
            assert_eq!(
                answer,
                found(own, told(complete)),
                "{query} {kind} {order:?}"
            );
        }
    }
}

/// The state of a Find's first usable page is every later source's, whatever becomes of the source that gave it: its
/// route ends or its root is refused at the page behind it, or the whole page asked for behind a ranked one fails. A
/// record written behind that page is no result. A page at 0 that holds a row, a count or a cut is no page and gives no
/// state, so the next source is read at the tip.
#[tokio::test]
async fn a_source_lost_behind_its_first_page_leaves_its_state_to_the_next() {
    let cut = json!({"truncated": true, "next": {"created_commit_seq": 5, "object_id": "in-a"}});
    let at_0 = |rows: Vec<Value>, member: &str, value: Value| json!({"known_as_of": 0, "rows": rows, member: value});
    let cases = [
        (cut.clone(), Some(Some(CallFailed::RouteEnded))),
        (cut, Some(None)),
        // The page holds the two rows it was asked for, so it left one of three out.
        (json!({"ranked": 3}), Some(Some(CallFailed::Answered))),
        (at_0(vec![], "truncated", json!(true)), None),
        (at_0(vec![], "ranked_at_most", json!(1)), None),
        (
            at_0(vec![memory(0, "in-a", "alpha")], "truncated", json!(false)),
            None,
        ),
    ];
    for (page, lost) in cases {
        let double = Workspaces::default();
        double.write("w-a", 5, "in-a", "no term of the query");
        double.write("w-a", 5, "ahead-in-a", "no term of the query");
        double.write("w-b", 4, "in-b", "alpha");
        let bound = Bound::reached(&double, &[("a", "w-a"), ("b", "w-b")]).await;
        double.store().alters = Some((unmapped_root("w-a"), "page", page.clone()));
        double.store().behind = lost.map(|fails| -> Behind {
            let lose = move |store: &mut Store| {
                store.write("w-b", 6, "written-behind", "alpha");
                store.failing.push((unmapped_root("w-a"), "page", fails));
            };
            (0, "page", Box::new(lose))
        });
        let answer = bound.find(&["a", "b"], "alpha", 1).await;
        let reports = vec![word("a", "unavailable"), complete("b")];
        assert_eq!(answer, found(&[("b", "in-b")], reports), "{page}");
        if lost.is_some() {
            assert_eq!(double.store().asked_at[..3], [Some(1), None, Some(5)]);
            let answer = bound.find(&["b"], "alpha", 1).await;
            assert_eq!(answer["results"][0]["key"], "written-behind");
        }
    }
}

/// The results of a Find stood at one state behind its lookups. The records of `a` and then of `b` are hidden once the
/// heads of `a` were read, so no state holds the first without the second: `a` is read again at the state `b` and `c`
/// were read at, and has a gap, the deadline's where that read outlasts it; where it finds the route of `a` ended, `a` is
/// `unavailable`, and where it finds the connection ended, every source is. The state it reads at is the newest that a
/// source was read at, and not the tip: a record of `a` that is hidden behind the reads of `b` and `c` is a result. A Find
/// ahead of the change is the control.
#[tokio::test]
async fn a_record_hidden_between_the_checks_of_two_sources_is_no_result() {
    let order = ["a", "b", "c"];
    let all: &[_] = &[("c", "in-c"), ("b", "in-b"), ("a", "in-a")];
    let whole = found(all, order.map(complete).to_vec());
    let beside = |of_a: Value| vec![of_a, interrupted("b"), complete("c")];
    let lost = order.map(|source| word(source, "unavailable")).to_vec();
    let (route, connection) = (CallFailed::RouteEnded, CallFailed::Unanswered);
    let cases = [
        (false, 0, None, &all[..1], beside(interrupted("a"))),
        (false, 1000, None, &all[..1], beside(late("a"))),
        (
            false,
            0,
            Some(route),
            &all[..1],
            beside(word("a", "unavailable")),
        ),
        (false, 0, Some(connection), &all[..0], lost),
        (true, 0, None, all, order.map(complete).to_vec()),
    ];
    for (is_behind_all, takes_ms, fails, results, reports) in cases {
        let double = Workspaces::default();
        for (workspace, seq, id) in [("w-a", 1, "in-a"), ("w-b", 2, "in-b"), ("w-c", 3, "in-c")] {
            double.write(workspace, seq, id, "alpha");
        }
        let entries = [("a", "w-a"), ("b", "w-b"), ("c", "w-c")];
        let bound = Bound::reached(&double, &entries).await;
        assert_eq!(bound.find(&order, "alpha", 4).await, whole);
        let hide = move |store: &mut Store| {
            let takes = Duration::from_millis(takes_ms);
            store.takes.insert(unmapped_root("w-a"), takes);
            let fails = fails.map(|fails| (unmapped_root("w-a"), "heads", Some(fails)));
            store.failing.extend(fails);
            if is_behind_all {
                // A commit that hides nothing moves the tip ahead of the reads of `b` and `c`.
                store.tip = 4;
                let hide = |store: &mut Store| {
                    store.hidden = [("in-a".to_owned(), 5)].into();
                    store.tip = 5;
                };
                store.behind = Some((1, "heads", Box::new(hide)));
            } else {
                store.hidden = [("in-a".to_owned(), 4), ("in-b".to_owned(), 5)].into();
                store.tip = 5;
            }
        };
        double.store().behind = Some((0, "heads", Box::new(hide)));
        let answer = bound.find(&order, "alpha", 4).await;
        assert_eq!(answer, found(results, reports), "{takes_ms} ms, {fails:?}");
    }
}

/// The budget is read behind the second read of a source's heads as behind the first. The tip moves between the heads of
/// `a` and those of `b`, so `a` is read once more at the state of `b`. Where the clock is in time when that page is
/// decoded and spent at the next reading, `a` was still searched at the deadline: it is `partial` with `deadline` and has
/// no result, and `b`, whose row was confirmed ahead of that, keeps its own. A clock that stands still is the control: the
/// same three reads of heads, and both rows. Rejects a search that reads no clock behind that page, one that names `b`
/// late in the place of `a` or beside it, and one that names `a` late and keeps its row.
#[tokio::test]
async fn a_deadline_behind_the_second_read_of_a_sources_heads_leaves_it_no_result() {
    let rows: &[_] = &[("b", "in-b"), ("a", "in-a")];
    for (spent_ms, results, of_a) in [(0, rows, complete("a")), (1000, &rows[..1], late("a"))] {
        let double = Workspaces::default();
        double.write("w-a", 1, "in-a", "alpha");
        double.write("w-b", 2, "in-b", "alpha");
        let bound = Bound::reached(&double, &[("a", "w-a"), ("b", "w-b")]).await;
        // Time passes behind the first reading of the clock that follows the second answer of the heads of `a`, which is
        // the one that decodes the page.
        let spend = move |store: &mut Store| store.tick = Duration::from_millis(spent_ms);
        // A commit that hides nothing moves the tip behind the first read of the heads of `a`.
        let moved = move |store: &mut Store| {
            store.tip = 3;
            store.behind = Some((1, "heads", Box::new(spend)));
        };
        double.store().behind = Some((0, "heads", Box::new(moved)));
        let answer = bound.find(&["a", "b"], "alpha", 4).await;
        let reports = vec![of_a, complete("b")];
        assert_eq!(answer, found(results, reports), "{spent_ms} ms");
        let calls = double.store().calls.clone();
        let heads = calls.iter().filter(|(_, kind)| *kind == "heads");
        assert_eq!(heads.count(), 3, "{spent_ms} ms");
    }
}

/// A lookup for the ids that the first one left `unresolved` is sent only where the time left covers it for the sources
/// that wait behind this one too: `b` goes without its second record, and `c` has its own. Two memories of a source
/// under one first id are both left out, since the answer does not tell whose key it is.
#[tokio::test]
async fn an_answer_that_leaves_a_key_open_costs_its_source_alone() {
    let entry = |(first, id)| resolved_entry(first, id, first, 1, true);
    let [one, same, last] = [("b-1", "b-1"), ("b-1", "b-2"), ("b-3", "b-3")].map(entry);
    let open = json!([one, {"state": "unresolved"}, last]);
    let twice = json!([one, same, last]);
    let rows: &[_] = &[("b", "b-1"), ("b", "b-3"), ("c", "in-c")];
    for (chains, results) in [(open, rows), (twice, &rows[1..])] {
        let double = Workspaces::default();
        for (seq, id) in [(9, "b-1"), (8, "b-2"), (7, "b-3")] {
            double.write("w-b", seq, id, "alpha");
        }
        double.write("w-c", 6, "in-c", "alpha");
        let bound = Bound::reached(&double, &[("b", "w-b"), ("c", "w-c")]).await;
        // Two pages and the lookup leave 550 ms, and the three calls that must follow take 450.
        let takes = |workspace| (unmapped_root(workspace), Duration::from_millis(150));
        double.store().takes = ["w-b", "w-c"].map(takes).into();
        double.store().alters = Some((unmapped_root("w-b"), "chain", json!({"chains": chains})));
        let answer = bound.find(&["b", "c"], "alpha", 4).await;
        let reports = vec![interrupted("b"), complete("c")];
        assert_eq!(answer, found(results, reports));
    }
}

/// A deadline that ends while the last row is matched ends the scan: the memory takes no place in the cut, so a weaker
/// candidate stands at limit 1 as a stronger one does, and no lookup is sent. The clock moves 150 ms at each reading, and the eighth, the
/// one behind the row's own, is the first past 1000.
#[tokio::test]
async fn a_deadline_at_the_last_row_ranks_no_memory() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha bravo");
    let mut bound = Bound::new(&double, &bind_of("ws-own", &[])).await;
    bound.find(&["memory"], "delta", 1).await;
    double.store().calls.clear();
    double.store().tick = Duration::from_millis(150);
    for text in ["alpha", "alpha bravo charlie"] {
        bound.candidates = vec![candidate("mine", text)];
        let answer = bound
            .find(&["memory", HOST], "alpha bravo charlie", 1)
            .await;
        let reports = vec![late("memory"), complete(HOST)];
        assert_eq!(answer, found(&[(HOST, "mine")], reports));
    }
    assert!(double.store().calls.iter().all(|(_, kind)| *kind == "page"));
}

/// A snapshot at the last commit that the daemon's signed numbers hold is read from its first row on every source.
#[tokio::test]
async fn the_last_commit_of_the_daemons_range_is_read_on_each_source() {
    let double = Workspaces::default();
    double.write("w-a", i64::MAX, "in-a", "alpha");
    double.write("w-b", i64::MAX, "in-b", "alpha");
    let bound = Bound::reached(&double, &[("a", "w-a"), ("b", "w-b")]).await;
    let answer = bound.find(&["a", "b"], "alpha", 4).await;
    let reports = vec![complete("a"), complete("b")];
    assert_eq!(answer, found(&[("a", "in-a"), ("b", "in-b")], reports));
}

/// A seam that has no further routes fails a `reach` loudly, and not with the word of a daemon that opens none.
#[tokio::test]
#[should_panic(expected = "opens no further route")]
async fn a_reach_through_a_seam_with_no_further_routes_panics() {
    let mut fixture = Fixture::new();
    let handle = fixture.bind(&bind_of("ws-own", &["a"])).await;
    let _ = (fixture.gateway)
        .reach(&reach_of(&handle, &[("a", "w-a")]))
        .await;
}

/// A `reach` that its caller drops, at an open that does not end or at a close of its rollback, maps nothing, and the
/// next one closes what it left ahead of its first open: Bind's route and the three that are mapped then stand alone. The
/// close that was dropped had taken its route.
#[tokio::test]
async fn a_dropped_reach_leaves_its_routes_to_the_next_one() {
    let entries = [("a", "w-a"), ("b", "w-b"), ("c", "w-c")];
    for (at_open, at_close, left) in [
        (AtOpen::Pend, None, 3),
        (AtOpen::Fail(Cause::RouteNotOpened), Some(AtClose::Pend), 2),
    ] {
        let double = Workspaces::default();
        let mut bound = Bound::new(&double, &bind_of("ws-own", &["a", "b", "c"])).await;
        double.store().at_open = Some((2, at_open));
        double.store().at_close = at_close;
        let dropped = tokio::time::timeout(Duration::ZERO, bound.reach(&entries)).await;
        assert!(dropped.is_err());
        assert_eq!(double.store().open.len(), left);
        assert_eq!(bound.reach(&entries).await, json!({"outcome": "reached"}));
        assert_eq!(double.store().open.len(), 4);
    }
}

/// A `reach` that finds the connection ended, at an open or by a close of its rollback, is answered and ends the gateway,
/// so the line behind it is not. On the internal client the word is the one of a daemon that has stopped.
#[tokio::test]
async fn a_reach_that_meets_or_causes_the_end_of_the_connection_ends_the_gateway() {
    let entries = [("a", "w-a"), ("b", "w-b")];
    let ended = |(served, answers, log): (Served, Vec<Value>, Vec<Value>), cause: &str| {
        assert_eq!(served, Served::Lost, "{cause}");
        assert_eq!(
            answers,
            [json!({"request_id": "h-1", "refusal": "daemon_unreachable"})]
        );
        assert_eq!(
            (&log[0]["cause"], &log[1]["event"]),
            (&json!(cause), &json!("daemon_lost"))
        );
    };
    for (cause, word, at_close) in [
        (Cause::ConnectionRetired, "connection_retired", None),
        (
            Cause::RouteNotOpened,
            "route_not_opened",
            Some(AtClose::EndConnection),
        ),
    ] {
        let double = Workspaces::default();
        let mut bound = Bound::new(&double, &bind_of("ws-own", &["a", "b"])).await;
        double.store().at_open = Some((1, AtOpen::Fail(cause)));
        double.store().at_close = at_close;
        let reach = Request::Reach(reach_of(&bound.handle, &entries));
        ended(bound.serve(&[reach.clone(), reach]).await, word);
    }
    let host = ScriptedHost::start();
    let mut gateway = Gateway::new(host.config());
    let handle = handle_of(&gateway.bind(&bind_of("ws-alpha", &["a", "b"])).await);
    drop(host);
    let line = json!(Request::Reach(reach_of(&handle, &entries))).to_string() + "\n";
    let (mut answers, mut log) = (Vec::new(), Vec::new());
    let served = serve(
        &mut gateway,
        line.repeat(2).as_bytes(),
        &mut answers,
        &mut log,
    )
    .await;
    ended(
        (served.unwrap(), json_lines(answers), json_lines(log)),
        "connection_retired",
    );
}

/// The line loop answers each `reach`, and its log names the answer's word, why a well-formed one is malformed and the
/// step that failed behind `daemon_unreachable`, and no alias, workspace or handle. A Find is logged by the least report
/// among the sources that it asks for and the binding serves, an alias's among them, and as `denied` where the binding
/// serves none of those.
#[tokio::test]
async fn serve_answers_a_reach_and_logs_its_word_and_no_name() {
    let double = Workspaces::default();
    let aliases = ["alias_one", "alias_two"];
    let mut bound = Bound::new(&double, &bind_of("ws-own", &aliases)).await;
    double.store().at_open = Some((1, AtOpen::Fail(Cause::RouteNotOpened)));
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
    let results = answer["results"].as_array().unwrap();
    assert_eq!(results.len(), 16, "{answer}");
    let results = results.iter().map(|result| {
        assert_eq!(result["revision"], 1, "{result}");
        let text = |member: &str| result[member].as_str().unwrap().to_owned();
        (text("source"), text("key"))
    });
    assert_eq!(results.collect::<BTreeSet<_>>(), keys, "{answer}");
    let reports: Vec<Value> = aliases.iter().map(|alias| complete(alias)).collect();
    assert_eq!(answer["sources"], json!(reports));
    assert_eq!(daemon.activated_connections().await, activated + 1);
    assert_eq!(daemon.ended_connections().await, ended);
    gateway.close().await;
    daemon.await_ended_connections(ended + 1).await;
}

/// The daemon reads the memory switch of an alias's project when the `reach` maps it, and not at the Bind: the user's
/// configuration holds the other value then, which the Bind's own source keeps. An alias mapped while the
/// project's own configuration turns memory off finds and reads nothing of it until its binding ends, while the source
/// beside it answers from its own memory in either order, and one mapped
/// behind the change back finds the memory that stood there all along.
#[tokio::test]
async fn an_alias_keeps_the_memory_switch_that_its_reach_read() {
    let daemon = Daemon::start().await;
    let project = checkout(&daemon, "checkout");
    daemon.plugin_put(&project, "kept").await;
    daemon.plugin_put(&unmapped_root("ws-own"), "own").await;
    let (own_tier, user) = (
        project_tier(&daemon, &project),
        user_tier(&daemon, &project),
    );
    let mut gateways = Vec::new();
    for (tier, at_bind, config) in [
        (&own_tier, None, OFF),
        (&own_tier, None, ON),
        (&user, Some(ON), OFF),
        (&user, Some(OFF), ON),
    ] {
        if let Some(at_bind) = at_bind {
            switch_memory(&daemon, &project, tier, at_bind).await;
        }
        let mut gateway = daemon.unhurried().with_clock(start);
        let handle = handle_of(&gateway.bind(&bind_of("ws-own", &["team"])).await);
        switch_memory(&daemon, &project, tier, config).await;
        // The read that tells this switch from an empty store answers with the state it asks for where memory is on.
        let wire = Wire::at(&daemon.fixture.connection_file());
        let route = wire.open(&project, "look", None).await.unwrap();
        let (ids, as_of) = (&[][..], Some(1));
        let look = wire.read(
            &route,
            Rows::Objects { ids, as_of },
            Duration::from_secs(60),
        );
        let look = decoded(&look.await.unwrap());
        assert_eq!(
            look["known_as_of"],
            json!(i32::from(config == ON)),
            "{look}"
        );
        let mut reach = reach_of(&handle, &[("team", "ws-team")]);
        reach.sources[0].directory = Some(project.to_str().unwrap().to_owned());
        reach.sources[0].existing_project = true;
        let answer = serde_json::to_value(gateway.reach(&reach).await).unwrap();
        assert_eq!(answer["outcome"], "reached", "{answer}");
        gateways.push((gateway, handle, at_bind != Some(OFF), config == ON));
    }
    for (gateway, handle, is_own_on, is_on) in &gateways {
        let mut expected = vec![("memory", "own"), ("team", "kept")];
        expected.retain(|(source, _)| {
            if *source == "memory" {
                *is_own_on
            } else {
                *is_on
            }
        });
        let report = |source: &str| match expected.iter().any(|(served, _)| *served == source) {
            true => complete(source),
            false => off(source),
        };
        for order in [["memory", "team"], ["team", "memory"]] {
            let mut find = find_over(handle, &order, "plugin", 4);
            find.deadline_ms = 5000;
            let answer = decoded(&super::find(gateway, &find).await);
            assert_eq!(
                without_id(answer, "f-1"),
                found(&expected, order.map(report).to_vec())
            );
        }
        let mut read = read_request(handle, "kept", 1, 5000);
        read.source = "team".to_owned();
        let answer = serde_json::to_value(gateway.read(&read, start()).await).unwrap();
        let expected = if *is_on { "content" } else { "missing" };
        assert_eq!(answer["outcome"], expected, "{answer}");
    }
}

/// What a new binding that reaches the project of `beside` as `team` and the unmapped workspace as `other` answers to a
/// Find over both and to a Read of each one's memory, without their request ids.
async fn answers_over_aliases(daemon: &Daemon, beside: &Beside) -> Vec<Value> {
    let mut gateway = daemon.gateway().with_clock(start);
    let handle = handle_of(&gateway.bind(&bind_of("ws-own", &["team", "other"])).await);
    let mut reach = reach_of(&handle, &[("team", "ws-team"), ("other", "ws-alpha")]);
    reach.sources[0].directory = Some(beside.project.to_str().unwrap().to_owned());
    reach.sources[0].existing_project = true;
    let answer = serde_json::to_value(gateway.reach(&reach).await).unwrap();
    assert_eq!(without_id(answer, "h-1"), json!({"outcome": "reached"}));
    let mut find = find_over(&handle, &["team", "other"], "plugin", 4);
    find.deadline_ms = 5000;
    let found = decoded(&super::find(&gateway, &find).await);
    let mut answers = vec![without_id(found, "f-1")];
    for (source, key) in [("team", KEPT), ("other", UNMAPPED)] {
        let mut read = read_request(&handle, key, 1, 5000);
        (read.source, read.request_id) = (source.to_owned(), format!("r-{source}"));
        let answer = serde_json::to_value(gateway.read(&read, start()).await).unwrap();
        answers.push(without_id(answer, &read.request_id));
    }
    end(daemon, gateway).await;
    answers
}

/// A `reach` succeeds where the path of the user's configuration directory comes to go up from a directory that is not
/// there, and where it holds U+FFFD from the start of a second daemon on the same store. No file stands under either.
/// Each alias, mapped to a project or not, answers then as one whose memory is off. The aliases reached
/// while the first directory resolved are the control that both memories are there to find.
#[tokio::test]
async fn an_alias_under_a_users_directory_that_is_not_followed_answers_as_one_whose_memory_is_off()
{
    let reports = vec![complete("team"), complete("other")];
    let kept = found(&[("other", UNMAPPED), ("team", KEPT)], reports);
    let missing = json!({"outcome": "missing"});
    let none = found(&[], vec![off("team"), off("other")]);
    let none = [none, missing.clone(), missing];
    let beside = Beside::new();
    std::fs::create_dir(beside.at("real")).unwrap();
    let daemon = Daemon::start_under(private_dir(), &beside.at("real/../cfg")).await;
    beside.fill(&daemon).await;
    let served = answers_over_aliases(&daemon, &beside).await;
    assert_eq!(served[0], kept);
    for read in &served[1..] {
        assert_eq!(read["outcome"], "content", "{read}");
    }
    std::fs::remove_dir(beside.at("real")).unwrap();
    assert_eq!(answers_over_aliases(&daemon, &beside).await, none);

    let state = daemon.into_state().await;
    let daemon = Daemon::start_under(state, &beside.at("up-\u{fffd}/cfg")).await;
    assert_both_stored(&daemon);
    assert_eq!(answers_over_aliases(&daemon, &beside).await, none);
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
    let (script, path) = (Arc::downgrade(&host.script), reserved.clone());
    *host.script.before_answer.lock().unwrap() = Some(Box::new(move || {
        if script.upgrade().unwrap().opens.lock().unwrap().len() == 3 {
            std::fs::create_dir(&path).unwrap();
        }
    }));
    let reach = reach_of(&handle, &[("a", "ws-beta"), ("b", "ws-gamma")]);
    let answer = serde_json::to_value(gateway.reach(&reach).await).unwrap();
    assert_eq!(answer["refusal"], "reserved_path_present", "{answer}");
    host.await_ended(2).await;
    let of = |routes: &Mutex<Vec<_>>| routes.lock().unwrap().clone();
    let (admitted, mut ended) = (of(&host.script.admitted), of(&host.script.ended));
    ended.sort_by_key(|route| admitted.iter().position(|admitted| admitted == route));
    assert_eq!(ended, admitted[1..], "Bind's own route stands");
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

/// SC1 on the internal client: a call on an alias's route that was closed alone fails as the end of that route, with the
/// connection standing, and a call on an alias's route once the connection has ended fails as the end of the connection,
/// the call that meets the end and the one behind it alike.
#[tokio::test]
async fn a_call_on_an_aliass_route_tells_the_end_of_its_connection_from_its_own() {
    let host = ScriptedHost::start();
    let wire = Wire::at(host.config().connection_file());
    let first = wire.open(Path::new(ALPHA_ROOT), "own", None).await.unwrap();
    let closed = wire.open_beside(&first, Path::new(BETA_ROOT), "closed", None);
    let closed = closed.await.unwrap();
    let alias = wire.open_beside(&first, Path::new(BETA_ROOT), "alias", None);
    let alias = alias.await.unwrap();
    let limit = Duration::from_secs(5);
    assert!(wire.close_beside(&closed).await, "the connection stands");
    let alone = wire.chain(&closed, &["key"], limit).await;
    assert_eq!(alone, Err(CallFailed::RouteEnded));
    let again = wire.close_beside(&closed).await;
    assert!(again, "a route that is gone is no lost connection");
    drop(host);
    for call in ["the first", "the second"] {
        let ended = wire.chain(&alias, &["key"], limit).await;
        assert_eq!(ended, Err(CallFailed::Unanswered), "{call} call");
    }
    assert!(!wire.close_beside(&alias).await, "the connection has ended");
}

/// A version 2 answer names the shared scope and a principal's own by the forms of their ids. A row under any other, as
/// of a root that the daemon resolved elsewhere, makes the page none: the source answers `unavailable`, and no word that
/// would be wrong.
#[tokio::test]
async fn a_row_under_a_scope_that_no_answer_names_is_no_page() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    double.write("ws-own", 2, "shared", "alpha");
    let bound = Bound::new(&double, &bind_of("ws-own", &[])).await;
    let unavailable = json!({"source": "memory", "outcome": "unavailable"});
    for (scope, word) in [
        (None, Some("workspace")),
        (Some(":principal:0a"), Some("principal")),
        (Some("project:0a"), None),
        (Some(":team:0a"), None),
    ] {
        double.store().scope_behind = scope;
        let found = bound.find(&["memory"], "alpha", 4).await;
        let read = bound.read("memory", "own").await;
        if let Some(word) = word {
            let stated = [0, 1].map(|at| found["results"][at]["provenance"]["scope"].clone());
            assert_eq!(stated, [json!("workspace"), json!(word)]);
            assert_eq!(read["provenance"]["scope"], word, "{read}");
        } else {
            assert_eq!(found, json!({"results": [], "sources": [unavailable]}));
            assert_eq!(read, json!({"outcome": "unavailable"}), "{scope:?}");
        }
    }
}

/// A row whose payload holds a name as `null` makes the page none: read as absent, a `null` for `applies_to` would say
/// that the store names no principal the record applies to.
#[tokio::test]
async fn a_row_with_a_name_that_is_null_is_no_page() {
    let unavailable = json!({"source": "memory", "outcome": "unavailable"});
    for name in ["applies_to", "author"] {
        let double = Workspaces::default();
        double.write("ws-null", 1, "own", "alpha");
        let bound = Bound::new(&double, &bind_of("ws-null", &[])).await;
        let found = bound.find(&["memory"], "alpha", 4).await;
        assert_eq!(found["results"][0]["key"], "own", "{found}");
        double.store().null_name = Some(name);
        let found = bound.find(&["memory"], "alpha", 4).await;
        assert_eq!(
            found,
            json!({"results": [], "sources": [unavailable]}),
            "{name}"
        );
        let read = bound.read("memory", "own").await;
        assert_eq!(read, json!({"outcome": "unavailable"}), "{name}");
    }
}
