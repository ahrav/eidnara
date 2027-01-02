//! What a Read tells of the records that the store took behind the revision it names, through the gateway library over
//! the fixture daemon: `since`, on a binding whose Bind listed the word.

use std::path::Path;

use portable_contract::{BindRequest, ReachRequest, ReachSource, SINCE};
use portable_gateway::{Gateway, SeedMemory, SeedStanding, SeedStatement, Written, seed_as};
use serde_json::{Value, json};

use super::find::find_request;
use super::label::{self, read_request};
use super::scripted::wall_ms;
use super::tools::{read_call, result};
use super::{
    ALPHA_ROOT, BETA_ROOT, Daemon, Unhurried, bind_request, decoded, find, handle_of,
    insert_decision, start,
};
use crate::support::gateway_process::GatewayProcess as Process;

/// The newest version that the build serves.
const VERSION: u32 = *portable_contract::SERVED_VERSIONS.last().unwrap();

/// A binding of a workspace for `principal`, with the word or without it, on a gateway whose answers rest on no deadline.
struct Reader {
    gateway: Gateway<Unhurried>,
    handle: String,
}

impl Reader {
    async fn of(daemon: &Daemon, request: &BindRequest) -> Self {
        let mut gateway = daemon.unhurried().with_clock(start);
        let handle = handle_of(&gateway.bind(request).await);
        Self { gateway, handle }
    }

    /// Ends the gateway and waits until the daemon has counted its connection as ended, so a later count is of others alone.
    async fn close(self, daemon: &Daemon) {
        let ended = daemon.ended_connections().await;
        drop(self.gateway);
        daemon.await_ended_connections(ended + 1).await;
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
    is_expired: bool,
    /// Whether it stands in the other workspace.
    is_elsewhere: bool,
}

const APPROACH: &str = "Trigger: a cold kiln of the history\nRejected strategy: fire at once\nRejection reason: it cracks\nExpires at: ";

const HOUR_MS: u64 = 60 * 60 * 1000;

/// Twelve histories of fourteen acts, each in two workspaces of one store: a record of the workspace, one that alice or
/// bob keeps for herself or himself, an approach that expired an hour ago and one that does in an hour, a record of the
/// other workspace, a correction and a retirement of a record that stands. Every pair that a history gave is then read by
/// alice and by bob. The model is the list of the acts alone: a pair of a record that stands and that the reader may see
/// tells each record of her workspace that stands, that she may see and that has not expired, whose newest revision an act
/// behind the pair's gave, in the order of those acts; any other pair is `missing` and tells nothing. A Find of a word that
/// every record holds names exactly the records that the model lets a list name. It rejects a build that goes by the
/// record's first revision or its newest in place of the one asked for, and one that names a record of another person, of
/// another workspace, an expired or a retired one.
#[tokio::test]
async fn since_tells_what_a_model_of_its_history_tells() {
    let daemon = Daemon::start().await;
    let (mut drawn, mut read, mut named, mut superseded, mut expired) = (7_u64, 0, 0, 0, 0);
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
            let standing = records.iter_mut();
            let standing = standing.filter(|it| it.is_live && !it.is_expired && !it.is_elsewhere);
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
            let approach = |at: u64| ("REJECTED_APPROACH", format!("{APPROACH}{at}"));
            let (own, place, (category, text)) = match kind {
                1 => (Some("alice"), &workspace, ("DECISION", text)),
                2 => (Some("bob"), &workspace, ("DECISION", text)),
                3 => (None, &workspace, approach(wall_ms() - HOUR_MS)),
                4 => (None, &workspace, approach(wall_ms() + HOUR_MS)),
                5 => (None, &other, ("DECISION", text)),
                _ => (None, &workspace, ("DECISION", text)),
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
                is_expired: kind == 3,
                is_elsewhere: kind == 5,
            });
        }
        for reader in ["alice", "bob"] {
            let bound = Reader::asking(&daemon, &workspace, reader).await;
            let sees = |record: &Modelled| {
                let is_hers = record.own.is_none_or(|own| own == reader);
                record.is_live && !record.is_elsewhere && is_hers
            };
            let can_be_named = records.iter().filter(|it| sees(it) && !it.is_expired);
            let can_be_named: Vec<_> = can_be_named
                .map(|it| {
                    (
                        it.revisions.last().unwrap().1,
                        (it.key.clone(), it.head.revision),
                    )
                })
                .collect();
            let request = find_request(&bound.handle, "history", 32);
            let found = decoded(&find(&bound.gateway, &request).await);
            let found = found["results"].as_array().expect("results").iter();
            let mut found: Vec<_> = found
                .map(|it| {
                    (
                        it["key"].as_str().unwrap().to_owned(),
                        it["revision"].as_u64().unwrap(),
                    )
                })
                .collect();
            found.sort_unstable();
            let mut expected: Vec<_> = can_be_named.iter().map(|(_, pair)| pair.clone()).collect();
            expected.sort_unstable();
            assert_eq!(found, expected, "{history}, {reader}: what a Find names");
            for record in &records {
                for &(revision, act) in &record.revisions {
                    let answer = bound.read((&record.key, revision)).await;
                    read += 1;
                    if !sees(record) {
                        assert_eq!(answer, json!({"outcome": "missing"}), "{history}, {reader}");
                        continue;
                    }
                    let mut behind = can_be_named.clone();
                    behind.retain(|(at, _)| *at > act);
                    behind.sort_unstable();
                    let expected: Vec<_> = behind.into_iter().map(|(_, pair)| pair).collect();
                    named += expected.len();
                    expired += usize::from(record.is_expired);
                    let context = format!("{history}, {reader}, act {act}: {answer}");
                    assert_eq!(answer["revision"], record.head.revision, "{context}");
                    if revision < record.head.revision {
                        superseded += 1;
                        assert_eq!(answer["outcome"], "changed", "{context}");
                        assert_eq!(answer["key"], record.key, "{context}");
                    } else {
                        assert_eq!(answer["outcome"], "content", "{context}");
                    }
                    assert_eq!(pairs(&answer), Some(expected), "{context}");
                }
            }
            bound.close(&daemon).await;
        }
    }
    assert!(
        read > 150 && named > 300 && superseded > 15 && expired > 5,
        "{read}, {named}, {superseded}, {expired}"
    );
}

