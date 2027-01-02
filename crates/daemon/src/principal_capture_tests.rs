//! Capture and delivery on routes that name a principal: whose queue holds what a person types, whose sessions are
//! served it, and what a person's statement does to a row that others read.

use super::*;
use kernel::DecisionAttribution;
use memory_store::memory_capture::{
    BesideFragment, CAPTURE_UNASKED_MAX_AGE_MS, CaptureEnqueue, CaptureSource,
};

const RULE: &str = "Write my hand-off notes in French and address them to Alice.";
const HOUR_MS: i64 = 3_600_000;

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

/// The binding of `route` in the folder `root`.
fn binding_at(root: &Path, (_, session, principal): Route, config: DaemonConfig) -> SessionBinding {
    SessionBinding {
        config,
        principal: principal.map(str::to_owned),
        ..binding_with_harness(root.to_str().unwrap(), "pi", session)
    }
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

    /// The rig behind a restart of the daemon: a second handler over the same stores, with no route open.
    async fn restarted(self) -> Self {
        (self.handler.kernel).mark_unavailable(kernel_routes::UnavailableKind::Store);
        let factory = TestProducerFactory {
            state: Arc::default(),
        };
        let handler =
            Handler::with_producer_factory_and_config(Arc::new(factory), capture_config());
        handler.install_store_for_test(Arc::clone(&self.store));
        handler.kernel.set_expected(true);
        let root = self._dir.path().join("kernel");
        let cancel = handler.cancel.clone();
        (handler.kernel)
            .open(root, StoreOpenPolicy::default(), cancel)
            .await;
        assert_eq!(handler.kernel.state(), kernel_routes::KernelState::Ready);
        self.store.restart_memory_capture_for_test();
        Self { handler, ..self }
    }

    fn open(&self, route: Route) {
        self.open_reading(route, false);
    }

    /// Opens `route` with the reading of statements on or off.
    fn open_reading(&self, route: Route, enabled: bool) {
        let config = DaemonConfig {
            statement_reading: crate::config::StatementReadingConfig {
                enabled,
                ..Default::default()
            },
            ..capture_config()
        };
        self.open_with(route, config);
    }

    fn open_with(&self, route: Route, config: DaemonConfig) {
        let binding = binding_at(&self.project, route, config);
        self.handler.bind_route(test_route(route.0), binding);
    }

    /// The project as `route` reads it.
    fn reader(&self, (.., principal): Route) -> kernel_routes::ProjectBinding {
        kernel_routes::ProjectBinding::new(&self.project).read_by(principal)
    }

    async fn offer(&self, route: Route, id: &str, text: &str) -> Value {
        self.offer_all(route, &[(id, "user", text)]).await
    }

    /// Offers `messages`, each an id, a role and a text, in one request.
    async fn offer_all(
        &self,
        (channel, session, _): Route,
        messages: &[(&str, &str, &str)],
    ) -> Value {
        let messages: Vec<Value> = (messages.iter())
            .map(|(id, role, text)| json!({"id": id, "role": role, "text": text}))
            .collect();
        let request =
            json!({"method": "memory.capture", "session_id": session, "messages": messages});
        let answer = self
            .handler
            .handle_memory_capture(test_route(channel), &request);
        body(answer.await)
    }

    /// [`Self::offer_all`] with what the harness says of when the conversation `began`.
    async fn offer_begun(
        &self,
        (channel, session, _): Route,
        began: &Value,
        messages: &[(&str, &str, &str)],
    ) -> PreparedOutcome {
        let messages: Vec<Value> = (messages.iter())
            .map(|(id, role, text)| json!({"id": id, "role": role, "text": text}))
            .collect();
        let request = json!({
            "method": "memory.capture", "session_id": session, "began": began, "messages": messages,
        });
        self.handler
            .handle_memory_capture(test_route(channel), &request)
            .await
    }

    async fn next(&self, (channel, session, _): Route) -> Value {
        let request = json!({"method": "memory.capture.next", "session_id": session});
        let answer = self
            .handler
            .handle_native_capture_next(test_route(channel), &request);
        body(answer.await)
    }

    /// Queues a message of `route` as one that was offered at `at_ms`.
    fn offered_at(&self, route: Route, id: &str, at_ms: i64) {
        self.queued_at(&self.reader(route).reader_key(), route.1, id, at_ms);
    }

    fn queued_at(&self, project: &str, session_id: &str, message_id: &str, at_ms: i64) {
        let source = CaptureSource {
            project,
            harness: "pi",
            session_id,
            message_id,
            role: "user",
            text: RULE,
        };
        self.queue(source, at_ms);
    }

    fn queue(&self, source: CaptureSource, at_ms: i64) {
        let taken = self.store.enqueue_memory_capture(source, at_ms).unwrap();
        assert!(matches!(taken, CaptureEnqueue::Accepted { .. }));
    }

    /// What `column` holds in the row of the message `id` that `route` queued.
    fn stored<T: rusqlite::types::FromSql>(&self, route: Route, id: &str, column: &str) -> T {
        let sql = format!(
            "SELECT {column} FROM memory_capture_jobs WHERE project=?1 AND session_id=?2 AND message_id=?3"
        );
        let row = (self.reader(route).reader_key(), route.1, id);
        let read =
            (self.store).with_conn_for_test(|conn| conn.query_row(&sql, row, |row| row.get(0)));
        read.unwrap()
    }

    /// `memory.capture.drop` on `route`: a count, or a drop that sends back the `through` of one.
    async fn drops(
        &self,
        (channel, session, _): Route,
        (all, preview): (bool, bool),
        through: Option<&Value>,
    ) -> Value {
        let mut request = json!({"method": "memory.capture.drop", "session_id": session, "all": all, "preview": preview});
        if let Some(through) = through {
            request["through"] = through.clone();
        }
        let answer = self
            .handler
            .handle_memory_capture_drop(test_route(channel), &request);
        body(answer.await)
    }

    fn status(&self, (channel, session, _): Route) -> Value {
        let request = json!({"method": "memory.capture.status", "session_id": session});
        let answer = self
            .handler
            .handle_memory_capture_status(test_route(channel), &request);
        body(answer)
    }

    async fn session_status(&self, (channel, session, _): Route) -> Value {
        let request = json!({"method": "session.status", "session_id": session});
        let answer = self
            .handler
            .handle_session_status_value(test_route(channel), &request);
        body(answer.await)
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

    /// Writes `text` as the agent does with the memory tool on `route`: `mem-agent`, a memory of the workspace.
    async fn note(&self, route: Route, text: &str) {
        self.note_kept(route, text, false).await;
    }

    /// The same note, kept for the person of `route` alone where `own` is set.
    async fn note_kept(&self, (channel, session, _): Route, text: &str, own: bool) {
        let mut note = json!({"op": "insert_decision", "spec": {
            "decision_id": "dec-agent", "object_id": "mem-agent", "domain_id": "memory",
            "decision_kind": "PROJECT_RULES", "payload": {"summary": text, "rationale": ""},
            "source_id": "eidnara_memory", "source_revision": 1,
        }});
        if own {
            note["spec"]["principal_only"] = json!(true);
        }
        let commit = kernel_route_fixtures::commit_request;
        let request = commit(&self.project, session, "note", vec![note], Vec::new());
        let route = test_route(channel);
        let written = body(self.handler.dispatch_value_for_test(route, request).await);
        assert_eq!(written["state"]["kind"], "available", "{written}");
    }

    /// Rejects the one live memory that holds `text`, as its user does on `route`.
    async fn reject(&self, (channel, session, _): Route, text: &str) {
        let kernel = self.handler.kernel.kernel_store().unwrap();
        let tip = kernel.tip().unwrap();
        let mut ids: Vec<String> = Vec::new();
        for object in kernel.known_as_of(tip).unwrap().objects {
            let id = [object.object_id];
            let held = kernel.decisions_for_objects_as_of(&id, tip).unwrap();
            let holds = |row: &kernel::DecisionRow| row.payload.summary.contains(text);
            if object.domain_id == "memory" && held.first().is_some_and(holds) {
                ids.extend(id);
            }
        }
        assert_eq!(ids.len(), 1, "{ids:?}");
        let operations = vec![disposition_of(&ids[0], "explicit_reject")];
        let commit = kernel_route_fixtures::commit_request;
        let mut request = commit(&self.project, session, "reject", operations, Vec::new());
        request["source_kind"] = json!("user");
        let route = test_route(channel);
        let answer = body(self.handler.dispatch_value_for_test(route, request).await);
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }

    /// The rationale of each live decision of the store.
    fn rationales(&self) -> Vec<String> {
        let kernel = self.handler.kernel.kernel_store().unwrap();
        let tip = kernel.tip().unwrap();
        let ids = kernel.known_as_of(tip).unwrap().objects.into_iter();
        let ids: Vec<_> = ids.map(|object| object.object_id).collect();
        let rows = kernel.decisions_for_objects_as_of(&ids, tip).unwrap();
        rows.into_iter().map(|row| row.payload.rationale).collect()
    }

    /// Every column of the rows that hold the memory `id`, of its events, and of the admissions of it and of its lineage.
    fn bytes_of(&self, id: &str) -> Vec<String> {
        let kernel = self.handler.kernel.kernel_store().unwrap();
        let db = rusqlite::Connection::open(kernel.db_path_for_test()).unwrap();
        let mut held = Vec::new();
        for of_it in [
            "object_registry WHERE object_id=?1",
            "decisions WHERE object_id=?1",
            "decision_events WHERE decision_id IN (SELECT decision_id FROM decisions WHERE object_id=?1)",
            "admission_decisions WHERE subject_object_id=?1",
            "admission_decisions WHERE subject_object_id IS NULL AND (source_kind, source_id) IN
                (SELECT source_kind, source_id FROM object_registry WHERE object_id=?1)",
        ] {
            let sql = format!("SELECT * FROM {of_it} ORDER BY 1, 2");
            let mut rows = db.prepare(&sql).unwrap();
            let columns = rows.column_count();
            let mut rows = rows.query([id]).unwrap();
            while let Some(row) = rows.next().unwrap() {
                held.extend((0..columns).map(|at| format!("{:?}", row.get_ref(at).unwrap())));
            }
        }
        held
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
            decision.payload.summary.contains(text).then(|| {
                let scope = decision.scope_id.unwrap();
                (object.domain_id, scope, decision.attribution)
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

/// The id of the listed statement of `text` that the reading person may not change.
fn theirs(existing: &[Value], text: &str) -> String {
    let row = existing
        .iter()
        .find(|row| row["can_replace"] == false && row["content"] == stated(text));
    row.expect("the workspace's row")["id"]
        .as_str()
        .unwrap()
        .to_owned()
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
    // A lease is its queue's: a route of the same session under another name, or under none, submits it in vain.
    let (_, session, _) = ALICE_LATER;
    for (at, principal) in [Some("bob"), None].into_iter().enumerate() {
        let other = (44 + at as u16, session, principal);
        rig.open(other);
        let (lease, model) = (&held[1].2["lease"], &held[1].2["model"]);
        let output = json!({"version": 1, "decisions": []}).to_string();
        let submission = json!({"method": "memory.capture.submit", "session_id": session, "lease": lease, "model": model, "output": output});
        let answer = (rig.handler).handle_native_capture_submit(test_route(other.0), &submission);
        assert_eq!(body(answer.await)["state"], "stale", "{other:?}");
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

    // What a later extraction is offered: the workspace's statement on each route, and her rule on hers alone.
    const LATER: &str = "Keep the hand-off notes of this repository short.";
    for (route, lists_hers) in [(ALICE, true), (BOB, false), (NOBODY, false)] {
        assert_eq!(rig.offer(route, "m2", LATER).await["state"], "accepted");
        let sent = rig.next(route).await.to_string();
        assert!(sent.contains(&stated(THURSDAY)), "{route:?}: {sent}");
        assert_eq!(sent.contains(RULE), lists_hers, "{route:?}: {sent}");
    }
}

/// In a person's block each line of a record that is kept for that person alone says so, and no line of the project's,
/// one that names the same person as its author among them. The block of another named person and of a route that names
/// nobody holds the project's lines alone, and no mark.
#[tokio::test]
async fn a_block_marks_the_lines_that_are_kept_for_its_own_reader_and_no_others() {
    const NOTE: &str = "The docs site is built with Hugo.";
    let rig = Rig::new().await;
    rig.state(NOBODY, ("m1", "user", PNPM), |_| classed(PNPM, "lasting"))
        .await;
    // A record of the project that alice wrote.
    let kernel = rig.handler.kernel.kernel_store().unwrap();
    let scope = rig.reader(NOBODY).scope_id();
    let written = kernel.commit(kernel_route_fixtures::intent("note"), |envelope| {
        let spec = kernel_route_fixtures::memory_decision_spec;
        let note = spec("mem_note", &scope, "PROJECT_RULES", NOTE);
        let author = Some("alice".to_owned());
        let applies_to = None;
        envelope.insert_attributed_decision(note, DecisionAttribution { author, applies_to })?;
        kernel_route_fixtures::verify_decision(envelope, "mem_note")?;
        Ok(String::new())
    });
    written.unwrap();
    for (id, text) in [("m1", RULE), ("m2", THURSDAY), ("m3", TUESDAY)] {
        rig.state(ALICE, (id, "user", text), |_| classed(text, "lasting"))
            .await;
    }

    // The text of each line of a memory, behind its id.
    let texts = |block: &str| {
        let lines = block.lines().filter(|line| line.starts_with("mem"));
        let mut texts: Vec<String> = lines
            .map(|line| line.split_once(": ").unwrap().1.to_owned())
            .collect();
        texts.sort();
        texts
    };
    let shared = [NOTE.to_owned(), stated(PNPM)];
    let own =
        [RULE, THURSDAY, TUESDAY].map(|text| format!("(for this user alone) {}", stated(text)));
    let mut both = [&own[..], &shared].concat();
    both.sort();
    let hers = rig.block(ALICE_LATER).await.expect("a block");
    assert_eq!(texts(&hers), both);
    for other in [BOB, NOBODY_LATER] {
        let block = rig.block(other).await.expect("a block");
        assert_eq!(texts(&block), shared, "{other:?}");
        assert!(!block.contains("for this user alone"), "{other:?}: {block}");
    }
}

/// Work in progress that is kept for one person and contested: the mark stands behind the handle, the id or the number, and
/// the words that say whom the line is for stand at the head of the text. An excerpt that would mask the text is left out,
/// and the text stands whole.
#[tokio::test]
async fn contested_work_of_one_person_has_its_mark_ahead_of_whom_it_is_for() {
    const WORK: &str = "I am moving \"main\" to the new parser.";
    for (report, quote) in [
        ("The parser is in place.", ": \"The parser is in place.\""),
        ("The parser reads API_KEY=", ""),
    ] {
        for memory_numbered_block in [false, true] {
            let rig = Rig::new().await;
            let config = DaemonConfig {
                memory_numbered_block,
                ..capture_config()
            };
            rig.open_with(ALICE_LATER, config);
            let reader = rig.reader(ALICE);
            let kernel = rig.handler.kernel.kernel_store().unwrap();
            let intent = kernel_route_fixtures::intent("work");
            let written = kernel.commit(intent, |envelope| {
                kernel_route_fixtures::ensure_domain(envelope, "memory")?;
                let (mut ready, mut domains, mut refusal) = (false, HashSet::new(), None);
                kernel_routes::commit::ensure_scope(
                    envelope,
                    &reader,
                    &mut ready,
                    &mut domains,
                    &mut refusal,
                )?;
                let spec = kernel_route_fixtures::memory_decision_spec;
                let scope = reader.scope_id();
                envelope.insert_decision(spec("mem-report", &scope, "PROJECT_RULES", report))?;
                let classes = (
                    kernel::SourceClass::TrustedLocalCode,
                    kernel::TaintClass::CurrentCode,
                );
                let labeled = kernel::EventKind::Other;
                let labeled =
                    kernel_route_fixtures::admission("mem-report", labeled, None, classes);
                envelope.record_admission(labeled)?;
                let mut work = pi_native_serving_tests::statement(&scope, "mem-work", 1);
                work.payload.summary = stated(WORK);
                work.payload.rationale = json!({
                    "session": "alice-1",
                    "lifetime": "current_work",
                    "contested_by": { "memory": "mem-report", "stated_seq": 1 },
                })
                .to_string();
                envelope.insert_attributed_decision(work, by("alice"))?;
                let lineage = ("assistant", memory_capture::CAPTURE_SOURCE_ID, 1);
                pi_native_serving_tests::verify_on(envelope, "mem-work", lineage)?;
                Ok(String::new())
            });
            written.unwrap();
            let day = |seq: i64| commit_day(&rig.handler, seq);
            let (stated_day, contested_day) = (day(1), day(kernel.tip().unwrap()));
            let block = rig.block(ALICE_LATER).await.expect("a block");
            let handle = if memory_numbered_block {
                "1"
            } else {
                "mem-work"
            };
            let work = block_element(&block, "CURRENT_WORK").expect("the section");
            assert_eq!(
                work.lines().skip(1).collect::<Vec<_>>(),
                [format!(
                    "{handle} (stated {stated_day}; contested {contested_day} by mem-report{quote}): (for this user alone) {}",
                    stated(WORK)
                )],
                "{block}"
            );
        }
    }
}

/// A person's own statements and the project's stand in one order, the newest first: with room for one of two, her block
/// holds the one that was stated last, whosever it is.
#[tokio::test]
async fn a_block_with_room_for_one_statement_holds_the_newer_one_of_hers_and_of_the_project() {
    // The element that tells of further statements takes its room beside the one that stays. Each text alone, with no
    // id, costs more than the room the trim sets aside for that element, so the older line frees that room whatever
    // its id costs.
    const SHARED: &str = "Run the migration check before every schema change, because the staging database is rebuilt from the migration files every night and a change without one is gone by the next morning, and whoever finds a table missing then loses half a day asking in the channel who dropped it before anybody looks at the nightly job.";
    const HERS: &str = "Write each summary of a change for me as three short sentences in plain words, because I read them on a small screen between two meetings and lose the thread of a longer text, and put the one thing that I have to decide into the first sentence, where I see it even on a day when I read nothing else.";
    let estimate = crate::token_cache::cached_estimate_tokens;
    let also = memory_render::also_in_memory_rows(true, true);
    let element =
        crate::m0_compose::section_cost(&also, memory_render::ALSO_IN_MEMORY_SECTION, estimate);
    for text in [SHARED, HERS] {
        let cost = estimate(text) as u64;
        assert!(
            cost > element,
            "the text left out makes room for the element: {cost} against {element}: {text}"
        );
    }
    for hers_last in [false, true] {
        let rig = Rig::new().await;
        let mut stated = [(NOBODY, SHARED), (ALICE, HERS)];
        if !hers_last {
            stated.reverse();
        }
        for (route, text) in stated {
            rig.state(route, ("m1", "user", text), |_| classed(text, "lasting"))
                .await;
        }
        let whole = canonical_memory::read_project_memory(
            &rig.handler.kernel,
            &rig.reader(ALICE),
            "reader",
            f64::MAX,
        );
        assert_eq!(whole.rows().len(), 2);
        let block = memory_render::render_delivered_memory_block(whole.rows());
        let config = DaemonConfig {
            memory_budget_tokens: estimate(&block) as f64 - 1.0,
            ..capture_config()
        };
        rig.open_with(ALICE_LATER, config);
        let block = rig.block(ALICE_LATER).await.expect("room for one");
        let [older, newer] = stated.map(|(_, text)| text);
        assert!(block.contains(newer), "{hers_last}: {block}");
        assert!(!block.contains(older), "{hers_last}: {block}");
    }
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
    // Her repeat of a statement of theirs is hers as well, and is stored once.
    for (id, linked) in [("m4", false), ("m5", true)] {
        rig.state(ALICE, (id, "user", THURSDAY), |existing| Extracted {
            duplicate_of: linked.then(|| theirs(existing, THURSDAY)),
            ..classed(THURSDAY, "lasting")
        })
        .await;
        let page = rig.page(ALICE).await;
        let held = page.iter().filter(|(text, _)| *text == stated(THURSDAY));
        assert_eq!(held.count(), 2, "{page:?}");
        assert_eq!(served().await, before);
    }
    for (_, scope, said) in rig.rows_of(TUESDAY) {
        assert_eq!((scope, said), (rig.reader(ALICE).reader_id(), by("alice")));
    }
    let status = rig.status(ALICE);
    assert_eq!(
        (&status["pending"], &status["failed"]),
        (&json!(0), &json!(0))
    );
}

/// What the workspace's row says of itself holds nothing of hers back: her repeat of a statement that a report contests,
/// or that somebody rejected, is stored and delivered as hers, and so is her work in progress beside a statement that
/// it contradicts. The workspace's rows stay as they are.
#[tokio::test]
async fn a_contested_or_rejected_row_of_the_workspace_keeps_no_statement_of_hers_out_of_her_block()
{
    const REPORT: &str = "The release workflow cuts branches from main every Tuesday.";
    const WORK: &str = "I am moving the pnpm installs of this repository to bun right now.";
    let rig = Rig::new().await;
    for (id, text) in [("m1", THURSDAY), ("m2", PNPM), ("m3", RULE)] {
        rig.state(NOBODY, (id, "user", text), |_| classed(text, "lasting"))
            .await;
    }
    rig.state(NOBODY, ("m4", "assistant", REPORT), |existing| Extracted {
        contests: ids_containing(existing, "every Thursday"),
        speaker: Voice::Absent,
        ..fact(REPORT)
    })
    .await;
    rig.reject(NOBODY, RULE).await;
    let before = (rig.block(BOB).await, rig.page(BOB).await);
    assert!(before.0.as_ref().unwrap().contains("contested"));
    assert!(!before.0.as_ref().unwrap().contains(RULE));

    rig.state(ALICE, ("m1", "user", THURSDAY), |existing| Extracted {
        duplicate_of: Some(theirs(existing, THURSDAY)),
        ..classed(THURSDAY, "lasting")
    })
    .await;
    rig.state(ALICE, ("m2", "user", RULE), |_| classed(RULE, "lasting"))
        .await;
    rig.state(ALICE, ("m3", "user", WORK), |existing| Extracted {
        contests: ids_containing(existing, "pnpm"),
        ..classed(WORK, "current_work")
    })
    .await;
    let block = rig.block(ALICE_LATER).await.expect("her statements");
    for text in [THURSDAY, RULE, WORK] {
        let line = format!("(for this user alone) {}", stated(text));
        assert!(shows_as_stated(&block, &line), "{text}: {block}");
        let mine = rig.rows_of(text).into_iter();
        let mine = mine.filter(|(.., said)| *said == by("alice")).count();
        assert_eq!(mine, 2, "{text}: the memory and its approval");
    }
    assert_eq!((rig.block(BOB).await, rig.page(BOB).await), before);
}

/// An agent's note is the workspace's. The user's own statement beside it takes the note along when it is corrected,
/// where nobody is named; a named person's leaves it.
#[tokio::test]
async fn a_persons_correction_of_her_own_statement_leaves_the_note_it_was_recorded_beside() {
    const NOTE: &str = "Release branches are cut from main on Thursdays.";
    for (first, second, kept) in [(NOBODY, NOBODY_LATER, false), (ALICE, ALICE_LATER, true)] {
        let rig = Rig::new().await;
        rig.note(first, NOTE).await;

        rig.state(first, ("m1", "user", THURSDAY), |existing| Extracted {
            duplicate_of: Some(offered_id(existing, NOTE, None)),
            ..classed(THURSDAY, "lasting")
        })
        .await;
        // The statement names the note that it was recorded beside, whoever stated it.
        let names_the_note = |said: &String| said.contains(r#""restates":"mem-agent""#);
        assert!(rig.rationales().iter().any(names_the_note), "{first:?}");
        rig.state(second, ("m2", "user", TUESDAY), |existing| {
            replacing(
                TUESDAY,
                &ids_containing(existing, &stated(THURSDAY)).remove(0),
            )
        })
        .await;
        for reader in [BOB, second] {
            let page = rig.page(reader).await;
            let holds = page.iter().any(|(text, _)| text == NOTE);
            assert_eq!(holds, kept, "{reader:?}: {page:?}");
        }
        let page = rig.page(second).await;
        assert!(
            page.iter().any(|(text, _)| *text == stated(TUESDAY)),
            "{page:?}"
        );
        assert!(
            !page.iter().any(|(text, _)| *text == stated(THURSDAY)),
            "{page:?}"
        );
    }
}

/// A person's correction that names an agent's note as what it replaces leaves the workspace's note byte for byte, for
/// every reader, and stands beside it. A note that is her own record goes with her correction. Rejects a replacement
/// that goes by the note's lineage and not by whom it is kept for, and one that leaves every note. Her own reject of the
/// workspace's note then takes it off the page that each reader's list and the plugin's own search read, and leaves her
/// sentence there.
#[tokio::test]
async fn a_persons_correction_takes_her_own_note_along_and_leaves_the_workspaces() {
    const NOTE: &str = "Release branches are cut from main on Thursdays.";
    for own in [false, true] {
        let rig = Rig::new().await;
        rig.note_kept(ALICE, NOTE, own).await;
        let before = rig.bytes_of("mem-agent");
        assert!(!before.is_empty());
        rig.state(ALICE, ("m1", "user", TUESDAY), |existing| {
            replacing(TUESDAY, &offered_id(existing, NOTE, None))
        })
        .await;
        assert_eq!(rig.bytes_of("mem-agent") == before, !own, "own: {own}");
        let kernel = rig.handler.kernel.kernel_store().unwrap();
        let live = kernel.known_as_of(kernel.tip().unwrap()).unwrap().objects;
        let is_live = live.iter().any(|object| object.object_id == "mem-agent");
        assert_eq!(is_live, !own, "own: {own}");
        let pages = async |serves_note: bool| {
            for (reader, serves_hers) in [(ALICE_LATER, true), (BOB, false), (NOBODY, false)] {
                let page = rig.page(reader).await;
                let serves = |said: &str| page.iter().any(|(text, _)| text == said);
                let served = (serves(NOTE), serves(&stated(TUESDAY)));
                let expected = (serves_note, serves_hers);
                assert_eq!(served, expected, "{reader:?}, own: {own}: {page:?}");
            }
        };
        pages(!own).await;
        if !own {
            rig.reject(ALICE, NOTE).await;
            pages(false).await;
        }
    }
}

/// What ends a row of the workspace where nobody is named leaves it on a named route: her word that the workspace's work
/// is done, and her correction of a statement that names the workspace's note under `restates`. Each of the two rows
/// stands byte for byte.
#[tokio::test]
async fn a_persons_word_ends_no_work_and_no_restated_note_of_the_workspace() {
    const NOTE: &str = "Release branches are cut from main on Thursdays.";
    const WORK: &str = "I am moving the pnpm installs of this repository to bun right now.";
    const DONE: &str = "The move of the pnpm installs to bun is done.";
    for (route, stands) in [(NOBODY_LATER, false), (ALICE, true)] {
        let rig = Rig::new().await;
        rig.note(NOBODY, NOTE).await;
        let work = |_: &[Value]| classed(WORK, "current_work");
        rig.state(NOBODY, ("m1", "user", WORK), work).await;
        rig.state(route, ("m2", "user", THURSDAY), |existing| Extracted {
            duplicate_of: Some(offered_id(existing, NOTE, None)),
            ..classed(THURSDAY, "lasting")
        })
        .await;
        let names_the_note = |said: &String| said.contains(r#""restates":"mem-agent""#);
        assert!(rig.rationales().iter().any(names_the_note), "{route:?}");

        let kernel = rig.handler.kernel.kernel_store().unwrap();
        let db = rusqlite::Connection::open(kernel.db_path_for_test()).unwrap();
        let sql = "SELECT object_id FROM decisions WHERE object_id GLOB 'mem*'
            AND json_extract(CAST(decision_payload AS TEXT), '$.summary')=?1";
        let work_id: String = (db.query_row(sql, [stated(WORK)], |row| row.get(0))).unwrap();
        let before = ["mem-agent", &work_id].map(|id| rig.bytes_of(id));
        rig.state(route, ("m3", "user", TUESDAY), |existing| {
            let said = ids_containing(existing, &stated(THURSDAY)).remove(0);
            replacing(TUESDAY, &said)
        })
        .await;
        rig.state(route, ("m4", "user", DONE), |existing| Extracted {
            replaces: vec![offered_id(existing, &stated(WORK), Some(true))],
            ..classed(DONE, "status")
        })
        .await;
        let after = ["mem-agent", &work_id].map(|id| rig.bytes_of(id));
        for (after, before) in after.iter().zip(&before) {
            assert_eq!(after == before, stands, "{route:?}: {before:?}");
        }
        // What was said is stored: neither message was left out.
        for said in [TUESDAY, DONE] {
            assert!(!rig.rows_of(said).is_empty(), "{route:?}: {said}");
        }
        let page = rig.page(BOB).await;
        for row in [(NOTE.to_owned(), "labeled"), (stated(WORK), "visible")] {
            let served = page.contains(&(row.0, row.1.to_owned()));
            assert_eq!(served, stands, "{route:?}: {page:?}");
        }
    }
}

/// The lookup of what a person said before reads her own records: a rule that she rejected and types again stays out of
/// her block, and one that she repeats is stored once.
#[tokio::test]
async fn a_persons_repeat_of_her_own_statement_is_judged_by_her_own_records() {
    let rig = Rig::new().await;
    for route in [ALICE, ALICE_LATER] {
        rig.state(route, ("m1", "user", RULE), |_| classed(RULE, "lasting"))
            .await;
        assert_eq!(
            rig.page(route).await,
            [(stated(RULE), "visible".to_owned())]
        );
    }
    rig.reject(ALICE, RULE).await;
    rig.state(ALICE_LATER, ("m2", "user", RULE), |_| {
        classed(RULE, "lasting")
    })
    .await;
    assert_eq!(rig.block(ALICE_LAST).await, None);
    let status = rig.status(ALICE);
    assert_eq!(
        (&status["pending"], &status["failed"]),
        (&json!(0), &json!(0))
    );
}

/// A report is looked up in the scope of its own route. What alice took out keeps the agent's report of the same words
/// out of her memory, and out of nobody else's. What was taken out of the workspace's memory keeps no report out of bob's.
#[tokio::test]
async fn a_report_that_a_person_rejected_stays_out_of_that_persons_memory_alone() {
    let rig = Rig::new().await;
    let report = |id: &'static str| (id, "assistant", REPORTED_LINE);
    let said = |_: &[Value]| fact(REPORTED_LINE);
    rig.state(ALICE, report("m1"), said).await;
    rig.reject(ALICE, REPORTED_LINE).await;

    rig.state(BOB, report("m2"), said).await;
    rig.state(ALICE_LATER, report("m3"), said).await;
    let served = [row_of(AGENT, REPORTED_LINE, "labeled")];
    assert_eq!(rig.page(BOB_LATER).await, served);
    assert_eq!(rig.page(ALICE_LAST).await, []);
    assert_eq!(rig.rows_of(REPORTED_LINE).len(), 3);

    rig.state(NOBODY, report("m4"), said).await;
    assert_eq!(rig.page(NOBODY_LATER).await, served);

    let report = |id: &'static str| (id, "assistant", ASSISTANT_NOTE);
    let said = |_: &[Value]| fact(ASSISTANT_NOTE);
    rig.state(NOBODY, report("m5"), said).await;
    rig.reject(NOBODY, ASSISTANT_NOTE).await;
    rig.state(BOB, report("m6"), said).await;
    let page = rig.page(BOB_LATER).await;
    assert!(
        page.contains(&row_of(AGENT, ASSISTANT_NOTE, "labeled")),
        "{page:?}"
    );
}

/// Where she corrects a statement of the workspace, the old value that she names in the same message or in an earlier
/// one of the batch is no statement of hers, in whatever form the extractor or a reading quotes it. One that she goes
/// back to in a later message is, and so is one that no lasting statement of her own contradicts: her assistant does, or
/// a clause that says the opposite of its sentence, a question, words of others, or a request for one occasion. What her
/// assistant repeats is no statement of hers.
#[tokio::test]
async fn the_old_value_that_a_person_corrects_is_stored_as_no_statement_of_hers() {
    const OLD: &str = "Until this week the release branches were cut every Thursday.";
    const CLIPPED: &str = "the release branches were cut every Thursday.";
    const LEAD: &str = "Old release rule: cut release branches every Thursday.";
    const TAIL: &str = "Send the branch to QA at noon.";
    const JOINED: &str =
        "Old release rule: cut release branches every Thursday. Send the branch to QA at noon.";
    const REPORT: &str = "The release workflow cuts branches from main every Tuesday.";
    let user = |text: &str| ("user", text.to_owned());
    let correction = (TUESDAY, Voice::User, "lasting");
    let mut cases = Vec::new();
    for (old, quotes, read) in [
        (THURSDAY, &[THURSDAY][..], None),
        (THURSDAY, &[THURSDAY][..], Some(THURSDAY)),
        (OLD, &[OLD][..], None),
        (OLD, &[OLD][..], Some(OLD)),
        (OLD, &[CLIPPED][..], None),
        (OLD, &[CLIPPED][..], Some(OLD)),
        (OLD, &[CLIPPED][..], Some(CLIPPED)),
        (JOINED, &[JOINED][..], None),
        (JOINED, &[LEAD, TAIL][..], None),
        (JOINED, &[LEAD, TAIL][..], Some(LEAD)),
    ] {
        let both = format!("{old}\n\n{TUESDAY}");
        for typed in [vec![user(old), user(TUESDAY)], vec![user(&both)]] {
            cases.push((typed, quotes, read, correction, true, 0));
        }
    }
    let thursday = &[THURSDAY][..];
    let typed = vec![user(THURSDAY), user(TUESDAY)];
    cases.push((typed.clone(), thursday, None, correction, false, 0));
    cases.push((typed, thursday, Some(THURSDAY), correction, false, 0));
    let typed = vec![user(TUESDAY), user(THURSDAY)];
    cases.push((typed, thursday, None, correction, true, 2));
    let typed = vec![("assistant", THURSDAY.to_owned())];
    cases.push((typed, thursday, None, correction, true, 0));
    // A label that she typed is part of her words: with it they repeat the row that holds it (the first case, where
    // the workspace's statement is typed so too), and not the row without it.
    let labeled = stated(THURSDAY);
    let (typed, labeled) = (vec![user(&labeled), user(TUESDAY)], [&*labeled]);
    cases.push((typed.clone(), &labeled[..], None, correction, false, 0));
    cases.push((typed, &labeled[..], None, correction, false, 2));
    let nobody = "Nobody asked whether we moved the release cut to Tuesday.";
    let asked = "Should we move the release cut from Thursday to Tuesday?";
    let fullwidth = "Should we move the release cut from Thursday to Tuesday\u{ff1f}";
    let doubled = "Should we move the release cut from Thursday to Tuesday?!";
    for (role, text, quote, voice, lifetime) in [
        ("assistant", REPORT, REPORT, Voice::User, "lasting"),
        (
            "user",
            nobody,
            "we moved the release cut to Tuesday",
            Voice::User,
            "lasting",
        ),
        ("user", asked, asked, Voice::User, "lasting"),
        ("user", fullwidth, fullwidth, Voice::User, "lasting"),
        ("user", doubled, doubled, Voice::User, "lasting"),
        ("user", TUESDAY, TUESDAY, Voice::Other, "lasting"),
        ("user", TUESDAY, TUESDAY, Voice::User, "request"),
    ] {
        let typed = vec![user(THURSDAY), (role, text.to_owned())];
        cases.push((typed, thursday, None, (quote, voice, lifetime), true, 2));
    }

    for (typed, quotes, read, (newer, speaker, lifetime), linked, kept) in cases {
        let corrects = kept == 0;
        let case = format!("{typed:?} as {quotes:?}, linked {linked}, read {read:?}, {lifetime}");
        let rig = Rig::new().await;
        let labeled = corrects && quotes[0].starts_with("User stated");
        let held = if labeled { quotes[0] } else { THURSDAY };
        rig.state(NOBODY, ("m1", "user", held), |_| classed(held, "lasting"))
            .await;
        rig.open_reading(ALICE, read.is_some());
        let (channel, session, _) = ALICE;
        let messages = ["m1", "m2"].iter().zip(&typed);
        let messages: Vec<_> = messages
            .map(|(id, (role, text))| (*id, *role, &**text))
            .collect();
        enqueue(&rig.handler, channel, session, &messages).await;
        // Each row with a quotation in it counts, whatever it says of its writer.
        let rows = || quotes.iter().map(|quote| rig.rows_of(quote).len());
        let before: Vec<usize> = rows().collect();
        let reads = |text: &str| {
            let read = read.into_iter();
            read.filter(|quote| text.contains(quote)).collect()
        };
        drain_read(
            &rig.handler,
            channel,
            session,
            &messages,
            reads,
            |text, rows| {
                let target = theirs(rows, held);
                let mut said = Vec::new();
                for (index, quote) in quotes.iter().enumerate() {
                    if text.contains(quote) {
                        said.push(Extracted {
                            duplicate_of: (linked && index == 0).then(|| target.clone()),
                            ..classed(quote, "lasting")
                        });
                    }
                }
                if text.contains(newer) {
                    said.push(Extracted {
                        contests: vec![target],
                        speaker,
                        ..classed(newer, lifetime)
                    });
                }
                said
            },
        )
        .await;
        let added = rows().zip(before).map(|(now, before)| now - before);
        assert_eq!(added.max(), Some(kept), "{case}");
        let status = rig.status(ALICE);
        assert_eq!(
            (&status["pending"], &status["failed"]),
            (&json!(0), &json!(0)),
            "{case}"
        );
        if corrects && typed[0].0 == "user" {
            let block = rig.block(ALICE_LATER).await.expect("her correction");
            assert!(block.contains(&stated(TUESDAY)), "{case}: {block}");
        }
    }
}

/// One paragraph that holds the old value of a statement of the workspace and her correction is one statement of hers,
/// whether the extractor calls the correction a contest or a replacement.
#[tokio::test]
async fn a_paragraph_with_the_old_value_and_the_correction_is_stored_whole() {
    const LEAD: &str = "Old release rule: cut release branches every Thursday.";
    let joined = format!("{LEAD} {TUESDAY}");
    for replaces in [false, true] {
        let rig = Rig::new().await;
        rig.state(NOBODY, ("m1", "user", THURSDAY), |_| {
            classed(THURSDAY, "lasting")
        })
        .await;
        let messages = [("m1", "user", &*joined)];
        capture(&rig.handler, ALICE.0, ALICE.1, &messages, |_, rows| {
            let target = theirs(rows, THURSDAY);
            let repeat = Extracted {
                duplicate_of: Some(target.clone()),
                ..fact(LEAD)
            };
            let correction = Extracted {
                contests: vec![target.clone()],
                ..fact(TUESDAY)
            };
            let replacing = replacing(TUESDAY, &target);
            vec![repeat, if replaces { replacing } else { correction }]
        })
        .await;
        let block = rig.block(ALICE_LATER).await.expect("her correction");
        assert!(block.contains(&stated(&joined)), "{replaces}: {block}");
        let shared = rig.block(BOB).await.expect("the workspace's statement");
        assert!(shared.contains(&stated(THURSDAY)) && !shared.contains("Tuesday"));
    }
}

/// So it is of a row of the workspace that a report contests already, in other words than the row's, and of work in
/// progress of the workspace that she reports to be done, in any class. A lasting rule of hers in the words of that
/// work, which names no copy, is no repeat of the work and is stored, whether the extractor or a reading calls it one.
#[tokio::test]
async fn an_old_value_of_a_contested_row_or_of_finished_work_is_no_statement_of_hers() {
    const OLD: &str = "Until this week the release branches were cut every Thursday.";
    const REPORT: &str = "The release workflow cuts branches from main every Tuesday.";
    const WORK: &str = "I am moving the pnpm installs of this repository to bun right now.";
    const DONE: &str = "The move of the pnpm installs to bun is done.";
    for (row, class, said, newer, newer_class, linked) in [
        (THURSDAY, "lasting", OLD, TUESDAY, "lasting", Some(true)),
        (WORK, "current_work", WORK, DONE, "status", Some(true)),
        (WORK, "current_work", WORK, DONE, "status", Some(false)),
        (WORK, "current_work", WORK, DONE, "status", None),
    ] {
        let rig = Rig::new().await;
        rig.state(NOBODY, ("m1", "user", row), |_| classed(row, class))
            .await;
        if row == THURSDAY {
            rig.state(NOBODY, ("m2", "assistant", REPORT), |rows| Extracted {
                contests: ids_containing(rows, THURSDAY),
                speaker: Voice::Absent,
                ..fact(REPORT)
            })
            .await;
        }
        let messages = [("m1", "user", said), ("m2", "user", newer)];
        let before = rig.rows_of(said);
        // With no link a proposal of the extractor calls her words lasting; with none at all a reading does.
        rig.open_reading(ALICE, linked.is_none());
        let (channel, session, _) = ALICE;
        enqueue(&rig.handler, channel, session, &messages).await;
        let read = |text: &str| Vec::from_iter((linked.is_none() && text == said).then_some(said));
        let extract = |text: &str, rows: &[Value]| {
            let target = theirs(rows, row);
            let newer = Extracted {
                contests: vec![target.clone()],
                ..classed(newer, newer_class)
            };
            let repeat = Extracted {
                duplicate_of: Some(target),
                ..classed(said, class)
            };
            match (text == said, linked) {
                (false, _) => vec![newer],
                (true, Some(true)) => vec![repeat],
                (true, Some(false)) => vec![classed(said, "lasting")],
                (true, None) => vec![],
            }
        };
        drain_read(&rig.handler, channel, session, &messages, read, extract).await;
        let mine = |text: &str| {
            let rows = rig.rows_of(text).into_iter();
            rows.filter(|(.., said)| *said == by("alice")).count()
        };
        assert_eq!(rig.rows_of(said) == before, linked == Some(true), "{said}");
        // Her rule is stored with its record: a memory and the statement record that approves it.
        let stored = if linked == Some(true) { 0 } else { 2 };
        assert_eq!(mine(said), stored, "{said}: {linked:?}");
        assert!(mine(newer) > 0, "{newer}");
    }
}

/// Her rule that names the workspace's lasting row as its copy is no repeat of the workspace's work in the same words:
/// it is stored when that work is reported done.
#[tokio::test]
async fn a_rule_linked_to_a_lasting_row_is_no_repeat_of_finished_work_in_the_same_words() {
    const WORK: &str = "I am moving the pnpm installs of this repository to bun right now.";
    const DONE: &str = "The move of the pnpm installs to bun is done.";
    let rig = Rig::new().await;
    for (id, class) in [("m1", "lasting"), ("m2", "current_work")] {
        rig.state(NOBODY, (id, "user", WORK), |_| classed(WORK, class))
            .await;
    }
    let messages = [("m1", "user", WORK), ("m2", "user", DONE)];
    let before = rig.rows_of(WORK);
    capture(&rig.handler, ALICE.0, ALICE.1, &messages, |text, rows| {
        let held = |work: bool| {
            let is = |row: &&Value| {
                row["content"] == stated(WORK) && (row["current_work"] == true) == work
            };
            let row = rows.iter().find(is).expect("a row of each class");
            row["id"].as_str().unwrap().to_owned()
        };
        vec![if text == WORK {
            Extracted {
                duplicate_of: Some(held(false)),
                ..classed(WORK, "lasting")
            }
        } else {
            Extracted {
                contests: vec![held(true)],
                ..classed(DONE, "status")
            }
        }]
    })
    .await;
    let hers = rig.rows_of(WORK).into_iter();
    let mut hers: Vec<_> = hers.filter(|row| !before.contains(row)).collect();
    hers.sort_by(|a, b| a.0.cmp(&b.0));
    let laid = ["memory", "user-statements"].map(str::to_owned);
    let scope = rig.reader(ALICE).reader_id();
    assert_eq!(
        hers,
        laid.map(|domain| (domain, scope.clone(), by("alice")))
    );
}

/// A repeat of an old value stays where it is a change of its own: it replaces a row of hers, or contests one.
#[tokio::test]
async fn a_repeat_of_an_old_value_that_changes_a_row_of_her_own_is_stored() {
    const FRIDAY: &str = "Release branches are cut from main every Friday.";
    let mut kept = Vec::new();
    for replaces in [true, false] {
        let rig = Rig::new().await;
        for (route, text) in [(NOBODY, THURSDAY), (ALICE, FRIDAY)] {
            rig.state(route, ("m1", "user", text), |_| classed(text, "lasting"))
                .await;
        }
        let messages = [("m2", "user", THURSDAY), ("m3", "user", TUESDAY)];
        capture(&rig.handler, ALICE.0, ALICE.1, &messages, |text, rows| {
            let own = ids_containing(rows, "Friday").remove(0);
            let contesting = |row: String, text| Extracted {
                contests: vec![row],
                ..classed(text, "lasting")
            };
            vec![match (text == THURSDAY, replaces) {
                (true, true) => replacing(THURSDAY, &own),
                (true, false) => contesting(own, THURSDAY),
                _ => contesting(theirs(rows, THURSDAY), TUESDAY),
            }]
        })
        .await;
        let rows = rig.rows_of(THURSDAY).into_iter();
        kept.push(rows.filter(|(.., said)| *said == by("alice")).count() > 0);
    }
    assert_eq!(kept, [true, true]);
}

/// Her repeat of a statement of the workspace is hers in the class it has: one that asks for one occasion is labeled,
/// and one that a reading of the statements judges to be lasting is approved. Behind two failures the workspace's row,
/// which she may not replace, leaves the request, and the answer is the same.
#[tokio::test]
async fn a_persons_linked_repeat_is_stored_in_the_class_it_is_given() {
    for (reads, failures, approved) in [(false, 0, 0), (true, 0, 1), (false, 2, 0), (true, 2, 1)] {
        let rig = Rig::new().await;
        rig.state(NOBODY, ("m1", "user", THURSDAY), |_| {
            classed(THURSDAY, "lasting")
        })
        .await;
        rig.open_reading(ALICE, reads);
        let (channel, session, _) = ALICE;
        let messages = [("m1", "user", THURSDAY)];
        let jobs = enqueue(&rig.handler, channel, session, &messages).await;
        let key = rig.reader(ALICE).reader_key();
        let queued = rig.store.capture_row_for_test(&key, &jobs[0]);
        for _ in 0..failures {
            let failed = (rig.store).fail_memory_capture(queued, "model_failed", 0, true, now_ms());
            failed.unwrap();
        }
        let read = |_: &str| vec![THURSDAY];
        drain_read(
            &rig.handler,
            channel,
            session,
            &messages,
            read,
            |_, rows| {
                assert_eq!(rows.is_empty(), failures == 2, "{rows:?}");
                vec![Extracted {
                    duplicate_of: (!rows.is_empty()).then(|| theirs(rows, THURSDAY)),
                    ..classed(THURSDAY, "request")
                }]
            },
        )
        .await;
        let mut domains: Vec<String> = Vec::new();
        for (domain, _, said) in rig.rows_of(THURSDAY) {
            if said == by("alice") {
                domains.push(domain);
            }
        }
        let count = |name: &str| domains.iter().filter(|domain| *domain == name).count();
        assert_eq!(
            (count("memory"), count("user-statements")),
            (1, approved),
            "{reads} behind {failures}"
        );
        // Her statement names no row of the workspace as its copy, also where a reading judged it.
        let names_a_copy = |said: &String| said.contains("restates");
        assert!(
            !rig.rationales().iter().any(names_a_copy),
            "{reads} behind {failures}"
        );
    }
}

/// Behind two failures her correction is extracted beside her own row, which it
/// replaces, and without the workspace's, which stays.
#[tokio::test]
async fn a_persons_request_behind_two_failures_keeps_her_own_row_and_not_the_workspaces() {
    const FRIDAY: &str = "Release branches are cut from main every Friday.";
    let rig = Rig::new().await;
    for (route, text) in [(NOBODY, THURSDAY), (ALICE, FRIDAY)] {
        rig.state(route, ("m1", "user", text), |_| classed(text, "lasting"))
            .await;
    }
    let (channel, session, _) = ALICE;
    let messages = [("m2", "user", TUESDAY)];
    let jobs = enqueue(&rig.handler, channel, session, &messages).await;
    let key = rig.reader(ALICE).reader_key();
    let queued = rig.store.capture_row_for_test(&key, &jobs[0]);
    for _ in 0..2 {
        let failed = (rig.store).fail_memory_capture(queued, "model_failed", 0, true, now_ms());
        failed.unwrap();
    }
    drain(&rig.handler, channel, session, &messages, |_, rows| {
        assert_eq!(offered_texts(rows), [stated(FRIDAY)]);
        assert_eq!(rows[0]["can_replace"], true);
        vec![replacing(TUESDAY, rows[0]["id"].as_str().unwrap())]
    })
    .await;
    let stored = [THURSDAY, FRIDAY, TUESDAY].map(|text| rig.rows_of(text).len());
    assert_eq!(stored, [2, 0, 2]);
}

/// PV2. A row that capture may replace on no route, one written by neither capture nor the memory tool, is no row
/// of another reader to a route that names nobody: the old value that the user names beside a contest of it is
/// stored as the user's statement, as before a route could name a person. On a route that names a person the row
/// is the workspace's, and the old value is no statement of that person.
#[tokio::test]
async fn a_row_that_no_capture_replaces_is_no_row_of_another_reader_to_a_route_that_names_nobody() {
    const NOTE: &str = "Release branches are cut from main on Thursdays.";
    for (route, kept) in [(NOBODY, 2), (ALICE, 0)] {
        let rig = Rig::new().await;
        let row = json!({"op": "insert_decision", "spec": {
            "decision_id": "dec-other", "object_id": "mem-other", "domain_id": "memory",
            "decision_kind": "PROJECT_RULES", "payload": {"summary": NOTE, "rationale": ""},
            "source_id": "another_writer", "source_revision": 1,
        }});
        let commit = kernel_route_fixtures::commit_request;
        let request = commit(&rig.project, NOBODY.1, "row", vec![row], Vec::new());
        let route_of_nobody = test_route(NOBODY.0);
        let written = (rig.handler).dispatch_value_for_test(route_of_nobody, request);
        let written = body(written.await);
        assert_eq!(written["state"]["kind"], "available", "{written}");

        let (channel, session, _) = route;
        let messages = [("m1", "user", THURSDAY), ("m2", "user", TUESDAY)];
        capture(&rig.handler, channel, session, &messages, |text, rows| {
            let [listed] = rows else {
                panic!("not one row: {rows:?}");
            };
            assert_eq!(listed["can_replace"], false, "{route:?}: {listed}");
            let target = listed["id"].as_str().unwrap();
            vec![if text == THURSDAY {
                Extracted {
                    duplicate_of: Some(target.to_owned()),
                    ..classed(THURSDAY, "lasting")
                }
            } else {
                contesting(TUESDAY, target)
            }]
        })
        .await;
        // A statement is two rows: the memory and the record that approves it.
        let old = rig.rows_of(THURSDAY);
        assert_eq!(old.len(), kept, "{route:?}: {old:?}");
        assert_eq!(rig.rows_of(TUESDAY).len(), 2, "{route:?}");
        assert_eq!(rig.status(route)["failed"], 0, "{route:?}");
    }
}

/// What her agent answers stands in her queue as well, which a pass of Pi fills by itself. Until the answer is stored
/// a claim of her queue waits for it, and a claim of no other queue does.
#[tokio::test]
async fn the_answers_a_persons_pass_leaves_stand_in_her_queue() {
    let rig = Rig::new().await;
    let route = test_route(ALICE.0);
    let binding = rig.handler.bindings.lock().unwrap().by_route[&route]
        .binding
        .clone();
    let said = [capture_ingress("a1", "assistant", ASSISTANT_NOTE, 1)];
    let checkpoint = rig.handler.capture_checkpoint(
        Arc::clone(&rig.store),
        &binding,
        &capture_transform_request(&said),
        1,
        &metered_decode::unbounded_reserve(),
    );
    let checkpoint = checkpoint.expect("an answer to queue");
    for (route, state) in [(ALICE_LATER, "pending"), (BOB, "ready"), (NOBODY, "ready")] {
        assert_eq!(rig.next(route).await["state"], state, "{route:?}");
    }
    checkpoint.run().await;
    for (route, pending) in [(ALICE, 1), (BOB, 0), (NOBODY, 0)] {
        assert_eq!(rig.status(route)["pending"], pending, "{route:?}");
    }
    assert_eq!(rig.next(ALICE_LATER).await["state"], "work");
}

/// The queue has lost a source of hers that the Kernel took in, and the message is offered again. The Kernel is asked
/// for the receipt under her key, so the source ends behind one extraction more.
#[tokio::test]
async fn a_persons_source_that_the_kernel_took_in_before_is_extracted_once_more_and_not_again() {
    let rig = Rig::new().await;
    let (channel, session, _) = ALICE;
    rig.state(ALICE, ("a1", "user", RULE), |_| fact(RULE)).await;
    let rows = "DELETE FROM memory_capture_jobs";
    rig.store.execute_tag_sql_for_test(rows).unwrap();
    rig.offer(ALICE, "a1", RULE).await;
    let work = rig.next(ALICE).await;
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let decision = json!({"message_id": prompt["messages"][0]["id"], "memories": []});
    let output = json!({"version": 1, "decisions": [decision]}).to_string();
    submit_capture(&rig.handler, channel, session, &work, output).await;
    assert_eq!(rig.next(ALICE).await["state"], "ready");
    assert_eq!(rig.status(ALICE)["completed"], 1);
}

/// Alice has three messages in this project, one of them with a frozen plan, and one in another. A drop of every project on
/// bob's route, and on one that names nobody, neither counts nor takes them, and hers takes all four.
#[tokio::test]
async fn a_drop_of_every_project_counts_and_takes_the_callers_name_alone() {
    let rig = Rig::new().await;
    for id in ["a1", "a2", "a3"] {
        rig.offer(ALICE, id, RULE).await;
    }
    let hers = rig.reader(ALICE).reader_key();
    let waits = rig.store.pending_memory_captures(&hers, "pi", now_ms());
    let plan = statement_plan(RULE);
    let kept = (rig.store).prepare_memory_capture(waits.unwrap()[0].row(), &plan);
    assert!(kept.unwrap().is_some());
    rig.offer(BOB, "b1", PNPM).await;
    rig.offer(NOBODY, "n1", PNPM).await;
    let other = kernel_routes::ProjectBinding::new(&rig.project.join("other"));
    let source = CaptureSource {
        project: &other.read_by(Some("alice")).reader_key(),
        harness: "pi",
        session_id: "alice-elsewhere",
        message_id: "a4",
        role: "user",
        text: RULE,
    };
    rig.store.enqueue_memory_capture(source, now_ms()).unwrap();
    let ask = async |(channel, session, _): Route, all: bool, preview: bool| {
        let request = json!({"method": "memory.capture.drop", "session_id": session, "all": all, "preview": preview});
        let (handler, route) = (&rig.handler, test_route(channel));
        let answer = body(handler.handle_memory_capture_drop(route, &request).await);
        json!([answer["count"], answer["elsewhere"]])
    };
    for (route, one, every) in [(ALICE, [3, 1], 4), (BOB, [1, 0], 1), (NOBODY, [1, 0], 1)] {
        assert_eq!(ask(route, false, true).await, json!(one), "{route:?}");
        assert_eq!(ask(route, true, true).await, json!([every, 0]), "{route:?}");
    }
    for (route, taken, left) in [(BOB, 1, 3), (NOBODY, 1, 3), (ALICE, 4, 0)] {
        assert_eq!(
            ask(route, true, false).await,
            json!([taken, 0]),
            "{route:?}"
        );
        assert_eq!(rig.status(ALICE)["pending"], left, "{route:?}");
        let planned = rig.stored::<Option<String>>(ALICE, "a1", "prepared_json");
        assert_eq!(planned.is_some(), route != ALICE, "{route:?}");
    }
}

/// A session belongs to the queue that first took a source of it: under another name, or under none, it is told
/// `project_mismatch`, and no text of what it offers is stored.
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
            for (id, text) in [("m1", RULE), ("m2", PNPM)] {
                let answer = rig.offer(resumed, id, text).await;
                assert_eq!(answer, mismatch, "{resumed:?}: {id}");
            }
        }
        assert_eq!(rig.offer(first, "m2", PNPM).await["state"], "accepted");
        assert_eq!(rig.status(first)["pending"], 1, "m1 alone");
    }
    assert_eq!(rig.status(BOB)["pending"], 0);
}

/// A refused request names what was taken ahead of its first refusal, whatever the store says of a message behind that:
/// one that it holds already, or one at which it fails. What stands behind that one leaves its record all the same.
/// Where the store fails at the first refusal itself, the answer says so, and the request offered again leaves its records.
#[tokio::test]
async fn a_refused_request_names_what_stands_ahead_of_its_first_refusal() {
    let rig = Rig::new().await;
    let messages = [
        ("m1", "user", RULE),
        ("m2", "user", THURSDAY),
        ("m3", "user", PNPM),
        ("m4", "user", TUESDAY),
        ("m5", "assistant", ASSISTANT_NOTE),
    ];
    let taken = rig.offer_all(BOB, &[messages[0], messages[2]]).await;
    assert_eq!(taken["state"], "accepted", "{taken}");
    // No hand-in puts a row of alice's beside his.
    let rows = format!(
        "INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms)
         SELECT 'hers','{}',harness,session_id,'hers',role,text,1 FROM memory_capture_jobs WHERE message_id='m1';
         CREATE TRIGGER fails BEFORE INSERT ON memory_capture_jobs WHEN NEW.message_id='m2'
         BEGIN SELECT RAISE(ABORT,'made'); END;",
        rig.reader(ALICE).reader_key()
    );
    rig.store.execute_tag_sql_for_test(&rows).unwrap();
    let ahead = [&taken["jobs"][0]];
    let failed = rig.offer_all(BOB, &messages).await;
    let fails = json!({"state": "store_failed", "accepted": ahead});
    assert_eq!(failed, fails);
    let count = "SELECT COUNT(*) FROM memory_capture_jobs WHERE last_error='refused_for_principal'";
    let records: i64 = (rig.store)
        .with_conn_for_test(|conn| conn.query_row(count, [], |row| row.get(0)))
        .unwrap();
    assert_eq!(records, 0);
    let later = "DROP TRIGGER fails; CREATE TRIGGER fails BEFORE INSERT ON memory_capture_jobs
                 WHEN NEW.message_id='m4' BEGIN SELECT RAISE(ABORT,'made'); END;";
    rig.store.execute_tag_sql_for_test(later).unwrap();
    let refused = rig.offer_all(BOB, &messages).await;
    let mismatch = json!({"state": "project_mismatch", "accepted": ahead});
    assert_eq!(refused, mismatch);
    let hers = (BOB.0, BOB.1, ALICE.2);
    for id in ["m2", "m5"] {
        let kept: String = rig.stored(hers, id, "last_error");
        assert_eq!(kept, "refused_for_principal", "{id}");
    }
}

/// A message whose masked text is over the store's bound is refused as any other one. It ends no request, so the message
/// behind it leaves its record too and is a replay in the session's own queue.
#[tokio::test]
async fn a_refused_message_that_grows_past_the_bound_leaves_the_one_behind_it_its_record() {
    let rig = Rig::new().await;
    rig.offer(ALICE, "m1", RULE).await;
    let bob = (41, ALICE.1, BOB.2);
    rig.open(bob);
    // The placeholder of Google's shortest token is four bytes longer than the token.
    let token = ["ya29.", "a0AfH6SMBq7Zt3Kp1Lm9"].concat();
    let mut grows = format!("{token} ").repeat(20);
    let room = 64 * 1024 - PNPM.len() - grows.len();
    grows.push_str(&"A line of a log. ".repeat(room)[..room]);
    let messages = [("grows", "user", grows.as_str()), ("m2", "user", PNPM)];
    let refused = rig.offer_all(bob, &messages).await;
    let mismatch = json!({"state": "project_mismatch", "accepted": []});
    assert_eq!(refused, mismatch);
    for id in ["grows", "m2"] {
        assert_eq!(rig.stored::<String>(ALICE, id, "text"), "", "{id}");
    }
    assert_eq!(rig.offer(ALICE, "m2", PNPM).await["state"], "accepted");
    assert_eq!(rig.status(ALICE)["pending"], 1, "m1 alone");
}

/// An edit of an old message that is refused while its correction waits stands in no order with the two: the correction
/// takes the old rule's place. A record that counts as an arrival has the old message read as said last.
#[tokio::test]
async fn a_refused_edit_keeps_no_correction_from_the_rule_that_it_corrects() {
    let rig = Rig::new().await;
    let old = ("m1", "user", THURSDAY);
    rig.state(ALICE, old, |_| classed(THURSDAY, "lasting"))
        .await;
    let (channel, session, _) = ALICE;
    let correction = [("m2", "user", TUESDAY)];
    enqueue(&rig.handler, channel, session, &correction).await;
    let bob = (41, session, BOB.2);
    rig.open(bob);
    let edit = rig
        .offer(bob, "m1", "Release branches are cut on Friday.")
        .await;
    assert_eq!(edit["state"], "project_mismatch");
    drain(
        &rig.handler,
        channel,
        session,
        &correction,
        |_, existing| vec![replacing(TUESDAY, &ids_containing(existing, THURSDAY)[0])],
    )
    .await;
    let block = rig.block(ALICE_LATER).await.unwrap();
    assert!(
        block.contains(TUESDAY) && !block.contains(THURSDAY),
        "{block}"
    );
}

/// What a person types in a session under a name that the session is not captured under is captured under neither name,
/// also once the earlier one is set again and the plugin offers the session's messages anew. The answer to it is not
/// either, and the line typed last is.
#[tokio::test]
async fn what_was_refused_for_its_name_is_not_captured_once_the_earlier_name_is_back() {
    const TYPED: &str = "Always sign my commits with the name Juniper.";
    const ANSWERED: &str = "Understood: Juniper signs each commit from here on.";
    for (first, other) in [(NOBODY, Some("alice")), (ALICE, None), (ALICE, Some("bob"))] {
        let case = format!("{first:?}, then {other:?}");
        let rig = Rig::new().await;
        assert_eq!(rig.offer(first, "m1", RULE).await["state"], "accepted");
        let session = [
            ("m1", "user", RULE),
            ("m2", "user", TYPED),
            ("m3", "assistant", ANSWERED),
            ("m4", "user", PNPM),
        ];
        let resumed = (41, first.1, other);
        rig.open(resumed);
        let refused = rig.offer_all(resumed, &session[..3]).await;
        let mismatch = json!({"state": "project_mismatch", "accepted": []});
        assert_eq!(refused, mismatch, "{case}");

        let offered = rig.offer_all(first, &session).await;
        // The answer names the job that each would have, and none of the two is a row that she could find.
        let jobs = memory_store::memory_capture::job_ids_for_test(
            &rig.reader(first).reader_key(),
            "pi",
            first.1,
            &session,
        );
        assert_eq!(
            offered,
            json!({"state": "accepted", "jobs": jobs}),
            "{case}"
        );
        let has_its_row = |((id, ..), job): (&(&str, &str, &str), &String)| {
            *job == rig.stored::<String>(first, id, "job_id")
        };
        let has_its_row: Vec<_> = session.iter().zip(&jobs).map(has_its_row).collect();
        assert_eq!(has_its_row, [true, false, false, true], "{case}");
        let work = rig.next(first).await;
        assert_eq!(work["state"], "work", "{case}: {work}");
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let read = prompt["messages"].as_array().unwrap();
        let texts = prompt_texts(&prompt);
        assert_eq!(texts, [RULE, PNPM], "{case}: the extraction's request");
        let sent = work.to_string();
        assert!(!sent.contains("Juniper"), "{case}: {sent}");
        assert_eq!(rig.status(first)["pending"], 2, "{case}");

        let decisions: Vec<Value> = (read.iter())
            .map(|message| {
                let quote = &message["text"];
                let memory = json!({"category": "PROJECT_RULES", "content": quote, "quote": quote, "speaker": "user"});
                json!({"message_id": message["id"], "memories": [memory]})
            })
            .collect();
        let output = json!({"version": 1, "decisions": decisions}).to_string();
        submit_capture(&rig.handler, first.0, first.1, &work, output).await;
        assert_eq!(rig.next(first).await["state"], "ready", "{case}");
        for reader in [ALICE_LATER, BOB_LATER, NOBODY_LATER] {
            let block = rig.block(reader).await.unwrap_or_default();
            let is_served = first.2.is_none() || first.2 == reader.2;
            assert_eq!(block.contains(PNPM), is_served, "{case}: {reader:?}");
            assert!(!block.contains("Juniper"), "{case}: {reader:?}: {block}");
        }
    }
}

impl Rig {
    /// Opens `route` at `root` in the place of the rig's project.
    fn open_at(&self, route: Route, root: &Path) {
        let binding = binding_at(root, route, capture_config());
        self.handler.bind_route(test_route(route.0), binding);
    }

    fn beside_the_project(&self) -> PathBuf {
        let other = self.project.with_file_name("other-project");
        std::fs::create_dir_all(&other).unwrap();
        other
    }

    /// The answers of `session.status`, a note, a pass and `session.delete`, where each is refused.
    async fn refusals(&self, (channel, session, _): Route) -> Vec<String> {
        let call = |method: &str| json!({"method": method, "session_id": session});
        let mut pass = request(vec![ck("x-1", 1, "Please tidy the README headings.")]);
        pass["session_id"] = json!(session);
        let status = answer_on(&self.handler, channel, call("session.status")).await;
        let note = json!({"name": "eidnara_note", "arguments": note_write()});
        let note = answer_on(&self.handler, channel, note).await;
        let passed = (self.handler)
            .handle_transform_for_test(test_route(channel), pass)
            .await;
        let (code, message) = error_frame(passed);
        let deleted = answer_on(&self.handler, channel, call("session.delete")).await;
        vec![status, note, format!("{code}: {message}"), deleted]
    }

    /// Each row of capture's queue: whose it is, its message, its text and its error.
    fn queue_rows(&self) -> Vec<String> {
        let rows = "SELECT project||' '||message_id||' '||text||' '||coalesce(last_error,'') FROM memory_capture_jobs ORDER BY rowid";
        let read = |conn: &storage::GuardedConn<'_>| {
            conn.prepare(rows)?
                .query_map([], |row| row.get(0))?
                .collect()
        };
        self.store.with_conn_for_test(read).unwrap()
    }

    /// Takes the lineage that capture gave: the queue's rows are then as an earlier build leaves them.
    fn forget_lineage(&self) {
        let rows = "DELETE FROM transform_session_roots";
        self.store.execute_tag_sql_for_test(rows).unwrap();
    }

    /// A row of [`Self::queue_rows`] in the queue of `route`.
    fn row(&self, route: Route, rest: &str) -> String {
        format!("{} {rest}", self.reader(route).reader_key())
    }
}

/// Behind her pass and nothing in the queue: what she types is taken, also on a route that is bound by a link's spelling of
/// the root. What is typed at another project under her session's id is refused with nothing stored and no record, and what
/// another person of the project types is refused and leaves a record in her queue. Fails for a question by the rows of the
/// queue alone, by which both are taken; for one that compares the root's spellings; and for a record at every refusal.
#[cfg(unix)]
#[tokio::test]
async fn a_hand_in_goes_by_the_pass_that_made_the_session() {
    let rig = Rig::new().await;
    rig.block(ALICE).await;
    let elsewhere = (41, ALICE.1, ALICE.2);
    rig.open_at(elsewhere, &rig.beside_the_project());
    let mismatch = json!({"state": "project_mismatch", "accepted": []});
    assert_eq!(rig.offer(elsewhere, "theirs", PNPM).await, mismatch);
    assert_eq!(rig.queue_rows(), [""; 0]);

    let bob = (42, ALICE.1, BOB.2);
    rig.open(bob);
    assert_eq!(rig.offer(bob, "his", PNPM).await, mismatch);
    let record = rig.row(ALICE, "his  refused_for_principal");
    assert_eq!(rig.queue_rows(), std::slice::from_ref(&record));

    let link = rig.project.with_file_name("link");
    std::os::unix::fs::symlink(&rig.project, &link).unwrap();
    let spelled = (43, ALICE.1, ALICE.2);
    rig.open_at(spelled, &link);
    assert_eq!(rig.offer(spelled, "hers", RULE).await["state"], "accepted");
    let hers = rig.row(ALICE, &format!("hers {RULE} "));
    assert_eq!(rig.queue_rows(), [record, hers]);
}

/// A session that nobody's pass made is that of the route that typed first, also where the harness goes ahead of the answer.
/// Another project's status, note, pass and delete of the id are refused, and another person's; the first's own note and pass
/// are served.
/// Capture makes no stored state. Fails for lineage that no reader asks, for a stored state of capture's own making, and
/// for a lineage question that stands ahead of the work which outlives its request.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_was_typed_first_gives_the_session_its_owner_ahead_of_any_pass() {
    for is_dropped in [false, true] {
        let rig = Rig::new().await;
        if is_dropped {
            let gate = rig.handler.capture_commit_gate.lock().unwrap();
            let mut call = Box::pin(rig.offer(ALICE, "m1", RULE));
            let mut context = std::task::Context::from_waker(std::task::Waker::noop());
            assert!(call.as_mut().poll(&mut context).is_pending());
            drop((call, gate));
            let deadline = Instant::now() + Duration::from_secs(20);
            while rig.queue_rows().is_empty() {
                assert!(Instant::now() < deadline, "the hand-in was never stored");
                tokio::task::yield_now().await;
            }
        }
        // Offered again, the message that was stored is a replay.
        assert_eq!(rig.offer(ALICE, "m1", RULE).await["state"], "accepted");
        let hers = [rig.row(ALICE, &format!("m1 {RULE} "))];
        assert_eq!(rig.queue_rows(), hers, "{is_dropped}");
        assert_eq!(rig.store.load(ALICE.1).unwrap().row_version, None);

        let elsewhere = (41, ALICE.1, ALICE.2);
        rig.open_at(elsewhere, &rig.beside_the_project());
        let bob = (42, ALICE.1, BOB.2);
        rig.open(bob);
        let refused = [ANOTHER_ROOTS_SESSION; 4];
        for other in [elsewhere, bob] {
            assert_eq!(rig.refusals(other).await, refused, "{other:?}");
        }
        let note = json!({"name": "eidnara_note", "arguments": note_write()});
        let noted = answer_on(&rig.handler, ALICE.0, note).await;
        assert!(noted.contains("Saved session note"), "{noted}");
        assert_eq!(rig.queue_rows(), hers, "{is_dropped}");
        assert_eq!(rig.store.load(ALICE.1).unwrap().row_version, None);
        let served = serve(&rig.handler, ALICE.0, ALICE.1).await;
        assert_eq!(served["committed"], true, "{served}");
        for other in [elsewhere, bob] {
            assert_eq!(rig.refusals(other).await, refused, "{other:?}");
        }
    }
}

/// Her session goes on under his name and then under hers again, with her messages in the queue and with her mark alone, as
/// where a prune took them. What was typed under his name is refused then and stores nothing once her name is back, and what
/// is typed behind it is captured. Fails for a refusal ahead of the record, by which his line becomes a memory of hers.
#[tokio::test]
async fn what_was_typed_under_his_name_is_not_captured_where_her_mark_alone_holds_the_session() {
    for has_rows in [true, false] {
        let rig = Rig::new().await;
        assert_eq!(rig.offer(ALICE, "m1", RULE).await["state"], "accepted");
        if !has_rows {
            let pruned = "DELETE FROM memory_capture_jobs";
            rig.store.execute_tag_sql_for_test(pruned).unwrap();
        }
        let bob = (42, ALICE.1, BOB.2);
        rig.open(bob);
        let mismatch = json!({"state": "project_mismatch", "accepted": []});
        let typed = [("m2", "user", PNPM), ("m3", "assistant", ASSISTANT_NOTE)];
        assert_eq!(rig.offer_all(bob, &typed).await, mismatch, "{has_rows}");
        let again = [typed[0], typed[1], ("m4", "user", THURSDAY)];
        let taken = rig.offer_all(ALICE, &again).await;
        assert_eq!(taken["jobs"].as_array().unwrap().len(), 3, "{taken}");
        let hers = has_rows.then(|| format!("m1 {RULE} "));
        let refused = ["m2", "m3"].map(|id| format!("{id}  refused_for_principal"));
        let rows = hers.into_iter().chain(refused);
        let rows = rows.chain([format!("m4 {THURSDAY} ")]);
        let rows: Vec<_> = rows.map(|rest| rig.row(ALICE, &rest)).collect();
        assert_eq!(rig.queue_rows(), rows, "{has_rows}");
    }
}

/// Her session has moved to another folder, and somebody types there under another name and is refused. The words stand in
/// the session's file, so she offers them with her own once she goes on, in the one folder or the other: they are queued
/// nowhere, and hers is, also in the new folder beside the record that the old one holds. Fails for a record in the folder
/// of the refusal alone, by which his words are queued as hers in the other, and for a record of another folder that keeps
/// her own words out.
#[tokio::test]
async fn what_was_typed_under_his_name_in_the_moved_folder_is_captured_in_neither() {
    for goes_on_in_the_new_one in [false, true] {
        let rig = Rig::new().await;
        rig.block(ALICE).await;
        let moved = rig.beside_the_project();
        let bob = (41, ALICE.1, BOB.2);
        rig.open_at(bob, &moved);
        let refused = rig.offer(bob, "his", PNPM).await;
        assert_eq!(refused["state"], "project_mismatch", "{refused}");
        let hers = if goes_on_in_the_new_one {
            let there = (42, ALICE.1, ALICE.2);
            rig.open_at(there, &moved);
            there
        } else {
            ALICE
        };
        let served = serve(&rig.handler, hers.0, hers.1).await;
        assert_eq!(served["status"], "ok", "{served}");
        let typed = [("his", "user", PNPM), ("hers", "user", RULE)];
        let taken = rig.offer_all(hers, &typed).await;
        assert_eq!(
            taken["state"], "accepted",
            "{goes_on_in_the_new_one}: {taken}"
        );
        let rows = rig.queue_rows().into_iter();
        let with_text: Vec<_> = rows
            .filter(|row| !row.contains("refused_for_principal"))
            .collect();
        let folder = if goes_on_in_the_new_one {
            &moved
        } else {
            &rig.project
        };
        let queue = kernel_routes::ProjectBinding::new(folder)
            .read_by(hers.2)
            .reader_key();
        assert_eq!(with_text, [format!("{queue} hers {RULE} ")]);
    }
}

/// What a person types while a pass of another route runs its first transform under the same id, behind the pass's lineage
/// question: the session is that person's. The pass is refused with nothing stored, and so is the next one, and the
/// owner's is served; beside the owner's own pass the message costs it nothing. Fails for a commit that
/// goes by the version of the session's stored row alone: both routes are then served the one conversation.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_typed_beside_anothers_first_pass_gives_the_session_its_one_owner() {
    // The hook stands under the session's name for the whole process.
    for (session, passes) in [
        ("typed-beside-another-project", "another project"),
        ("typed-beside-another-person", "another person"),
        ("typed-beside-her-own-pass", "her own"),
    ] {
        let rig = Rig::new().await;
        let hers = (41, session, ALICE.2);
        rig.open(hers);
        let passing = match passes {
            "another person" => (42, session, BOB.2),
            _ => (42, session, ALICE.2),
        };
        match passes {
            "another project" => rig.open_at(passing, &rig.beside_the_project()),
            _ => rig.open(passing),
        }
        let (store, reader) = (Arc::clone(&rig.store), rig.reader(hers));
        crate::transform::install_transform_attempt_hook(
            &format!("fold_authority:{session}"),
            move || {
                let route = store
                    .capture_route(session, route_lineage(&reader, None).unwrap(), || false)
                    .unwrap();
                let source = CaptureSource {
                    project: &reader.reader_key(),
                    harness: "pi",
                    session_id: session,
                    message_id: "m1",
                    role: "user",
                    text: RULE,
                };
                let beside = Default::default();
                let typed = store.enqueue_memory_capture_fragment(
                    source,
                    beside,
                    None,
                    Some(&route),
                    now_ms(),
                );
                assert!(matches!(typed.unwrap(), CaptureEnqueue::Accepted { .. }));
            },
        );
        let mut pass = request(vec![ck("x-1", 1, "Please tidy the README headings.")]);
        pass["session_id"] = json!(session);
        let first = (rig.handler)
            .handle_transform_for_test(test_route(passing.0), pass)
            .await;
        if passes == "her own" {
            assert_eq!(tool_body(first)["committed"], true);
        } else {
            let (code, message) = error_frame(first);
            assert_eq!(format!("{code}: {message}"), ANOTHER_ROOTS_SESSION);
            assert_eq!(rig.store.load(session).unwrap().row_version, None);
            assert_eq!(rig.refusals(passing).await, [ANOTHER_ROOTS_SESSION; 4]);
        }
        let served = serve(&rig.handler, hers.0, session).await;
        assert_eq!(served["status"], "ok", "{passes}: {served}");
        assert_eq!(rig.queue_rows(), [rig.row(hers, &format!("m1 {RULE} "))]);
    }
}

/// Another route's first to-do list or note lands behind a pass's lineage question: the session is the other's. It stands ahead
/// of the pass's first read of the session, which finds that row, or behind it, where the pass's commit meets the row. The
/// pass is asked about again in both and refused. Nothing of it is stored, and the owner is served; a pass of her own beside
/// her list commits. Fails for a pass that goes on from the row it finds at either place: the session then has two owners.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pass_that_anothers_first_state_overtakes_is_refused() {
    // The hook stands under the session's name for the whole process.
    for (session, passes, is_read) in [
        ("overtaken-by-a-note", "another person, a note", true),
        ("a-note-ahead-of-the-read", "another person, a note", false),
        ("overtaken-by-another-project", "another project", true),
        ("overtaken-by-another-person", "another person", true),
        ("overtaken-by-her-own-list", "her own", true),
        (
            "another-project-ahead-of-the-read",
            "another project",
            false,
        ),
        ("another-person-ahead-of-the-read", "another person", false),
        ("her-own-list-ahead-of-the-read", "her own", false),
    ] {
        let rig = Rig::new().await;
        let hers = (41, session, ALICE.2);
        rig.open(hers);
        let person = if passes.starts_with("another person") {
            BOB.2
        } else {
            ALICE.2
        };
        let passing = (42, session, person);
        match passes {
            "another project" => rig.open_at(passing, &rig.beside_the_project()),
            _ => rig.open(passing),
        }
        let (store, reader) = (Arc::clone(&rig.store), rig.reader(hers));
        let (is_a_note, root) = (passes.ends_with("a note"), rig.project.clone());
        let owned = Arc::new(Mutex::new(None));
        let (saw, stored) = (Arc::clone(&owned), Arc::clone(&rig.store));
        let first_row = move || {
            let root = root.to_str().unwrap();
            let note = memory_store::NoteInput {
                project_path: root,
                route_project_root: Some(root),
                session_id: session,
                content: RULE,
                surface_condition: None,
                anchor_block_id: None,
                now_ms: now_ms(),
            };
            // The tool refuses a note while a pass of another route runs, so this is one whose question stood ahead of it.
            if is_a_note {
                let noted = store.with_facade_command(
                    root,
                    root,
                    "notes",
                    session,
                    "eidnara_note",
                    "write",
                    None,
                    |tx| {
                        tx.insert_note_once(note, true, route_lineage(&reader, None))
                            .map(|_| b"{}".to_vec())
                    },
                );
                noted.unwrap();
            } else {
                let route = route_lineage(&reader, None);
                let set = store.set_todo_state_by_route(session, "[]", "m1", "hash", route);
                set.unwrap();
            }
            *saw.lock().unwrap() = Some(rows_of_each_table(&stored));
        };
        if is_read {
            let behind_the_read = format!("fold_authority:{session}");
            crate::transform::install_transform_attempt_hook(&behind_the_read, first_row);
        } else {
            let ahead_of_it = format!("transform_run:{session}");
            let mut hooks = rig.handler.step_hooks.lock().unwrap();
            hooks.insert(ahead_of_it, Box::new(first_row));
        }
        let mut pass = request(vec![ck("x-1", 1, "Please tidy the README headings.")]);
        pass["session_id"] = json!(session);
        let first = (rig.handler)
            .handle_transform_for_test(test_route(passing.0), pass)
            .await;
        if passes == "her own" {
            assert_eq!(tool_body(first)["committed"], true);
        } else {
            let (code, message) = error_frame(first);
            let refused = format!("{code}: {message}");
            assert_eq!(refused, ANOTHER_ROOTS_SESSION, "{session}");
            let owned = owned.lock().unwrap().take();
            assert_eq!(Some(rows_of_each_table(&rig.store)), owned, "{session}");
            let refusals = rig.refusals(passing).await;
            assert_eq!(refusals, [ANOTHER_ROOTS_SESSION; 4], "{session}");
        }
        let served = serve(&rig.handler, hers.0, session).await;
        assert_eq!(served["status"], "ok", "{passes}: {served}");
    }
}

/// A session in which she alone has typed is proven on the root as one with her pass is. So a route of the root that names
/// nobody, which no mark refuses, deletes it whole with what waits of hers, and so does her own route once the directory has
/// moved and left a link. Fails for a deletion that takes such a proof for one with nothing stored behind it: it leaves her
/// message and takes the session's owner, and refuses her where the directory moved.
#[cfg(unix)]
#[tokio::test]
async fn a_session_that_was_only_typed_in_is_deleted_whole_on_its_own_root() {
    for has_moved in [false, true] {
        let rig = Rig::new().await;
        assert_eq!(rig.offer(ALICE, "m1", RULE).await["state"], "accepted");
        let deleting = (41, ALICE.1, if has_moved { ALICE.2 } else { None });
        let project = rig.reader((0, ALICE.1, None)).reader_key();
        let her_term = rig.reader(ALICE).principal_term().unwrap().to_owned();
        if has_moved {
            let moved = rig.project.with_file_name("moved");
            std::fs::rename(&rig.project, &moved).unwrap();
            std::os::unix::fs::symlink(&moved, &rig.project).unwrap();
            rig.open_at(deleting, &moved);
        } else {
            rig.open(deleting);
        }
        let delete = json!({"method": "session.delete", "session_id": ALICE.1});
        let deleted = answer_on(&rig.handler, deleting.0, delete).await;
        assert!(deleted.contains("\"ok\":true"), "{has_moved}: {deleted}");
        // A mark for her and for nobody in each folder of the session, and for nobody alone where nobody's route deletes it.
        let mut folders = vec![project];
        if has_moved {
            let moved = rig.project.with_file_name("moved");
            folders.push(kernel_routes::ProjectBinding::new(&moved).reader_key());
        }
        let hers = has_moved.then_some(format!(":{her_term}"));
        let people: Vec<_> = [String::new()].into_iter().chain(hers).collect();
        let marks = folders.iter().flat_map(|folder| {
            (people.iter()).map(move |person| format!("{folder}{person}   dropped_by_user"))
        });
        let (mut marks, mut rows) = (marks.collect::<Vec<_>>(), rig.queue_rows());
        marks.sort();
        rows.sort();
        assert_eq!(rows, marks, "{has_moved}");
        assert!(!rig.store.knows_session(ALICE.1).unwrap(), "{has_moved}");
    }
}

/// The whole answer to `session.status` on `route`, as a consumer asks once a second, or for a user who asks.
async fn whole_status(handler: &Handler, (channel, session, _): Route, looks: bool) -> Value {
    let mut request = json!({"method": "session.status", "session_id": session});
    if looks {
        request["looks"] = json!(true);
    }
    body(
        handler
            .dispatch_value_for_test(test_route(channel), request)
            .await,
    )
}

/// What a status says of capture on `route`: ahead of a look at the user's file, and behind one.
async fn capture_said(handler: &Handler, route: Route) -> [Value; 2] {
    let poll = whole_status(handler, route, false).await;
    let asked = whole_status(handler, route, true).await;
    [poll, asked].map(|status| status["capture"].clone())
}

/// The capture rows of every session.
fn capture_rows(rig: &Rig) -> i64 {
    let count = "SELECT count(*) FROM memory_capture_jobs";
    let read = |conn: &storage::GuardedConn<'_>| conn.query_row(count, [], |row| row.get(0));
    rig.store.with_conn_for_test(read).unwrap()
}

/// A session whose capture identity is kept for another folder, or under another name or under none, has its messages
/// refused, and its first status says so, ahead of any of them and by a second handler over the same store. Nothing else in
/// the status tells of the identity or of its cause. What waits under no name is told of the queue, to every session of the
/// name alike. A no of the bind and one of the user's file stand ahead. The session on
/// its own route, and another session under the name, are told as before.
#[tokio::test]
async fn a_refused_session_says_so_from_its_first_status() {
    // Fails where a refusal is told behind a refused message alone, or behind a look alone, or of every session of a project,
    // or where a member of the status tells one cause from another.
    let rig = Rig::new().await;
    let elsewhere = rig._dir.path().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    let missing = Arc::new(MissingProducerFactory);
    let restarted = Handler::with_producer_factory_and_config(missing, capture_config());
    restarted.install_store_for_test(Arc::clone(&rig.store));
    restarted.kernel.set_expected(false);
    let refused = [json!("refused"), json!("refused")];
    let off = [json!("off"), json!("off")];
    let on = [Value::Null, json!("on")];
    for (at, (kept, root, principal)) in [
        (NOBODY, &rig.project, Some("alice")),
        (ALICE, &rig.project, None),
        (BOB, &rig.project, Some("alice")),
        (NOBODY_LATER, &elsewhere, None),
    ]
    .into_iter()
    .enumerate()
    {
        let resumed = (41 + at as u16, kept.1, principal);
        let bind = |handler: &Handler, memory_auto_capture: bool| {
            let config = DaemonConfig {
                memory_auto_capture,
                ..capture_config()
            };
            handler.bind_route(test_route(resumed.0), binding_at(root, resumed, config));
        };
        bind(&rig.handler, true);
        bind(&restarted, true);
        let mut before = whole_status(&rig.handler, resumed, false).await;
        assert_eq!(rig.offer(kept, "m1", RULE).await["state"], "accepted");
        rig.forget_lineage();
        let mut behind = whole_status(&rig.handler, resumed, false).await;
        let told = behind.as_object_mut().unwrap().remove("capture");
        assert_eq!(told, Some(json!("refused")), "{resumed:?}");
        let [_, unnamed] =
            [&mut before, &mut behind].map(|status| status["waiting_under_no_name"].take());
        let mut another = whole_status(&rig.handler, ALICE_LATER, false).await;
        let to_the_name = another["waiting_under_no_name"].take();
        let alike = principal.map_or(Value::Null, |_| to_the_name);
        assert_eq!(unnamed, alike, "{resumed:?}");
        assert_eq!(behind, before, "{resumed:?}");
        for handler in [&restarted, &rig.handler] {
            assert_eq!(capture_said(handler, resumed).await, refused, "{resumed:?}");
        }
        let answer = rig.offer(resumed, "m2", PNPM).await;
        assert_eq!(answer["state"], "project_mismatch", "{resumed:?}: {answer}");
        for told_as_before in [kept, ALICE_LATER] {
            let said = capture_said(&rig.handler, told_as_before).await;
            assert_eq!(said, on, "{told_as_before:?}");
        }
        bind(&rig.handler, false);
        assert_eq!(
            capture_said(&rig.handler, resumed).await,
            off,
            "{resumed:?}"
        );
    }
    let resumed = (41, NOBODY.1, Some("alice"));
    rig.open(resumed);
    rig.handler.capture_yeses.store(0, Ordering::SeqCst);
    // The look finds the no, and each later status goes by it.
    let found = [json!("refused"), json!("off")];
    assert_eq!(capture_said(&rig.handler, resumed).await, found);
    assert_eq!(capture_said(&rig.handler, resumed).await, off);
}

/// A session with an accepted transform in one folder is given no status in another, so none says that it is refused, until a
/// transform is accepted there. The first status behind that says so.
#[tokio::test]
async fn a_session_of_another_folder_says_that_it_is_refused_once_it_is_given_a_status() {
    // Fails where the refusal of the status is taken for an answer on capture, or where the pass ends the refusal.
    let rig = Rig::new().await;
    let elsewhere = rig._dir.path().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    let served = serve(&rig.handler, NOBODY.0, NOBODY.1).await;
    assert_eq!(served["status"], "ok", "{served}");
    assert_eq!(rig.offer(NOBODY, "m1", RULE).await["state"], "accepted");
    let moved = (41, NOBODY.1, None);
    let binding = binding_at(&elsewhere, moved, capture_config());
    rig.handler.bind_route(test_route(moved.0), binding);
    for looks in [false, true] {
        let request = json!({"method": "session.status", "session_id": moved.1, "looks": looks});
        let answer = answer_on(&rig.handler, moved.0, request).await;
        assert_eq!(answer, ANOTHER_ROOTS_SESSION, "looks: {looks}");
    }
    let served = serve(&rig.handler, moved.0, moved.1).await;
    assert_eq!(served["status"], "ok", "{served}");
    let said = capture_said(&rig.handler, moved).await;
    assert_eq!(said, [json!("refused"), json!("refused")]);
}

/// A session's id can stand in two projects. A row of the one keeps nothing of the other's session out once both have told
/// when their conversation began and it is not one, and the status says so as the queue does. Until then a transform of the
/// other's shows nothing.
#[tokio::test]
async fn a_session_that_shares_its_id_with_another_projects_is_not_called_refused() {
    // Fails where the status asks for any row of another project, and not by the queue's own rule.
    let rig = Rig::new().await;
    let [first, second] = ["1", "2"].map(|digit| json!(digit.repeat(64)));
    let theirs = rig.offer_begun(NOBODY, &first, &[("m1", "user", RULE)]);
    assert_eq!(body(theirs.await)["state"], "accepted");
    rig.forget_lineage();
    let elsewhere = rig._dir.path().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    let other = (41, NOBODY.1, None);
    let binding = binding_at(&elsewhere, other, capture_config());
    rig.handler.bind_route(test_route(other.0), binding);
    let refused = [json!("refused"), json!("refused")];
    assert_eq!(capture_said(&rig.handler, other).await, refused);
    let served = serve(&rig.handler, other.0, other.1).await;
    assert_eq!(served["status"], "ok", "{served}");
    assert_eq!(capture_said(&rig.handler, other).await, refused);
    let own = rig.offer_begun(other, &second, &[("m2", "user", PNPM)]);
    assert_eq!(body(own.await)["state"], "accepted");
    let on = [Value::Null, json!("on")];
    assert_eq!(capture_said(&rig.handler, other).await, on);
}

/// One conversation that goes on in a second project is refused there for what is typed and for what is answered. Another
/// one under its id is taken there, both of it, though the first has the session's transforms and one of them withheld a
/// text: an answer waits for no transform, which that project would be refused. Each goes its own way then, and the deletion
/// of the first leaves the second. What a transform stores counts as of the conversation that its route handed in last.
///
/// Fails for a look at the queue's rows or at the lineage alone, for an answer that waits for a transform of this project, for
/// a transform whose sources tell no beginning, and for a deletion by the id. A beginning of another form is none.
#[tokio::test]
async fn a_conversation_that_began_apart_goes_its_own_way_under_one_id() {
    let rig = Rig::new().await;
    let [first, second] = ["1", "2"].map(|digit| json!(digit.repeat(64)));
    let says = |id: &'static str| [(id, "user", RULE), ("answer", "assistant", PNPM)];
    let accepted = |outcome| {
        let answer = body(outcome);
        assert_eq!(answer["state"], "accepted", "{answer}");
        answer["jobs"].as_array().unwrap().len()
    };
    let taken = rig.offer_begun(NOBODY, &first, &[("m1", "user", RULE)]);
    assert_eq!(accepted(taken.await), 1);
    let messages = [
        capture_ingress("m1", "user", RULE, 1),
        capture_ingress("m2", "assistant", "It is written.", 2),
    ];
    let mut window = serde_json::to_value(capture_transform_request(&messages)).unwrap();
    window["session_id"] = json!(NOBODY.1);
    let served = call_transform_request_on_channel(&rig.handler, NOBODY.0, window).await;
    assert_eq!(served["status"], "ok", "{served}");
    rig.handler.tasks.close();
    rig.handler.tasks.wait().await;
    rig.handler.tasks.reopen();
    assert!(
        rig.queue_rows()
            .iter()
            .any(|row| row.contains("It is written."))
    );
    let withheld = "UPDATE cache_state SET meta=json_set(meta,'$.has_withheld',json('true'))";
    rig.store.execute_tag_sql_for_test(withheld).unwrap();

    let other = (41, NOBODY.1, None);
    rig.open_at(other, &rig.beside_the_project());
    for malformed in [json!(1), json!("1"), json!("A".repeat(64)), Value::Null] {
        let refused = rig.offer_begun(other, &malformed, &says("m1")).await;
        assert_eq!(error_code(refused), "invalid_params", "{malformed}");
    }
    let mismatch = json!({"state": "project_mismatch", "accepted": []});
    for id in ["m1", "m3"] {
        let same = rig.offer_begun(other, &first, &says(id)[..1]).await;
        assert_eq!(body(same), mismatch, "{id}");
    }
    let apart = rig.offer_begun(other, &second, &says("m1")).await;
    assert_eq!(accepted(apart), 2);
    let on = rig
        .offer_begun(NOBODY, &first, &[("m4", "user", PNPM)])
        .await;
    assert_eq!(accepted(on), 1);

    let delete = json!({"method": "session.delete", "session_id": NOBODY.1});
    let deleted = answer_on(&rig.handler, NOBODY.0, delete).await;
    assert!(deleted.contains("true"), "{deleted}");
    let left = rig.queue_rows();
    let key = kernel_routes::ProjectBinding::new(&rig.beside_the_project());
    let its = left.iter().filter(|row| row.starts_with(key.digest()));
    assert_eq!(
        its.count(),
        3,
        "two messages and the record of the beginning: {left:?}"
    );
    assert!(
        !left.iter().any(|row| row.contains("It is written.")),
        "{left:?}"
    );
}

/// A drop of what waits keeps the session's capture identity, and so does a message that a model has read: the session stays
/// refused under another name. A status deletes no identity, also where it is due. Behind the prune that does, the same
/// route is told that capture is on, and its message is taken.
#[tokio::test]
async fn a_session_with_no_waiting_message_is_still_refused() {
    // Fails where the status asks for a message that waits, or for one that no model has read, or keeps its answer.
    let rig = Rig::new().await;
    assert_eq!(rig.offer(NOBODY, "m1", RULE).await["state"], "accepted");
    assert_eq!(rig.drops(NOBODY, (false, false), None).await["count"], 1);
    rig.state(NOBODY_LATER, ("m1", "user", RULE), |_| fact(RULE))
        .await;
    assert_eq!(rig.status(NOBODY)["pending"], 0);
    assert_eq!(rig.status(NOBODY)["completed"], 1);
    let refused = [json!("refused"), json!("refused")];
    let resumed =
        [(41, NOBODY.1), (42, NOBODY_LATER.1)].map(|(at, session)| (at, session, Some("alice")));
    for route in resumed {
        rig.open(route);
        assert_eq!(
            capture_said(&rig.handler, route).await,
            refused,
            "{route:?}"
        );
        let answer = rig.offer(route, "m2", PNPM).await;
        assert_eq!(answer["state"], "project_mismatch", "{route:?}: {answer}");
    }
    let old =
        "UPDATE memory_capture_jobs SET created_at_ms=1,abandoned_at_ms=MIN(abandoned_at_ms,1)";
    rig.store.execute_tag_sql_for_test(old).unwrap();
    for route in resumed {
        assert_eq!(
            capture_said(&rig.handler, route).await,
            refused,
            "{route:?}"
        );
    }
    // The two messages refused above each left the record of its refusal, which is due with the identity beside it.
    assert_eq!(capture_rows(&rig), 4);
    let pruned = rig.store.prune_terminal_memory_captures(now_ms()).unwrap();
    assert_eq!(pruned, 4);
    for route in resumed {
        let on = [Value::Null, json!("on")];
        assert_eq!(capture_said(&rig.handler, route).await, on, "{route:?}");
        let answer = rig.offer(route, "m2", PNPM).await;
        assert_eq!(answer["state"], "accepted", "{route:?}: {answer}");
    }
}

/// A refused session's messages are asked of the store only where capture would take them. One that was said ahead of the
/// last change of the user's file is passed over with an `accepted` that names no job, and one said behind it is a mismatch.
/// Neither is queued, and the status says that the session is refused beside both.
#[tokio::test]
async fn a_refused_sessions_message_that_capture_passes_over_is_no_mismatch() {
    // Fails where an `accepted` with no job is taken for the end of the refusal.
    let rig = Rig::new().await;
    assert_eq!(rig.offer(NOBODY, "m1", RULE).await["state"], "accepted");
    let resumed = (41, NOBODY.1, Some("alice"));
    rig.open(resumed);
    rig.handler
        .capture_changed_ms
        .store(1_000, Ordering::SeqCst);
    // The mismatch leaves the record of its refusal beside the session's message: a second row, which holds no text.
    for (said_at, answered, rows) in [
        (900, json!({"state": "accepted", "jobs": []}), 1),
        (
            now_ms(),
            json!({"state": "project_mismatch", "accepted": []}),
            2,
        ),
    ] {
        let message = json!({"id": "m2", "role": "user", "text": PNPM, "created_at_ms": said_at});
        let request =
            json!({"method": "memory.capture", "session_id": resumed.1, "messages": [message]});
        let route = test_route(resumed.0);
        let answer = rig.handler.handle_memory_capture(route, &request).await;
        assert_eq!(body(answer), answered);
        assert_eq!(capture_rows(&rig), rows);
        assert_eq!(rig.status(NOBODY)["pending"], 1);
        let status = whole_status(&rig.handler, resumed, false).await;
        assert_eq!(status["capture"], "refused");
    }
}

/// A refused session is called that also where its key is not the daemon's for a model that the user's file names, or the
/// address at which its harness calls the provider is not the kept one. A status says nothing of capture for these otherwise.
/// Capture is off for them ahead of the store's question, so the message is answered `disabled`, and nothing is queued.
#[tokio::test]
async fn a_refused_session_whose_key_or_address_withholds_capture_is_answered_disabled() {
    // Fails where the store is asked behind the session's keys.
    use host_runtime::{AddressDifference, CredentialDifference, RouteDifferences};
    const ASKED: &str = "anthropic";
    let key = keys_found([(ASKED, CredentialDifference::Differs)]);
    let address = RouteDifferences {
        addresses: [(ASKED, AddressDifference::Differs)].into(),
        ..Default::default()
    };
    for differs in [key, address] {
        let rig = Rig::new().await;
        assert_eq!(rig.offer(NOBODY, "m1", RULE).await["state"], "accepted");
        let config = DaemonConfig {
            model_chain: vec![format!("{ASKED}/claude-sonnet-5")],
            ..capture_config()
        };
        let named = crate::config::CaptureModels::Named {
            chain: config.model_chain.clone().into(),
            reading: Default::default(),
            reviewers: Vec::new(),
        };
        *rig.handler.named_models.lock().unwrap() = [named].into();
        for (session, says) in [
            (NOBODY.1, [json!("refused"), json!("refused")]),
            ("not-captured", [Value::Null, Value::Null]),
        ] {
            let route = (41, session, Some("alice"));
            let mut identity = kernel_route_fixtures::route_identity(&rig.project, "pi", session);
            identity.principal = route.2.map(str::to_owned);
            let project = kernel_routes::ProjectBinding::new(&rig.project);
            let load = (Arc::new(config.clone()), project);
            rig.handler
                .bind_session(test_route(route.0), identity, Some(&differs), load);
            let said = capture_said(&rig.handler, route).await;
            assert_eq!(said, says, "{session}: {differs:?}");
            let answer = rig.offer(route, "m2", PNPM).await;
            assert_eq!(
                answer,
                json!({"state": "disabled"}),
                "{session}: {differs:?}"
            );
            assert_eq!(capture_rows(&rig), 1, "{session}: {differs:?}");
        }
    }
}

/// A refused session is called that also where the user's file gave no answer in time. Where the store does not answer
/// whether it is refused, a status says nothing.
#[tokio::test]
async fn a_refusal_stands_ahead_of_a_look_with_no_answer_and_an_unread_one_says_nothing() {
    // Fails where the store is asked behind the word of the look, or where a question that failed counts as no refusal.
    use crate::memory_capture::switch::CaptureWord;
    let rig = Rig::new().await;
    assert_eq!(rig.offer(NOBODY, "m1", RULE).await["state"], "accepted");
    let says = async |session: &'static str, looked: CaptureWord| {
        let route = (41, session, Some("alice"));
        let binding = binding_at(&rig.project, route, capture_config());
        let said = rig.handler.capture_says(Some(looked), &rig.store, &binding);
        said.await
    };
    assert_eq!(
        says(NOBODY.1, CaptureWord::Unanswered).await,
        Some("refused")
    );
    let other = says(NOBODY_LATER.1, CaptureWord::Unanswered).await;
    assert_eq!(other, Some("unanswered"));

    let yes = rig.handler.capture_consent.word();
    assert_eq!(says(NOBODY_LATER.1, yes.clone()).await, Some("on"));
    let lost = "ALTER TABLE memory_capture_jobs RENAME TO lost";
    rig.store.execute_tag_sql_for_test(lost).unwrap();
    assert_eq!(says(NOBODY_LATER.1, yes).await, None);
    let no = CaptureWord::No { unread: false };
    assert_eq!(says(NOBODY_LATER.1, no).await, Some("off"));
}

