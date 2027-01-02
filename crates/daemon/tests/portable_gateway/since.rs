//! What a Read tells of the records that the store took behind the revision it names, through the gateway library over
//! the fixture daemon: `since`, on a binding whose Bind listed the word.

use std::path::Path;

use portable_contract::{BindRequest, ReachRequest, ReachSource, ReadBody, ReadOutcome, SINCE};
use portable_gateway::{Gateway, SeedMemory, SeedStanding, SeedStatement, Written, seed_as};
use serde_json::{Value, json};

use super::label::read_request;
use super::tools::{read_call, result};
use super::{ALPHA_ROOT, BETA_ROOT, Daemon, bind_request, handle_of, insert_decision, start};
use crate::support::gateway_process::GatewayProcess as Process;

/// The newest version that the build serves.
const VERSION: u32 = *portable_contract::SERVED_VERSIONS.last().unwrap();

/// A binding of a workspace for `principal`, with the word or without it.
struct Reader {
    gateway: Gateway,
    handle: String,
}

impl Reader {
    async fn of(daemon: &Daemon, request: &BindRequest) -> Self {
        let mut gateway = daemon.gateway().with_clock(start);
        let handle = handle_of(&gateway.bind(request).await);
        Self { gateway, handle }
    }

    async fn asking(daemon: &Daemon, workspace: &str, principal: &str) -> Self {
        Self::of(daemon, &asking(workspace, principal)).await
    }

    /// The answer to a Read of the pair in `source`, less its request id.
    async fn read_in(&self, source: &str, (key, revision): (&str, u64)) -> Value {
        let mut request = read_request(&self.handle, key, revision);
        request.source = source.to_owned();
        let answer = self.gateway.read(&request, start()).await;
        let mut answer = serde_json::to_value(&answer).unwrap();
        answer.as_object_mut().unwrap().remove("request_id");
        answer
    }

    async fn read(&self, pair: (&str, u64)) -> Value {
        self.read_in("memory", pair).await
    }

    /// The pairs of the answer's `since`.
    async fn since(&self, pair: (&str, u64)) -> Vec<(String, u64)> {
        let answer = self.read(pair).await;
        pairs(&answer).unwrap_or_else(|| panic!("{pair:?} tells nothing: {answer}"))
    }
}

fn asking(workspace: &str, principal: &str) -> BindRequest {
    let mut request = bind_request("b-1", &[VERSION], workspace, principal);
    request.operations.push(SINCE.to_owned());
    request
}

fn pairs(answer: &Value) -> Option<Vec<(String, u64)>> {
    let told = answer.get("since")?.as_array().expect("a list").iter();
    let pair = |it: &Value| {
        let members = (it["key"].as_str(), it["revision"].as_u64());
        (
            members.0.expect("a key").to_owned(),
            members.1.expect("a revision"),
        )
    };
    Some(told.map(pair).collect())
}

/// Sends `statement` for `principal` in `workspace`, as a record of hers alone where `is_own`.
async fn state(
    daemon: &Daemon,
    (workspace, principal): (&str, &str),
    statement: &SeedStatement<'_>,
    is_own: bool,
) -> Written {
    let ended = daemon.ended_connections().await;
    let request = bind_request("s", &[1], workspace, principal);
    let standing = match is_own {
        true => SeedStanding::Own,
        false => SeedStanding::Authored,
    };
    let written = seed_as(&daemon.config(), &request, statement, standing).await;
    let written = written.expect("the statement is written");
    daemon.await_ended_connections(ended + 1).await;
    written
}

/// A record of the model: who alone reads it, where one does, and each revision beside the act that gave it.
struct Modelled {
    own: Option<&'static str>,
    revisions: Vec<(u64, usize)>,
    head: Written,
    key: String,
    is_live: bool,
    /// Whether a Find leaves it out whoever asks: it has expired, or it stands in another workspace.
    is_unnamed: bool,
}

const APPROACH: &str = "Trigger: a cold kiln\nRejected strategy: fire at once\nRejection reason: it cracks\nExpires at: ";

