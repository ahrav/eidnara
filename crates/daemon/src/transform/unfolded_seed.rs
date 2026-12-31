//! A state sync that adopts a boundary stores no m0, and the first pass that folds composes it. A primary session's pass
//! that defers ahead of that one is served an m0 of its own, which holds the history up to the boundary that the pass
//! keeps and no memory, and of which nothing is stored.

use memory_store::{MemoryStore, ModuleDropSeedRow, ModuleStateSyncRequest, StoredHistorySegment};

use super::tests::{
    canonical_read, comp, item, m0_bytes, pctx, req, served_bytes, store, switched, tail_ids,
    with_usage,
};
use super::*;

const SESSION: &str = "seeded";
const PROFILES: [SerializerProfile; 4] = [
    SerializerProfile::OwnedLlmRunner,
    SerializerProfile::ClaudeCodeAnthropic,
    SerializerProfile::Pi,
    SerializerProfile::OpencodeAiSdk,
];
const FIRST: &str = "Laid the base.";
const SECOND: &str = "Built the walls.";
const LATER: &str = "Raised the roof.";
const DOCUMENT: &str = "Two storeys and a cellar.";

/// A session that a state sync seeded with [`FIRST`] over messages 1 to 5 and [`SECOND`] over 6 to 10, at the end of
/// the second, and with a drop, whose unit the seed does store.
struct Seeded {
    _dir: tempfile::TempDir,
    store: MemoryStore,
    ctx: ProducerContext<'static>,
    profile: SerializerProfile,
}

impl Seeded {
    fn new(profile: SerializerProfile) -> Self {
        let seeded = Self::empty(profile);
        seeded.sync(Some("m10#0"), &summaries(1));
        seeded
    }

    /// The store and the route of the session, with nothing of it stored yet.
    fn empty(profile: SerializerProfile) -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("ARCHITECTURE.md"), DOCUMENT).unwrap();
        let project = String::leak(dir.path().to_str().unwrap().to_string());
        let mut ctx = pctx("git:proj", project, 1);
        ctx.document_reads = Some(Box::leak(Box::default()));
        Self {
            store: store(dir.path()),
            _dir: dir,
            ctx,
            profile,
        }
    }

    fn sync(&self, boundary: Option<&str>, history_segments: &[StoredHistorySegment]) {
        let meta = self.stored().1;
        let drop = ModuleDropSeedRow {
            block_id: "m3#0".to_string(),
            related_block_ids: vec![],
            drop_mode: "full".to_string(),
            payload: None,
        };
        self.store
            .apply_authority_state_sync(ModuleStateSyncRequest {
                session_id: SESSION,
                project_path: "git:proj",
                shadow_generation: meta.shadow_generation,
                expected_shadow_seq: meta.shadow_seq,
                seed_boundary_id: boundary,
                drop_seeds: boundary.map_or(&[], |_| std::slice::from_ref(&drop)),
                drop_seed_skipped: 0,
                strip_seeds: &[],
                strip_seed_skipped: 0,
                reasoning_cleared_through_tag: None,
                history_segments,
                user_profile: &[],
                user_profile_present: false,
                workspace: None,
                workspace_present: false,
                last_todo_state: None,
                project_memory_epoch: None,
                user_profile_version: None,
                pending_agent_drops: &[],
                pending_agent_drops_skipped: 0,
                user_hint_seeds: &[],
                auto_search_hint_skipped: 0,
                user_hints_replace_session: false,
                note_nudge_anchors: None,
                todo_synthetic_anchor: None,
                todo_synthetic_anchor_present: false,
                emergency_latches: None,
                pending_compaction_marker: None,
                deferred_execute_state: None,
                channel2_nudge_state: None,
                acked_watermarks: Value::Null,
            })
            .unwrap();
    }

    fn stored(&self) -> (CoreState, ModuleMeta) {
        let loaded = self.store.load(SESSION).unwrap();
        (loaded.core, loaded.meta)
    }

    fn rewrite_meta(&self, edit: impl FnOnce(&mut ModuleMeta)) {
        let loaded = self.store.load(SESSION).unwrap();
        let mut meta = loaded.meta.clone();
        edit(&mut meta);
        self.store
            .commit(SESSION, loaded.row_version, &loaded.core, &meta)
            .unwrap();
    }

    /// A request over `mids`, which declares the end of a summary or none.
    fn request(&self, mids: &[&str], declared: Option<(&str, i64)>) -> TransformRequest {
        let messages = (1..).zip(mids).map(|(at, mid)| item(mid, at, "live"));
        let mut request = with_usage(req(SESSION, "cfg", messages.collect()), 1_000, 200_000);
        request.serializer_profile = self.profile.wire_id().to_string();
        request.boundary = Some(declared.map(boundary));
        request
    }

    fn pass(&self, request: &TransformRequest) -> TransformResponse {
        transform(&self.store, request, &self.ctx).unwrap()
    }

    /// A pass that defers ahead of the seed's first fold, held to what it leaves: the shape of the seed and no text or
    /// read of the m0 that it served.
    fn deferred(&self, request: &TransformRequest) -> TransformResponse {
        let seed = self.stored();
        assert_eq!(seed.0.frozen_units.len(), 1, "{:?}", self.profile);
        let answer = self.pass(request);
        assert_eq!(answer.action, "SOFT+", "{:?}", self.profile);
        assert!(answer.reconcile_pending, "{:?}", self.profile);
        let (core, meta) = self.stored();
        assert_eq!(core.frozen_units, seed.0.frozen_units);
        assert_eq!(core.boundary_id, seed.0.boundary_id, "{:?}", self.profile);
        assert!(meta.bootstrap_seed_fold_pending, "{:?}", self.profile);
        let marks = |meta: &ModuleMeta| (meta.coverage_ordinal, meta.folded_history_segment_seq);
        assert_eq!(marks(&meta), marks(&seed.1), "{:?}", self.profile);
        assert_eq!(meta.project_memory, None, "{:?}", self.profile);
        let row = format!("{core:?} {meta:?}");
        assert!(!row.contains(DOCUMENT), "{:?}: {row}", self.profile);
        let reads = crate::project_docs::take_reads(self.ctx.document_reads);
        assert!(reads.is_none(), "{:?}", self.profile);
        answer
    }

    /// The first pass that folds, which clears the mark and stores its m0.
    fn folded(&self, request: &TransformRequest) -> TransformResponse {
        let answer = self.pass(request);
        assert_eq!(answer.action, "HARD", "{:?}", self.profile);
        assert!(!answer.reconcile_pending, "{:?}", self.profile);
        let (core, meta) = self.stored();
        assert!(!meta.bootstrap_seed_fold_pending, "{:?}", self.profile);
        let m0 = core.frozen_units.iter().find(|unit| unit.key == "m0");
        assert_eq!(m0.unwrap().frozen_payload, m0_bytes(&answer));
        assert!(crate::project_docs::take_reads(self.ctx.document_reads).is_some());
        answer
    }
}