/// The lease of a route that is gone waits for a claim of its own queue. A claim of another name's queue, or of the one
/// that names nobody, gets none of it.
#[tokio::test]
async fn a_gone_routes_lease_is_taken_by_a_claim_of_its_own_queue_alone() {
    let rig = Rig::new().await;
    assert_eq!(rig.offer(ALICE, "m1", RULE).await["state"], "accepted");
    let left = rig.next(ALICE).await;
    assert_eq!(left["state"], "work", "{left}");
    end_backoffs(&rig.store);
    rig.handler.unbind_route(test_route(ALICE.0));
    for other in [BOB, NOBODY] {
        assert_eq!(rig.next(other).await["state"], "ready", "{other:?}");
    }
    let taken = rig.next(ALICE_LATER).await;
    assert_eq!(taken["state"], "work", "{taken}");
    assert_ne!(taken["lease"], left["lease"]);
}

/// The bound of 1,024 pending sources counts the sources of each principal of a project apart, and those of the routes
/// that name nobody. A message that was refused in her session under bob's name is a replay in her full queue.
#[tokio::test]
async fn a_full_queue_refuses_its_own_routes_and_no_other_queue_of_the_project() {
    let rig = Rig::new().await;
    let project = rig.reader(ALICE).reader_key();
    rig.offer(ALICE, "m0", RULE).await;
    let bob = (44, ALICE.1, BOB.2);
    rig.open(bob);
    assert_eq!(
        rig.offer(bob, "typed", PNPM).await["state"],
        "project_mismatch"
    );
    for index in 0..1_024 {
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
    let both = [("typed", "user", PNPM), ("new", "user", PNPM)];
    let named = memory_store::memory_capture::job_ids_for_test(&project, "pi", ALICE.1, &both[..1]);
    let full = json!({"state": "queue_full", "accepted": named});
    assert_eq!(rig.offer_all(ALICE, &both).await, full);
    for other in [BOB, NOBODY] {
        let taken = rig.offer(other, "m1", PNPM).await;
        assert_eq!(taken["state"], "accepted", "{other:?}: {taken}");
    }
}

/// With no route of its queue, a source that no model has read expires, though another queue's enqueue brings the prune.
/// One with a frozen plan stays, and no other queue's claim publishes it. A claim of its own queue does, once a route
/// of it opens, and the deletion of its session on a route of that queue removes one that stands. An earlier build queued the
/// session's messages and gave it no lineage,
/// so a deletion on a route that names nobody takes the row that names nobody and leaves hers. Fails for a deletion that
/// takes each person's rows of the project.
#[tokio::test]
async fn a_queue_that_no_route_opens_keeps_its_frozen_plans_until_one_does_or_their_session_goes() {
    for comes_back in [true, false] {
        leave_a_frozen_plan(comes_back).await;
    }
}

async fn leave_a_frozen_plan(comes_back: bool) {
    let rig = Rig::new().await;
    for (id, text) in [("m1", RULE), ("m2", PNPM)] {
        assert_eq!(rig.offer(ALICE, id, text).await["state"], "accepted");
    }
    rig.forget_lineage();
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
    let plan = statement_plan(RULE);
    let kept = rig.store.prepare_memory_capture(frozen.row(), &plan);
    assert!(kept.unwrap().is_some());

    let bobs = rig.reader(BOB).reader_key();
    let late = now_ms() + CAPTURE_UNASKED_MAX_AGE_MS;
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
    let counts = || {
        let status = rig.store.memory_capture_status(&project).unwrap();
        (
            status.pending,
            status.prepared,
            status.failed,
            status.completed,
        )
    };
    assert_eq!(counts(), (1, 1, 1, 0));
    for other in [BOB, NOBODY] {
        rig.next(other).await;
        assert_eq!(counts(), (1, 1, 1, 0), "{other:?}");
        assert_eq!(rig.rows_of(RULE), [], "{other:?}");
    }
    if comes_back {
        rig.open(ALICE_LATER);
        rig.next(ALICE_LATER).await;
        assert_eq!(counts(), (0, 0, 1, 1));
        // The plan's statement stands under her scope with her name, and under no other.
        let hers = rig.reader(ALICE).reader_id();
        let rows = rig.rows_of(RULE);
        assert_eq!(rows.len(), 2, "{rows:?}");
        for (_, scope, said) in rows {
            assert_eq!((scope, said), (hers.clone(), by("alice")));
        }
        return;
    }
    let nobodys = rig.reader(NOBODY).reader_key();
    // No hand-in puts it beside hers: a row of the project under another name refuses one.
    let row = format!(
        "INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms)
         VALUES ('unnamed','{nobodys}','pi','{}','m0','user','{PNPM}',1);",
        ALICE.1
    );
    rig.store.execute_tag_sql_for_test(&row).unwrap();
    let unnamed = || {
        let status = rig.store.memory_capture_status(&nobodys);
        status.unwrap().pending
    };
    assert_eq!(unnamed(), 1);
    // What bob types in her session is refused, and leaves a record in each of the two queues that hold it.
    let bob = (44, ALICE.1, BOB.2);
    rig.open(bob);
    assert_eq!(
        rig.offer(bob, "m3", PNPM).await["state"],
        "project_mismatch"
    );
    let records = || -> Vec<String> {
        let queues =
            "SELECT project FROM memory_capture_jobs WHERE message_id='m3' ORDER BY project";
        let read = |conn: &storage::GuardedConn<'_>| {
            conn.prepare(queues)?
                .query_map([], |row| row.get(0))?
                .collect()
        };
        rig.store.with_conn_for_test(read).unwrap()
    };
    assert_eq!(records(), [nobodys.clone(), project.clone()]);
    for (route, left, recorded) in [
        ((43, ALICE.1, None), (1, 1, 1, 0), vec![project.clone()]),
        (ALICE, (0, 0, 0, 0), vec![]),
    ] {
        rig.open(route);
        let request = json!({"method": "session.delete", "session_id": ALICE.1});
        let core = &rig.handler.core;
        let deleted = core
            .handle_session_delete_value(test_route(route.0), &request)
            .await;
        assert_eq!(body(deleted)["ok"], true);
        assert_eq!((counts(), unnamed()), (left, 0), "{route:?}");
        assert_eq!(records(), recorded, "{route:?}");
        // The list goes by the project, so neither what waits of hers nor what expired is named to her, and nobody else of
        // the project is captured under the id.
        rig.open(ALICE);
        rig.open(bob);
        let held = rig.store.memory_capture_status(&bobs).unwrap();
        for (person, id, text) in [
            (ALICE, "m1", RULE),
            (ALICE, "m2", PNPM),
            (ALICE, "m3", PNPM),
            (bob, "m1", RULE),
        ] {
            let again = rig.offer(person, id, text).await;
            let nothing = json!({"state": "accepted", "jobs": []});
            assert_eq!(again, nothing, "{route:?}: {person:?} {id}");
        }
        assert_eq!((counts(), unnamed()), (left, 0), "{route:?}: offered again");
        assert_eq!(records(), recorded, "{route:?}: offered again");
        assert_eq!(rig.store.memory_capture_status(&bobs).unwrap(), held);
    }
    assert_eq!(rig.rows_of(RULE), []);
}

