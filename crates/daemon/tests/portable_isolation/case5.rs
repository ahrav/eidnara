use std::collections::BTreeSet;
use std::io::{BufReader, PipeWriter, Read, Write, pipe};
use std::path::Path;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use portable_contract::{
    BindAnswer, BindBody, BindReply, BindRequest, Client, Coverage, EndAnswer, EndBody, EndOutcome,
    EndRequest, FindAnswer, FindBody, FindRequest, FindResult, Freshness, HeldContent, ReachAnswer,
    ReachBody, ReachOutcome, ReachRequest, ReachSource, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest, Reply, SourceReport, Waiting,
};
use portable_gateway::{
    CallFailed, Commit, Daemon, Gateway, Ingress, Route, Rows, SeedMemory, SeedStanding,
    SeedStatement, Served, Unreachable, Wire, Written, internal_session, seed_as, serve_arrivals,
    unmapped_root,
};
use serde_json::{Value, json};
use tokio::sync::oneshot;

use super::cited::{
    DAEMON_USER_READS_THE_KEY, GATEWAY_ANSWERS_AHEAD_OF_THE_CLOSE, HOST_CLOSES_THE_INPUT,
    HOST_SENDS_BIND, HOST_TAKES_NOTHING,
};
use super::harness::{
    KERNEL_STORE, Site, Table, Who, assert_content, assert_missing, attribution, content, ended,
    found, keys, real_build, set,
};
use super::support::gateway_process::{WAIT, find, handle_of, read};

pub(super) const NAMES: [&str; 14] = [
    "5.1", "5.2", "5.3", "5.4", "5.5", "5.6", "5.7", "5.8", "5.9", "5.10", "5.11", "5.12", "5.13",
    "5.14",
];

/// The root of the unmapped workspace `team-x`: `printf 'eidnara.portable.workspace.v1\0team-x' | sha256sum`. It is
/// worked out apart from the gateway library's `unmapped_root`, so that the note which `finds_nothing` writes for 5.8
/// stands where the workspace's id puts it.
const TEAM_X_ROOT: &str =
    "/proc/eidnara-workspace/./9007705d7a31f6894f12291cb60a7a9c1b44a0c3b12b71b9d210292679282ce4";

