//! KD-E02 on the additive path: a Pi or OpenCode pass keeps m0 across a project-memory epoch
//! while m0's inventory is still served; a disable, a withdrawn inventory, a missing inventory,
//! a project move, the folding path, and Claude Code keep the epoch's HARD.

use memory_store::MemoryStore;

use super::tests::{canonical_read, item, pctx, req, store, with_usage};
use super::*;

const FIRST: (&str, &str, &str) = ("mem_first", "PROJECT_RULES", "First rule.");
const SECOND: (&str, &str, &str) = ("mem_second", "PROJECT_RULES", "Second rule.");
const PROFILE: &str = "Prefers short commit subjects.";
const NATIVE: [&str; 2] = ["pi", "opencode-aisdk"];
type Outcome<'a> = (&'a str, Option<&'a str>, Option<&'a str>);
const HARD_EPOCH: Outcome<'_> = ("HARD", Some("project_memory_epoch"), None);
const HELD: Outcome<'_> = ("SOFT+", None, Some(HELD_PROJECT_MEMORY_EPOCH));
const STEADY: Outcome<'_> = ("SOFT+", None, None);

/// A session of `profile` whose first pass rendered `first`; `folds` false sends every pass to
/// the additive path.
struct Session {
    _dir: tempfile::TempDir,
    store: MemoryStore,
    ctx: ProducerContext<'static>,
    profile: &'static str,
    cfg: &'static str,
    first: TransformResponse,
}

impl Session {
    /// A session whose first pass rendered `FIRST` read at commit 5.
    fn new(profile: &'static str, folds: bool) -> Self {
        Self::first_read(profile, folds, canonical_read(5, &[FIRST]))
    }

    fn first_read(profile: &'static str, folds: bool, first: Option<CanonicalMemoryRead>) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
        ctx.fold_authority.eidnara_folds = folds;
        ctx.project_memory = first;
        let mut session = Self {
            store: store(dir.path()),
            _dir: dir,
            ctx,
            profile,
            cfg: "cfg",
            first: TransformResponse::session_busy(),
        };
        session
            .store
            .with_fenced_conn_for_test(|tx| {
                tx.execute(
                    "INSERT INTO user_memories (id, content, status, promoted_at)
                     VALUES (1, ?1, 'active', 1)",
                    [PROFILE],
                )?;
                Ok(())
            })
            .unwrap();
        session.first = session.pass(1_000);
        assert_eq!(outcome(&session.first).0, "HARD", "{profile}");
        session
    }

    /// A pass at `input_tokens` of 200,000: 1,000 defers, 150,000 passes the execute threshold.
    fn pass(&self, input_tokens: u64) -> TransformResponse {
        let messages = vec![item("u1", 1, "live prompt")];
        let mut request = with_usage(req("epoch", self.cfg, messages), input_tokens, 200_000);
        request.serializer_profile = self.profile.to_string();
        transform(&self.store, &request, &self.ctx).unwrap()
    }

    fn meta(&self) -> ModuleMeta {
        self.store.load("epoch").unwrap().meta
    }

    /// The in-session m1 digest of the store's inputs with `memory` as the memory revision.
    fn digest(&self, memory: Option<u64>) -> u64 {
        crate::m1_compose::m1_revision_signal_timed(
            &self.store,
            "git:proj",
            "epoch",
            0,
            true,
            None,
            None,
        )
        .unwrap()
        .in_session_revision(memory)
    }

    fn frozen_revision(&self) -> Option<u64> {
        self.meta()
            .project_memory
            .and_then(|frozen| frozen.revision())
    }

    /// Rewrites the stored core with `edit`, as a store written by another build holds it.
    fn rewrite_core(&self, edit: impl FnOnce(&mut CoreState)) {
        let loaded = self.store.load("epoch").unwrap();
        let mut core = loaded.core.clone();
        edit(&mut core);
        let version = loaded.row_version;
        self.store
            .commit("epoch", version, &core, &loaded.meta)
            .unwrap();
    }
}

fn outcome(response: &TransformResponse) -> Outcome<'_> {
    (
        response.action.as_str(),
        response.materialize_reason.as_deref(),
        response.project_memory_epoch.as_deref(),
    )
}

fn served(response: &TransformResponse) -> String {
    serde_json::to_string(response.messages()).unwrap()
}

/// A kernel that no longer serves a fact of any m0 inventory at commit 9.
fn withdrawn_by_9(_inventory: &MemoryInventory, read: i64) -> bool {
    read < 9
}

fn withheld() -> Option<CanonicalMemoryRead> {
    let outcome = crate::kernel_routes::KernelOutcome::unavailable(
        crate::kernel_routes::UnavailableReason::StoreStarting,
    );
    Some(CanonicalMemoryRead::Withheld(outcome))
}