/// Behind the delete of alice's route a message of the session that was said ahead of it is passed over where she offers it,
/// or a route that names nobody, and gets its job where bob does, whose own it is: also where the delete took a row of his,
/// as it does where the session is proven on the project. Fails for a mark that goes by the id or by the project alone.
#[tokio::test]
async fn a_delete_of_hers_keeps_no_earlier_message_of_his_out() {
    for takes_his in [false, true] {
        let rig = Rig::new().await;
        let (nobody, bob) = ((43, ALICE.1, None), (44, ALICE.1, BOB.2));
        rig.open(nobody);
        rig.open(bob);
        rig.queued_at(&rig.reader(bob).reader_key(), ALICE.1, "his", 1);
        if takes_his {
            let core = CoreState::empty();
            let passed = rig
                .store
                .commit(ALICE.1, None, &core, &ModuleMeta::default());
            passed.unwrap();
            let root = format!(
                "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('{}','{}',1);",
                ALICE.1,
                canonical_root(&rig.project).display()
            );
            rig.store.execute_tag_sql_for_test(&root).unwrap();
        }
        let request = json!({"method": "session.delete", "session_id": ALICE.1});
        let deleted = rig
            .handler
            .core
            .handle_session_delete_value(test_route(ALICE.0), &request);
        assert_eq!(body(deleted.await)["ok"], true);
        let waits = || {
            let his = rig
                .store
                .memory_capture_status(&rig.reader(bob).reader_key());
            his.unwrap().pending
        };
        assert_eq!(waits(), i64::from(!takes_his));
        let hers = [rig.reader(ALICE).reader_key()];
        let marked = rig
            .store
            .session_deleted_at(ALICE.1, &hers)
            .unwrap()
            .unwrap();
        for (route, jobs) in [(ALICE, 0), (nobody, 0), (bob, 1)] {
            let request = json!({"method": "memory.capture", "session_id": ALICE.1, "messages": [
                {"id": "m1", "role": "user", "text": RULE, "created_at_ms": marked}]});
            let answer = rig
                .handler
                .handle_memory_capture(test_route(route.0), &request);
            let answer = body(answer.await);
            assert_eq!(answer["state"], "accepted", "{route:?}: {answer}");
            let named = answer["jobs"].as_array().map(Vec::len);
            assert_eq!(named, Some(jobs), "{route:?}, takes his: {takes_his}");
        }
        assert_eq!(waits(), 1 + i64::from(!takes_his));
    }
}

