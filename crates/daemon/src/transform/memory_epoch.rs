//! KD-E02 on the additive path: a Pi or OpenCode pass keeps m0 across a project-memory epoch
//! while m0's inventory is still served; a disable, a withdrawn inventory, a missing inventory,
//! a withheld read of an m0 that holds kernel memory, another kernel history, a project move,
//! the folding path, and Claude Code keep the epoch's HARD.

use memory_store::MemoryStore;

use super::tests::{canonical_read, item, pctx, req, served_bytes as served, store, with_usage};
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

    fn inventory(&self) -> Option<MemoryInventory> {
        m0_inventory(&self.store.load("epoch").unwrap().core)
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

    fn set_inventory_payload(&self, payload: &str) {
        self.rewrite_core(|core| {
            let unit = core
                .frozen_units
                .iter_mut()
                .find(|unit| unit.key == M0_INVENTORY_KEY)
                .unwrap();
            unit.frozen_payload = payload.to_string();
        });
    }

    fn arm_pending_epoch(&self) {
        let loaded = self.store.load("epoch").unwrap();
        let mut meta = loaded.meta.clone();
        meta.project_memory_epoch_pending = true;
        let version = loaded.row_version;
        self.store
            .commit("epoch", version, &loaded.core, &meta)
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

/// A kernel that no longer serves any fact of an m0 inventory at commit 9.
fn withdrawn_by_9(inventory: &MemoryInventory, reads: InventoryReads) -> InventoryCheck {
    if reads.read < 9 {
        return InventoryCheck::Served;
    }
    InventoryCheck::Withdrawn(inventory.facts.iter().map(|(id, _)| id.clone()).collect())
}

fn withheld() -> Option<CanonicalMemoryRead> {
    let outcome = crate::kernel_routes::KernelOutcome::unavailable(
        crate::kernel_routes::UnavailableReason::StoreStarting,
    );
    Some(CanonicalMemoryRead::Withheld(outcome))
}

/// [`canonical_read`] of a store whose kernel history `history` stamps.
fn read_in_history(
    known_as_of: i64,
    rows: &[(&str, &str, &str)],
    history: u64,
) -> Option<CanonicalMemoryRead> {
    let Some(CanonicalMemoryRead::Available(snapshot)) = canonical_read(known_as_of, rows) else {
        unreachable!("a canonical read is available");
    };
    Some(CanonicalMemoryRead::Available(
        snapshot.with_history(history),
    ))
}

#[test]
fn an_epoch_between_injected_revisions_keeps_m0_and_reports_it_held_once() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        let frozen = s.meta();
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let held = s.pass(1_000);
        assert_eq!(outcome(&held), HELD, "{profile}");
        // Every row is served byte for byte, under the composition m0 was frozen with.
        assert_eq!(served(&held), served(&s.first), "{profile}");
        assert_eq!(held.project_memory, frozen.project_memory, "{profile}");
        let meta = s.meta();
        assert_eq!(meta.project_memory, frozen.project_memory, "{profile}");
        assert!(meta.m1_external_revision != frozen.m1_external_revision);
        let next = s.pass(1_000);
        assert_eq!((outcome(&next), next.committed), (STEADY, false));
        assert_eq!(served(&next), served(&s.first), "{profile}");
    }
}

#[test]
fn a_disable_or_a_withdrawn_inventory_rebuilds_m0() {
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
    }
}

#[test]
fn a_hard_from_a_read_that_still_renders_a_withdrawn_fact_drops_it_at_the_next_pass() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        s.ctx.memory_inventory_served = &withdrawn_by_9;
        // The check runs after the pass's read, which still renders the fact it finds withdrawn.
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let stale = s.pass(1_000);
        assert_eq!(outcome(&stale), HARD_EPOCH, "{profile}");
        assert!(served(&stale).contains("First rule."), "{profile}");
        // The next pass's read shows the withdrawal, and its check rebuilds m0 without the fact.
        s.ctx.project_memory = canonical_read(10, &[SECOND]);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(!served(&rebuilt).contains("First rule."), "{profile}");
        let facts = s.inventory().unwrap().facts;
        assert_eq!(facts, [("mem_second".to_string(), 1)], "{profile}");
    }
}