/// Names a content of the message `m10` that no request brings.
fn fail_the_anchor(meta: &mut ModuleMeta) {
    meta.anchor_block_id = Some("m10#0".to_string());
    meta.anchor_content_hash = Some("0".repeat(64));
    meta.ordinal_continuation_base = Some(9);
    meta.descent_completed = true;
}

/// [`FIRST`] and [`SECOND`], numbered from `sequence`.
fn summaries(sequence: i64) -> [StoredHistorySegment; 2] {
    [
        comp(sequence, 1, 5, "m5", FIRST),
        comp(sequence + 1, 6, 10, "m10", SECOND),
    ]
}

fn boundary((mid, sequence): (&str, i64)) -> BoundaryAnchor {
    BoundaryAnchor {
        mid: mid.to_string(),
        sequence,
    }
}

/// The m0 that `answer` leads with.
fn leading_m0(answer: &TransformResponse) -> &str {
    let first = answer.messages().first();
    assert!(
        first.is_some_and(|message| message.meta.synthetic),
        "the answer's first message is no m0; it serves {:?}",
        tail_ids(answer)
    );
    m0_bytes(answer)
}

/// The history block of the m0 that `answer` leads with.
fn history(answer: &TransformResponse) -> &str {
    let m0 = leading_m0(answer);
    let block = m0.split_once("<session-history>").expect(m0).1;
    block.split_once("</session-history>").expect(m0).0
}