/// Behind the delete of a route that names nobody a message that was said ahead of it is passed over where such a route
/// offers it, and gets its job where alice does, whose own it is. Fails for a mark that each person of the project meets.
#[tokio::test]
async fn a_delete_that_names_nobody_keeps_no_earlier_message_of_hers_out() {
    let rig = Rig::new().await;
    let nobody = (43, ALICE.1, None);
    rig.open(nobody);
    let request = json!({"method": "session.delete", "session_id": ALICE.1});
    let deleted = rig
        .handler
        .core
        .handle_session_delete_value(test_route(nobody.0), &request);
    assert_eq!(body(deleted.await)["ok"], true);
    for (route, jobs) in [(nobody, 0), (ALICE, 1)] {
        let request = json!({"method": "memory.capture", "session_id": ALICE.1, "messages": [
            {"id": "m1", "role": "user", "text": RULE, "created_at_ms": 1}]});
        let answer = rig
            .handler
            .handle_memory_capture(test_route(route.0), &request);
        let answer = body(answer.await);
        assert_eq!(answer["state"], "accepted", "{route:?}: {answer}");
        assert_eq!(
            answer["jobs"].as_array().map(Vec::len),
            Some(jobs),
            "{route:?}"
        );
    }
}

/// The status of a session counts what waits in the queue of its route, and dates it.
#[tokio::test]
async fn a_status_counts_and_dates_what_waits_in_the_routes_own_queue() {
    // Fails where the status counts by the project alone.
    let rig = Rig::new().await;
    for (route, id, at_ms) in [
        (ALICE, "m1", 5),
        (ALICE, "m2", 6),
        (BOB, "m1", 7),
        (NOBODY, "m1", 8),
    ] {
        rig.offered_at(route, id, at_ms);
    }
    for (route, waits) in [
        (ALICE_LATER, json!({"count": 2, "oldest_at_ms": 5})),
        (BOB_LATER, json!({"count": 1, "oldest_at_ms": 7})),
        (NOBODY_LATER, json!({"count": 1, "oldest_at_ms": 8})),
    ] {
        let request = json!({"method": "session.status", "session_id": route.1});
        let status = rig
            .handler
            .handle_session_status_value(test_route(route.0), &request);
        assert_eq!(body(status.await)["waiting_messages"], waits, "{route:?}");
    }
}

