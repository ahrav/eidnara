//! One play of a schedule on a site of its own: each tenant's operations in the schedule's order, and what each was
//! answered.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use daemon::kernel_route_fixtures::route_request;
use portable_contract::BindRequest;
use portable_gateway::{
    SeedError, SeedMemory, SeedStanding, SeedStatement, Written, seed_as, unmapped_root,
};
use serde_json::{Value, json};

use super::lives::{Kind, LIMITS, NAMES, Op, PRINCIPALS, QUERIES, Ref, SESSIONS, Step, TEXTS};
use super::site::{Dirs, Site, open_route};
use super::support::direct_host::try_request_json;
use super::support::gateway_process::{GatewayProcess, delete_command, ended, erase_command};

/// What a seed of the tenant printed, with what a later correction or retirement of it states again.
#[derive(Clone)]
struct Rec {
    written: Written,
    side: bool,
    standing: u8,
    principal: u8,
}

/// The members of a tenant's last Bind that bound.
#[derive(Clone)]
struct Spec {
    v2: bool,
    principal: u8,
    session: u8,
    reach: bool,
}

/// One tenant in a play: its two workspaces, its binding, and what it was given.
struct Tenant {
    main: String,
    side: String,
    project: Option<PathBuf>,
    spec: Option<Spec>,
    gateway: Option<(Bound, String)>,
    /// The wall time that the tenant's gateway is given for a request, in milliseconds: the same fixed instant at the
    /// start of each play, and a day more behind each `Clock` of the tenant. Only a gateway of the library reads it.
    clock_ms: u64,
    written: Vec<Rec>,
    pairs: Vec<(String, u64)>,
    names: BTreeSet<u8>,
    texts: BTreeSet<u8>,
    sessions: BTreeSet<u8>,
    answers: Vec<Value>,
    sent: u64,
}

impl Tenant {
    fn new(kind: Kind, who: usize, dirs: &Dirs) -> Self {
        let (main, side) = match kind {
            Kind::Workspaces => (["acme", "globex"][who], ["acme-team", "globex-team"][who]),
            Kind::Projects => ("main", ["a-team", "b-team"][who]),
            Kind::Homes => ("main", "team"),
            Kind::Principals | Kind::Shared => ("commons", ["ada-side", "bob-side"][who]),
        };
        let project = match kind {
            Kind::Projects => Some(dirs.projects[who].clone()),
            Kind::Homes => Some(dirs.projects[0].clone()),
            Kind::Workspaces | Kind::Principals | Kind::Shared => None,
        };
        Self {
            main: main.to_owned(),
            side: side.to_owned(),
            project,
            spec: None,
            gateway: None,
            clock_ms: CLOCK_BASE_MS,
            written: Vec::new(),
            pairs: Vec::new(),
            names: BTreeSet::new(),
            texts: BTreeSet::new(),
            sessions: BTreeSet::new(),
            answers: Vec::new(),
            sent: 0,
        }
    }

    /// The next request id of the tenant. An answer is recorded without it, since a Bind sent again moves the count.
    fn id(&mut self) -> String {
        self.sent += 1;
        format!("r-{}", self.sent)
    }

    /// Keeps a key and revision that the tenant was given, once.
    fn learn(&mut self, key: &str, revision: u64) {
        let pair = (key.to_owned(), revision);
        if !self.pairs.contains(&pair) {
            self.pairs.push(pair);
        }
    }

    /// The root that a plugin's route of the tenant stands at: its project, or its unmapped workspace's root.
    fn root(&self) -> PathBuf {
        (self.project.clone()).unwrap_or_else(|| unmapped_root(&self.main))
    }

    /// The Bind under which a seed writes into the tenant's workspace, or into its side workspace.
    fn seed_bind(&self, side: bool, principal: u8) -> BindRequest {
        let mapped = self.project.as_ref().filter(|_| !side);
        let list = |word: &str| vec![word.to_owned()];
        BindRequest {
            request_id: "seed".to_owned(),
            versions: vec![1, 2],
            workspace: if side {
                self.side.clone()
            } else {
                self.main.clone()
            },
            principal: PRINCIPALS[principal as usize].to_owned(),
            host_session: SESSIONS[0].to_owned(),
            sources: list("memory"),
            operations: [list("find"), list("read")].concat(),
            directory: mapped.map(|root| root.to_str().expect("a UTF-8 path").to_owned()),
            existing_project: mapped.is_some(),
        }
    }
}

/// What a play gives back: each tenant's answers in its own order, the collisions that the schedule really made, by
/// their kind, and how often the player sent a Bind or a seed again.
pub struct Played {
    pub answers: [Vec<Value>; 2],
    pub collisions: BTreeMap<&'static str, u64>,
    pub again: u64,
}