#[test]
fn a_withheld_read_rebuilds_an_m0_of_kernel_memory_once_and_keeps_a_pending_epoch() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        s.arm_pending_epoch();
        s.ctx.project_memory = withheld();
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(!served(&rebuilt).contains("First rule."), "{profile}");
        assert!(s.meta().project_memory_epoch_pending, "{profile}");
        // The rebuilt m0 holds no kernel memory, so a withheld read changes nothing more.
        let kept = s.pass(1_000);
        assert_eq!(
            (outcome(&kept), kept.committed),
            (STEADY, false),
            "{profile}"
        );
        assert!(s.meta().project_memory_epoch_pending, "{profile}");
        // A HARD of another cause during the withheld read keeps the pending epoch.
        s.cfg = "cfg-2";
        assert_eq!(outcome(&s.pass(1_000)).0, "HARD", "{profile}");
        assert!(s.meta().project_memory_epoch_pending, "{profile}");
        // The first available read rebuilds m0 and consumes the epoch.
        s.ctx.project_memory = canonical_read(5, &[FIRST]);
        let recovered = s.pass(1_000);
        assert_eq!(outcome(&recovered), HARD_EPOCH, "{profile}");
        assert!(served(&recovered).contains("First rule."), "{profile}");
        assert!(!s.meta().project_memory_epoch_pending, "{profile}");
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
        s.ctx.project_memory = canonical_read(9, &[SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
    }
}

#[test]
fn an_m0_with_no_readable_inventory_rebuilds_at_the_next_pass() {
    for profile in NATIVE {
        // No unit, as a build before the inventory stored it, and a unit that does not parse.
        for edit in [None, Some("{not an inventory")] {
            let s = Session::new(profile, false);
            match edit {
                None => s.rewrite_core(|core| {
                    core.frozen_units
                        .retain(|unit| unit.key != M0_INVENTORY_KEY)
                }),
                Some(payload) => s.set_inventory_payload(payload),
            }
            // The same block at the same commit: no epoch and no newer read.
            let rebuilt = s.pass(1_000);
            assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile} {edit:?}");
            let inventory = s.inventory().unwrap();
            assert_eq!(inventory.project, s.ctx.memory_project, "{profile}");
            assert_eq!(outcome(&s.pass(1_000)), STEADY, "{profile} {edit:?}");
        }
    }
}

#[test]
fn an_oversized_inventory_holds_no_epoch_and_rebuilds_no_steady_pass() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        let oversized = MemoryInventory::oversized(s.ctx.memory_project.to_owned(), 0);
        s.set_inventory_payload(&serde_json::to_string(&oversized).unwrap());
        s.ctx.project_memory = canonical_read(7, &[FIRST]);
        let steady = s.pass(1_000);
        assert_eq!((outcome(&steady), steady.committed), (STEADY, false));
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
    }
}

#[test]
fn another_project_or_kernel_history_or_a_rewound_tip_takes_the_hard() {
    for profile in NATIVE {
        // A move to another project rebuilds m0 with no epoch, also on a withheld read.
        for read in [canonical_read(5, &[FIRST]), withheld()] {
            let mut moved = Session::new(profile, false);
            moved.ctx.memory_project = "another-project";
            moved.ctx.project_memory = read;
            assert_eq!(outcome(&moved.pass(1_000)), HARD_EPOCH, "{profile}");
        }
        // The same block read from another kernel history, at the frozen commit or below it.
        for read in [
            read_in_history(5, &[FIRST], 7),
            read_in_history(3, &[FIRST], 0),
        ] {
            let mut restored = Session::new(profile, false);
            restored.ctx.project_memory = read;
            assert_eq!(outcome(&restored.pass(1_000)), HARD_EPOCH, "{profile}");
            assert_eq!(outcome(&restored.pass(1_000)), STEADY, "{profile}");
        }
    }
}