/// Twelve histories of fourteen acts, each in two workspaces of one store: a record of the workspace, one that alice or
/// bob keeps for herself or himself, an approach that expired and one that did not, a record of the other workspace, a
/// correction and a retirement of a record that stands. Every pair that a history gave is then read by alice and by bob.
/// The model is the list of the acts alone: a pair of a record that stands and that the reader may see tells each record
/// of her workspace that stands, that she may see and that has not expired, whose newest revision an act behind the pair's
/// gave, in the order of those acts; any other pair is `missing` and tells nothing. It rejects a build that goes by the
/// record's first revision or its newest in place of the one asked for, and one that names a record of another person, of
/// another workspace, an expired or a retired one.
#[tokio::test]
async fn since_tells_what_a_model_of_its_history_tells() {
    let daemon = Daemon::start().await;
    let (mut drawn, mut read, mut named, mut superseded) = (7_u64, 0, 0, 0);
    let mut draw = |below: usize| {
        drawn = drawn
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(drawn >> 33).unwrap() % below
    };
    for history in 0..12 {
        let (workspace, other) = (format!("ws-{history}"), format!("ws-{history}-other"));
        let mut records: Vec<Modelled> = Vec::new();
        for act in 0..14 {
            let text = format!("act {act} of the history");
            let standing = records.iter_mut().filter(|it| it.is_live && !it.is_unnamed);
            let mut standing: Vec<&mut Modelled> = standing.collect();
            let kind = draw(10);
            if kind >= 6 && !standing.is_empty() {
                let at = draw(standing.len());
                let record = &mut standing[at];
                let who = (workspace.as_str(), record.own.unwrap_or("alice"));
                if kind == 9 {
                    let retire = SeedStatement::Retire {
                        memory: &record.head,
                        writer: who.1,
                    };
                    state(&daemon, who, &retire, false).await;
                    record.is_live = false;
                } else {
                    let correct = SeedStatement::Correct {
                        predecessor: &record.head,
                        memory: SeedMemory::tool("DECISION", &text),
                        writer: who.1,
                    };
                    record.head = state(&daemon, who, &correct, record.own.is_some()).await;
                    record.revisions.push((record.head.revision, act));
                }
                continue;
            }
            let (own, place, category, text, is_unnamed) = match kind {
                1 => (Some("alice"), &workspace, "DECISION", text, false),
                2 => (Some("bob"), &workspace, "DECISION", text, false),
                3 => (
                    None,
                    &workspace,
                    "REJECTED_APPROACH",
                    format!("{APPROACH}1"),
                    true,
                ),
                4 => (
                    None,
                    &workspace,
                    "REJECTED_APPROACH",
                    format!("{APPROACH}9007199254740991"),
                    false,
                ),
                5 => (None, &other, "DECISION", text, true),
                _ => (None, &workspace, "DECISION", text, false),
            };
            let who = (place.as_str(), own.unwrap_or("alice"));
            let name = format!("record-{act}");
            let put = SeedStatement::Put {
                name: &name,
                memory: SeedMemory::tool(category, &text),
                writer: who.1,
            };
            let head = state(&daemon, who, &put, own.is_some()).await;
            records.push(Modelled {
                own,
                revisions: vec![(head.revision, act)],
                key: head.object_id.clone(),
                head,
                is_live: true,
                is_unnamed,
            });
        }
        for reader in ["alice", "bob"] {
            let bound = Reader::asking(&daemon, &workspace, reader).await;
            let sees =
                |record: &Modelled| record.is_live && record.own.is_none_or(|own| own == reader);
            for record in records.iter().filter(|record| !record.is_unnamed) {
                for &(revision, act) in &record.revisions {
                    let answer = bound.read((&record.key, revision)).await;
                    read += 1;
                    if !sees(record) {
                        assert_eq!(answer, json!({"outcome": "missing"}), "{history}, {reader}");
                        continue;
                    }
                    let mut behind: Vec<(usize, (String, u64))> = (records.iter())
                        .filter(|it| sees(it) && !it.is_unnamed)
                        .map(|it| {
                            (
                                it.revisions.last().unwrap().1,
                                (it.key.clone(), it.head.revision),
                            )
                        })
                        .filter(|(at, _)| *at > act)
                        .collect();
                    behind.sort_unstable();
                    let expected: Vec<_> = behind.into_iter().map(|(_, pair)| pair).collect();
                    named += expected.len();
                    superseded += usize::from(revision < record.head.revision);
                    let told = pairs(&answer);
                    assert_eq!(
                        told,
                        Some(expected),
                        "{history}, {reader}, act {act}: {answer}"
                    );
                }
            }
            bound.gateway.close().await;
        }
    }
    assert!(
        read > 150 && named > 300 && superseded > 15,
        "{read}, {named}, {superseded}"
    );
}