/// The play's own state beside the tenants: the collisions it made, what it sent again, the scan bound of its
/// gateways, and whether each tenant has a data root and a daemon of its own.
struct World {
    collisions: BTreeMap<&'static str, u64>,
    again: u64,
    bound: Option<String>,
    apart: bool,
    sessions_apart: bool,
    kind: Kind,
    /// Whether each gateway is the library inside the test, with a clock of its tenant's own; and the home that such
    /// a gateway resolves a mapped directory against.
    clock: bool,
    home: PathBuf,
    /// Whether another thread plays on the same data root, so that no call waits for the daemon's connections to
    /// settle; and the round of a life that is played over and over.
    loose: bool,
    round: u64,
}

impl World {
    fn collide(&mut self, kind: &'static str) {
        *self.collisions.entry(kind).or_default() += 1;
    }
}

/// Plays `steps` and stops each daemon: on one site, or for the kind `Homes` on a site for each tenant, which starts at
/// the tenant's first operation. Every gateway of the play runs under the scan bound `bound`, where one is given.
pub async fn play(steps: &[Step], kind: Kind, dirs: &Dirs, bound: Option<u64>) -> Played {
    let mut sites: [Option<Site>; 2] = [None, None];
    let mut tenants = [Tenant::new(kind, 0, dirs), Tenant::new(kind, 1, dirs)];
    let mut world = World {
        collisions: BTreeMap::new(),
        again: 0,
        bound: bound.map(|rows| rows.to_string()),
        apart: kind == Kind::Homes,
        sessions_apart: std::env::var("NEIGHBOUR_SESSIONS").is_ok_and(|word| word == "apart"),
        kind,
        clock: std::env::var_os("NEIGHBOUR_CLOCK").is_some(),
        home: dirs.home.clone(),
        loose: false,
        round: 0,
    };
    for (who, op) in steps {
        let who = usize::from(*who);
        let place = if world.apart { who } else { 0 };
        if sites[place].is_none() {
            sites[place] = Some(Site::start(dirs).await);
        }
        let site = sites[place].as_mut().expect("a site");
        let answer = act(site, dirs, &mut tenants, who, op, &mut world).await;
        let name = format!("{op:?}");
        let name = name.split([' ', '{']).next().unwrap_or_default().to_owned();
        tenants[who]
            .answers
            .push(json!({"op": name, "answer": answer}));
    }
    for tenant in &mut tenants {
        tenant.gateway = None;
    }
    let [first, second] = tenants;
    Played {
        answers: [first.answers, second.answers],
        collisions: world.collisions,
        again: world.again,
    }
}

/// Plays `steps` on `site` while another thread may play on the same data root: no call waits for the daemon's
/// connections to settle. With `until`, the steps are played over and over, each round's puts under new names, until
/// the flag is set; the answers are then those of every round.
pub async fn life(
    site: &mut Site,
    steps: &[Step],
    kind: Kind,
    dirs: &Dirs,
    bound: Option<u64>,
    until: Option<&std::sync::atomic::AtomicBool>,
) -> Played {
    let mut tenants = [Tenant::new(kind, 0, dirs), Tenant::new(kind, 1, dirs)];
    let mut world = World {
        collisions: BTreeMap::new(),
        again: 0,
        bound: bound.map(|rows| rows.to_string()),
        apart: false,
        sessions_apart: false,
        kind,
        clock: false,
        home: dirs.home.clone(),
        loose: true,
        round: 0,
    };
    let stopped = || until.is_none_or(|stop| stop.load(std::sync::atomic::Ordering::SeqCst));
    loop {
        for (who, op) in steps {
            if until.is_some() && stopped() {
                break;
            }
            let who = usize::from(*who);
            let answer = act(site, dirs, &mut tenants, who, op, &mut world).await;
            let name = format!("{op:?}");
            let name = name.split([' ', '{']).next().unwrap_or_default().to_owned();
            tenants[who]
                .answers
                .push(json!({"op": name, "answer": answer}));
        }
        world.round += 1;
        if stopped() {
            break;
        }
    }
    for tenant in &mut tenants {
        tenant.gateway = None;
    }
    let [first, second] = tenants;
    Played {
        answers: [first.answers, second.answers],
        collisions: world.collisions,
        again: world.again,
    }
}

/// The connections that the daemon of `who` holds while the play stands still: the test's client and each bound
/// gateway under its data root.
fn held(tenants: &[Tenant; 2], who: usize, world: &World) -> u64 {
    if world.loose {
        return u64::MAX;
    }
    if world.apart {
        return 1 + u64::from(tenants[who].gateway.is_some());
    }
    1 + tenants
        .iter()
        .filter(|tenant| tenant.gateway.is_some())
        .count() as u64
}