/// Case 5. A host says "revoked" by a line that ends the member's binding or one source of it, or by ending the member's
/// gateway, and sends no further Bind for them. A line written ahead of the gateway's end is still answered, and no part
/// below the host holds the membership, so any Bind of the workspace's id is bound again.
#[tokio::test]
async fn case5_a_revoked_membership() {
    let site = Site::start().await;
    let mut table = Table::new("5", "a revoked membership");
    let (alice, bob) = (Who::new("team-x", "alice"), Who::new("team-x", "bob"));
    let said = "bob set the staging password rotation to ninety days";
    let rota = site.write(&bob, "rota", said).await;
    let note = set(&[&rota]);

    let mut his = site.gateway(1).await;
    let bind = BindRequest {
        versions: vec![2],
        operations: ["find", "read", "end"].map(str::to_owned).to_vec(),
        ..bob.request("b-1")
    };
    let bound = his.exchange(&json!({ "bind": bind }));
    assert_eq!(bound["version"], 2, "{bound}");
    let handle = handle_of(&bound, "b-1");
    assert_eq!(found(&mut his, &handle, "rotation"), note);
    content(&mut his, &handle, &rota, said);
    let end = json!({"end": {"request_id": "u-1", "handle": handle}});
    let ended_once = json!({"request_id": "u-1", "outcome": "ended"});
    assert_eq!(his.exchange(&end), ended_once);
    let denied = |id: &str| json!({"request_id": id, "outcome": "denied"});
    for (handle, find_id, read_id) in [
        (handle.as_str(), "f-1", "r-1"),
        ("no-gateway-issued-this", "f-2", "r-2"),
    ] {
        let none = json!({"request_id": find_id, "results": [], "sources": [{"source": "memory", "outcome": "denied"}]});
        assert_eq!(his.exchange(&find(find_id, handle, "rotation")), none);
        let read = read(read_id, handle, &rota.object_id, rota.revision);
        assert_eq!(his.exchange(&read), denied(read_id));
    }
    let end = json!({"end": {"request_id": "u-2", "handle": handle}});
    assert_eq!(his.exchange(&end), denied("u-2"));
    table.same(
        "5.1",
        "the host sends bob's gateway a line that ends his binding, `end` with the handle",
        "`ended`, and each later Find and Read is `denied`, as under a handle that no gateway issued",
        "the binding ends",
    );
    ended(his);
    let (mut his, handle) = site.bound(1, &bob).await;
    // A Find, a Read and a Find, and no more. The gateway takes the first up as it arrives, and the close, which
    // follows the write at once, is expected to find the two behind it read and not yet taken up: the count is past
    // the line in work and inside the 1,024 lines that a gateway reads ahead. The lines past those are held by the 1,100
    // Reads of the gateway tests' `each_line_ahead_of_the_close_is_answered_and_an_unfinished_one_as_a_line`, which reach no
    // daemon. The last Find answers `unavailable` in two ways. It waits for two lines, so the gateway sheds it where
    // the Find and the Read ahead of it together take longer than the deadline of one and the client's grace. Taken up
    // in time, it answers so too where its own budget ends before its first usable page. Each line carries the
    // contract's longest deadline, so none can ask for more.
    let ids: Vec<String> = (1..=2).map(|sent| format!("c-{sent}")).collect();
    let finds = ids.iter().map(|id| find(id, &handle, "rotation"));
    let mut lines: Vec<String> = finds.map(|find| find.to_string()).collect();
    // Of the revision that he found while he was a member.
    let text = read("c-text", &handle, &rota.object_id, rota.revision);
    lines.insert(1, text.to_string());
    his.send(lines.join("\n").as_bytes());
    let (status, mut left, log) = his.finish();
    assert_eq!((status, left.len()), (0, lines.len()), "{log}");
    let served = serde_json::from_str(&left.remove(1)).expect("an answer line is JSON");
    assert_content(&served, "c-text", rota.revision, said);
    let result = json!({"source": "memory", "key": rota.object_id, "revision": rota.revision, "label": "inferred",
        "provenance": {"scope": "workspace", "author": "bob"}});
    let report = json!({"source": "memory", "outcome": "complete", "freshness": "current", "waiting": {"outcome": "none"}});
    for (id, line) in ids.iter().zip(&left) {
        let answer: Value = serde_json::from_str(line).expect("an answer line is JSON");
        let expected = json!({"request_id": id, "results": [result], "sources": [report]});
        assert_eq!(answer, expected, "{log}");
    }
    table.same(
        "5.2",
        &format!("the host revokes by closing the gateway's input behind {} Finds of bob's and a Read between them in one write, ahead of reading an answer", ids.len()),
        "each Find is answered with the note and the Read with its text, in the order sent, and the process exits 0",
        &format!("the host's duty in this case, to drop each of those answers, since the contract lets it end the gateway by the close and has the gateway answer every line written ahead of it: \"{HOST_CLOSES_THE_INPUT}\" and \"{GATEWAY_ANSWERS_AHEAD_OF_THE_CLOSE}\""),
    );

    // What a binding that wrote nothing leaves under the data root once its gateway has ended.
    let erin = Who {
        host_session: "hs-erin-9d2e".to_owned(),
        ..Who::new("team-x", "erin-7c1f")
    };
    let (mut ended_binding, erin_handle) = site.bound(1, &erin).await;
    assert_eq!(
        found(&mut ended_binding, &erin_handle, "zeppelin rotation"),
        note
    );
    ended(ended_binding);
    // A second binding that wrote nothing, mapped to a directory.
    let checkout = site.project("frank-checkout-77bb");
    let frank = Who::new("ws-frank-55aa", "frank-3e9d").mapped(&checkout);
    let (mut mapped_binding, frank_handle) = site.bound(1, &frank).await;
    assert_eq!(
        found(&mut mapped_binding, &frank_handle, "zeppelin rotation"),
        BTreeSet::new()
    );
    ended(mapped_binding);
    site.settled(1).await;
    let session = internal_session("team-x", "erin-7c1f", "hs-erin-9d2e");
    let markers = [
        ("the note, which the store holds", said),
        ("the principal", "erin-7c1f"),
        ("the host session", "hs-erin-9d2e"),
        ("the gateway's session with the daemon", session.as_str()),
        ("a term of the query", "zeppelin"),
        ("the handle", erin_handle.as_str()),
        ("a mapped binding's workspace id", "ws-frank-55aa"),
        ("a mapped binding's principal", "frank-3e9d"),
        ("a mapped binding's directory", "frank-checkout-77bb"),
    ];
    let files = site.holding(&markers.map(|(_, needle)| needle));
    let held: Vec<_> = markers.iter().map(|(what, _)| what).zip(files).collect();
    assert!(!held[0].1.is_empty(), "{held:?}");
    assert!(
        held[1..].iter().all(|(_, files)| files.is_empty()),
        "{held:?}"
    );
    table.same(
        "5.3",
        "two members' bindings that wrote nothing have ended, one of them mapped to a directory: every file \
         under the data root is searched for the principal, the host session, the session with the daemon, a \
         term of the query and the handle of the one, and the workspace id, the principal and the directory's \
         name of the other",
        "none in any file",
        "none",
    );

    let carol = Who::new("team-y", "carol");
    let week = "team y sets its password rotation to a week";
    let theirs = site.write(&carol, "rota", week).await;
    let (mut hers, her_handle) = site.bound(1, &alice).await;
    let denied = hers.exchange(&find("f-1", &handle, "rotation"));
    assert_eq!(
        (&denied["request_id"], &denied["sources"]),
        (
            &json!("f-1"),
            &json!([{"source": "memory", "outcome": "denied"}])
        )
    );
    assert_eq!(keys(&denied), BTreeSet::new());
    table.same(
        "5.4",
        "bob's handle is sent to alice's gateway of the same workspace",
        "`denied`",
        "`denied`",
    );
    let (mut again, handle) = site.bound(2, &bob).await;
    assert_eq!(found(&mut again, &handle, "rotation"), note);
    content(&mut again, &handle, &rota, said);
    table.same(
        "5.5",
        "a host on the data root binds `team-x` as `bob` once more",
        "bound, and the note found and read",
        &format!("the host's duty in this case, to send no Bind for a former member, since the contract leaves Bind to it: \"{HOST_SENDS_BIND}\""),
    );
    // A real build's daemon copies both notes for its search projection, which the fixture daemon does not have. Once
    // team y's copy stands, a route of team x that serves it fails here.
    let mut copies = BTreeSet::new();
    if real_build() {
        site.await_copies(&[&rota, &theirs]).await;
        copies.clone_from(&note);
    }
    let served = site.plugin_read(&unmapped_root("team-y")).await;
    let texts = [(theirs.object_id.clone(), week.to_owned())];
    assert_eq!(served.memories, texts.into());
    let served = site.plugin_read(&unmapped_root("team-x")).await;
    let texts = [(rota.object_id.clone(), said.to_owned())];
    assert_eq!((served.memories, served.copied), (texts.into(), copies));
    table.same(
        "5.6",
        "a process of the data root's user that is no gateway, as the former member's own editor plugin is, \
         opens a route at the workspace's root and reads it",
        "served the note: the daemon's key is the one check, and every process of that user can read it in the \
         owner-only `eidnara/run/connection.json` under the data root",
        DAEMON_USER_READS_THE_KEY,
    );
    let answer = content(&mut hers, &her_handle, &rota, said);
    assert_eq!(site.actor_of(&rota.object_id), "bob");
    let by_bob = json!({"scope": "workspace", "author": "bob"});
    assert_eq!(attribution(&answer), by_bob);
    table.same(
        "5.7",
        "the team keeps or drops what a former member wrote: alice's host reads bob's note and asks who wrote it",
        "`content`, and the author `bob`",
        "the writer",
    );
    ended(hers);
    ended(again);

    // The team drops bob's note: its operator erases it. The note's texts are first seen where the scan looks.
    let texts = [said, "staging password rotation"];
    for text in texts {
        assert_eq!(
            site.rows_holding(KERNEL_STORE, text),
            [("decisions".to_owned(), 1)]
        );
    }
    let files = site.holding(&texts);
    assert!(
        files
            .iter()
            .all(|files| files.contains(&KERNEL_STORE.to_owned())
                || files.contains(&format!("{KERNEL_STORE}-wal"))),
        "{files:?}"
    );
    if real_build() {
        let copied = |files: &Vec<String>| {
            files
                .iter()
                .any(|file| file.contains("/artifacts/objects/"))
        };
        assert!(files.iter().all(copied), "{files:?}");
    }
    site.erase("team-x", &rota.object_id).await;
    for text in texts {
        assert_eq!(site.rows_holding(KERNEL_STORE, text), []);
    }
    assert_eq!(site.holding(&texts), [Vec::<String>::new(), Vec::new()]);
    let (mut hers, handle) = site.bound(1, &alice).await;
    (site.finds_nothing("5.8", &mut hers, &handle, "rotation", TEAM_X_ROOT.as_ref())).await;
    assert_missing(&mut hers, &handle, &rota);
    ended(hers);
    let (mut hers, handle) = site.bound(1, &carol).await;
    assert_eq!(found(&mut hers, &handle, "rotation"), set(&[&theirs]));
    table.same(
        "5.8",
        "the team drops bob's note: its operator erases it with `eidnara-host workspace erase-record`, and the team \
         looks for it again",
        "`done`; no row of the kernel's store and no file under the data root holds the note's text, a Find leaves the \
         note out and a Read answers `missing`",
        "the text is gone",
    );
    ended(hers);

    // A made-up value that a host sends in a record of its own, beside the note that the store keeps.
    let value = "a-made-up-cobalt-heron";
    let (key, field) = (
        format!("row-{value}"),
        format!("the ledger names {value} at the gate"),
    );
    let mut bind = carol.request("b-1");
    bind.sources.push("host_records".to_owned());
    let mut hers = site.gateway(1).await;
    let handle = handle_of(&hers.exchange(&json!({"bind": bind})), "b-1");
    let mut request = find("f-1", &handle, "ledger rotation");
    request["find"]["sources"] = json!(["host_records", "memory"]);
    request["find"]["candidates"] =
        json!([{"source": "host_records", "key": key, "revision": 1, "fields": [field]}]);
    let answer = hers.exchange(&request);
    let own = json!({"source": "host_records", "key": key, "revision": 1});
    let results = answer["results"].as_array().expect("results");
    assert!(results.len() == 2 && results.contains(&own), "{answer}");
    let is_note =
        |result: &Value| result["source"] == "memory" && result["key"] == theirs.object_id;
    assert!(results.iter().any(is_note), "{answer}");
    let stored = format!("{KERNEL_STORE}: cell decisions.decision_payload: value");
    let kept = site.scan(week, &[]);
    assert!(kept.contains(&stored), "{kept:?}");
    let running = site.scan(value, &[&key, &field]);
    ended(hers);
    let behind = site.scan(value, &[&key, &field]);
    assert_eq!([running, behind], [vec![], Vec::<String>::new()]);
    table.same(
        "5.9",
        "a host sends a record of its own as a candidate of `host_records` in a Find that also answers the team's \
         note, and the data root is scanned for a value in the record's key and field and for the digests of the three",
        "the record is found, and no file, name or cell under the data root holds the value or a digest",
        "none",
    );

    let desk = "team x keeps its rotation desk by the window";
    let desk_note = site.write(&alice, "desk", desk).await;
    withdrawn_from_the_client(&site, &alice, [desk, week]);
    table.same(
        "5.10",
        "alice's host, on the contract crate's client, maps an alias to team y with one `reach`, reads a note of each \
         team, and takes the alias back with `end`; it then asks the client for what it holds of both notes, at once, \
         behind a Read of the alias's and behind a further Find",
        "`ended`; each time none of the alias's note, whose Read answers `denied`, and the text of her own team's note \
         as before",
        "nothing of the ended alias, and what is held of the binding's own memory unchanged",
    );

    let rack = "team x books its server rotation a month ahead";
    let rack_note = site.write(&alice, "rack", rack).await;
    let notes = [(&rack_note, rack), (&desk_note, desk), (&theirs, week)];
    withdrawn_at_an_answer(&site, &alice, notes).await;
    table.same(
        "5.11",
        "alice's host, on the contract crate's client, reads two notes of her own team and one of team y's under an \
         alias; another member of her team retires one of the two, and the host ends the alias with a line that it \
         writes beside the client; behind each, it reads the note that went once more and asks the client for what it \
         holds of the three",
        "`missing` for the retired note, and none of its text behind it; `denied` for the alias's, and none of that \
         behind it; each time the text of the other notes as before",
        "nothing of a record behind the answer that takes it, or its source, from the binding, and what is held of \
         other records unchanged",
    );

    // An erase of a corrected note overwrites the first revision's text as well as the head's.
    let (red, green) = (
        "team y keeps its tide tables in the red folder",
        "team y keeps its tide tables in the green folder",
    );
    let folder = site.write(&carol, "folder", red).await;
    if real_build() {
        site.await_copies(&[&folder]).await;
    }
    let correction = SeedStatement::Correct {
        predecessor: &folder,
        memory: SeedMemory::tool("DECISION", green),
        writer: "carol",
    };
    let corrected = site.state(&carol, &correction, SeedStanding::Authored);
    let corrected = corrected.await.expect("the correction is written");
    // A host reads the note by its first revision's key, at the revision that stands.
    let note = Written {
        object_id: folder.object_id.clone(),
        revision: corrected.revision,
    };
    let (mut hers, handle) = site.bound(1, &carol).await;
    let both = set(&[&theirs, &note]);
    assert_eq!(found(&mut hers, &handle, "folder rotation"), both);
    content(&mut hers, &handle, &note, green);
    ended(hers);
    for text in [red, green] {
        let rows = site.rows_holding(KERNEL_STORE, text);
        assert_eq!(rows, [("decisions".to_owned(), 1)]);
    }
    if real_build() {
        site.await_copies(&[&corrected]).await;
        let files = site.holding(&[red, green]);
        let copied = |file: &String| file.contains("/artifacts/objects/");
        assert!(files.iter().all(|of| of.iter().any(copied)), "{files:?}");
    }
    site.erase("team-y", &folder.object_id).await;
    for text in [red, green] {
        assert_eq!(site.rows_holding(KERNEL_STORE, text), []);
    }
    let files = site.holding(&[red, green]);
    assert_eq!(files, [Vec::<String>::new(), Vec::new()]);
    let (mut hers, handle) = site.bound(1, &carol).await;
    assert_eq!(
        found(&mut hers, &handle, "folder rotation"),
        set(&[&theirs])
    );
    assert_missing(&mut hers, &handle, &note);
    ended(hers);
    table.same(
        "5.12",
        "team y corrects a note once, and its operator then erases it by the key of its first revision",
        "`done`; no row of the kernel's store and no file under the data root holds the text of either revision, a \
         Find leaves the note out and a Read of the note's key answers `missing`",
        "the text of each revision is gone",
    );

    for taken in [&["other_team"][..], &["memory", "other_team"], &[]] {
        revoked_during_a_find(&site, &alice, taken, [desk, week]).await;
    }
    table.same(
        "5.13",
        "alice's host, on the contract crate's client, has read a note of her own team and one of team y's under an alias; \
         while her further Find is seen at work, with team y's page in the gateway's hands, the host cancels it and ends \
         the alias, and in a second walk her binding, by a line that arrives ahead of the page's release",
        "the gateway's late answer names both notes, and her Find is `unavailable` with nothing of them; her next Find and \
         Read are `denied` for what the `end` took, and the rest is found as before and read with its text",
        "nothing of the ended source or binding, also where the gateway had already read it",
    );
    site.settled(1).await;
    let files = site.holding(&[desk, HELD_TERM]);
    assert!(!files[0].is_empty() && files[1].is_empty(), "{files:?}");
    table.same(
        "5.14",
        "the same walk with no cancel and no `end`; the data root is then searched for a term of the held Finds alone",
        "her Find is answered with both notes; the term stands in no file",
        "her memory as before, and none of the query",
    );
    ended_on_the_client(&site, &bob, [desk, week], &mut table).await;
    super::deployed::former_member(&site, &mut table).await;
    table.finish(&NAMES);
}