#[test]
fn a_seeded_session_that_defers_ahead_of_its_first_fold_is_served_its_history() {
    // The window begins at the end of the first summary and says so, or it is whole and declares nothing.
    let windows = [
        (&["m5", "n6", "n7"][..], Some(("m5", 1))),
        (&["m1", "m2", "m3", "m4", "m5", "n6", "n7"][..], None),
    ];
    for (profile, (window, declared)) in PROFILES
        .into_iter()
        .flat_map(|profile| windows.map(|window| (profile, window)))
    {
        let case = format!("{profile:?}, {declared:?}");
        let s = Seeded::new(profile);
        let reverted = s.request(window, declared);
        // A request of a session that was switched removes no summary, so its pass defers on the revert.
        let deferred = s.deferred(&switched(reverted.clone()));
        let served = history(&deferred);
        assert!(served.contains(FIRST), "{case}: {served}");
        assert!(!served_bytes(&deferred).contains(SECOND), "{case}");
        assert!(m0_bytes(&deferred).contains(DOCUMENT), "{case}");
        assert_eq!(tail_ids(&deferred), ["n6", "n7"], "{case}");
        // The answer names the end of its own history, and the store keeps the adopted boundary until the fold.
        assert_eq!(deferred.boundary, Some(Some(boundary(("m5", 1)))));
        assert_eq!(deferred.boundary_id, "m10#0", "{case}");

        let folded = s.folded(&reverted);
        assert_eq!(history(&folded), served, "{case}");
        assert_eq!(tail_ids(&folded), tail_ids(&deferred), "{case}");
        assert_eq!(folded.boundary, Some(Some(boundary(("m5", 1)))));
    }
}

/// A request that shows a revert to a session whose anchor fails its check: the window is served whole, and m0 ends
/// where the revert does all the same.
#[test]
fn a_seeded_session_that_defers_on_a_revert_and_a_failed_anchor_is_served_what_the_revert_keeps() {
    for profile in PROFILES {
        let s = Seeded::new(profile);
        s.rewrite_meta(fail_the_anchor);
        let deferred = s.deferred(&s.request(&["m5", "n6"], Some(("m5", 1))));
        let reason = Some("lineage_anchor_mismatch");
        assert_eq!(deferred.materialize_reason.as_deref(), reason);
        assert!(history(&deferred).contains(FIRST), "{profile:?}");
        assert!(!served_bytes(&deferred).contains(SECOND), "{profile:?}");
        assert_eq!(tail_ids(&deferred), ["m5", "n6"], "{profile:?}");
    }
}

/// The control: the pass of an ordinary request removes what its window disproves and folds at once.
#[test]
fn a_seeded_session_folds_at_once_on_the_revert_of_an_ordinary_request() {
    for profile in PROFILES {
        let s = Seeded::new(profile);
        let folded = s.folded(&s.request(&["m5", "n6", "n7"], Some(("m5", 1))));
        assert!(history(&folded).contains(FIRST), "{profile:?}");
        assert!(!served_bytes(&folded).contains(SECOND), "{profile:?}");
        assert_eq!(tail_ids(&folded), ["n6", "n7"], "{profile:?}");
        let kept = s.store.load_history_segments(SESSION).unwrap();
        assert_eq!(kept.len(), 1, "{profile:?}");
    }
}

#[test]
fn a_seeded_session_that_defers_ahead_of_its_first_fold_at_a_failed_anchor_is_served_its_history() {
    for profile in PROFILES {
        for is_later_stored in [false, true] {
            let s = Seeded::new(profile);
            s.rewrite_meta(fail_the_anchor);
            let window = s.request(&["m10", "t11"], Some(("m10", 2)));
            let first = s.deferred(&window);
            let reason = Some("lineage_anchor_mismatch");
            assert_eq!(first.materialize_reason.as_deref(), reason, "{profile:?}");
            let served = history(&first);
            for summary in [FIRST, SECOND] {
                assert_eq!(served.matches(summary).count(), 1, "{profile:?}: {served}");
            }
            assert_eq!(tail_ids(&first), ["m10", "t11"], "{profile:?}");
            if is_later_stored {
                s.sync(None, &[comp(3, 11, 11, "t11", LATER)]);
            }
            let second = s.deferred(&window);
            assert_eq!(m0_bytes(&second), m0_bytes(&first), "{profile:?}");
            assert!(!served_bytes(&second).contains(LATER), "{profile:?}");

            s.rewrite_meta(ModuleMeta::forget_lineage_continuation);
            let folded = s.folded(&window);
            if is_later_stored {
                assert!(history(&folded).contains(LATER), "{profile:?}");
            } else {
                assert_eq!(history(&folded), served, "{profile:?}");
            }
        }
    }
}