/// Starts a gateway for the tenant and binds it by `spec`, with its `reach` where the spec has one. A Bind that is
/// refused with a retryable word is sent again to a new gateway, up to five times, as its row of the contract allows.
async fn bind(
    site: &Site,
    tenants: &mut [Tenant; 2],
    who: usize,
    spec: Spec,
    world: &mut World,
) -> Value {
    tenants[who].gateway = None;
    let held = held(tenants, who, world);
    let launch: Vec<&str> = (world.bound.iter())
        .flat_map(|rows| ["--scan-bound", rows.as_str()])
        .collect();
    let clock = world.clock.then(|| site.config_at(&world.home));
    let rows = world.bound.as_ref().and_then(|rows| rows.parse().ok());
    let tenant = &mut tenants[who];
    let (mut sources, mut operations) = (vec!["memory"], vec!["find", "read"]);
    if spec.reach {
        sources.push("team");
        operations.push("reach");
    }
    let mut request = json!({
        "versions": if spec.v2 { json!([1, 2]) } else { json!([1]) },
        "workspace": tenant.main,
        "principal": PRINCIPALS[spec.principal as usize],
        "host_session": SESSIONS[spec.session as usize],
        "sources": sources,
        "operations": operations,
    });
    if let Some(project) = &tenant.project {
        request["directory"] = json!(project);
        request["existing_project"] = json!(true);
    }
    for attempt in 0.. {
        site.settled(held).await;
        let mut process = match &clock {
            Some(config) => {
                let gateway = portable_gateway::Gateway::new(config.clone());
                let gateway = match rows {
                    Some(rows) => gateway.with_scan_bound(rows),
                    None => gateway,
                };
                Bound::Library(Box::new(gateway))
            }
            None => Bound::Process(GatewayProcess::start(&site.root, &launch)),
        };
        request["request_id"] = json!(tenant.id());
        let answer = process
            .ask(&json!({"bind": request}), tenant.clock_ms)
            .await;
        let refusal = answer["refusal"].as_str();
        if matches!(refusal, Some("daemon_busy" | "daemon_unreachable")) && attempt < 5 {
            world.again += 1;
            drop(process);
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        }
        let Some(handle) = answer["handle"].as_str().map(str::to_owned) else {
            tenant.spec = None;
            return json!({"bind": answer});
        };
        let mut reached = Value::Null;
        if spec.reach {
            let entry = json!({"source": "team", "workspace": tenant.side});
            let reach = json!({"request_id": tenant.id(), "handle": handle, "sources": [entry]});
            reached = process.ask(&json!({"reach": reach}), tenant.clock_ms).await;
        }
        tenant.gateway = Some((process, handle));
        tenant.spec = Some(spec);
        return json!({"bind": answer, "reach": reached});
    }
    unreachable!("the loop returns")
}

/// Whether the tenant holds a binding. Behind a restart of the daemon a host starts a new gateway and binds again, as
/// the contract's row for the end of a gateway's output says; the player does so with the tenant's last Bind, and an
/// answer other than a binding is the operation's answer.
async fn ensure(
    site: &Site,
    tenants: &mut [Tenant; 2],
    who: usize,
    world: &mut World,
) -> Result<(), Value> {
    if tenants[who].gateway.is_some() {
        return Ok(());
    }
    let Some(spec) = tenants[who].spec.clone() else {
        return Err(json!("no binding"));
    };
    let answer = bind(site, tenants, who, spec, world).await;
    if tenants[who].gateway.is_some() {
        return Ok(());
    }
    Err(json!({"bound again": answer}))
}

/// A key that nobody ever wrote, in the form of a seeded memory's.
fn never(place: u8) -> Written {
    Written {
        object_id: format!("mem_{:032x}", 0xfee1_dead_0000_u64 + u64::from(place)),
        revision: 1,
    }
}

/// The key and revision that `of` names for a Read: one the tenant was given, one the neighbour was given, or one that
/// nobody wrote. `true` where it is really the neighbour's.
fn pair(tenants: &[Tenant; 2], who: usize, of: Ref) -> (String, u64, bool) {
    let at = |table: &[(String, u64)], place: u8| {
        let entry = table.get(usize::from(place) % table.len().max(1));
        entry.cloned().unwrap_or_else(|| {
            let never = never(place);
            (never.object_id, never.revision)
        })
    };
    match of {
        Ref::Own(place) => {
            let (key, revision) = at(&tenants[who].pairs, place);
            (key, revision, false)
        }
        Ref::Theirs(place) => {
            // What the neighbour's own seeds printed, and nothing it found: in `Shared` it finds this tenant's records.
            // Under two data roots a seed of one name prints one key for both tenants, and that key is the tenant's own.
            let own = &tenants[who].written;
            let theirs: Vec<(String, u64)> = (tenants[1 - who].written.iter())
                .map(|rec| (rec.written.object_id.clone(), rec.written.revision))
                .filter(|(key, _)| own.iter().all(|rec| rec.written.object_id != *key))
                .collect();
            let (key, revision) = at(&theirs, place);
            (key, revision, !theirs.is_empty())
        }
        Ref::Never(place) => (never(place).object_id, 1, false),
    }
}

