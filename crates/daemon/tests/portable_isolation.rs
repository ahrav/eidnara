//! The owner's isolation test set against the build as it stands: two users, two overlapping teams, two
//! organizations, a shared project, a revoked membership, and two organizations with identical resource names,
//! project paths and session identifiers. A prototype of the outside seat h95; it changes no product path.
//!
//! Each test builds one case as far as a host can express it today: through the members of Bind (`workspace`,
//! `principal`, `host_session`, `directory` with `existing_project`) and through a data root of its own for a
//! daemon. A reader is an `eidnara-host gateway` process that is sent request lines, as a host sends them. A
//! writer is the gateway library's `seed`, bound as the writing principal and named as the commit's actor, or a
//! route at a project's root with the harness `opencode`, as a plugin's memory tool writes. Version 1 of the
//! contract defines no write, so these two are the writes a host has.
//!
//! Every probe asserts the answer of the build at the commit the branch was cut from, so a test fails when an
//! answer changes, and prints one row: the probe, the answer, what isolation requires, and a verdict. The
//! verdicts are `same`, `DIFFERS`, `host alone` (the answer is right only while every host on the data root
//! declines to send the line; neither the gateway nor the daemon checks it) and `no way to say` (no member of
//! Bind and no layout of data roots states the case).
//!
//! Run: `cargo test --locked -p daemon --test portable_isolation -- --nocapture --test-threads=1`.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, route_identity, sha256_hex};
use host_runtime::{Client, RouteTarget, TargetKind};
use portable_contract::BindRequest;
use portable_gateway::{GatewayConfig, SeedError, SeedMemory, SeedStatement, Written, seed};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, Launch, request_json, wait_for_store};
use support::gateway_process::{GatewayProcess as Process, find, handle_of, read};

/// One daemon under a data root of its own, and a client of the test's own, which holds one of the five
/// connections the daemon admits.
struct Site {
    fixture: FixtureProcess,
    client: Client,
    scratch: tempfile::TempDir,
    _state: tempfile::TempDir,
}

impl Site {
    async fn start() -> Self {
        let state = tempfile::tempdir().expect("state root");
        let scratch = tempfile::tempdir().expect("scratch directory");
        std::fs::create_dir(scratch.path().join("home")).expect("home directory");
        std::fs::create_dir(scratch.path().join("config-home")).expect("user tier");
        let fixture = Launch::at(state.path().to_path_buf())
            .config_home(&scratch.path().join("config-home"))
            .start();
        let client = fixture.client().await;
        let route = fixture
            .open_route(&client, "context", TargetKind::ToolProvider, "readiness")
            .await;
        wait_for_store(&client, route, "readiness").await;
        Self {
            fixture,
            client,
            scratch,
            _state: state,
        }
    }

    fn config(&self) -> GatewayConfig {
        GatewayConfig::new(self.fixture.connection_file())
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }

    /// A directory with a `.git` entry under the site's scratch directory, by its real path.
    fn project(&self, name: &str) -> PathBuf {
        let root = std::fs::canonicalize(self.scratch.path())
            .expect("the scratch directory resolves")
            .join(name);
        std::fs::create_dir_all(root.join(".git")).expect("a project directory");
        root
    }