/// What was queued ahead of the name is told to the sessions of the name, also behind a restart of the daemon.
#[tokio::test]
async fn a_named_sessions_status_tells_what_waits_under_no_name() {
    // Fails where a status tells of the route's own queue alone, counts no answer of the agent, or carries
    // `in_other_sessions` beside the count.
    let rig = Rig::new().await;
    rig.offered_at(NOBODY, "m1", 8);
    let status = rig.session_status(ALICE).await;
    let told = json!({"count": 1, "oldest_at_ms": 8});
    assert_eq!(status["waiting_under_no_name"], told, "{status}");
    let answer = CaptureSource {
        project: &rig.reader(NOBODY_LATER).reader_key(),
        harness: "pi",
        session_id: NOBODY_LATER.1,
        message_id: "m2",
        role: "assistant",
        text: ASSISTANT_NOTE,
    };
    rig.queue(answer, 9);
    let told = json!({"count": 2, "oldest_at_ms": 8});
    let status = rig.session_status(ALICE).await;
    assert_eq!(status["waiting_under_no_name"], told, "{status}");

    let rig = rig.restarted().await;
    for route in [ALICE_LATER, BOB] {
        let keeps_to_session = DaemonConfig {
            capture_keeps_to_session: true,
            ..capture_config()
        };
        rig.open_with(route, keeps_to_session);
        let status = rig.session_status(route).await;
        assert_eq!(status["waiting_under_no_name"], told, "{route:?}: {status}");
    }
    // The count stands while capture is off too, where the status words another way to have them read.
    let off = DaemonConfig {
        memory_auto_capture: false,
        ..capture_config()
    };
    rig.open_with(ALICE, off);
    let status = rig.session_status(ALICE).await;
    assert_eq!(status["capture"], "off", "{status}");
    assert_eq!(status["waiting_under_no_name"], told, "{status}");
}