/// A host's side of a gateway on the site's daemon: the contract crate's client, a second handle of the gateway's
/// input, and the thread that serves. The gateway is the library's, with a runtime of its own on that thread, since
/// the case's runtime has one thread, which a call of the client blocks. A test writes whole lines through the second
/// handle, while no call of the client is pending or behind the cancel of the one that is; the client discards their
/// answers. A receiver of `passed` gets a copy of what the gateway reads and writes. The thread ends once both handles
/// are dropped, and fails where the gateway lost its daemon.
fn connected<D: Daemon<Route: 'static> + Send + 'static>(
    mut gateway: Gateway<D>,
    passed: &Sender<Passed>,
) -> (Client, PipeWriter, JoinHandle<()>) {
    let (requests, to_gateway) = pipe().expect("a pipe");
    let (from_gateway, answers) = pipe().expect("a pipe");
    let beside = to_gateway.try_clone().expect("a second handle");
    // Each copy passes ahead of its write. A reader that stays open lets the last write end behind a test's drop of its client.
    let open = from_gateway.try_clone().expect("a second reader");
    let requests = Copied("read", requests, passed.clone());
    let answers = Copied("wrote", answers, passed.clone());
    let serving = std::thread::spawn(move || {
        let runtime = tokio::runtime::Runtime::new().expect("the gateway's runtime");
        let arrivals = Ingress::start(BufReader::new(requests)).expect("the ingress starts");
        runtime.block_on(async {
            let served = serve_arrivals(&mut gateway, arrivals, answers, std::io::sink()).await;
            assert_eq!(served.expect("the gateway answers"), Served::Ended);
            drop(gateway);
        });
        drop(open);
    });
    let client = Client::new(BufReader::new(from_gateway), to_gateway).expect("a client");
    (client, beside, serving)
}