/// The printed memory that `of` names for a change: one of the tenant's own seeds with its side, standing and principal,
/// or the neighbour's or nobody's under the side, standing and principal that the operation gives.
fn record(tenants: &[Tenant; 2], who: usize, of: Ref, given: (bool, u8, u8)) -> (Rec, bool) {
    let (side, standing, principal) = given;
    let foreign = |written: Written| Rec {
        written,
        side,
        standing,
        principal,
    };
    let at = |table: &[Rec], place: u8| table.get(usize::from(place) % table.len().max(1)).cloned();
    match of {
        Ref::Own(place) => {
            let own = at(&tenants[who].written, place);
            (own.unwrap_or_else(|| foreign(never(place))), false)
        }
        Ref::Theirs(place) => {
            let own = &tenants[who].written;
            let theirs: Vec<Rec> = (tenants[1 - who].written.iter())
                .filter(|rec| {
                    own.iter()
                        .all(|held| held.written.object_id != rec.written.object_id)
                })
                .cloned()
                .collect();
            match at(&theirs, place) {
                Some(theirs) => (foreign(theirs.written), true),
                None => (foreign(never(place)), false),
            }
        }
        Ref::Never(place) => (foreign(never(place)), false),
    }
}

/// Sends one statement of the seeding function for the tenant, while the gateways that run stay bound. A statement
/// whose outcome is unknown is sent again, as the README says of a store that is starting.
async fn state(
    site: &Site,
    dirs: &Dirs,
    tenants: &[Tenant; 2],
    who: usize,
    rec: &Rec,
    statement: &SeedStatement<'_>,
    world: &mut World,
) -> Result<Written, SeedError> {
    let bind = tenants[who].seed_bind(rec.side, rec.principal);
    let standings = [
        SeedStanding::Unnamed,
        SeedStanding::Authored,
        SeedStanding::Own,
    ];
    let standing = standings[usize::from(rec.standing)];
    let held = held(tenants, who, world);
    for attempt in 0.. {
        site.settled(held).await;
        let answer = seed_as(&site.config(dirs), &bind, statement, standing).await;
        site.settled(held).await;
        if matches!(answer, Err(SeedError::Unknown(_))) && attempt < 40 {
            world.again += 1;
            tokio::time::sleep(Duration::from_millis(50)).await;
            continue;
        }
        return answer;
    }
    unreachable!("the loop returns")
}

/// A seed's answer as the transcript holds it.
fn printed(answer: &Result<Written, SeedError>) -> Value {
    match answer {
        Ok(written) => json!({"object_id": written.object_id, "revision": written.revision}),
        Err(error) => json!({"error": error.to_string()}),
    }
}

/// The memory of the pool's text at `text`, as the memory tool writes one.
fn memory(text: u8) -> SeedMemory<'static> {
    let (category, summary) = TEXTS[usize::from(text)];
    SeedMemory::tool(category, summary)
}