/// A revert that keeps no summary keeps none of sequence 0 either. Without a lineage anchor such a request is passed
/// through as it came, so the session has one.
#[test]
fn a_seeded_session_that_defers_on_a_revert_to_no_summary_is_served_none() {
    for profile in PROFILES {
        let s = Seeded::empty(profile);
        s.sync(Some("m10#0"), &summaries(0));
        s.rewrite_meta(|meta| meta.anchor_block_id = Some("m1#0".to_string()));
        let reverted = s.request(&["x1", "x2"], None);
        let deferred = s.deferred(&switched(reverted.clone()));
        let folded = s.folded(&reverted);
        for answer in [&deferred, &folded] {
            assert!(leading_m0(answer).contains(DOCUMENT), "{profile:?}");
            assert_eq!(tail_ids(answer), ["x1", "x2"], "{profile:?}");
            for summary in [FIRST, SECOND] {
                assert!(!served_bytes(answer).contains(summary), "{profile:?}");
            }
        }
    }
}

#[test]
fn a_seeded_session_that_defers_is_served_no_memory_whether_memory_is_on_or_off() {
    const RULE: &str = "Paint nothing blue.";
    const HABIT: &str = "Prefers short commit subjects.";
    for profile in PROFILES {
        for is_on in [true, false] {
            let mut s = Seeded::new(profile);
            let user = "INSERT INTO user_memories (id, content, status, promoted_at) VALUES (1, ?1, 'active', 1)";
            s.store
                .with_fenced_conn_for_test(|tx| tx.execute(user, [HABIT]))
                .unwrap();
            s.ctx.memory_enabled = is_on;
            s.ctx.project_memory = canonical_read(9, &[("mem_rule", "PROJECT_RULES", RULE)]);
            let reverted = s.request(&["m5", "n6"], Some(("m5", 1)));

            let deferred = s.deferred(&switched(reverted.clone()));
            assert!(history(&deferred).contains(FIRST), "{profile:?}, {is_on}");
            let messages = deferred.messages();
            assert_eq!(messages.len(), 2, "m0 and n6 alone: {profile:?}, {is_on}");
            for memory in [RULE, HABIT] {
                assert!(!served_bytes(&deferred).contains(memory), "{memory}");
            }
            assert_eq!(deferred.project_memory, None, "{profile:?}, {is_on}");

            let folded = s.folded(&reverted);
            for memory in [RULE, HABIT] {
                let is_served = m0_bytes(&folded).contains(memory);
                assert_eq!(is_served, is_on, "{profile:?}: {memory}");
            }
            assert_eq!(folded.project_memory.is_some(), is_on, "{profile:?}");
        }
    }
}

/// A subagent reads its own messages alone. Its first request takes the seeded history away and the mark with it. The
/// last one runs with the mark set again, so that what keeps the m0 out is the rule and not the lack of a seed.
#[test]
fn a_seeded_subagent_that_defers_is_served_its_window_alone() {
    for profile in PROFILES {
        let s = Seeded::new(profile);
        let mut request = s.request(&["m9", "m10", "t11"], None);
        request.is_subagent = true;
        let refused = transform(&s.store, &request, &s.ctx);
        let is_refused = matches!(refused, Err(TransformError::BoundaryUnknown));
        assert!(is_refused, "{profile:?}: {refused:?}");
        for is_mark_set in [false, true] {
            s.rewrite_meta(|meta| meta.bootstrap_seed_fold_pending |= is_mark_set);
            let answer = s.pass(&request);
            assert_eq!(answer.action, "SOFT+", "{profile:?}");
            assert_eq!(tail_ids(&answer), ["m9", "m10", "t11"], "{profile:?}");
            assert_eq!(answer.messages().len(), 3, "{profile:?}");
            let is_marked = s.stored().1.bootstrap_seed_fold_pending;
            assert_eq!(is_marked, is_mark_set, "{profile:?}");
        }
    }
}

/// The control: a session that no state sync seeded defers on its first pass, and nothing says that its stored history
/// stands for messages that its window lacks.
#[test]
fn a_session_never_seeded_that_defers_on_its_first_pass_is_served_its_window_alone() {
    for profile in PROFILES {
        let s = Seeded::empty(profile);
        s.store
            .replace_history_segments(SESSION, &summaries(1))
            .unwrap();
        // A descent that recorded no anchor fails the anchor's check at every pass.
        s.rewrite_meta(|meta| meta.descent_completed = true);
        let answer = s.pass(&s.request(&["m1", "m2"], None));
        assert_eq!(answer.action, "SOFT+", "{profile:?}");
        assert!(answer.reconcile_pending, "{profile:?}");
        assert_eq!(tail_ids(&answer), ["m1", "m2"], "{profile:?}");
        assert_eq!(answer.messages().len(), 2, "{profile:?}");
    }
}