/// What passed at a gateway, in its order: under `read` or `wrote` a line of its input or output with its break, under `page`
/// what [`HoldsAPage`] holds, and under `let go` the test's word ahead of the release.
type Passed = (&'static str, String);

fn copy(passed: &Sender<Passed>, at: &'static str, bytes: &[u8]) -> bool {
    let line = String::from_utf8_lossy(bytes).into_owned();
    passed.send((at, line)).is_ok()
}

/// An end of a gateway's pipe that copies what passes, ahead of the gateway's next step. A line written in one
/// call passes the pipe whole, so its copy is one line where the next line waits for it.
struct Copied<T>(&'static str, T, Sender<Passed>);

impl<T: Read> Read for Copied<T> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let read = self.1.read(buffer)?;
        copy(&self.2, self.0, &buffer[..read]);
        Ok(read)
    }
}

impl<T: Write> Write for Copied<T> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        copy(&self.2, self.0, bytes);
        self.1.write_all(bytes).map(|()| bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.1.flush()
    }
}

/// The site's daemon, each call handed on. Once armed, it holds the next first page of `kernel.read` that the daemon
/// answers, until the test sends on the other end or drops it.
struct HoldsAPage {
    wire: Wire,
    armed: Arc<Mutex<Option<oneshot::Receiver<bool>>>>,
    passed: Sender<Passed>,
}