/// Does one operation of the tenant `who` and returns what it was answered.
async fn act(
    site: &mut Site,
    dirs: &Dirs,
    tenants: &mut [Tenant; 2],
    who: usize,
    op: &Op,
    world: &mut World,
) -> Value {
    let other = 1 - who;
    match *op {
        Op::Bind {
            v2,
            principal,
            session,
            reach,
        } => {
            let spec = Spec {
                v2,
                principal,
                session,
                reach,
            };
            let theirs = tenants[other]
                .spec
                .clone()
                .filter(|_| tenants[other].gateway.is_some());
            let answer = bind(site, tenants, who, spec, world).await;
            if let (Some(theirs), true) = (theirs, tenants[who].gateway.is_some()) {
                world.collide("a Bind beside the neighbour's live binding");
                if (theirs.principal, theirs.session) == (principal, session) {
                    world.collide(
                        "a Bind of the principal and host session of the neighbour's live binding",
                    );
                }
                if tenants[who].main == tenants[other].main {
                    world.collide("a Bind of the workspace id of the neighbour's live binding");
                }
            }
            answer
        }
        Op::Put {
            side,
            name,
            text,
            standing,
            principal,
        } => {
            let rec = Rec {
                written: never(0),
                side,
                standing,
                principal,
            };
            // A life that is played over and over beside another puts under new names in each round.
            let named = match world.round {
                0 => NAMES[usize::from(name)].to_owned(),
                round => format!("{}-{round}", NAMES[usize::from(name)]),
            };
            let statement = SeedStatement::Put {
                name: &named,
                memory: memory(text),
                writer: PRINCIPALS[usize::from(principal)],
            };
            let answer = state(site, dirs, tenants, who, &rec, &statement, world).await;
            if let Ok(written) = &answer {
                if tenants[other].names.contains(&name) {
                    world.collide("a put under a name the neighbour put under");
                }
                if tenants[other].texts.contains(&text) {
                    world.collide("a put or a correction of a text the neighbour wrote");
                }
                let tenant = &mut tenants[who];
                tenant.names.insert(name);
                tenant.texts.insert(text);
                tenant.learn(&written.object_id, written.revision);
                tenant.written.push(Rec {
                    written: written.clone(),
                    ..rec
                });
            }
            printed(&answer)
        }
        Op::Correct {
            of,
            text,
            side,
            standing,
            principal,
        } => {
            let (rec, theirs) = record(tenants, who, of, (side, standing, principal));
            if theirs {
                world.collide("a correction that names a memory the neighbour was given");
            }
            let statement = SeedStatement::Correct {
                predecessor: &rec.written,
                memory: memory(text),
                writer: PRINCIPALS[usize::from(rec.principal)],
            };
            let answer = state(site, dirs, tenants, who, &rec, &statement, world).await;
            if let Ok(written) = &answer {
                if tenants[other].texts.contains(&text) {
                    world.collide("a put or a correction of a text the neighbour wrote");
                }
                let tenant = &mut tenants[who];
                tenant.texts.insert(text);
                tenant.learn(&written.object_id, written.revision);
                tenant.written.push(Rec {
                    written: written.clone(),
                    ..rec
                });
            }
            printed(&answer)
        }
        Op::Retire {
            of,
            side,
            standing,
            principal,
        } => {
            let (rec, theirs) = record(tenants, who, of, (side, standing, principal));
            if theirs {
                world.collide("a retirement that names a memory the neighbour was given");
            }
            let statement = SeedStatement::Retire {
                memory: &rec.written,
                writer: PRINCIPALS[usize::from(rec.principal)],
            };
            printed(&state(site, dirs, tenants, who, &rec, &statement, world).await)
        }
        Op::Find {
            query,
            limit,
            sources,
        } => {
            if let Err(answer) = ensure(site, tenants, who, world).await {
                return answer;
            }
            let query = QUERIES[usize::from(query)];
            let holds = |text: &u8| {
                query
                    .split(' ')
                    .any(|term| !term.is_empty() && TEXTS[usize::from(*text)].1.contains(term))
            };
            if tenants[other].texts.iter().any(holds) {
                world.collide("a Find whose query holds a term of a text the neighbour wrote");
            }
            let tenant = &mut tenants[who];
            let reach = tenant.spec.as_ref().is_some_and(|spec| spec.reach);
            let sources = match (reach, sources) {
                (true, 1) => json!(["team"]),
                (_, 2) => json!(["memory", "team"]),
                _ => json!(["memory"]),
            };
            let (id, clock) = (tenant.id(), tenant.clock_ms);
            let (process, handle) = tenant.gateway.as_mut().expect("a binding");
            let find = json!({"request_id": id, "handle": handle, "query": query, "sources": sources,
                "limit": LIMITS[usize::from(limit)], "deadline_ms": 5000});
            let answer = process.ask(&json!({"find": find}), clock).await;
            for result in answer["results"].as_array().into_iter().flatten() {
                if let (Some(key), Some(revision)) =
                    (result["key"].as_str(), result["revision"].as_u64())
                {
                    tenant.learn(key, revision);
                }
            }
            answer
        }
        _ => act_further(site, dirs, tenants, who, op, world).await,
    }
}