#[test]
fn a_stored_inventory_reads_back_as_written_and_an_oversized_one_is_marked() {
    let s = Session::new("pi", false);
    let id = |seed: &str| format!("mem_{}", seed.repeat(2));
    let inventory = MemoryInventory {
        project: "9f".repeat(2),
        history: 7,
        oversized: false,
        facts: vec![(id("a1"), 3), (id("b2"), i64::MAX)],
        contests: vec![id("c3")],
        files: vec![id("d4")],
    };
    let unit = inventory_unit(&inventory);
    assert_eq!(
        unit.frozen_payload,
        r#"{"project":"9f9f","history":7,"oversized":false,"facts":[["mem_a1a1",3],["mem_b2b2",9223372036854775807]],"contests":["mem_c3c3"],"files":["mem_d4d4"]}"#
    );
    s.rewrite_core(|core| {
        core.frozen_units
            .retain(|unit| unit.key != M0_INVENTORY_KEY);
        core.frozen_units.push(unit);
    });
    assert_eq!(s.inventory().as_ref(), Some(&inventory));
    let listed = MemoryInventory {
        facts: vec![(id("e5"), 1); MAX_M0_INVENTORY_BYTES / 8],
        ..inventory
    };
    assert_eq!(
        inventory_unit(&listed).frozen_payload,
        r#"{"project":"9f9f","history":7,"oversized":true,"facts":[],"contests":[],"files":[]}"#
    );
}

#[test]
fn an_inventory_that_would_pass_the_lineage_copy_limit_is_stored_oversized() {
    // Each fact fits the block, and the whole inventory fits its own bound.
    let ids: Vec<String> = (0..1_600).map(|n| format!("mem_{n:064x}")).collect();
    let content = "keep the rendered block within the lineage copy limit ".repeat(4);
    let rows: Vec<(&str, &str, &str)> = ids
        .iter()
        .map(|id| (id.as_str(), "PROJECT_RULES", content.as_str()))
        .collect();
    let s = Session::first_read("pi", false, canonical_read(5, &rows));
    let core = s.store.load("epoch").unwrap().core;
    let listed = MemoryInventory {
        facts: ids.iter().map(|id| (id.clone(), 1)).collect(),
        project: s.ctx.memory_project.to_owned(),
        ..MemoryInventory::default()
    };
    assert!(serde_json::to_string(&listed).unwrap().len() <= MAX_M0_INVENTORY_BYTES);
    let inventory = s.inventory().unwrap();
    assert!(inventory.oversized && inventory.facts.is_empty());
    assert!(serde_json::to_string(&core).unwrap().len() <= MAX_CORE_WITH_INVENTORY_BYTES);
    // Without the inventory's items the same core fits, so the items alone would pass the limit.
    let mut with_items = core.clone();
    let unit = with_items
        .frozen_units
        .iter_mut()
        .find(|unit| unit.key == M0_INVENTORY_KEY)
        .unwrap();
    unit.frozen_payload = serde_json::to_string(&listed).unwrap();
    assert!(
        serde_json::to_string(&with_items).unwrap().len() > memory_store::MAX_DURABLE_TEXT_BYTES
    );
}

/// `core` with its m0 grown to `bytes`, past what the core bound lets the inventory list beside.
fn with_m0_of(core: &mut CoreState, bytes: usize) {
    let m0 = core.frozen_units.iter_mut().find(|unit| unit.key == "m0");
    m0.unwrap().frozen_payload = "x".repeat(bytes);
}