/// Neither another person's queue nor that of another project or harness is told, and a route that names nobody has its
/// own queue in `waiting_messages`.
#[tokio::test]
async fn a_status_tells_nothing_of_another_persons_queue() {
    // Fails where the count goes over every name, every project or every harness.
    let rig = Rig::new().await;
    rig.offered_at(ALICE, "m1", 5);
    let elsewhere = kernel_routes::ProjectBinding::new(&rig.project.join("other"));
    rig.queued_at(&elsewhere.reader_key(), "plain-elsewhere", "m1", 6);
    let source = CaptureSource {
        project: &rig.reader(NOBODY).reader_key(),
        harness: "opencode",
        session_id: "plain-opencode",
        message_id: "m1",
        role: "user",
        text: RULE,
    };
    rig.queue(source, 7);
    for route in [ALICE_LATER, BOB, NOBODY] {
        let status = rig.session_status(route).await;
        let told = status.get("waiting_under_no_name");
        assert_eq!(told, None, "{route:?}: {status}");
    }
    rig.offered_at(NOBODY, "m1", 8);
    let status = rig.session_status(BOB).await;
    let told = json!({"count": 1, "oldest_at_ms": 8});
    assert_eq!(status["waiting_under_no_name"], told, "{status}");
    assert_eq!(status.get("waiting_messages"), None, "{status}");
    let status = rig.session_status(ALICE_LATER).await;
    let hers = json!({"count": 1, "oldest_at_ms": 5});
    assert_eq!(status["waiting_messages"], hers, "{status}");
    assert_eq!(status["waiting_under_no_name"], told, "{status}");
    let on_opencode = SessionBinding {
        principal: Some("alice".to_owned()),
        ..binding_with_harness(rig.project.to_str().unwrap(), "opencode", "alice-opencode")
    };
    let hers: Route = (38, "alice-opencode", Some("alice"));
    rig.handler.bind_route(test_route(hers.0), on_opencode);
    let status = rig.session_status(hers).await;
    let there = json!({"count": 1, "oldest_at_ms": 7});
    assert_eq!(status["waiting_under_no_name"], there, "{status}");
    let status = rig.session_status(NOBODY_LATER).await;
    assert_eq!(status.get("waiting_under_no_name"), None, "{status}");
    assert_eq!(status["waiting_messages"], told, "{status}");
}