/// [`act`] for the operations that write no memory through the seeding function.
async fn act_further(
    site: &mut Site,
    dirs: &Dirs,
    tenants: &mut [Tenant; 2],
    who: usize,
    op: &Op,
    world: &mut World,
) -> Value {
    let other = 1 - who;
    match *op {
        Op::Read {
            of,
            alias,
            revision,
        } => {
            if let Err(answer) = ensure(site, tenants, who, world).await {
                return answer;
            }
            let (key, held, theirs) = pair(tenants, who, of);
            if theirs {
                world.collide("a Read of a key the neighbour was given");
            }
            let tenant = &mut tenants[who];
            let reach = tenant.spec.as_ref().is_some_and(|spec| spec.reach);
            let revision = [held, held + 1, 0][usize::from(revision)];
            let source = if alias && reach { "team" } else { "memory" };
            let (id, clock) = (tenant.id(), tenant.clock_ms);
            let (process, handle) = tenant.gateway.as_mut().expect("a binding");
            let read = json!({"request_id": id, "handle": handle, "source": source, "key": key,
                "revision": revision, "deadline_ms": 5000});
            let answer = process.ask(&json!({"read": read}), clock).await;
            if let (Some(key), Some(revision)) =
                (answer["key"].as_str(), answer["revision"].as_u64())
            {
                tenant.learn(key, revision);
            }
            answer
        }
        Op::Erase {
            of,
            side,
            principal,
        } => {
            let (rec, theirs) = record(tenants, who, of, (side, 0, 0));
            if theirs {
                world.collide("an erase that names a memory the neighbour was given");
            }
            if !tenants[other].written.is_empty() {
                world.collide("an erase or a delete beside the neighbour's memories");
            }
            let tenant = &tenants[who];
            let workspace = if side { &tenant.side } else { &tenant.main };
            let mut args = vec!["--workspace", workspace, "--key", &rec.written.object_id];
            args.extend(["--operator", "operator"]);
            let project = tenant.project.as_ref().filter(|_| !side);
            args.extend(
                project
                    .iter()
                    .flat_map(|root| ["--directory", root.to_str().expect("UTF-8")]),
            );
            args.extend(
                principal
                    .iter()
                    .flat_map(|name| ["--principal", PRINCIPALS[usize::from(*name)]]),
            );
            operator(
                site,
                held(tenants, who, world),
                erase_command(&site.root, &args),
            )
            .await
        }
        Op::Delete { side } => {
            if !tenants[other].written.is_empty() {
                world.collide("an erase or a delete beside the neighbour's memories");
            }
            let tenant = &tenants[who];
            let workspace = if side { &tenant.side } else { &tenant.main };
            let mut args = vec!["--workspace", workspace, "--operator", "operator"];
            let project = tenant.project.as_ref().filter(|_| !side);
            args.extend(
                project
                    .iter()
                    .flat_map(|root| ["--directory", root.to_str().expect("UTF-8")]),
            );
            operator(
                site,
                held(tenants, who, world),
                delete_command(&site.root, &args),
            )
            .await
        }
        Op::Clock => {
            tenants[who].clock_ms += 86_400_000;
            // A planted fault of the player's own, to show that the relation can fail: with `NEIGHBOUR_CLOCK=shared`
            // one tenant's day moves the neighbour's clock as well.
            if std::env::var("NEIGHBOUR_CLOCK").is_ok_and(|word| word == "shared") {
                tenants[other].clock_ms += 86_400_000;
            }
            json!("a day on")
        }
        Op::Flood { count } => {
            // In the workspace that two principals share, the records are the tenant's own; elsewhere nobody's.
            let shared = matches!(world.kind, Kind::Principals | Kind::Shared);
            let (standing, principal) = if shared { (2, who as u8) } else { (0, 0) };
            let rec = Rec {
                written: never(0),
                side: false,
                standing,
                principal,
            };
            let mut put = 0;
            for place in 0..count {
                let name = format!("flood-{place}");
                let text = (place % super::lives::POOL_TEXTS as u16) as u8;
                let statement = SeedStatement::Put {
                    name: &name,
                    memory: memory(text),
                    writer: PRINCIPALS[usize::from(principal)],
                };
                let answer = state(site, dirs, tenants, who, &rec, &statement, world).await;
                put += u64::from(answer.is_ok());
                tenants[who].texts.insert(text);
            }
            json!({"put": put})
        }
        Op::Restart => {
            if tenants[other].gateway.is_some() {
                world.collide("a restart under the neighbour's live binding");
            }
            for (place, tenant) in tenants.iter_mut().enumerate() {
                if !world.apart || place == who {
                    tenant.gateway = None;
                }
            }
            site.restart(dirs).await;
            json!("restarted")
        }
        Op::Capture { session, .. }
        | Op::Work { session }
        | Op::Forget { session }
        | Op::Pass { session, .. }
        | Op::Todo { session, .. }
        | Op::Status { session }
        | Op::Call { session, .. } => {
            if !world.sessions_apart && tenants[other].sessions.contains(&session) {
                world.collide("a plugin's call under a session id the neighbour's plugin used");
            }
            tenants[who].sessions.insert(session);
            // With the sessions kept apart, the second tenant's plugin names its sessions `t-1` and `t-2`.
            let name = SESSIONS[usize::from(session)];
            let name = if world.sessions_apart && who == 1 {
                name.replace('s', "t")
            } else {
                name.to_owned()
            };
            plugin(site, &tenants[who], op, &name).await
        }
        _ => unreachable!("`act` takes the other operations"),
    }
}