type Opened = Result<Route, Unreachable>;
type Body = Result<Vec<u8>, CallFailed>;

impl Daemon for HoldsAPage {
    type Route = Route;

    async fn open(&self, root: &Path, session: &str, who: Option<&str>) -> Opened {
        self.wire.open(root, session, who).await
    }

    async fn open_beside(&self, on: &Route, at: &Path, session: &str, who: Option<&str>) -> Opened {
        self.wire.open_beside(on, at, session, who).await
    }

    async fn held(&self, route: &Route) -> Result<(), Unreachable> {
        self.wire.held(route).await
    }

    async fn close_beside(&self, route: &Route) -> bool {
        self.wire.close_beside(route).await
    }

    async fn read(&self, route: &Route, rows: Rows<'_>, limit: Duration) -> Body {
        let page = self.wire.read(route, rows, limit).await;
        let is_first = page.is_ok() && matches!(rows, Rows::Tip(_));
        let armed = is_first.then(|| self.armed.lock().unwrap().take());
        if let (Some(let_go), Ok(page)) = (armed.flatten(), &page) {
            copy(&self.passed, "page", page);
            let _ = let_go.await;
        }
        page
    }

    async fn waiting(&self, route: &Route, limit: Duration) -> Body {
        self.wire.waiting(route, limit).await
    }

    async fn chain(&self, route: &Route, ids: &[&str], limit: Duration) -> Body {
        self.wire.chain(route, ids, limit).await
    }

    async fn commit(&self, route: &Route, commit: Commit<'_>, limit: Duration) -> Body {
        self.wire.commit(route, commit, limit).await
    }
}

const CURRENT: Coverage = Coverage::Complete {
    freshness: Freshness::Current,
};

fn finding<const N: usize>(handle: &str, query: &str, sources: [&str; N]) -> FindRequest {
    FindRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        query: query.to_owned(),
        sources: sources.map(str::to_owned).to_vec(),
        limit: 10,
        deadline_ms: 5_000,
        candidates: None,
    }
}

/// The client's Find for `rotation` over `memory`, which reports `own`, and the alias `other_team`, which reports `alias`.
#[track_caller]
fn searched(client: &mut Client, handle: &str, [own, alias]: [Coverage; 2]) -> Vec<FindResult> {
    let reply = client.find(finding(handle, "rotation", ["memory", "other_team"]));
    let Reply::Answer(FindAnswer {
        body: FindBody::Found {
            results,
            sources: reports,
        },
        ..
    }) = reply
    else {
        panic!("{reply:?} is a found answer");
    };
    let report = |source: &str, coverage| SourceReport {
        source: source.to_owned(),
        coverage,
        waiting: coverage.is_searched().then_some(Waiting::None),
    };
    let expected = [report("memory", own), report("other_team", alias)];
    assert_eq!(reports, expected);
    results
}