#[test]
fn an_epoch_between_injected_revisions_keeps_m0_and_reports_it_held_once() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        let frozen = s.meta();
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let held = s.pass(1_000);
        assert_eq!(outcome(&held), HELD, "{profile}");
        // Every row is served byte for byte.
        assert_eq!(served(&held), served(&s.first), "{profile}");
        let meta = s.meta();
        assert_eq!(meta.project_memory, frozen.project_memory, "{profile}");
        assert!(meta.m1_external_revision != frozen.m1_external_revision);
        let next = s.pass(1_000);
        assert_eq!((outcome(&next), next.committed), (STEADY, false));
        assert_eq!(served(&next), served(&s.first), "{profile}");
    }
}

#[test]
fn a_disable_or_a_withdrawn_inventory_rebuilds_m0_and_a_withheld_read_changes_nothing() {
    for profile in NATIVE {
        let mut off = Session::new(profile, false);
        off.ctx.memory_enabled = false;
        off.ctx.project_memory = None;
        let rebuilt = off.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(!served(&rebuilt).contains("First rule."), "{profile}");

        // A fact m0's inventory holds is no longer served at the pinned read's commit.
        let mut removed = Session::new(profile, false);
        removed.ctx.memory_inventory_served = &withdrawn_by_9;
        removed.ctx.project_memory = canonical_read(9, &[SECOND]);
        let rebuilt = removed.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        let bytes = served(&rebuilt);
        assert!(bytes.contains("Second rule.") && !bytes.contains("First rule."));

        let mut kept = Session::new(profile, false);
        let frozen = kept.meta();
        kept.ctx.project_memory = withheld();
        let pass = kept.pass(150_000);
        assert_eq!(outcome(&pass), STEADY, "{profile}");
        assert_eq!(served(&pass), served(&kept.first), "{profile}");
        let meta = kept.meta();
        assert_eq!(meta.m1_external_revision, frozen.m1_external_revision);
        assert_eq!(meta.project_memory, frozen.project_memory, "{profile}");
    }
}

#[test]
fn every_pass_with_a_newer_read_checks_the_inventory_whether_or_not_the_block_moved() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        // A newer read of the same block whose inventory is still served is steady and writes
        // nothing.
        s.ctx.project_memory = canonical_read(7, &[FIRST]);
        let checked = s.pass(1_000);
        assert_eq!((outcome(&checked), checked.committed), (STEADY, false));
        // The same block, read after the fact was withdrawn.
        s.ctx.memory_inventory_served = &withdrawn_by_9;
        s.ctx.project_memory = canonical_read(9, &[FIRST]);
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
    }
}

#[test]
fn a_missing_inventory_or_one_of_another_project_takes_the_hard() {
    for profile in NATIVE {
        let mut legacy = Session::new(profile, false);
        legacy.rewrite_core(|core| {
            core.frozen_units
                .retain(|unit| unit.key != M0_INVENTORY_KEY)
        });
        legacy.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        assert_eq!(outcome(&legacy.pass(1_000)), HARD_EPOCH, "{profile}");
        let unit = m0_inventory(&legacy.store.load("epoch").unwrap().core);
        assert_eq!(
            unit.map(|unit| unit.project),
            Some(legacy.ctx.memory_project.to_owned())
        );

        // A move to another project rebuilds m0 with no epoch, also on a withheld read.
        for read in [canonical_read(5, &[FIRST]), withheld()] {
            let mut moved = Session::new(profile, false);
            moved.ctx.memory_project = "another-project";
            moved.ctx.project_memory = read;
            assert_eq!(outcome(&moved.pass(1_000)), HARD_EPOCH, "{profile}");
        }
    }
}

#[test]
fn a_stored_inventory_reads_back_as_written_and_an_oversized_one_is_left_out() {
    let s = Session::new("pi", false);
    let id = |seed: &str| format!("mem_{}", seed.repeat(32));
    let inventory = MemoryInventory {
        project: "9f".repeat(32),
        facts: vec![(id("a1"), 3), (id("b2"), i64::MAX)],
        contests: vec![id("c3")],
        files: vec![id("d4")],
    };
    let unit = inventory_unit(&inventory).unwrap();
    s.rewrite_core(|core| {
        core.frozen_units
            .retain(|unit| unit.key != M0_INVENTORY_KEY);
        core.frozen_units.push(unit);
    });
    let stored = m0_inventory(&s.store.load("epoch").unwrap().core);
    assert_eq!(stored.as_ref(), Some(&inventory));
    let oversized = MemoryInventory {
        facts: vec![(id("e5"), 1); MAX_M0_INVENTORY_BYTES / 64],
        ..inventory
    };
    assert!(inventory_unit(&oversized).is_none());
}