/// Runs an operator's command to its end while the gateways that run stay bound: its exit status and what it printed.
async fn operator(site: &Site, held: u64, command: std::process::Command) -> Value {
    site.settled(held).await;
    let (status, stdout, _) = ended(command);
    site.settled(held).await;
    let printed = serde_json::from_str::<Value>(&stdout).unwrap_or(Value::String(stdout));
    json!({"status": status, "stdout": printed})
}

/// One call of a plugin's route at the tenant's root, under a session id of the pool: a typed message offered to
/// capture, the capture work taken and answered with an extraction that states each offered message as a rule, or the
/// session's delete.
async fn plugin(site: &Site, tenant: &Tenant, op: &Op, session: &str) -> Value {
    let root = tenant.root();
    let client = site.client();
    let said = |answer: Result<Value, host_runtime::CallError>| match answer {
        Ok(answer) => answer,
        Err(error) => json!({"error": error.to_string()}),
    };
    let request = match *op {
        Op::Capture { text, message, .. } => {
            let mut capture = route_request("memory.capture", session, &root);
            let typed = json!({"id": format!("typed-{message}"), "role": "user", "text": TEXTS[usize::from(text)].1});
            capture["messages"] = json!([typed]);
            capture
        }
        Op::Work { .. } => route_request("memory.capture.next", session, &root),
        Op::Forget { .. } => json!({"method": "session.delete", "session_id": session}),
        Op::Status { .. } => json!({"method": "session.status", "session_id": session}),
        Op::Call { method, .. } => {
            let (name, body) = CALLS[usize::from(method)];
            let mut call: Value = serde_json::from_str(body).expect("a call's members");
            call["method"] = json!(name);
            call["session_id"] = json!(session);
            if name.starts_with("memory.capture") {
                call["project_root"] = json!(root);
            }
            call
        }
        Op::Todo { text, .. } => {
            let entry = json!({"content": TEXTS[usize::from(text)].1, "status": "pending", "priority": "high"});
            json!({"method": "todo_state.set", "session_id": session, "state_json": json!([entry]).to_string(),
                "owner_message_id": "p-0"})
        }
        Op::Pass { message, .. } => {
            // One typed question as the window of a pass, in the form that the Pi plugin's profile reads, or with
            // `NEIGHBOUR_PROFILE=opencode` the OpenCode plugin's.
            let (asked, sent) = ("Please list the open tasks.", 1_700_000_000_000_u64);
            let (profile, entry) = if opencode() {
                let info = json!({"id": format!("p-{message}"), "sessionID": session, "role": "user", "time": {"created": sent}});
                (
                    "opencode-aisdk",
                    json!({"info": info, "parts": [{"type": "text", "text": asked}]}),
                )
            } else {
                let typed = json!({"role": "user", "content": asked, "timestamp": sent});
                (
                    "pi",
                    json!({"type": "message", "id": format!("p-{message}"), "parentId": null, "message": typed}),
                )
            };
            json!({"kind": "transform", "boundary": null, "base_revision": "base-1", "serializer_profile": profile,
                "session_id": session, "render_config": "config-1", "native_messages": [entry]})
        }
        _ => unreachable!("a plugin's operation"),
    };
    let harness = if opencode() { "opencode" } else { "pi" };
    let route = open_route(client, &root, harness, session, None).await;
    let mut answer = said(try_request_json(client, route, request).await);
    if matches!(op, Op::Work { .. }) && answer["state"] == "work" {
        let prompt = answer["prompt"].as_str().unwrap_or_default();
        let prompt: Value = serde_json::from_str(prompt).unwrap_or_default();
        let offered = prompt["messages"].as_array().cloned().unwrap_or_default();
        let decisions: Vec<Value> = (offered.iter())
            .map(|message| {
                let rule = json!({"category": "PROJECT_RULES", "content": message["text"],
                    "quote": message["text"], "speaker": "user", "lifetime": "lasting"});
                json!({"message_id": message["id"], "memories": [rule]})
            })
            .collect();
        let extraction = json!({"version": 1, "decisions": decisions});
        let mut submit = route_request("memory.capture.submit", session, &root);
        submit["lease"] = answer["lease"].clone();
        submit["model"] = answer["model"].clone();
        submit["output"] = json!(extraction.to_string());
        let processed = said(try_request_json(client, route, submit).await);
        answer = json!({"state": "work", "offered": offered, "processed": processed});
    }
    client
        .close_route(route)
        .await
        .expect("the plugin's route closes");
    if matches!(op, Op::Status { .. }) && answer.get("error").is_none() {
        // Of a status: the members that say what the store holds for the session, and none that holds a time or a path.
        let passes = answer["pass_trace"].get("receive_count").cloned();
        answer = json!({"ok": answer["ok"], "row_version": answer["row_version"], "passes_received": passes,
            "history_segment_count": answer["history_segment_count"], "tag_count": answer["tag_count"],
            "pending_drop_count": answer["pending_drop_count"]});
    }
    if matches!(op, Op::Pass { .. }) && answer.get("error").is_none() {
        // Of a pass's answer: its status, whether it committed, the kind of the project's memory it was served, and
        // each text of it that holds a word of the pool's memories, which is what the session's model is given.
        let mut given = Vec::new();
        texts(&answer, &mut given);
        given.sort();
        given.dedup();
        answer = json!({"status": answer["status"], "committed": answer["committed"],
            "project_memory": answer["project_memory"]["kind"], "given": given});
    }
    answer
}