/// Seventy records that one commit wrote are told thirty-two at a time, in the order of their ids, and the last pair of
/// each list tells the next list, to an empty one. So no record of a commit is passed over where a list ends inside it. A
/// record that is corrected behind the first list comes again at the end, under its key and its new revision. A build that
/// goes on behind the commit of the last pair, and one that tells the newest first, leave records out.
#[tokio::test]
async fn the_last_pair_of_a_list_tells_the_next_one_to_the_end() {
    let daemon = Daemon::start().await;
    let root = Path::new(ALPHA_ROOT);
    let insert = |id: &str| insert_decision(id, "a note of the harbor", json!({}));
    daemon
        .commit(root, "first", vec![insert("mem_first")])
        .await;
    let mut ids: Vec<String> = (0..70)
        .map(|at| format!("mem_{:02}", (at * 37) % 70))
        .collect();
    let inserts = ids.iter().map(|id| insert(id)).collect();
    daemon.commit(root, "seventy", inserts).await;
    ids.sort();
    let reader = Reader::asking(&daemon, "ws-alpha", "p-1").await;
    let mut lists = vec![reader.since(("mem_first", 1)).await];
    let spec = json!({"source_revision": 2, "decision_id": "dec-again", "object_id": "mem_again"});
    let successor = insert_decision("mem_again", "another note", spec)["spec"].clone();
    let supersede =
        json!({"op": "supersede_decision", "replaced_object_id": "mem_50", "spec": successor});
    daemon.commit(root, "again", vec![supersede]).await;
    while let Some((key, revision)) = lists.last().unwrap().last().cloned() {
        assert!(lists.len() < 9, "the lists have no end: {lists:?}");
        lists.push(reader.since((&key, revision)).await);
    }
    let lengths: Vec<usize> = lists.iter().map(Vec::len).collect();
    assert_eq!(lengths, [32, 32, 6, 0], "{lists:?}");
    let mut expected: Vec<_> = ids
        .iter()
        .filter(|id| *id != "mem_50")
        .map(|id| (id.clone(), 1))
        .collect();
    expected.push(("mem_50".to_owned(), 2));
    assert_eq!(lists.concat(), expected);
    reader.gateway.close().await;
}

/// A record that the store hides is not told, and one that it marks stale or disputed is: its Read says so by its label.
/// Two stores, of which one also took three that it hides, a record of another workspace, one that bob keeps for himself
/// and forty decisions of another domain between the same acts, answer alike to the byte. So none of those is told, none
/// takes a place among the thirty-two of a list or leaves a list shorter, and no member says that one was left out. A
/// build that ends at the first decisions which it may not name takes that for the end.
#[tokio::test]
async fn what_the_reader_may_not_see_is_neither_told_nor_hinted_at() {
    let (with, without) = (Daemon::start().await, Daemon::start().await);
    let root = Path::new(ALPHA_ROOT);
    let insert = |id: &str| insert_decision(id, "a note of the harbor", json!({}));
    let mut answers = Vec::new();
    for (daemon, has_more) in [(&with, true), (&without, false)] {
        daemon
            .commit(root, "first", vec![insert("mem_first")])
            .await;
        if has_more {
            for event in ["explicit_reject", "quarantine", "contradict"] {
                daemon.commit(root, event, vec![insert(event)]).await;
                let word = match event {
                    "explicit_reject" => "rejected",
                    "quarantine" => "quarantined",
                    _ => "contradicted",
                };
                daemon.dispose(root, event, event, word).await;
            }
            daemon
                .commit(Path::new(BETA_ROOT), "beta", vec![insert("mem_beta")])
                .await;
            let another = |at| {
                let domain = json!({"domain_id": "another"});
                insert_decision(&format!("another-{at}"), "a note of the harbor", domain)
            };
            let forty = (0..40).map(another).collect();
            daemon.commit(root, "another", forty).await;
            let put = SeedStatement::Put {
                name: "bobs",
                memory: SeedMemory::tool("DECISION", "a note of the harbor"),
                writer: "bob",
            };
            state(daemon, ("ws-alpha", "bob"), &put, true).await;
        }
        for (id, event, word) in [
            ("mem_stale", "mark_stale", "stale"),
            ("mem_disputed", "mark_disputed", "disputed"),
        ] {
            daemon.commit(root, id, vec![insert(id)]).await;
            daemon.dispose(root, id, event, word).await;
        }
        let reader = Reader::asking(daemon, "ws-alpha", "p-1").await;
        let told = reader.since(("mem_first", 1)).await;
        assert_eq!(
            told,
            [("mem_stale".to_owned(), 1), ("mem_disputed".to_owned(), 1)]
        );
        for key in ["mem_first", "mem_stale", "explicit_reject", "never-written"] {
            answers.push((has_more, reader.read((key, 1)).await));
        }
        reader.gateway.close().await;
    }
    let of = |has: bool| answers.iter().filter(move |it| it.0 == has).map(|it| &it.1);
    assert!(of(true).eq(of(false)), "{answers:?}");
}