#[test]
fn a_soft_asks_the_core_bound_and_an_inventory_that_lists_nothing_stays_as_it_is() {
    for profile in NATIVE {
        // A SOFT over a core past the bound stores the listed inventory's oversized form.
        let s = Session::new(profile, false);
        s.rewrite_core(|core| with_m0_of(core, MAX_CORE_WITH_INVENTORY_BYTES));
        assert!(!s.inventory().unwrap().oversized, "{profile}");
        assert!(s.store.arm_soft_refresh("epoch").unwrap());
        assert_eq!(outcome(&s.pass(150_000)).0, "SOFT", "{profile}");
        assert!(s.inventory().unwrap().oversized, "{profile}");

        // An inventory that lists nothing has nothing to drop and claims no kernel memory.
        let empty = Session::first_read(profile, false, canonical_read(5, &[]));
        let mut core = empty.store.load("epoch").unwrap().core;
        with_m0_of(&mut core, MAX_CORE_WITH_INVENTORY_BYTES);
        bound_core_with_inventory(&mut core);
        let inventory = m0_inventory(&core).unwrap();
        assert!(
            !inventory.oversized && !inventory.holds_memory(),
            "{profile}"
        );
    }
}

#[test]
fn a_held_m0_whose_inventory_a_soft_made_oversized_rebuilds_at_the_next_pass_once() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HELD, "{profile}");
        // A SOFT over a core past the bound stores the oversized form of the held inventory.
        s.rewrite_core(|core| with_m0_of(core, MAX_CORE_WITH_INVENTORY_BYTES));
        assert!(s.store.arm_soft_refresh("epoch").unwrap());
        assert_eq!(outcome(&s.pass(150_000)).0, "SOFT", "{profile}");
        assert!(s.inventory().unwrap().oversized, "{profile}");
        // The same read: m0 holds the revision of commit 5 and the read is that of commit 9.
        let rebuilt = s.pass(150_000);
        assert_eq!(rebuilt.action, "HARD", "{profile}");
        assert!(served(&rebuilt).contains("Second rule."), "{profile}");
        let steady = s.pass(150_000);
        assert_eq!(
            (outcome(&steady), steady.committed),
            (STEADY, false),
            "{profile}"
        );
    }
}

#[test]
fn a_withheld_read_of_an_empty_m0_is_reported_withheld_with_the_bytes_kept() {
    for profile in NATIVE {
        let mut s = Session::first_read(profile, false, canonical_read(5, &[]));
        let outcome_of_read = crate::kernel_routes::KernelOutcome::unavailable(
            crate::kernel_routes::UnavailableReason::StoreUnsupported,
        );
        s.ctx.project_memory = Some(CanonicalMemoryRead::Withheld(outcome_of_read));
        let pass = s.pass(1_000);
        assert_ne!(pass.action, "HARD", "{profile}");
        assert_eq!(served(&pass), served(&s.first), "{profile}");
        assert_eq!(
            pass.project_memory,
            Some(ProjectMemoryComposition::Withheld {
                state: "unavailable:store_unsupported".to_string()
            }),
            "{profile}"
        );
    }
}

#[test]
fn a_disable_after_a_withheld_composition_rebuilds_m0_without_the_profile() {
    for (profile, folds) in NATIVE
        .into_iter()
        .flat_map(|profile| [(profile, false), (profile, true)])
    {
        let mut s = Session::first_read(profile, folds, withheld());
        assert!(served(&s.first).contains(PROFILE), "{profile} {folds}");
        s.ctx.memory_enabled = false;
        s.ctx.project_memory = None;
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile} {folds}");
        assert!(!served(&rebuilt).contains(PROFILE), "{profile} {folds}");
        assert_ne!(outcome(&s.pass(1_000)).0, "HARD", "{profile} {folds}");
    }
}

#[test]
fn a_disable_a_soft_already_recorded_still_rebuilds_the_m0_it_left() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        let loaded = s.store.load("epoch").unwrap();
        let mut meta = loaded.meta.clone();
        meta.memory_disabled = true;
        let version = loaded.row_version;
        s.store
            .commit("epoch", version, &loaded.core, &meta)
            .unwrap();
        s.ctx.memory_enabled = false;
        s.ctx.project_memory = None;
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(!served(&rebuilt).contains("First rule."), "{profile}");
        assert_eq!(outcome(&s.pass(1_000)), STEADY, "{profile}");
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
        s.profile = "owned-llmrunner";
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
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