#[test]
fn a_disable_after_a_withheld_composition_rebuilds_m0_without_the_profile() {
    for profile in NATIVE {
        let mut s = Session::first_read(profile, false, withheld());
        assert!(served(&s.first).contains(PROFILE), "{profile}");
        s.ctx.memory_enabled = false;
        s.ctx.project_memory = None;
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(!served(&rebuilt).contains(PROFILE), "{profile}");
        assert_eq!(outcome(&s.pass(1_000)), STEADY, "{profile}");
    }
}

#[test]
fn a_withheld_read_keeps_the_pending_epoch_for_the_first_available_read() {
    for profile in NATIVE {
        // An m0 frozen from a withheld read takes its HARD at the first available read.
        let mut s = Session::first_read(profile, false, withheld());
        s.ctx.project_memory = canonical_read(5, &[FIRST]);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(served(&rebuilt).contains("First rule."), "{profile}");

        let mut s = Session::new(profile, false);
        let loaded = s.store.load("epoch").unwrap();
        let mut meta = loaded.meta.clone();
        meta.project_memory_epoch_pending = true;
        let version = loaded.row_version;
        s.store
            .commit("epoch", version, &loaded.core, &meta)
            .unwrap();
        s.ctx.project_memory = withheld();
        assert_eq!(outcome(&s.pass(1_000)), STEADY, "{profile}");
        assert!(s.meta().project_memory_epoch_pending, "{profile}");
        // A HARD of another cause during the withheld read keeps the pending epoch.
        s.cfg = "cfg-2";
        assert_eq!(outcome(&s.pass(1_000)).0, "HARD", "{profile}");
        assert!(s.meta().project_memory_epoch_pending, "{profile}");
        s.ctx.project_memory = canonical_read(5, &[FIRST]);
        // The HARD froze the withheld read, so the first available read rebuilds m0.
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
        assert!(!s.meta().project_memory_epoch_pending, "{profile}");
    }
}

#[test]
fn a_held_epoch_keeps_the_frozen_digest_through_a_soft_and_a_hard_of_another_cause() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        let frozen = s.digest(s.frozen_revision());
        assert_eq!(s.meta().m1_revision, frozen, "{profile}");
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        // 150,000 tokens is a bust opportunity.
        assert_eq!(outcome(&s.pass(150_000)), HELD, "{profile}");
        assert_eq!(s.meta().m1_revision, frozen, "{profile}");
        assert_eq!(outcome(&s.pass(160_000)), STEADY, "{profile}");
        assert!(s.store.arm_soft_refresh("epoch").unwrap());
        assert_eq!(outcome(&s.pass(160_000)).0, "SOFT", "{profile}");
        assert_eq!(s.meta().m1_revision, frozen, "{profile}");
        assert_eq!(outcome(&s.pass(160_000)), STEADY, "{profile}");

        // A render change on the pass that moves the block rebuilds m0 and reports no hold.
        let mut s = Session::new(profile, false);
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        s.cfg = "cfg-2";
        let rebuilt = s.pass(1_000);
        assert_eq!(
            (rebuilt.action.as_str(), outcome(&rebuilt).2),
            ("HARD", None)
        );
        assert!(served(&rebuilt).contains("Second rule."), "{profile}");
    }
}

#[test]
fn a_profile_that_cannot_hold_rebuilds_the_m0_a_native_pass_held() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HELD, "{profile}");
        s.profile = SerializerProfile::ClaudeCodeAnthropic.wire_id();
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt).0, "HARD", "{profile}");
        assert!(served(&rebuilt).contains("Second rule."), "{profile}");
        assert_eq!(outcome(&s.pass(1_000)).2, None, "{profile}");
    }
}

#[test]
fn claude_code_and_the_folding_path_keep_the_epoch_hard_and_the_folding_digest() {
    let mut cc = Session::new(SerializerProfile::ClaudeCodeAnthropic.wire_id(), false);
    cc.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
    assert_eq!(outcome(&cc.pass(1_000)), HARD_EPOCH);
    for profile in NATIVE {
        let mut s = Session::new(profile, true);
        let frozen = s.digest(s.frozen_revision());
        assert_eq!(s.meta().m1_revision, frozen, "{profile}");
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
        // A folding disable moves the digest, which its fold reads to record the transition.
        let moved = s.meta().m1_revision;
        s.ctx.memory_enabled = false;
        s.ctx.project_memory = None;
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
        let disabled = s.meta().m1_revision;
        assert_eq!(
            (disabled == s.digest(None), disabled == moved),
            (true, false)
        );
    }
}
