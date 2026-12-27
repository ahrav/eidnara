//! Capture and delivery on routes that name a principal: whose queue holds what a person types, whose sessions are
//! served it, and what a person's statement does to a row that others read.

use super::*;
use kernel::DecisionAttribution;
use memory_store::memory_capture::{
    CAPTURE_UNPREPARED_MAX_AGE_MS, CaptureEnqueue, CaptureSource, MAX_PENDING_CAPTURE_PER_PROJECT,
};

const RULE: &str = "Write my hand-off notes in French and address them to Alice.";

/// The routes of the rig: a channel, its session and the principal it names.
type Route = (u16, &'static str, Option<&'static str>);
const ALICE: Route = (31, "alice-1", Some("alice"));
const ALICE_LATER: Route = (32, "alice-2", Some("alice"));
const ALICE_LAST: Route = (33, "alice-3", Some("alice"));
const BOB: Route = (34, "bob-1", Some("bob"));
const BOB_LATER: Route = (35, "bob-2", Some("bob"));
const NOBODY: Route = (36, "plain-1", None);
const NOBODY_LATER: Route = (37, "plain-2", None);
const ROUTES: [Route; 7] = [
    ALICE,
    ALICE_LATER,
    ALICE_LAST,
    BOB,
    BOB_LATER,
    NOBODY,
    NOBODY_LATER,
];

struct Rig {
    handler: Handler,
    store: Arc<MemoryStore>,
    _dir: tempfile::TempDir,
    project: PathBuf,
}

impl Rig {
    async fn new() -> Self {
        let (handler, store, dir, project) = delivery_handler(capture_config()).await;
        let rig = Self {
            handler,
            store,
            _dir: dir,
            project,
        };
        for route in ROUTES {
            rig.open(route);
        }
        rig
    }

    fn open(&self, (channel, session, principal): Route) {
        let binding = SessionBinding {
            config: capture_config(),
            principal: principal.map(str::to_owned),
            ..binding_with_harness(self.project.to_str().unwrap(), "pi", session)
        };
        self.handler.bind_route(test_route(channel), binding);
    }

    /// The project as `route` reads it.
    fn reader(&self, (.., principal): Route) -> kernel_routes::ProjectBinding {
        kernel_routes::ProjectBinding::new(&self.project).read_by(principal)
    }

    async fn offer(&self, (channel, session, _): Route, id: &str, text: &str) -> Value {
        let message = json!({"id": id, "role": "user", "text": text});
        let request =
            json!({"method": "memory.capture", "session_id": session, "messages": [message]});
        let answer = self
            .handler
            .handle_memory_capture(test_route(channel), &request);
        body(answer.await)
    }

    async fn next(&self, (channel, session, _): Route) -> Value {
        let request = json!({"method": "memory.capture.next", "session_id": session});
        let answer = self
            .handler
            .handle_native_capture_next(test_route(channel), &request);
        body(answer.await)
    }

    fn status(&self, (channel, session, _): Route) -> Value {
        let request = json!({"method": "memory.capture.status", "session_id": session});
        let answer = self
            .handler
            .handle_memory_capture_status(test_route(channel), &request);
        body(answer)
    }

    /// Queues `text` on `route` and answers its work item with what `extract` makes of the listed memories.
    async fn state(
        &self,
        (channel, session, _): Route,
        (id, role, text): (&str, &str, &str),
        extract: impl Fn(&[Value]) -> Extracted,
    ) {
        let messages = [(id, role, text)];
        capture(&self.handler, channel, session, &messages, |_, existing| {
            vec![extract(existing)]
        })
        .await;
    }

    async fn block(&self, (channel, session, _): Route) -> Option<String> {
        project_memory_block(&serve(&self.handler, channel, session).await)
    }

    async fn page(&self, (channel, session, _): Route) -> Vec<(String, String)> {
        explicit_search(&self.handler, (channel, session), &self.project).await
    }

    /// Lets each queued source be issued again at once.
    fn end_backoff(&self) {
        let sql = "UPDATE memory_capture_jobs SET retry_at_ms=0";
        self.store.execute_tag_sql_for_test(sql).unwrap();
    }