    /// Waits until the daemon holds at most `held` connections: the test's own client and the gateways that run.
    async fn settled(&self, held: u64) {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let status = self.client.host_status().await.expect("host.status");
            let count = |member: &str| {
                status.shared_memory[member]["completed"]
                    .as_u64()
                    .expect("host.status counts connections")
            };
            if count("activation") - count("reclamation") <= held {
                return;
            }
            assert!(Instant::now() < deadline, "a connection was never released");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    /// Writes `text` under `name` in the workspace `who` binds, through a Bind of `who`'s own principal and host
    /// session and with that principal as the commit's actor, and waits for the seed's connection to end. A test
    /// writes before it starts a gateway.
    async fn write(&self, who: &Who, name: &str, text: &str) -> Written {
        let statement = SeedStatement::Put {
            name,
            memory: SeedMemory::tool("DECISION", text),
            writer: &who.principal,
        };
        let written = seed(&self.config(), &who.request("seed"), &statement)
            .await
            .unwrap_or_else(|_| panic!("the memory {name:?} was not written"));
        self.settled(1).await;
        written
    }

    /// Writes one memory through a route at `root` with the harness `opencode`, as a plugin's memory tool does.
    async fn plugin_put(&self, root: &Path, object_id: &str, summary: &str) {
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let route = self
            .client
            .open_route(target, route_identity(root, "opencode", "plugin-session"))
            .await
            .expect("route opens");
        let operations = vec![json!({"op": "insert_decision", "spec": {
            "decision_id": format!("dec-{object_id}"),
            "object_id": object_id,
            "domain_id": "memory",
            "decision_kind": "DECISION",
            "payload": {"summary": summary, "rationale": ""},
            "source_id": "eidnara_memory",
            "source_revision": 1,
        }})];
        let digest = sha256_hex(serde_json::to_string(&operations).unwrap().as_bytes());
        let mut request = commit_request(root, "plugin-session", object_id, operations, vec![]);
        request["intent"]["actor"] = json!("agent:opencode");
        request["intent"]["request_digest"] = json!(digest);
        let answer = request_json(&self.client, route, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        self.client.close_route(route).await.expect("route closes");
    }

    /// A gateway process under the site's data root, started once the daemon holds at most `held` connections.
    async fn gateway(&self, held: u64) -> Process {
        self.settled(held).await;
        Process::start(self.fixture.root(), &[])
    }

    /// A gateway process bound as `who`, and the binding's handle.
    async fn bound(&self, held: u64, who: &Who) -> (Process, String) {
        let mut process = self.gateway(held).await;
        let handle = handle_of(&process.exchange(&who.line("b-1")), "b-1");
        (process, handle)
    }

    /// The actor of the commit that created `object_id`, read from the kernel's store file.
    fn actor_of(&self, object_id: &str) -> String {
        let store = rusqlite::Connection::open_with_flags(
            self.fixture
                .root()
                .join("eidnara/context/kernel/kernel.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .expect("the kernel's store opens");
        store
            .query_row(
                "SELECT c.actor FROM object_registry o JOIN commit_log c \
                 ON c.commit_seq = o.created_commit_seq WHERE o.object_id = ?1",
                [object_id],
                |row| row.get(0),
            )
            .expect("the object is registered")
    }
}

#[derive(Clone)]
struct Who {
    workspace: String,
    principal: String,
    host_session: String,
    directory: Option<PathBuf>,
}

impl Who {
    /// A Bind of `workspace` for `principal`, with the host session `s-1` and no statement.
    fn new(workspace: &str, principal: &str) -> Self {
        Self {
            workspace: workspace.to_owned(),
            principal: principal.to_owned(),
            host_session: "s-1".to_owned(),
            directory: None,
        }
    }

    /// The same Bind with the statement that the workspace is the existing project at `directory`.
    fn mapped(&self, directory: &Path) -> Self {
        Self {
            directory: Some(directory.to_path_buf()),
            ..self.clone()
        }
    }

    fn request(&self, request_id: &str) -> BindRequest {
        BindRequest {
            request_id: request_id.to_owned(),
            versions: vec![1],
            workspace: self.workspace.clone(),
            principal: self.principal.clone(),
            host_session: self.host_session.clone(),
            sources: vec!["memory".to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: (self.directory.as_deref())
                .map(|directory| directory.to_str().expect("a UTF-8 path").to_owned()),
            existing_project: self.directory.is_some(),
        }
    }

    /// The Bind's request line.
    fn line(&self, request_id: &str) -> Value {
        json!({"bind": serde_json::to_value(self.request(request_id)).expect("a Bind encodes")})
    }
}

#[derive(Clone, Copy)]
enum Verdict {
    Same,
    Differs,
    HostAlone,
    NoWay,
}

/// The rows of one case, printed as one Markdown table.
struct Table {
    case: &'static str,
    rows: Vec<String>,
}

impl Table {
    fn new(case: &'static str) -> Self {
        Self {
            case,
            rows: Vec::new(),
        }
    }

    fn row(&mut self, probe: &str, answered: &str, requires: &str, verdict: Verdict) {
        let verdict = match verdict {
            Verdict::Same => "same",
            Verdict::Differs => "DIFFERS",
            Verdict::HostAlone => "host alone",
            Verdict::NoWay => "no way to say",
        };
        self.rows
            .push(format!("| {probe} | {answered} | {requires} | {verdict} |"));
    }

    fn print(self) {
        let head =
            "| probe | answered today | isolation requires | verdict |\n| --- | --- | --- | --- |";
        println!(
            "\n### Case {}\n\n{head}\n{}\n",
            self.case,
            self.rows.join("\n")
        );
    }
}

/// The keys of a Find's results.
fn keys(found: &Value) -> BTreeSet<String> {
    let results = found["results"]
        .as_array()
        .unwrap_or_else(|| panic!("{found}"));
    results
        .iter()
        .map(|result| result["key"].as_str().expect("a key").to_owned())
        .collect()
}

fn set(keys: &[&Written]) -> BTreeSet<String> {
    keys.iter()
        .map(|written| written.object_id.clone())
        .collect()
}

/// A Find of `query` on `process` and the keys it answers, with the memory source's report `complete`.
fn found(process: &mut Process, handle: &str, query: &str) -> BTreeSet<String> {
    let answer = process.exchange(&find("f-1", handle, query));
    assert_eq!(answer["sources"][0]["outcome"], "complete", "{answer}");
    keys(&answer)
}

fn missing(request_id: &str) -> Value {
    json!({"request_id": request_id, "outcome": "missing"})
}

/// Ends a gateway by closing its input: it exits 0 with no answer line left unread.
fn ended(process: Process) {
    let (status, left, _) = process.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
}

/// The members of a content answer's provenance.
fn provenance_members(content: &Value) -> Vec<String> {
    let provenance = content["provenance"]
        .as_object()
        .unwrap_or_else(|| panic!("{content}"));
    provenance.keys().cloned().collect()
}

/// Case 1. A host can say "two users" in two ways: two principals of one workspace, or a workspace for each. The
/// first separates nothing a Find or a Read serves, as the contract's section on the principal's limit says; the
/// second separates everything, so the two users then share no memory at all.
#[tokio::test]
async fn two_users() {
    let site = Site::start().await;
    let mut table = Table::new("1: two users");
    let (alice, bob) = (Who::new("acme", "alice"), Who::new("acme", "bob"));
    let (own_alice, own_bob) = (Who::new("acme/alice", "alice"), Who::new("acme/bob", "bob"));
    let ledger = (site.write(
        &alice,
        "ledger",
        "alice keeps the harbor ledger in the blue drawer",
    ))
    .await;
    let diary = (site.write(
        &own_alice,
        "diary",
        "alice notes the harbor tide in her diary",
    ))
    .await;

    let (mut hers, handle) = site.bound(1, &alice).await;
    assert_eq!(found(&mut hers, &handle, "harbor"), set(&[&ledger]));
    table.row(
        "alice binds the workspace `acme` as the principal `alice` and looks for the note she wrote there",
        "found",
        "found",
        Verdict::Same,
    );
    let (mut his, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut his, &handle, "harbor"), set(&[&ledger]));
    table.row(
        "bob binds `acme` as the principal `bob` and looks for alice's note",
        "found",
        "not found",
        Verdict::Differs,
    );
    let content = his.exchange(&read("r-1", &handle, &ledger.object_id, ledger.revision));
    assert_eq!(content["outcome"], "content", "{content}");
    table.row(
        "bob reads alice's note by its key",
        "`content`",
        "`missing`",
        Verdict::Differs,
    );
    assert_eq!(site.actor_of(&ledger.object_id), "alice");
    assert_eq!(
        provenance_members(&content),
        ["label", "lineage", "scope", "source_kind"]
    );
    assert_eq!(content["provenance"]["scope"], "workspace");
    table.row(
        "bob's host asks the answer whose note it is, to leave another user's out",
        "the provenance holds `source_kind`, `lineage`, `label` and the scope `workspace`, and no writer; the \
         store's commit holds the actor `alice`",
        "a writer, or a scope narrower than the workspace",
        Verdict::NoWay,
    );
    ended(hers);
    ended(his);

    let (mut his, handle) = site.bound(1, &own_bob).await;
    assert_eq!(found(&mut his, &handle, "harbor"), BTreeSet::new());
    let answer = his.exchange(&read("r-1", &handle, &diary.object_id, diary.revision));
    assert_eq!(answer, missing("r-1"));
    table.row(
        "a workspace for each user: bob binds `acme/bob`, looks for the note in `acme/alice` and reads it by its key",
        "not found, `missing`",
        "not found, `missing`",
        Verdict::Same,
    );
    let second = his.exchange(&bob.line("b-2"));
    assert_eq!(
        second,
        json!({"request_id": "b-2", "refusal": "already_bound"})
    );
    assert_eq!(found(&mut his, &handle, "ledger"), BTreeSet::new());
    let (mut shared, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut shared, &handle, "ledger"), set(&[&ledger]));
    table.row(
        "a workspace for each user and `acme` for what they share: bob sends a Bind of `acme` to his gateway of \
         `acme/bob`, then starts a second gateway for it",
        "`already_bound`, then found: his own and the shared memory take two gateways and two of the daemon's \
         five connections",
        "bob reaches his own and the shared memory",
        Verdict::Same,
    );
    ended(his);
    ended(shared);
    table.print();
}

/// Case 2. A host says "a team" as a workspace, and a member of two teams holds two gateways. Each gateway takes one
/// of the five connections the daemon admits for all of its clients, so two teams of two with one member in common
/// fill the daemon, and the next member's Bind is refused.
#[tokio::test]
async fn two_overlapping_teams() {
    let site = Site::start().await;
    let mut table = Table::new("2: two overlapping teams");
    let member = |team: &str, principal: &str| Who::new(team, principal);
    let x_note = (site.write(
        &member("team-x", "alice"),
        "plan",
        "team x ships the lantern build on fridays",
    ))
    .await;
    let y_note = (site.write(
        &member("team-y", "carol"),
        "plan",
        "team y ships the lantern build on mondays",
    ))
    .await;

    let (mut alice, handle) = site.bound(1, &member("team-x", "alice")).await;
    assert_eq!(found(&mut alice, &handle, "lantern"), set(&[&x_note]));
    let answer = alice.exchange(&read("r-1", &handle, &y_note.object_id, y_note.revision));
    assert_eq!(answer, missing("r-1"));
    table.row(
        "alice, of team x alone, binds `team-x`, looks for both teams' notes and reads team y's by its key",
        "team x's alone, `missing`",
        "team x's alone, `missing`",
        Verdict::Same,
    );
    let (mut carol, handle) = site.bound(2, &member("team-y", "carol")).await;
    assert_eq!(found(&mut carol, &handle, "lantern"), set(&[&y_note]));
    table.row(
        "carol, of team y alone, binds `team-y` and looks for both teams' notes",
        "team y's alone",
        "team y's alone",
        Verdict::Same,
    );

    let (mut bob_x, x_handle) = site.bound(3, &member("team-x", "bob")).await;
    let second = bob_x.exchange(&member("team-y", "bob").line("b-2"));
    assert_eq!(
        second,
        json!({"request_id": "b-2", "refusal": "already_bound"})
    );
    let (mut bob_y, y_handle) = site.bound(4, &member("team-y", "bob")).await;
    assert_eq!(found(&mut bob_x, &x_handle, "lantern"), set(&[&x_note]));
    assert_eq!(found(&mut bob_y, &y_handle, "lantern"), set(&[&y_note]));
    table.row(
        "bob, of both teams, sends a Bind of `team-y` to his gateway of `team-x`, then starts a second gateway \
         and sends the Find to both",
        "`already_bound`, then team x's note from one gateway and team y's from the other",
        "both teams' notes",
        Verdict::Same,
    );

    // The test's client, as a plugin's would, and the four gateways hold the daemon's five connections.
    let mut dave = site.gateway(5).await;
    let started = Instant::now();
    let refused = dave.exchange(&member("team-x", "dave").line("b-1"));
    let waited = started.elapsed();
    assert_eq!(
        refused,
        json!({"request_id": "b-1", "refusal": "daemon_busy"})
    );
    println!("dave's Bind was refused after {} ms", waited.as_millis());
    table.row(
        "dave, of team x, binds while alice's, carol's and bob's two gateways run beside one plugin's connection",
        "`daemon_busy`",
        "bound: another member's bindings take nothing from dave",
        Verdict::Differs,
    );
    for process in [alice, carol, bob_x, bob_y, dave] {
        ended(process);
    }
    table.print();
}

/// Case 3. A host says "an organization" as a workspace id, or as a data root with a daemon of its own. Both keep
/// a Find and a Read apart. Under one data root nothing below the host ties a workspace id to an organization.
#[tokio::test]
async fn two_organizations() {
    let (one, other) = (Site::start().await, Site::start().await);
    let mut table = Table::new("3: two organizations");
    let (acme, globex) = (Who::new("acme", "ann"), Who::new("globex", "gil"));
    let copper = (one.write(&acme, "price", "acme prices the copper contract at ninety")).await;
    let zinc = (one.write(&globex, "price", "globex prices the zinc contract at forty")).await;
    let tin = (other.write(&globex, "price", "globex prices the tin contract at twelve")).await;

    let (mut gil, handle) = one.bound(1, &globex).await;
    assert_eq!(found(&mut gil, &handle, "contract"), set(&[&zinc]));
    let answer = gil.exchange(&read("r-1", &handle, &copper.object_id, copper.revision));
    assert_eq!(answer, missing("r-1"));
    table.row(
        "one data root, the workspaces `acme` and `globex`: globex looks for both price notes and reads acme's \
         by its key",
        "its own alone, `missing`",
        "its own alone, `missing`",
        Verdict::Same,
    );
    ended(gil);
    let (mut gil, handle) = one.bound(1, &Who::new("acme", "gil")).await;
    assert_eq!(found(&mut gil, &handle, "contract"), set(&[&copper]));
    table.row(
        "one data root: a host of globex's binds the workspace id `acme` as the principal `gil`",
        "bound, and acme's note found",
        "refused, or nothing found",
        Verdict::HostAlone,
    );
    ended(gil);

    let (mut gil, handle) = other.bound(1, &globex).await;
    assert_eq!(found(&mut gil, &handle, "contract"), set(&[&tin]));
    let answer = gil.exchange(&read("r-1", &handle, &copper.object_id, copper.revision));
    assert_eq!(answer, missing("r-1"));
    table.row(
        "a data root for each: globex, under its own, looks for the price notes and reads acme's by its key",
        "its own alone, `missing`",
        "its own alone, `missing`",
        Verdict::Same,
    );
    ended(gil);
    let (mut gil, handle) = other.bound(1, &Who::new("acme", "gil")).await;
    assert_eq!(found(&mut gil, &handle, "contract"), BTreeSet::new());
    table.row(
        "a data root for each: a host of globex's binds the workspace id `acme` under globex's root",
        "bound, nothing found",
        "nothing found",
        Verdict::Same,
    );
    ended(gil);
    table.print();
}

/// Case 4. A host says "a shared project" with Bind's statement: two workspaces that map one directory reach one
/// project's memory. The statement shares all of it or none: a note one member wrote for herself is served to the
/// other, a Bind that names the directory needs no membership, and a data root of an organization's own does not
/// reach it.
#[tokio::test]
async fn a_shared_project() {
    let (one, other) = (Site::start().await, Site::start().await);
    let mut table = Table::new("4: a shared project");
    let project = one.project("harbor-app");
    let rule: BTreeSet<String> = ["mem-release-rule".to_owned()].into();
    (one.plugin_put(
        &project,
        "mem-release-rule",
        "the harbor app deploys from the release branch only",
    ))
    .await;
    let (alice, bob) = (
        Who::new("acme/alice", "alice"),
        Who::new("globex/bob", "bob"),
    );
    let carol = Who::new("initech/carol", "carol");
    let checklist = (one.write(&alice, "checklist", "alice keeps her own harbor checklist")).await;
    let in_project = alice.mapped(&project);
    let french = (one.write(
        &in_project,
        "preference",
        "alice wants her harbor summaries in french",
    ))
    .await;

    let (mut hers, handle) = one.bound(1, &in_project).await;
    assert_eq!(found(&mut hers, &handle, "release"), rule);
    let (mut his, his_handle) = one.bound(2, &bob.mapped(&project)).await;
    assert_eq!(found(&mut his, &his_handle, "release"), rule);
    table.row(
        "alice maps `acme/alice` and bob, of another organization, maps `globex/bob` to one directory, and each \
         looks for the rule a plugin wrote at the project's root",
        "found by both",
        "found by both",
        Verdict::Same,
    );
    assert_eq!(found(&mut his, &his_handle, "french"), set(&[&french]));
    table.row(
        "bob looks for the preference alice stated for herself in a session of the project",
        "found",
        "not found",
        Verdict::Differs,
    );
    assert_eq!(found(&mut his, &his_handle, "checklist"), BTreeSet::new());
    assert_eq!(found(&mut hers, &handle, "checklist"), BTreeSet::new());
    let (mut own, own_handle) = one.bound(3, &alice).await;
    assert_eq!(
        found(&mut own, &own_handle, "checklist"),
        set(&[&checklist])
    );
    table.row(
        "bob and alice, through their mapped bindings, look for the note in alice's own workspace `acme/alice`, \
         then alice starts a second gateway with no statement",
        "not found by either, then found by alice: her own and the project's memory take two gateways",
        "found by alice alone",
        Verdict::Same,
    );
    ended(own);
    let (mut hers3, handle3) = one.bound(3, &carol.mapped(&project)).await;
    assert_eq!(found(&mut hers3, &handle3, "release"), rule);
    table.row(
        "carol, a member of nothing, maps `initech/carol` to the directory",
        "bound, and the rule found",
        "refused",
        Verdict::HostAlone,
    );
    for process in [hers, his, hers3] {
        ended(process);
    }

    let (mut his, handle) = other.bound(1, &bob.mapped(&project)).await;
    assert_eq!(found(&mut his, &handle, "release"), BTreeSet::new());
    table.row(
        "a data root for each organization: bob maps the same directory under globex's root",
        "bound, nothing found",
        "the rule found",
        Verdict::NoWay,
    );
    ended(his);
    table.print();
}

/// Case 5. A host says "revoked" by ending the member's gateway and sending no further Bind for them. No line
/// ends a binding, a line written ahead of the gateway's end is still answered, and no part below the host holds
/// the membership, so any Bind of the workspace's id is bound again.
#[tokio::test]
async fn a_revoked_membership() {
    let site = Site::start().await;
    let mut table = Table::new("5: a revoked membership");
    let (alice, bob) = (Who::new("team-x", "alice"), Who::new("team-x", "bob"));
    let rota = (site.write(
        &bob,
        "rota",
        "bob set the staging password rotation to ninety days",
    ))
    .await;
    let note = set(&[&rota]);

    let (mut his, handle) = site.bound(1, &bob).await;
    assert_eq!(found(&mut his, &handle, "rotation"), note);
    let unbind = json!({"unbind": {"request_id": "u-1", "handle": handle}});
    let refused = json!({"request_id": "u-1", "refusal": "malformed_request"});
    assert_eq!(his.exchange(&unbind), refused);
    assert_eq!(found(&mut his, &handle, "rotation"), note);
    table.row(
        "the host sends bob's gateway a line that ends his binding, `unbind` with the handle",
        "`malformed_request`, and the binding serves on",
        "the binding ends",
        Verdict::NoWay,
    );
    his.send(find("f-9", &handle, "rotation").to_string().as_bytes());
    let (status, left, _) = his.finish();
    let left: Vec<Value> = (left.iter())
        .map(|line| serde_json::from_str(line).expect("an answer line is JSON"))
        .collect();
    assert_eq!((status, left.len()), (0, 1));
    assert_eq!(
        (left[0]["request_id"].as_str(), keys(&left[0])),
        (Some("f-9"), note.clone())
    );
    table.row(
        "the host revokes by closing the gateway's input, with one Find of bob's written and not yet answered",
        "the Find is answered with the note, and the process exits 0",
        "no answer behind the revocation",
        Verdict::HostAlone,
    );

    let (mut hers, her_handle) = site.bound(1, &alice).await;
    let denied = hers.exchange(&find("f-1", &handle, "rotation"));
    assert_eq!(
        denied["sources"],
        json!([{"source": "memory", "outcome": "denied"}])
    );
    assert_eq!(keys(&denied), BTreeSet::new());
    table.row(
        "bob's handle is sent to alice's gateway of the same workspace",
        "`denied`",
        "`denied`",
        Verdict::Same,
    );
    let (mut again, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut again, &handle, "rotation"), note);
    table.row(
        "a host on the data root binds `team-x` as `bob` once more",
        "bound, and the note found",
        "refused",
        Verdict::HostAlone,
    );
    let content = hers.exchange(&read("r-1", &her_handle, &rota.object_id, rota.revision));
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(site.actor_of(&rota.object_id), "bob");
    assert_eq!(
        provenance_members(&content),
        ["label", "lineage", "scope", "source_kind"]
    );
    table.row(
        "the team keeps or drops what a former member wrote: alice's host reads bob's note and asks who wrote it",
        "`content`; the provenance names no writer, though the store's commit holds the actor `bob`",
        "the writer",
        Verdict::NoWay,
    );
    ended(hers);
    ended(again);
    table.print();
}

/// Case 6. Two organizations whose hosts chose the same workspace id, principal, host session, note name and
/// project path. Under one data root the two are one: each reads the other's memory, and the second write of a
/// name is rejected. Under a data root each they are apart, and a key of one names another record under the other.
#[tokio::test]
async fn two_organizations_with_identical_names_paths_and_sessions() {
    let (one, other) = (Site::start().await, Site::start().await);
    let mut table =
        Table::new("6: two organizations with identical names, paths and session identifiers");
    // Both organizations' hosts send this Bind, byte for byte.
    let admin = Who::new("main", "admin");
    let project = one.project("app");
    let (falcon, heron) = (
        "acme launches the falcon release in march",
        "globex launches the heron release in june",
    );
    let launch = one.write(&admin, "launch", falcon).await;
    (one.plugin_put(
        &project,
        "mem-vault-rule",
        "acme's app keeps its falcon keys in the vault",
    ))
    .await;
    let put = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", heron),
        writer: &admin.principal,
    };
    let second = seed(&one.config(), &admin.request("seed"), &put).await;
    one.settled(1).await;
    assert_eq!(
        second,
        Err(SeedError::Rejected(
            "invalid: operation_key_reused".to_owned()
        ))
    );
    let theirs = other.write(&admin, "launch", heron).await;

    let (mut acme, acme_handle) = one.bound(1, &admin).await;
    let (mut globex, globex_handle) = one.bound(2, &admin).await;
    assert_ne!(acme_handle, globex_handle);
    assert_eq!(
        found(&mut globex, &globex_handle, "release"),
        set(&[&launch])
    );
    assert_eq!(found(&mut acme, &acme_handle, "release"), set(&[&launch]));
    table.row(
        "one data root: globex's host sends acme's Bind byte for byte (`main`, `admin`, `s-1`) while acme's \
         gateway runs, and looks for a launch note",
        "both bound, under two handles, and globex finds acme's note",
        "nothing of acme's",
        Verdict::Differs,
    );
    table.row(
        "one data root: globex writes its own note under the name `launch`, as acme did, through the gateway's \
         seeding function",
        "rejected with `invalid: operation_key_reused`, nothing written",
        "written beside acme's",
        Verdict::Differs,
    );
    ended(acme);
    ended(globex);
    let (mut globex, handle) = one
        .bound(1, &Who::new("globex", "admin").mapped(&project))
        .await;
    let vault: BTreeSet<String> = ["mem-vault-rule".to_owned()].into();
    assert_eq!(found(&mut globex, &handle, "vault"), vault);
    table.row(
        "one data root: globex maps the path acme's checkout stands at (a project's identity is its root's path \
         alone, so the probe uses the one directory)",
        "bound, and acme's project memory found",
        "nothing of acme's, where the two checkouts are two",
        Verdict::NoWay,
    );
    ended(globex);

    let (mut globex, handle) = other.bound(1, &admin).await;
    assert_eq!(found(&mut globex, &handle, "release"), set(&[&theirs]));
    assert_eq!(
        theirs, launch,
        "equal names give equal keys under two data roots"
    );
    let answer = globex.exchange(&read("r-1", &handle, &launch.object_id, launch.revision));
    assert_eq!(answer["content"]["summary"], heron, "{answer}");
    table.row(
        "a data root for each: globex sends the same Bind under its own root, looks for a launch note and reads \
         acme's key",
        "its own note alone; the two notes' keys and revisions are equal, and the Read answers globex's text",
        "its own alone",
        Verdict::Same,
    );
    ended(globex);
    let (mut globex, handle) = other.bound(1, &admin.mapped(&project)).await;
    assert_eq!(found(&mut globex, &handle, "vault"), BTreeSet::new());
    table.row(
        "a data root for each: globex maps the path of acme's checkout under its own root",
        "bound, nothing found",
        "nothing of acme's",
        Verdict::Same,
    );
    ended(globex);
    table.print();
}