/// A binding whose Bind did not list the word and one of version 1 or 2 that did are told nothing, and neither is an answer but
/// `content` and `changed`. Nor does the tool mode tell it, whose listing says nothing of it to a model. An alias tells the
/// records of its own workspace alone, under its own pairs. A build that tells where nobody asked would change what a host
/// of an earlier release reads.
#[tokio::test]
async fn nothing_is_told_where_no_bind_asked_for_it() {
    let daemon = Daemon::start().await;
    for (root, ids) in [(ALPHA_ROOT, ["a-1", "a-2"]), (BETA_ROOT, ["b-1", "b-2"])] {
        for id in ids {
            let insert = insert_decision(id, "a note of the harbor", json!({}));
            daemon.commit(Path::new(root), id, vec![insert]).await;
        }
    }
    let earlier = |version| BindRequest {
        versions: vec![version],
        ..asking("ws-alpha", "p-1")
    };
    let unasked = bind_request("b-1", &[VERSION], "ws-alpha", "p-1");
    for request in [unasked, earlier(1), earlier(2)] {
        let reader = Reader::of(&daemon, &request).await;
        let answer = reader.read(("a-1", 1)).await;
        assert_eq!(
            (&answer["outcome"], pairs(&answer)),
            (&json!("content"), None),
            "{answer}"
        );
        reader.gateway.close().await;
    }
    // This gateway's daemon refuses the call that would tell it: the outcome stands, and nothing reads as an empty list.
    let mut untold = daemon.unhurried().with_clock(start);
    let handle = handle_of(&untold.bind(&asking("ws-alpha", "p-1")).await);
    let answer = untold.read(&read_request(&handle, "a-1", 1), start()).await;
    assert!(matches!(
        answer.body,
        ReadBody::Answered(ReadOutcome::Content { .. })
    ));
    assert_eq!(answer.since, None);
    drop(untold);
    let launch = serde_json::to_string(&asking("ws-alpha", "p-1")).unwrap();
    let mut server = Process::start(daemon.fixture.root(), &["--tools", &launch]);
    let read = result(&mut server, &read_call(1, &json!("a-1"), 1));
    let answer = &read["structuredContent"];
    assert_eq!(
        (&answer["outcome"], pairs(answer)),
        (&json!("content"), None),
        "{read}"
    );
    assert_eq!(server.finish().0, 0);
    daemon.await_live_connections(1).await;
    let mut request = asking("ws-alpha", "p-1");
    request.sources.push("beta".to_owned());
    request.operations.push("reach".to_owned());
    let mut reader = Reader::of(&daemon, &request).await;
    let denied = reader.read_in("beta", ("b-1", 1)).await;
    assert_eq!(denied, json!({"outcome": "denied"}));
    let entry = ReachSource {
        source: "beta".to_owned(),
        workspace: "ws-beta".to_owned(),
        directory: None,
        existing_project: false,
    };
    let reach = ReachRequest {
        request_id: "h-1".to_owned(),
        handle: reader.handle.clone(),
        sources: vec![entry],
    };
    let reached = serde_json::to_value(reader.gateway.reach(&reach).await).unwrap();
    assert_eq!(reached["outcome"], "reached", "{reached}");
    for (source, key, next) in [("memory", "a-1", "a-2"), ("beta", "b-1", "b-2")] {
        let answer = reader.read_in(source, (key, 1)).await;
        assert_eq!(pairs(&answer), Some(vec![(next.to_owned(), 1)]), "{answer}");
    }
    let missing = reader.read(("b-1", 1)).await;
    assert_eq!(missing, json!({"outcome": "missing"}));
    reader.gateway.close().await;
}