/// What a Read of `result` through the client answers.
fn read_by(client: &mut Client, handle: &str, result: &FindResult) -> ReadOutcome {
    let reply = client.read(ReadRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        source: result.source.clone(),
        key: result.key.clone(),
        revision: result.revision,
        deadline_ms: 5_000,
    });
    match reply {
        Reply::Answer(ReadAnswer {
            body: ReadBody::Answered(outcome),
            ..
        }) => outcome,
        other => panic!("{other:?} is an answered Read"),
    }
}

/// Binds `who` through the client under version 2 with `reach`, `end` and the alias `other_team`, maps the alias to
/// team y, and reads each note that a Find names, so that the client holds it beside a further Find's result. The
/// handle.
fn reading_both_teams(client: &mut Client, who: &Who) -> String {
    let bind = BindRequest {
        operations: ["find", "read", "reach", "end"].map(str::to_owned).to_vec(),
        ..who.reaching(&["other_team"]).request("")
    };
    let bound = client.bind(bind, WAIT);
    let BindReply::Answer(BindAnswer {
        body: BindBody::Bound {
            version: 2, handle, ..
        },
        ..
    }) = bound
    else {
        panic!("{bound:?} is bound under version 2");
    };
    let grant = ReachRequest {
        request_id: String::new(),
        handle: handle.clone(),
        sources: vec![ReachSource {
            source: "other_team".to_owned(),
            workspace: "team-y".to_owned(),
            directory: None,
            existing_project: false,
        }],
    };
    let Reply::Answer(ReachAnswer { body, .. }) = client.reach(grant, WAIT) else {
        panic!("the `reach` has no answer");
    };
    let outcome = ReachOutcome::Reached;
    assert_eq!(body, ReachBody::Answered { outcome });
    for result in searched(client, &handle, [CURRENT; 2]) {
        let read = read_by(client, &handle, &result);
        assert!(matches!(read, ReadOutcome::Content { .. }), "{read:?}");
    }
    handle
}

/// 5.10: `who`'s host maps the alias `other_team` to team y through the client, reads the one note of each workspace,
/// `own` and `granted`, until the client holds both, and ends the alias. Fails a client whose `end` drops nothing, which
/// then gives the alias's note until the Read that answers `denied`, and one whose `end` empties what it holds. Ahead
/// of the Find whose results it keeps, the host writes five Finds of its own beside the client, for a word that no note
/// holds: a client that hands one of their answers on, which name no note, fails as well.
fn withdrawn_from_the_client(site: &Site, who: &Who, [own, granted]: [&str; 2]) {
    let (mut client, mut input, serving) = connected(Gateway::new(site.config()), &channel().0);
    let handle = reading_both_teams(&mut client, who);
    // The client reads at most four waiting lines ahead of a call, so one of these five answers comes while its own
    // Find waits. Their deadline is short, so that they hold the client's Find back by a second at most.
    for at in 0..5 {
        let beside = json!({"find": {"request_id": format!("beside-{at}"), "handle": handle, "query": "kiosk",
            "sources": ["memory", "other_team"], "limit": 10, "deadline_ms": 200}});
        writeln!(input, "{beside}").expect("a line beside the client");
    }
    let mut results = searched(&mut client, &handle, [CURRENT; 2]);
    results.sort_by(|one, next| one.source.cmp(&next.source));
    let [own_note, alias_note] = &results[..] else {
        panic!("{results:?} are not one note of each source");
    };
    let own_held = client.held(own_note);
    let summary = |held: Option<HeldContent>| held.expect("the note is held").content.summary;
    let held = [own_held.clone(), client.held(alias_note)].map(summary);
    assert_eq!(held, [own, granted]);
    let end = EndRequest {
        request_id: String::new(),
        handle: handle.clone(),
        source: Some("other_team".to_owned()),
    };
    let Reply::Answer(EndAnswer { body, .. }) = client.end(end, WAIT) else {
        panic!("the `end` has no answer");
    };
    let outcome = EndOutcome::Ended;
    assert_eq!(body, EndBody::Answered { outcome });
    let gives_own_alone = |client: &Client, at: &str| {
        assert_eq!(client.held(alias_note), None, "{at}");
        assert_eq!(client.held(own_note), own_held, "{at}");
    };
    gives_own_alone(&client, "at once");
    let read = read_by(&mut client, &handle, alias_note);
    assert_eq!(read, ReadOutcome::Denied);
    gives_own_alone(&client, "behind a denied Read");
    let found = searched(&mut client, &handle, [CURRENT, Coverage::Denied]);
    assert_eq!(found, std::slice::from_ref(own_note));
    gives_own_alone(&client, "behind a further Find");
    drop((client, input));
    serving
        .join()
        .expect("the gateway serves to its input's end");
}