    /// Of each live row that capture wrote with `text` in it: its domain, its scope and what it says of its writer
    /// and of whom it applies to, by their order in the store's own list of objects.
    fn rows_of(&self, text: &str) -> Vec<(String, String, DecisionAttribution)> {
        let kernel = self.handler.kernel.kernel_store().unwrap();
        let tip = kernel.tip().unwrap();
        let live = kernel.known_as_of(tip).unwrap().objects.into_iter();
        live.filter_map(|object| {
            let id = [object.object_id];
            let decision = kernel
                .decisions_for_objects_as_of(&id, tip)
                .unwrap()
                .pop()?;
            let mut said = kernel.decision_attributions_as_of(&id, tip).unwrap();
            decision.payload.summary.contains(text).then(|| {
                let scope = decision.scope_id.unwrap();
                (object.domain_id, scope, said.pop().unwrap().1)
            })
        })
        .collect()
    }
}

/// The attribution of each row that capture writes from what `name` typed.
fn by(name: &str) -> DecisionAttribution {
    let name = Some(name.to_owned());
    DecisionAttribution {
        author: name.clone(),
        applies_to: name,
    }
}

/// RM1. No route but alice's is offered what she typed, counts it, leases it or is sent a word of it, her later
/// session can extract it, and what the extraction stores is delivered to her sessions alone. Each queue has its own
/// batch out at the same time. A key that left the principal out, a write under the workspace's scope and a delivery
/// by the project alone each fail here.
#[tokio::test]
async fn a_persons_statement_is_leased_by_and_delivered_to_that_persons_routes_alone() {
    let rig = Rig::new().await;
    assert_eq!(rig.offer(ALICE, "m1", RULE).await["state"], "accepted");
    let empty = json!({"state": "ready", "pending": 0, "failed": 0, "completed": 0});
    for other in [BOB, NOBODY] {
        assert_eq!(rig.next(other).await, empty, "{other:?}");
        assert_eq!(rig.status(other)["pending"], 0, "{other:?}");
    }
    assert_eq!(rig.status(ALICE_LATER)["pending"], 1);

    for (route, text) in [(BOB, PNPM), (NOBODY, THURSDAY)] {
        assert_eq!(rig.offer(route, "m1", text).await["state"], "accepted");
    }
    let mut held = Vec::new();
    for (route, text) in [(BOB, PNPM), (ALICE_LATER, RULE), (NOBODY_LATER, THURSDAY)] {
        let work = rig.next(route).await;
        assert_eq!(work["state"], "work", "{route:?}: {work}");
        let sent = work.to_string();
        for typed in [RULE, PNPM, THURSDAY] {
            assert_eq!(sent.contains(typed), typed == text, "{route:?}: {sent}");
        }
        held.push((route, text, work));
    }
    for ((channel, session, _), text, work) in held {
        let memory = json!({
            "category": "PROJECT_RULES", "content": "A fact.", "quote": text, "speaker": "user",
        });
        let decisions = json!([{"message_id": "source_1", "memories": [memory]}]);
        let output = json!({"version": 1, "decisions": decisions}).to_string();
        submit_capture(&rig.handler, channel, session, &work, output).await;
    }

    let block = rig.block(ALICE_LATER).await.expect("her later session");
    assert!(block.contains(&stated(RULE)), "{block}");
    let own = rig.block(ALICE).await.expect("what names nobody");
    assert!(!own.contains(RULE), "it stands in the conversation: {own}");
    for other in [BOB, BOB_LATER, NOBODY_LATER] {
        let block = rig.block(other).await.expect("what names nobody");
        assert!(block.contains(&stated(THURSDAY)), "{other:?}: {block}");
        assert!(!block.contains(RULE), "{other:?}: {block}");
        assert_eq!(
            block.contains(PNPM),
            other == BOB_LATER,
            "{other:?}: {block}"
        );
    }

    // The memory and the statement record that approves it, each under the person's scope.
    let laid = |scope: String, said: DecisionAttribution| {
        ["memory", "user-statements"].map(|domain| (domain.to_owned(), scope.clone(), said.clone()))
    };
    let mut hers = rig.rows_of(RULE);
    hers.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(hers, laid(rig.reader(ALICE).reader_id(), by("alice")));
    let mut unnamed = rig.rows_of(THURSDAY);
    unnamed.sort_by(|a, b| a.0.cmp(&b.0));
    let scope = rig.reader(NOBODY).scope_id();
    assert_eq!(unnamed, laid(scope, DecisionAttribution::default()));
}