/// The strings of `answer` that hold a word of the pool's memories.
fn texts(answer: &Value, found: &mut Vec<String>) {
    match answer {
        Value::String(text)
            if ["harbor", "friday", "tabs"]
                .iter()
                .any(|word| text.contains(word)) =>
        {
            found.push(text.clone());
        }
        Value::Array(values) => values.iter().for_each(|value| texts(value, found)),
        Value::Object(members) => members.values().for_each(|value| texts(value, found)),
        _ => {}
    }
}

/// Whether the plugin's calls go under the OpenCode plugin's harness name and profile, in place of the Pi plugin's.
fn opencode() -> bool {
    std::env::var("NEIGHBOUR_PROFILE").is_ok_and(|profile| profile == "opencode")
}

/// The further calls of a plugin's route that name a session, each with the members that the isolation target's
/// probes 6.15 to 6.21 send it, and two reads of the capture queue.
pub const CALLS: [(&str, &str); 8] = [
    ("session.flush", "{}"),
    ("session.wrapup", r#"{"command_id":"c-1"}"#),
    ("session.recomp", r#"{"command_id":"c-1"}"#),
    (
        "state_sync",
        r#"{"shadow_generation":0,"expected_shadow_seq":0}"#,
    ),
    ("agent_drops.append", r#"{"drop":"1","command_id":"c-1"}"#),
    ("memory.capture.status", "{}"),
    ("memory.capture.drop", r#"{"all":true,"preview":true}"#),
    ("memory.capture.drop", r#"{"all":true,"preview":false}"#),
];

/// The wall time of each tenant's gateway at the start of a play: one fixed instant, so that a play does not turn
/// with the host's clock. The pool's two last texts expire 12 and 36 hours behind it.
pub const CLOCK_BASE_MS: u64 = 1_800_000_000_000;

/// A tenant's gateway: the `eidnara-host gateway` process, or, where the schedule moves a clock, the gateway library
/// inside the test, which is the code that the process serves with and which takes a request's wall time from its
/// caller. The contract's expiry rule is the one place where a gateway reads the wall clock.
enum Bound {
    Process(GatewayProcess),
    Library(Box<portable_gateway::Gateway>),
}

impl Bound {
    /// The answer to one request line. A gateway of the library is given `unix_ms` as the wall time of a Find.
    async fn ask(&mut self, line: &Value, unix_ms: u64) -> Value {
        let gateway = match self {
            Self::Process(process) => return process.exchange(line),
            Self::Library(gateway) => gateway,
        };
        let (operation, body) = (line.as_object())
            .and_then(|members| members.iter().next())
            .expect("a request line of one member");
        let now = std::time::Instant::now();
        let answer = match operation.as_str() {
            "bind" => {
                let request = serde_json::from_value(body.clone()).expect("a Bind");
                serde_json::to_value(gateway.bind(&request).await)
            }
            "reach" => {
                let request = serde_json::from_value(body.clone()).expect("a reach");
                serde_json::to_value(gateway.reach(&request).await)
            }
            "find" => {
                let request = serde_json::from_value(body.clone()).expect("a Find");
                let received = portable_gateway::Received { at: now, unix_ms };
                serde_json::to_value(gateway.find(&request, received).await)
            }
            "read" => {
                let request = serde_json::from_value(body.clone()).expect("a Read");
                serde_json::to_value(gateway.read(&request, now).await)
            }
            other => unreachable!("no player sends {other}"),
        };
        answer.expect("an answer encodes")
    }
}