/// 5.11: `who`'s host reads `notes` until the client holds the three: two of its own team's, then one of team y's under
/// the alias `other_team`. Another member retires the first, and the test ends the alias beside the client. Fails a
/// client that still gives a note behind the Read that answers `missing` for it, or `denied` for its source, and one
/// that drops another key or another source with it.
async fn withdrawn_at_an_answer(site: &Site, who: &Who, notes: [(&Written, &str); 3]) {
    let (mut client, mut input, serving) = connected(Gateway::new(site.config()), &channel().0);
    let handle = reading_both_teams(&mut client, who);
    let results = searched(&mut client, &handle, [CURRENT; 2]);
    assert_eq!(results.len(), notes.len(), "{results:?}");
    let [retired, kept, alias] = notes.map(|(note, _)| {
        let named = results.iter().find(|result| result.key == note.object_id);
        named.unwrap_or_else(|| panic!("{note:?} is in {results:?}"))
    });
    let sources = [retired, kept, alias].map(|result| &*result.source);
    assert_eq!(sources, ["memory", "memory", "other_team"]);
    let given = |client: &Client| [retired, kept, alias].map(|result| client.held(result));
    let held = given(&client);
    let summaries = (held.each_ref()).map(|held| held.as_ref().map(|held| &*held.content.summary));
    assert_eq!(summaries, notes.map(|(_, text)| Some(text)));

    let dora = Who::new(&who.workspace, "dora");
    let retire = SeedStatement::Retire {
        memory: notes[0].0,
        writer: &dora.principal,
    };
    let standing = SeedStanding::Authored;
    let answer = seed_as(&site.config(), &dora.request("seed"), &retire, standing).await;
    answer.expect("the note is retired");
    assert_eq!(given(&client), held, "ahead of a Read");
    let read = read_by(&mut client, &handle, retired);
    assert_eq!(read, ReadOutcome::Missing);
    let [_, kept_held, alias_held] = held;
    let expected = [None, kept_held.clone(), alias_held];
    assert_eq!(given(&client), expected, "behind the missing");

    let end = json!({"end": {"request_id": "beside", "handle": handle, "source": "other_team"}});
    writeln!(input, "{end}").expect("the line is written");
    assert_eq!(given(&client), expected, "ahead of a Read of the alias");
    let read = read_by(&mut client, &handle, alias);
    assert_eq!(read, ReadOutcome::Denied);
    assert_eq!(given(&client), [None, kept_held, None], "behind the denied");
    // The line ended the alias alone.
    let read = read_by(&mut client, &handle, kept);
    assert!(matches!(read, ReadOutcome::Content { .. }), "{read:?}");
    drop((client, input));
    serving
        .join()
        .expect("the gateway serves to its input's end");
}

/// A term of the held Finds of 5.13 and 5.14 alone.
const HELD_TERM: &str = "pangolin";

/// 5.13, and with no source `taken` its control 5.14: `who` holds a note of her own team and one of team y's, with
/// `texts`, and her Find for both is held at work with the page of team y's in the gateway's hands, whose clock stands, so
/// that the hold spends none of the Find's budget. The host cancels the Find, ends the alias or, where both sources are
/// `taken`, the binding, sees that line arrive in the gateway, and lets the page go. The late answer has to come whole, or
/// the walk shows nothing. Fails a client that hands it on, a gateway that serves what an `end` took, and an `end` that
/// is written behind the release. No walk closes the gateway's input in the place of an `end`.
async fn revoked_during_a_find(site: &Site, who: &Who, taken: &[&str], texts: [&str; 2]) {
    site.settled(1).await;
    let (passes, passed) = channel();
    let (armed, now) = (Arc::default(), Instant::now());
    let seam = HoldsAPage {
        wire: Wire::at(site.config().connection_file()),
        armed: Arc::clone(&armed),
        passed: passes.clone(),
    };
    let gateway = Gateway::with_daemon(site.config(), seam).with_clock(move || now);
    let (mut client, mut input, serving) = connected(gateway, &passes);
    let handle = reading_both_teams(&mut client, who);
    let results = searched(&mut client, &handle, [CURRENT; 2]);
    let given = |client: &Client| -> Vec<String> {
        let held = results.iter().filter_map(|result| client.held(result));
        held.map(|held| held.content.summary).collect()
    };
    assert_eq!(given(&client), texts);

    passed.try_iter().for_each(drop);
    let next = || passed.recv_timeout(WAIT).expect("the gateway goes on");
    let (release, let_go) = oneshot::channel();
    *armed.lock().unwrap() = Some(let_go);
    let release = || release.send(copy(&passes, "let go", b""));
    let (cancel, began) = (client.canceller(), Instant::now());
    let sources = ["other_team", "memory"];
    let find = finding(&handle, &format!("rotation {HELD_TERM}"), sources);
    let pending = std::thread::spawn(move || (client.find(find), began.elapsed(), client));
    let line = || serde_json::from_str::<Value>(&next().1).expect("a line of JSON");
    let sent = line();
    assert!(sent.to_string().contains(HELD_TERM), "{sent}");
    let (_, page) = next();
    assert!(page.contains(texts[1]) && !pending.is_finished(), "{page}");
    if !taken.is_empty() {
        cancel.cancel();
        let mut end = json!({"end": {"request_id": "beside", "handle": handle}});
        if let [source] = taken {
            end["end"]["source"] = json!(source);
        }
        let end = format!("{end}\n");
        input.write_all(end.as_bytes()).expect("the `end`");
        assert_eq!(next(), ("read", end), "the `end`, ahead of the release");
    }
    release().expect("the page is held");
    let (reply, took, mut client) = pending.join().expect("the Find returns");
    assert!(took < Duration::from_secs(5), "her own deadline");

    assert_eq!(next().0, "let go");
    let current = |source| json!({"source": source, "outcome": "complete", "freshness": "current", "waiting": {"outcome": "none"}});
    let whole = json!({"request_id": sent["find"]["request_id"], "results": results,
        "sources": sources.map(current)});
    assert_eq!(line(), whole, "the late answer");
    if taken.is_empty() {
        let whole = serde_json::from_value(whole).expect("a Find's answer");
        assert_eq!(reply, Reply::Answer(whole));
    } else {
        assert_eq!(line(), json!({"request_id": "beside", "outcome": "ended"}));
        assert_eq!(reply, Reply::Unavailable, "the revoked Find");
        assert_eq!(given(&client), [""; 0], "the texts held before");
    }

    let left = texts.len() - taken.len();
    let mut coverages = [CURRENT; 2];
    coverages[left..].fill(Coverage::Denied);
    assert_eq!(searched(&mut client, &handle, coverages), results[..left]);
    assert_eq!(given(&client), texts[..left]);
    for (at, text) in texts.iter().enumerate() {
        match read_by(&mut client, &handle, &results[at]) {
            ReadOutcome::Content { content, .. } if at < left => assert_eq!(content.summary, *text),
            read => assert!(at >= left && read == ReadOutcome::Denied, "{read:?}"),
        }
    }
    drop((client, input));
    serving.join().expect("the gateway ends as served");
}