/// A session with a name tells of the queue of no name and reads nothing of it: a route that names nobody alone does.
#[tokio::test]
async fn what_a_named_sessions_status_tells_is_leased_by_a_route_of_no_name_alone() {
    // Fails where a route that names a person takes the queue of no name.
    let rig = Rig::new().await;
    rig.offered_at(NOBODY, "m1", now_ms());
    let told = rig.session_status(ALICE).await["waiting_under_no_name"].clone();
    assert_eq!(told["count"], 1, "{told}");
    for route in [ALICE, ALICE_LATER, BOB] {
        assert_eq!(rig.next(route).await["state"], "ready", "{route:?}");
        let status = rig.session_status(route).await;
        assert_eq!(status["waiting_under_no_name"], told, "{route:?}: {status}");
    }
    assert_eq!(rig.next(NOBODY_LATER).await["state"], "work");
}

/// The status counts each part of a long message that waits under no name, and none of the older sources there that wait
/// for no model any more.
#[tokio::test]
async fn a_named_status_counts_the_parts_that_wait_beside_older_sources_that_do_not() {
    // Fails where the count takes a frozen, a completed or an abandoned source, or takes a message for one source.
    let rig = Rig::new().await;
    let project = rig.reader(NOBODY).reader_key();
    let freeze = |id: &str, at_ms: i64| {
        rig.offered_at(NOBODY, id, at_ms);
        let jobs = rig.store.pending_memory_captures(&project, "pi", now_ms());
        let mut jobs = jobs.unwrap().into_iter();
        let job = jobs.find(|job| job.message_id == id).unwrap();
        let plan = statement_plan(RULE);
        let kept = rig.store.prepare_memory_capture(job.row(), &plan);
        assert!(kept.unwrap().is_some(), "{id}");
        job
    };
    let begun_ms = now_ms() - HOUR_MS;
    // The drop stands ahead of the plans, since it takes a frozen source too.
    rig.offered_at(NOBODY, "abandoned", begun_ms + 2);
    let dropped = rig.drops(NOBODY, (false, false), None).await;
    assert_eq!(dropped["count"], 1, "{dropped}");
    freeze("frozen", begun_ms);
    let completed = freeze("completed", begun_ms + 1);
    let done = rig.store.complete_memory_capture(completed.row(), 1);
    assert!(done.unwrap());
    let counted = rig.store.memory_capture_status(&project).unwrap();
    let held = (counted.prepared, counted.completed);
    assert_eq!(held, (1, 1));
    let error: Option<String> = rig.stored(NOBODY, "abandoned", "last_error");
    assert!(error.is_some());
    let status = rig.session_status(ALICE).await;
    assert_eq!(status.get("waiting_under_no_name"), None, "{status}");

    let long = format!("{RULE} {PNPM}");
    let digest = "a".repeat(64);
    for (part, range) in [(0, 0..RULE.len()), (1, RULE.len()..long.len())] {
        let source = CaptureSource {
            project: &project,
            harness: "pi",
            session_id: NOBODY.1,
            message_id: &format!("{digest}:{}", range.start),
            role: "user",
            text: &long[range.clone()],
        };
        let beside = BesideFragment::of(&long, range);
        let at_ms = begun_ms + 10 + part;
        let taken = (rig.store).enqueue_memory_capture_fragment(source, beside, None, None, at_ms);
        assert!(matches!(taken.unwrap(), CaptureEnqueue::Accepted { .. }));
    }
    let told = json!({"count": 2, "oldest_at_ms": begun_ms + 10});
    let status = rig.session_status(ALICE).await;
    assert_eq!(status["waiting_under_no_name"], told, "{status}");
}

/// A session that comes back with a name behind a restart is told of what it queued itself while it had none, and is not
/// given it.
#[tokio::test]
async fn a_session_that_takes_a_name_is_told_of_its_own_source_of_no_name_and_not_given_it() {
    // Fails where the session's own sources follow it into the queue of its name.
    let rig = Rig::new().await;
    let at_ms = now_ms();
    rig.offered_at(NOBODY, "m1", at_ms);
    let rig = rig.restarted().await;
    let named = (NOBODY.0, NOBODY.1, Some("alice"));
    rig.open(named);
    let told = json!({"count": 1, "oldest_at_ms": at_ms});
    let status = rig.session_status(named).await;
    assert_eq!(status["waiting_under_no_name"], told, "{status}");
    assert_eq!(rig.next(named).await["state"], "ready");
    rig.open(NOBODY_LATER);
    assert_eq!(rig.next(NOBODY_LATER).await["state"], "work");
}