/// Seventy records that one commit wrote are told thirty-two at a time, in the order of their ids, and the last pair of
/// each list tells the next list, to an empty one. So no record of a commit is passed over where a list ends inside it. Of
/// two that are corrected behind the first list, the one that it named comes again at the end, under its key and its new
/// revision, and the one that no list named yet comes there alone. A build that goes on behind the commit of the last
/// pair, one that tells the newest first and one that goes by the order of the decisions' own ids leave records out.
#[tokio::test]
async fn the_last_pair_of_a_list_tells_the_next_one_to_the_end() {
    let daemon = Daemon::start().await;
    let root = Path::new(ALPHA_ROOT);
    let first = insert_decision("mem_first", "a note of the harbor", json!({}));
    daemon.commit(root, "first", vec![first]).await;
    let numbers = (0..70).map(|at| (at * 37) % 70);
    let inserts = numbers.map(|number| {
        let of_the_decision = json!({"decision_id": format!("dec-{}", 99 - number)});
        insert_decision(
            &format!("mem_{number:02}"),
            "a note of the harbor",
            of_the_decision,
        )
    });
    daemon.commit(root, "seventy", inserts.collect()).await;
    let reader = Reader::asking(&daemon, "ws-alpha", "p-1").await;
    let mut lists = vec![reader.since(("mem_first", 1)).await];
    let again = ["mem_05", "mem_50"].map(|id| {
        let successor =
            insert_decision(&format!("{id}_2"), "another", json!({"source_revision": 2}));
        json!({"op": "supersede_decision", "replaced_object_id": id, "spec": successor["spec"]})
    });
    daemon.commit(root, "again", again.to_vec()).await;
    while let Some((key, revision)) = lists.last().unwrap().last().cloned() {
        assert!(lists.len() < 9, "the lists have no end: {lists:?}");
        lists.push(reader.since((&key, revision)).await);
    }
    let lengths: Vec<usize> = lists.iter().map(Vec::len).collect();
    assert_eq!(lengths, [32, 32, 7, 0], "{lists:?}");
    let mut expected: Vec<_> = (0..70)
        .map(|number| (format!("mem_{number:02}"), 1))
        .collect();
    expected.remove(50);
    expected.extend(["mem_05", "mem_50"].map(|id| (id.to_owned(), 2)));
    assert_eq!(lists.concat(), expected);
}

/// A record that the store hides is not told, and one that it marks stale or disputed is: its Read says so by its label.
/// Two stores, of which one also took three that it hides, a record of another workspace, one that bob keeps for himself
/// and forty decisions of another domain between the same acts, with twenty notes ahead of these and twenty behind, answer
/// alike to the byte. So none of those is told, none takes a place among the thirty-two of a list or leaves a list
/// shorter, and no member says that one was left out. A build that ends at the first decisions which it may not name takes
/// that for the end.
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
        let twenty = |of: &str| {
            (0..20)
                .map(|at| insert(&format!("mem_{of}_{at:02}")))
                .collect()
        };
        daemon.commit(root, "ahead", twenty("ahead")).await;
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
        daemon.commit(root, "behind", twenty("behind")).await;
        for (id, event, word) in [
            ("mem_stale", "mark_stale", "stale"),
            ("mem_disputed", "mark_disputed", "disputed"),
        ] {
            daemon.commit(root, id, vec![insert(id)]).await;
            daemon.dispose(root, id, event, word).await;
        }
        let reader = Reader::asking(daemon, "ws-alpha", "p-1").await;
        let first = reader.since(("mem_first", 1)).await;
        assert_eq!(first.len(), 32, "{first:?}");
        let rest = reader.since(("mem_behind_11", 1)).await;
        assert_eq!(rest.len(), 10, "{rest:?}");
        let marked = [("mem_stale".to_owned(), 1), ("mem_disputed".to_owned(), 1)];
        assert_eq!(rest[8..], marked);
        for key in [
            "mem_first",
            "mem_behind_11",
            "mem_stale",
            "explicit_reject",
            "never-written",
        ] {
            let request = read_request(&reader.handle, key, 1);
            let answer = label::read(&reader.gateway, &request).await;
            answers.push((has_more, String::from_utf8(answer).unwrap()));
        }
    }
    let of = |has: bool| answers.iter().filter(move |it| it.0 == has).map(|it| &it.1);
    assert!(of(true).eq(of(false)), "{answers:?}");
}

/// A binding whose Bind did not list the word, one of version 1 or 2 that did and one that may not Find are told nothing,
/// and neither is an answer but `content` and `changed`. Nor does the tool mode tell it, whose listing says nothing of it to a model. An alias tells the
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
    let mut reads_alone = asking("ws-alpha", "p-1");
    reads_alone.operations.retain(|word| word != "find");
    for request in [unasked, earlier(1), earlier(2), reads_alone] {
        let reader = Reader::of(&daemon, &request).await;
        let answer = reader.read(("a-1", 1)).await;
        assert_eq!(
            (&answer["outcome"], pairs(&answer)),
            (&json!("content"), None),
            "{answer}"
        );
        reader.close(&daemon).await;
    }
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
}