/// The page that the search tool reads for a question of more than 16 words serves a named statement on a route of its
/// name alone. The ranked search behind a shorter question is held by
/// `the_ranked_search_returns_no_record_of_one_principal` in `tests/principal_records.rs`.
#[tokio::test]
async fn the_page_behind_a_long_question_serves_a_named_statement_on_its_names_routes_alone() {
    let rig = Rig::new().await;
    rig.state(ALICE, ("m1", "user", RULE), |_| fact(RULE)).await;
    let hers = [(stated(RULE), "visible".to_owned())];
    for route in [ALICE, ALICE_LATER] {
        assert_eq!(rig.page(route).await, hers, "{route:?}");
    }
    for route in [BOB, NOBODY] {
        assert_eq!(rig.page(route).await, [], "{route:?}");
    }
}

/// What rewrites a person's statement stands where the statement stood: a contest by an assistant's report, and then
/// her own correction. Nobody else is served any of it at any point.
#[tokio::test]
async fn each_rewrite_of_a_persons_statement_stands_under_that_persons_scope() {
    const REPORT: &str = "The release workflow cuts branches from main every Tuesday.";
    let rig = Rig::new().await;
    let stands_with_her = |text: &str| {
        let rows = rig.rows_of(text);
        assert!(!rows.is_empty(), "{text}");
        for (domain, scope, said) in rows {
            assert_eq!(scope, rig.reader(ALICE).reader_id(), "{text} in {domain}");
            assert_eq!(said, by("alice"), "{text} in {domain}");
        }
    };
    rig.state(ALICE, ("m1", "user", THURSDAY), |_| {
        classed(THURSDAY, "lasting")
    })
    .await;
    stands_with_her(THURSDAY);

    rig.state(ALICE_LATER, ("m2", "assistant", REPORT), |existing| {
        let contests = ids_containing(existing, "Thursday");
        assert_eq!(contests.len(), 1, "{existing:?}");
        Extracted {
            contests,
            speaker: Voice::Absent,
            ..fact(REPORT)
        }
    })
    .await;
    let block = rig.block(ALICE_LAST).await.expect("her statement");
    assert!(block.contains("contested"), "{block}");
    stands_with_her(THURSDAY);
    stands_with_her(REPORT);

    rig.state(ALICE_LATER, ("m3", "user", TUESDAY), |existing| {
        let target = existing.iter().find(|row| row["user_statement"] == true);
        replacing(TUESDAY, target.unwrap()["id"].as_str().unwrap())
    })
    .await;
    let block = rig.block(ALICE_LAST).await.expect("her correction");
    assert!(block.contains(&stated(TUESDAY)), "{block}");
    assert!(!block.contains(&stated(THURSDAY)), "{block}");
    stands_with_her(TUESDAY);
    for other in [BOB, NOBODY] {
        assert_eq!(rig.block(other).await, None, "{other:?}");
        assert_eq!(rig.page(other).await, [], "{other:?}");
    }
}