/// A status whose count cannot be read is given without the member.
#[tokio::test]
async fn a_status_that_cannot_count_what_waits_under_no_name_says_nothing_of_it() {
    // Fails where a count that fails ends the status, or is told as a count of zero.
    let rig = Rig::new().await;
    rig.offered_at(NOBODY, "m1", 8);
    let status = rig.session_status(ALICE).await;
    assert_eq!(status["waiting_under_no_name"]["count"], 1, "{status}");
    // The index goes behind the status's read of the session, so that read is a good one.
    let store = Arc::clone(&rig.store);
    let drop_index = move || {
        let dropped = store.execute_tag_sql_for_test("DROP INDEX idx_memory_capture_pending");
        dropped.unwrap();
    };
    *rig.handler.status_snapshot_hook.lock().unwrap() = Some(Box::new(drop_index));
    let status = rig.session_status(ALICE).await;
    assert_eq!(status["ok"], true, "{status}");
    assert_eq!(status.get("waiting_under_no_name"), None, "{status}");
    let project = rig.reader(NOBODY).reader_key();
    assert!(rig.store.unprepared_in_queue(&project, "pi").is_err());
}

/// The seven days of a queue hold behind an hour of its own routes' asks, and not behind those of any other queue's.
#[tokio::test]
async fn an_hour_of_asks_on_another_names_routes_expires_nothing_of_hers() {
    // Fails where the asks are kept by the project, or where an enqueue expires by its own seven days elsewhere.
    let rig = Rig::new().await;
    let now = now_ms();
    rig.offered_at(ALICE, "old", now - 8 * DAY_MS);
    for other in [BOB, NOBODY] {
        assert_eq!(rig.next(other).await["state"], "ready", "{other:?}");
    }
    // An enqueue expires nothing behind a clock that jumped by days, so the first only gives the next its reading.
    for (hours, route) in [(1, BOB), (2, BOB), (3, NOBODY), (4, ALICE_LATER)] {
        rig.offered_at(route, &format!("at {hours}"), now + hours * HOUR_MS);
        let given_up: Option<String> = rig.stored(ALICE, "old", "last_error");
        assert_eq!(given_up, None, "{hours} hours on");
    }
    assert_eq!(rig.next(ALICE_LATER).await["state"], "work");
    rig.offered_at(ALICE_LATER, "at 5", now + 5 * HOUR_MS);
    let given_up: Option<String> = rig.stored(ALICE, "old", "last_error");
    assert_eq!(given_up.as_deref(), Some("source_expired"));
}

/// Bob's message is past its 30 days in a project and a harness where alice's sessions alone asked for work within the day.
/// An enqueue of hers and a pass of the daemon each end it, and her next answer counts it as one that waited elsewhere.
#[tokio::test]
async fn what_expires_in_another_names_queue_is_counted_as_elsewhere() {
    for by_a_pass in [false, true] {
        let rig = Rig::new().await;
        let now = now_ms();
        rig.offered_at(BOB, "old", now - 31 * DAY_MS);
        assert_eq!(rig.next(ALICE).await["state"], "ready");
        rig.offered_at(ALICE, "reading", now);
        if by_a_pass {
            let ended = rig.store.sweep_memory_captures(now + HOUR_MS);
            assert_eq!(ended.unwrap(), 1);
        } else {
            rig.offered_at(ALICE, "an hour on", now + HOUR_MS);
        }
        let given_up: Option<String> = rig.stored(BOB, "old", "last_error");
        assert_eq!(given_up.as_deref(), Some("source_expired"));
        let answer = rig.next(ALICE_LATER).await;
        assert_eq!(answer["given_up"], 1, "{answer}");
        assert_eq!(answer["given_up_elsewhere"], 1, "{answer}");
    }
}

/// A call that the route's own switch answers `disabled` is no ask that lets a source expire by its seven days.
#[tokio::test]
async fn an_hour_of_disabled_calls_expires_nothing_by_its_seven_days() {
    // Fails where the ask is kept ahead of that switch, or where a status that counts the queue of no name is kept as an
    // ask of it.
    let rig = Rig::new().await;
    let now = now_ms();
    let queues = [ALICE, BOB, NOBODY];
    for route in queues {
        rig.offered_at(route, "old", now - 8 * DAY_MS);
        let off = DaemonConfig {
            memory_auto_capture: false,
            ..capture_config()
        };
        rig.open_with(route, off);
        assert_eq!(rig.next(route).await["state"], "disabled", "{route:?}");
    }
    let told = rig.session_status(ALICE).await["waiting_under_no_name"].clone();
    assert_eq!(told["count"], 1, "{told}");
    let mut at_ms = now + HOUR_MS;
    rig.offered_at(ALICE, "reading", at_ms);
    for asks in [false, true] {
        for route in queues {
            if asks {
                rig.open(route);
                assert_eq!(rig.next(route).await["state"], "work", "{route:?}");
            }
            at_ms += HOUR_MS;
            rig.offered_at(route, &format!("asks {asks}"), at_ms);
            let abandoned: Option<i64> = rig.stored(route, "old", "abandoned_at_ms");
            assert_eq!(abandoned, asks.then_some(at_ms), "{route:?}, asks {asks}");
        }
    }
}

/// With no model to read it, what waits is dated by the oldest source of the route's own queue.
#[tokio::test]
async fn a_claim_with_no_chain_dates_the_oldest_source_of_its_own_queue() {
    // Fails where the date is that of the project's oldest source.
    let rig = Rig::new().await;
    rig.offered_at(ALICE, "m1", 5);
    rig.offered_at(BOB, "m1", 9);
    for (route, state, oldest) in [
        (ALICE, "pending", Some(5)),
        (BOB, "pending", Some(9)),
        (NOBODY, "ready", None),
    ] {
        let config = DaemonConfig {
            model_chain: Vec::new(),
            ..capture_config()
        };
        rig.open_with(route, config);
        let answer = rig.next(route).await;
        assert_eq!(answer["state"], state, "{route:?}: {answer}");
        let told = answer.get("oldest_unread_at_ms").cloned();
        assert_eq!(told, oldest.map(|at_ms| json!(at_ms)), "{route:?}");
    }
}

/// The answer to an extraction that reached no model is dated so too, and not at all where nothing waits there any more.
#[tokio::test]
async fn a_call_that_reached_no_model_is_dated_by_what_still_waits_in_its_own_queue() {
    // Fails where the date is that of the project's oldest source, or that of the batch that was out.
    const UNREACHED: &str = "provider_unavailable";
    let rig = Rig::new().await;
    rig.offered_at(BOB, "m1", 5);
    rig.offered_at(NOBODY, "m1", 6);
    rig.offered_at(ALICE, "m1", 9);
    let work = rig.next(ALICE).await;
    let answer = end_without_answer(&rig.handler, ALICE.0, ALICE.1, &work, UNREACHED).await;
    assert_eq!(answer["oldest_unread_at_ms"], 9, "{answer}");

    end_backoffs(&rig.store);
    let work = rig.next(ALICE).await;
    let dropped = rig.drops(ALICE_LATER, (false, false), None).await;
    assert_eq!(dropped["count"], 1, "{dropped}");
    let answer = end_without_answer(&rig.handler, ALICE.0, ALICE.1, &work, UNREACHED).await;
    assert_eq!(answer, json!({"state": "pending"}));
}

/// The yes to a count drops nothing on a route of another name, or on one that names nobody where the count named one.
#[tokio::test]
async fn a_yes_to_a_count_under_one_name_drops_nothing_under_another_or_none() {
    // Fails where the count signs the project and the harness alone. Hers is queued last, so her count covers all three.
    let rig = Rig::new().await;
    for route in [BOB, NOBODY, ALICE] {
        rig.offered_at(route, "m1", 5);
    }
    for (counted, all, others) in [
        (ALICE, true, &[BOB, NOBODY][..]),
        (ALICE, false, &[BOB, NOBODY]),
        (NOBODY, false, &[ALICE]),
    ] {
        let count = rig.drops(counted, (all, true), None).await;
        assert_eq!(count["count"], 1, "{counted:?}, all {all}");
        for other in others {
            let answer = rig
                .drops(*other, (all, false), Some(&count["through"]))
                .await;
            assert_eq!(answer["state"], "outdated", "{counted:?} {all} {other:?}");
        }
    }
    for route in [ALICE, BOB, NOBODY] {
        assert_eq!(rig.status(route)["pending"], 1, "{route:?}");
    }
}

/// A drop in one project says how much waits in the others that one with `all` would take too: what waits there under
/// another name is no part of it.
#[tokio::test]
async fn a_drop_in_one_project_counts_elsewhere_what_waits_under_its_own_name() {
    // Fails where the drop counts every other queue of the harness.
    let rig = Rig::new().await;
    let other = kernel_routes::ProjectBinding::new(&rig.project.join("other"));
    let hers = other.read_by(Some("alice")).reader_key();
    rig.queued_at(&hers, "alice-elsewhere", "m1", 5);
    for (route, elsewhere) in [(BOB, 0), (NOBODY, 0), (ALICE, 1)] {
        rig.offered_at(route, "m1", 6);
        let dropped = rig.drops(route, (false, false), None).await;
        assert_eq!(dropped["elsewhere"], elsewhere, "{route:?}: {dropped}");
    }
}

/// A claim sets the far end of a pause in the queue of its own route alone. The ends of the other queues stand until a
/// claim of theirs.
#[tokio::test]
async fn a_claim_sets_the_far_pause_of_the_sources_own_queue_alone() {
    // Fails where the claim sets the pauses of the project and the harness.
    let rig = Rig::new().await;
    let far = now_ms() + 7 * HOUR_MS;
    for route in [ALICE, BOB, NOBODY] {
        rig.offered_at(route, "m1", 5);
    }
    let pause = format!("UPDATE memory_capture_jobs SET paused_until_ms={far}");
    rig.store.execute_tag_sql_for_test(&pause).unwrap();
    let ends =
        || [BOB, NOBODY, ALICE].map(|route| rig.stored::<i64>(route, "m1", "paused_until_ms"));
    let mut expected = [far; 3];
    for (at, route) in [BOB, NOBODY, ALICE_LATER].into_iter().enumerate() {
        let before = now_ms();
        assert_eq!(rig.next(route).await["state"], "pending", "{route:?}");
        let claimed = before..=now_ms();
        expected[at] = ends()[at];
        assert!(claimed.contains(&(expected[at] - 6 * HOUR_MS)), "{route:?}");
        assert_eq!(ends(), expected, "{route:?}");
    }
}

/// An operator's delete of the project's memory abandons what waits in the queue of each name and of nobody, on whatever
/// route it comes, and nothing of a name's queue in another project.
#[tokio::test]
async fn a_projects_delete_abandons_what_waits_under_each_name() {
    // Fails where the delete looks for the project's own key alone.
    let rig = Rig::new().await;
    let queues = [ALICE, BOB, NOBODY];
    for route in queues {
        rig.offered_at(route, "m1", 5);
    }
    let other = kernel_routes::ProjectBinding::new(&rig.project.join("other"));
    let hers = other.read_by(Some("alice")).reader_key();
    rig.queued_at(&hers, "alice-elsewhere", "m1", 5);
    let root = rig.project.canonicalize().unwrap();
    let delete = vec![json!({"op": "erase_project", "operator_id": "operator-1"})];
    let request = kernel_route_fixtures::commit_request(&root, BOB.1, "delete", delete, vec![]);
    let answer = rig
        .handler
        .dispatch_value_for_test(test_route(BOB.0), request);
    let answer = body(answer.await);
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    for route in queues {
        let ended: Option<String> = rig.stored(route, "m1", "last_error");
        assert_eq!(ended.as_deref(), Some("project_deleted"), "{route:?}");
        assert_eq!(rig.stored::<String>(route, "m1", "text"), "", "{route:?}");
    }
    let (left, _) = rig.store.unprepared_in_queue(&hers, "pi").unwrap();
    assert_eq!(left, 1, "her queue in the other project");
}

/// `docs/host-wire-protocol.md` gives a capture work item 90 seconds.
#[tokio::test]
async fn a_capture_work_item_has_the_wire_documents_90_seconds() {
    let rig = Rig::new().await;
    assert_eq!(rig.offer(NOBODY, "m1", RULE).await["state"], "accepted");
    let work = rig.next(NOBODY).await;
    assert_eq!(work["max_duration_ms"], 90_000, "{work}");
}

/// A session of a route that names `principal`, or nobody, in a project whose owner recorded the authority for reviews and
/// whose gate is open.
async fn reviewed_session(
    producer: &Arc<ProducerState>,
    principal: Option<&str>,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(producer), default_test_config()).await;
    let root = project.to_str().unwrap();
    let mut bound = binding(root, "ses");
    bound.principal = principal.map(str::to_owned);
    handler.bind_route(test_route(7), bound);
    activate_module_authority(&store, "ctx", "git:p", root, "memories");
    let open = crate::memory_reviewer::lifecycle::ActivationState::Open;
    handler.memory_reviewer_status.set_activation(open);
    (handler, store, dir)
}

/// The History Summarizer hands the fact set of a session whose route names its person to no review of the project,
/// where a pass fires the run and where a wrap-up does. Under an authority that the root's owner recorded and an open
/// gate, it stages that of a session that names nobody. A run that awaited its answer when the daemon stopped goes by the
/// route that takes it up again.
#[tokio::test]
async fn a_named_sessions_fact_set_is_handed_to_no_review_of_the_project() {
    // Fails where one of the three places builds its target whatever the route names.
    for (principal, staged) in [(None, 1), (Some("alice"), 0)] {
        for starts in ["a pass", "a wrap-up", "a restart"] {
            let case = format!("{starts}, {principal:?}");
            let producer = Arc::new(ProducerState::default());
            let (handler, store, _dir) = reviewed_session(&producer, principal).await;
            let fact = "[s1:0-7] A rule of the session.";
            *producer.next_fact.lock().unwrap() = Some(fact.to_owned());
            if starts == "a wrap-up" {
                cache_wrapup_messages(&handler, wrapup_messages(80, 800));
                let wrapup = json!({"method": "session.wrapup", "session_id": "ses"});
                let answer = body(handler.dispatch_value(test_route(7), wrapup).await);
                assert_eq!(answer["disposition"], "completed", "{case}: {answer}");
            } else {
                if starts == "a restart" {
                    let output = history_summarizer_output_with_fact(1, 3, fact);
                    producer.outputs.lock().unwrap().push_back(output);
                    seed_awaiting(&store, &big_messages());
                }
                call_transform(&handler, big_messages()).await;
            }
            first_segment_title(&store).await;
            wait_for_idle(&store).await;
            let jobs = store.ready_memory_reviewer_jobs("git:p", 8, now_ms());
            let run = store.load("ses").unwrap().meta.history_summarizer;
            let told = run.memory_reviewer_nonadmission.latest;
            assert_eq!(jobs.unwrap().len(), staged, "{case}: {told:?}");
        }
    }
}

/// A run that has reserved its review job is settled on a route that names a person as on any other: it has the target by
/// which its reservation is looked up. Here the job is gone, so the run ends.
#[tokio::test]
async fn a_run_that_reserved_its_review_is_settled_on_a_named_route() {
    // Fails where the recovery of such a run goes by the route's name: the run then keeps its reservation for a day.
    let (handler, store, _dir) = reviewed_session(&Arc::default(), Some("alice")).await;
    seed_history_summarizer_phase(&store, HistorySummarizerPhase::Publishing);
    seed_retained_reservation(&store);
    let answer = call_transform(&handler, big_messages()).await;
    assert_eq!(answer["history_summarizer"]["no_fire"], "recovering");
    wait_for_reattach_to_finish(&handler).await;
    let run = store.load("ses").unwrap().meta.history_summarizer;
    assert_eq!(run.state, HistorySummarizerPhase::Idle, "{run:?}");
}

/// A pass on `route` of a window with one failed command, through the handler, which finds the binding of the route.
async fn pass_with_a_failed_command(rig: &Rig, (channel, session, _): Route) {
    use super::super::source_capture_tests::{pass_on, pi_request};
    let window = command_window(session, &[failed_run("call-1", "cargo test -p api", 1_000)]);
    let rows: Vec<Value> = (window.native_messages.unwrap().iter())
        .map(|row| Value::clone(row))
        .collect();
    let mut request = pi_request(&rows, "base-1");
    request["session_id"] = json!(session);
    pass_on(&rig.handler, test_route(channel), request).await;
    rig.handler.tasks.close();
    rig.handler.tasks.wait().await;
}

/// A failed command of a session whose route names its person is recorded for nobody: the record would stand under the
/// project, where another person's session finds it, as it finds that of a session that names nobody.
#[tokio::test]
async fn a_named_sessions_failed_command_is_no_fact_of_the_project() {
    // Fails where the recorder asks the session's switches alone.
    for (writes, found) in [(NOBODY, true), (ALICE, false)] {
        let rig = Rig::new().await;
        rig.open_with(writes, failure_config());
        pass_with_a_failed_command(&rig, writes).await;
        for reader in [BOB, writes] {
            let page = rig.page(reader).await;
            assert_eq!(!page.is_empty(), found, "{writes:?}, {reader:?}: {page:?}");
        }
    }
}

/// The route of the pass is asked, and no other route of the session: a pass under a name writes nothing and settles
/// nothing while a route that names nobody is open too, so a pass on that one then writes the one fact of the same
/// window, which another person's page holds.
#[tokio::test]
async fn a_later_pass_under_no_name_writes_the_failed_command_of_a_named_one() {
    // Fails where the gate asks the session's first or newest route, or any of them, and where a named pass settles calls.
    let rig = Rig::new().await;
    let unnamed = (45, ALICE.1, None);
    for route in [ALICE, unnamed] {
        rig.open_with(route, failure_config());
    }
    for (route, held) in [(ALICE, 0), (unnamed, 1), (ALICE, 1)] {
        pass_with_a_failed_command(&rig, route).await;
        assert_eq!(rig.page(BOB).await.len(), held, "{route:?}");
    }
}