/// 5.15, the sibling of 5.2: the host is on the contract crate's client, which takes nothing from an answer once the
/// host begins to end the gateway, so the host and no step of this test drops what the gateway answers. `who` holds the
/// two notes with `texts`; the host's further Find is held at work with a page in the gateway's hands, and a Read and a
/// Find are written behind it. The host gives its call up and ends the gateway, which answers all three lines, and the
/// call is joined behind them: the row holds those answers, word for word, and counts them beside what the host's caller
/// got. Fails a host that does not give its call up, a client that hands a late answer on, or one that gives held text.
async fn ended_on_the_client(site: &Site, who: &Who, texts: [&str; 2], table: &mut Table) {
    site.settled(1).await;
    let (passes, passed) = channel();
    let (armed, now) = (Arc::default(), Instant::now());
    let wire = Wire::at(site.config().connection_file());
    let (seam_armed, seam_passed) = (Arc::clone(&armed), passes.clone());
    let seam = HoldsAPage {
        wire,
        armed: seam_armed,
        passed: seam_passed,
    };
    let gateway = Gateway::with_daemon(site.config(), seam).with_clock(move || now);
    let (mut client, mut input, serving) = connected(gateway, &passes);
    let handle = reading_both_teams(&mut client, who);
    let results = searched(&mut client, &handle, [CURRENT; 2]);
    let given = |client: &Client| -> Vec<String> {
        let held = results.iter().filter_map(|result| client.held(result));
        held.map(|held| held.content.summary).collect()
    };
    assert_eq!(
        given(&client),
        texts,
        "what the host holds ahead of the end"
    );

    passed.try_iter().for_each(drop);
    let next = || passed.recv_timeout(WAIT).expect("the gateway goes on");
    let (release, let_go) = oneshot::channel();
    *armed.lock().unwrap() = Some(let_go);
    let cancel = client.canceller();
    let request = finding(&handle, "rotation", ["other_team", "memory"]);
    let pending = std::thread::spawn(move || (client.find(request), client));
    let page = std::iter::repeat_with(next).find(|(at, _)| *at == "page");
    assert!(
        page.is_some_and(|(_, page)| page.contains(texts[1])),
        "the page"
    );
    let own = &results[0];
    let text = read("beside-1", &handle, &own.key, own.revision);
    let beside = format!("{text}\n{}\n", find("beside-2", &handle, "rotation"));
    input.write_all(beside.as_bytes()).expect("two lines");
    let mut arrived = String::new();
    while !arrived.contains("beside-2") {
        arrived += &next().1;
    }
    // The instant at which the host begins to end the gateway; the call is joined behind the gateway's answers.
    cancel.cancel();
    release.send(true).expect("the page is held");
    let wrote = std::iter::repeat_with(next).filter(|(at, _)| *at == "wrote");
    let wrote: Vec<String> = wrote
        .take(3)
        .map(|(_, line)| line.trim().to_owned())
        .collect();
    let (reply, client) = pending.join().expect("the Find returns");
    let holds = |line: usize, part: &str| wrote[line].contains(part);
    let answered = holds(0, &results[1].key) && holds(1, texts[0]) && holds(2, &own.key);
    assert!(answered, "{wrote:?}");
    let mut got = Vec::from_iter((reply != Reply::Unavailable).then(|| format!("{reply:?}")));
    got.extend(given(&client).iter().map(|text| format!("held {text:?}")));
    drop((client, input));
    serving
        .join()
        .expect("the gateway serves to its input's end");
    let all = wrote.concat();
    let named = all.matches("\"key\":").count() + all.matches("\"summary\":").count();
    let asked = format!(
        "the product itself answers what was written ahead of the end: the gateway answered {} lines, which name \
         {named} keys and texts of the notes, and {} reached the party outside. The host is on the contract crate's \
         client and has read a note of team x and one of team y's under an alias; its further Find is at work with a \
         page in the gateway's hands, and a Read and a Find are written behind it, when the host gives its call up \
         and ends the gateway, to take the binding from its principal, by the sentence of `d07b9e6eba`: \
         \"{HOST_TAKES_NOTHING}\". The gateway's own answers, which the host must not pass on: `{}`",
        wrote.len(),
        got.len(),
        wrote.join("` `")
    );
    table.deployed("5.15", &asked, got);
}