/// A statement of the workspace is listed to a named person's extractor as one that she cannot replace, and nothing she
/// or her assistant says changes a byte of the workspace's rows or of what others are served: neither a repeat, nor a
/// correction that would replace one statement and retire another, nor a contest. Her correction stands under her
/// scope, is served to her beside theirs, and no source of hers is refused.
#[tokio::test]
async fn a_persons_correction_stands_beside_the_workspaces_statement_and_changes_it_for_nobody() {
    let rig = Rig::new().await;
    const AGAIN: &str = "Release branches are cut from main every Thursday morning.";
    for (id, text) in [("m1", THURSDAY), ("m2", AGAIN)] {
        rig.state(NOBODY, (id, "user", text), |_| classed(text, "lasting"))
            .await;
    }
    let served = async || {
        let kernel = rig.handler.kernel.kernel_store().unwrap();
        let tip = kernel.tip().unwrap();
        let objects = kernel.known_as_of(tip).unwrap().objects;
        let ids: Vec<String> = objects.into_iter().map(|row| row.object_id).collect();
        let mut rows = kernel.decisions_for_objects_as_of(&ids, tip).unwrap();
        rows.retain(|row| row.scope_id == Some(rig.reader(NOBODY).scope_id()));
        let mut rows: Vec<String> = rows.iter().map(|row| format!("{row:?}")).collect();
        rows.sort();
        let (bobs, plain) = (rig.block(BOB).await, rig.block(NOBODY_LATER).await);
        let blocks = (bobs.expect("a block"), plain.expect("a block"));
        (rows, blocks, rig.page(BOB).await)
    };
    let before = served().await;

    rig.state(ALICE, ("m1", "user", THURSDAY), |_| {
        classed(THURSDAY, "lasting")
    })
    .await;
    assert_eq!(rig.page(ALICE).await, before.2, "a repeat is stored once");

    rig.state(ALICE, ("m2", "user", TUESDAY), |existing| {
        assert_eq!(existing.len(), 2, "{existing:?}");
        for listed in existing {
            let word = (&listed["user_statement"], &listed["can_replace"]);
            assert_eq!(word, (&json!(true), &json!(false)));
        }
        Extracted {
            replaces: ids_containing(existing, "Thursday"),
            ..classed(TUESDAY, "lasting")
        }
    })
    .await;
    const REPORT: &str = "The release workflow cuts branches from main on Wednesday.";
    rig.state(ALICE, ("m3", "assistant", REPORT), |existing| Extracted {
        contests: ids_containing(existing, "every Thursday"),
        speaker: Voice::Absent,
        ..fact(REPORT)
    })
    .await;

    let block = rig.block(ALICE_LATER).await.expect("both statements");
    assert!(block.contains(&stated(TUESDAY)), "{block}");
    for kept in [THURSDAY, AGAIN] {
        assert!(block.contains(&stated(kept)), "{block}");
    }
    assert!(!block.contains("contested"), "{block}");
    assert_eq!(served().await, before);
    for (_, scope, said) in rig.rows_of(TUESDAY) {
        assert_eq!((scope, said), (rig.reader(ALICE).reader_id(), by("alice")));
    }
    let status = rig.status(ALICE);
    assert_eq!(
        (&status["pending"], &status["failed"]),
        (&json!(0), &json!(0))
    );
}

/// A session belongs to the queue that first took a source of it: under another name, or under none, it is told
/// `project_mismatch`, and nothing of what it offers is stored.
#[tokio::test]
async fn a_session_with_a_retained_source_under_another_name_or_none_is_a_mismatch() {
    let rig = Rig::new().await;
    let mismatch = json!({"state": "project_mismatch", "accepted": []});
    for (first, others) in [
        (ALICE, [Some("bob"), None]),
        (NOBODY, [Some("alice"), Some("bob")]),
    ] {
        assert_eq!(rig.offer(first, "m1", RULE).await["state"], "accepted");
        for (at, principal) in others.into_iter().enumerate() {
            let resumed = (41 + at as u16, first.1, principal);
            rig.open(resumed);
            assert_eq!(
                rig.offer(resumed, "m2", PNPM).await,
                mismatch,
                "{resumed:?}"
            );
        }
        assert_eq!(rig.offer(first, "m2", PNPM).await["state"], "accepted");
    }
    assert_eq!(rig.status(BOB)["pending"], 0);
}

/// The lease of a route that is gone waits for a claim of its own queue. A claim of another name's queue, or of the one
/// that names nobody, gets none of it.
#[tokio::test]
async fn a_gone_routes_lease_is_taken_by_a_claim_of_its_own_queue_alone() {
    let rig = Rig::new().await;
    assert_eq!(rig.offer(ALICE, "m1", RULE).await["state"], "accepted");
    let left = rig.next(ALICE).await;
    assert_eq!(left["state"], "work", "{left}");
    rig.end_backoff();
    rig.handler.unbind_route(test_route(ALICE.0));
    for other in [BOB, NOBODY] {
        assert_eq!(rig.next(other).await["state"], "ready", "{other:?}");
    }
    let taken = rig.next(ALICE_LATER).await;
    assert_eq!(taken["state"], "work", "{taken}");
    assert_ne!(taken["lease"], left["lease"]);
}

/// The bound of 1,024 pending sources counts each queue of a project apart.
#[tokio::test]
async fn a_full_queue_refuses_its_own_routes_and_no_other_queue_of_the_project() {
    let rig = Rig::new().await;
    let project = rig.reader(ALICE).reader_key();
    for index in 0..MAX_PENDING_CAPTURE_PER_PROJECT {
        let source = CaptureSource {
            project: &project,
            harness: "pi",
            session_id: ALICE.1,
            message_id: &format!("m{index}"),
            role: "user",
            text: RULE,
        };
        let taken = rig.store.enqueue_memory_capture(source, now_ms()).unwrap();
        assert!(matches!(taken, CaptureEnqueue::Accepted { .. }));
    }
    let full = json!({"state": "queue_full", "accepted": []});
    assert_eq!(rig.offer(ALICE_LATER, "m1", PNPM).await, full);
    for other in [BOB, NOBODY] {
        let taken = rig.offer(other, "m1", PNPM).await;
        assert_eq!(taken["state"], "accepted", "{other:?}: {taken}");
    }
}

/// With no route of its queue, a source that no model has read expires, though another queue's enqueue brings the prune.
/// One with a frozen plan stays, and no other queue's claim publishes it. The deletion of its session removes it, on a
/// route that names nobody.
#[tokio::test]
async fn a_queue_that_no_route_opens_keeps_its_frozen_plans_until_their_session_is_deleted() {
    let rig = Rig::new().await;
    for (id, text) in [("m1", RULE), ("m2", PNPM)] {
        assert_eq!(rig.offer(ALICE, id, text).await["state"], "accepted");
    }
    for (channel, ..) in [ALICE, ALICE_LATER, ALICE_LAST] {
        rig.handler.unbind_route(test_route(channel));
    }
    let project = rig.reader(ALICE).reader_key();
    let jobs = rig.store.pending_memory_captures(&project, "pi", now_ms());
    let frozen = jobs.unwrap().remove(0);
    assert_eq!(frozen.text, RULE);
    let due = now_ms() + 1_000;
    assert!(
        rig.store
            .begin_memory_capture_attempt(frozen.row(), due)
            .unwrap()
    );
    let plan = json!({"version": 1, "model": "test/model", "memories": []}).to_string();
    let kept = rig.store.prepare_memory_capture(frozen.row(), &plan);
    assert!(kept.unwrap().is_some());

    let bobs = rig.reader(BOB).reader_key();
    let late = now_ms() + CAPTURE_UNPREPARED_MAX_AGE_MS;
    // The first of the two only sets the reading that the second one's prune counts from.
    for (id, hours) in [("m1", 1), ("m2", 2)] {
        let source = CaptureSource {
            project: &bobs,
            harness: "pi",
            session_id: BOB.1,
            message_id: id,
            role: "user",
            text: PNPM,
        };
        let at = late + hours * 60 * 60 * 1_000;
        rig.store.enqueue_memory_capture(source, at).unwrap();
    }
    let status = rig.store.memory_capture_status(&project).unwrap();
    let counts = (status.pending, status.prepared, status.failed);
    assert_eq!(counts, (1, 1, 1), "{status:?}");
    for other in [BOB, NOBODY] {
        rig.next(other).await;
    }
    let status = rig.store.memory_capture_status(&project).unwrap();
    assert_eq!((status.pending, status.completed), (1, 0), "{status:?}");

    let deleting = (43, ALICE.1, None);
    rig.open(deleting);
    let request = json!({"method": "session.delete", "session_id": ALICE.1});
    let core = &rig.handler.core;
    let deleted = core
        .handle_session_delete_value(test_route(deleting.0), &request)
        .await;
    assert_eq!(body(deleted)["ok"], true);
    let status = rig.store.memory_capture_status(&project).unwrap();
    assert_eq!((status.pending, status.failed), (0, 0), "{status:?}");
}

/// `docs/host-wire-protocol.md` gives a capture work item 90 seconds.
#[tokio::test]
async fn a_capture_work_item_has_the_wire_documents_90_seconds() {
    let rig = Rig::new().await;
    assert_eq!(rig.offer(NOBODY, "m1", RULE).await["state"], "accepted");
    let work = rig.next(NOBODY).await;
    assert_eq!(work["max_duration_ms"], 90_000, "{work}");
}
