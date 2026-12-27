//! KD-E05 on the additive path: a Pi or OpenCode pass keeps m0 across a project-memory epoch
//! while the pass's own read shows each line of m0's inventory; a disable, a line the read does
//! not show, a missing or unreadable inventory on any profile, a withheld read of an m0 that holds
//! kernel memory, a project move, and every profile other than Pi and OpenCode
//! keep the epoch's HARD.
//! When memory is disabled, the folding path omits memory from both deferred and raw pending-rewrite answers.

use memory_store::{MemoryStore, StoredHistorySegment};

use super::tests::{
    canonical_read, comp, item, m0_bytes, pctx, plugin_window, req, served_bytes as served, store,
    subagent_req, switched, system_item, with_usage,
};
use super::*;

const FIRST: (&str, &str, &str) = ("mem_first", "PROJECT_RULES", "First rule.");
const SECOND: (&str, &str, &str) = ("mem_second", "PROJECT_RULES", "Second rule.");
const PROFILE: &str = "Prefers short commit subjects.";
const NEWER_PROFILE: &str = "Speaks Danish.";
/// Every memory that [`Session::folded`] serves.
const MEMORIES: [&str; 3] = [FIRST.2, PROFILE, NEWER_PROFILE];
const WINDOW: [&str; 4] = ["system", "u2", "u3", "u4"];
/// The text of the message `system`, which m0 covers.
const SYSTEM: &str = "Obey the house rules.";
/// A system message that a later pass covered and m0 does not hold.
const LATER_SYSTEM: &str = "Paint it blue.";
const UNRENDERED: &str = "Hung the door.";
/// What the segment that ends on each of the first three messages of [`WINDOW`] says.
const SUMMARIES: [&str; 3] = ["Laid the base.", "Built the walls.", "Raised the roof."];
/// It quotes the tag that opens its own block.
const NOTE: &str = "Call Ada about <new-notes>.";
const DOCUMENT: &str = "Two storeys and a cellar.";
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
        let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
        ctx.fold_authority.eidnara_folds = folds;
        ctx.project_memory = first;
        Self::with_context(profile, ctx)
    }

    /// A session of `profile` whose first pass ran under `ctx`.
    fn with_context(profile: &'static str, ctx: ProducerContext<'static>) -> Self {
        let dir = tempfile::tempdir().unwrap();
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
        self.pass_over(&["u1"], input_tokens, false)
    }

    /// A pass over a user message of each of `ids`, numbered from 1; `system` and `later` are system messages.
    fn pass_over(&self, ids: &[&str], input_tokens: u64, subagent: bool) -> TransformResponse {
        let request = self.request_over(ids, input_tokens, subagent);
        transform(&self.store, &request, &self.ctx).unwrap()
    }

    /// A deferring pass over `ids` of a session that was switched: a revert that it shows removes nothing yet.
    fn switched_pass_over(&self, ids: &[&str]) -> TransformResponse {
        let request = switched(self.request_over(ids, 1_000, false));
        transform(&self.store, &request, &self.ctx).unwrap()
    }

    /// The first pass of a subagent over what the session got as the user's own takes that history away. The window
    /// that began behind it is refused, and the next one is whole.
    fn assert_history_goes_with_a_subagents_pass(&self, window: &TransformRequest) {
        let refused = transform(&self.store, window, &self.ctx);
        assert!(
            matches!(refused, Err(TransformError::BoundaryUnknown)),
            "{}: {refused:?}",
            self.profile
        );
        assert_eq!(self.meta().coverage_ordinal, None, "{}", self.profile);
    }

    fn request_over(&self, ids: &[&str], input_tokens: u64, subagent: bool) -> TransformRequest {
        let messages = (1..).zip(ids);
        let messages = messages.map(|(ordinal, id)| match *id {
            "system" => system_item(id, ordinal, SYSTEM),
            "later" => system_item(id, ordinal, LATER_SYSTEM),
            id => item(id, ordinal, "live prompt"),
        });
        let request = req("epoch", self.cfg, messages.collect());
        let mut request = with_usage(request, input_tokens, 200_000);
        request.serializer_profile = self.profile.to_string();
        request.is_subagent = subagent;
        request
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
        self.rewrite_meta(|meta| meta.project_memory_epoch_pending = true);
    }

    fn rewrite_meta(&self, edit: impl FnOnce(&mut ModuleMeta)) {
        let loaded = self.store.load("epoch").unwrap();
        let mut meta = loaded.meta.clone();
        edit(&mut meta);
        let version = loaded.row_version;
        self.store
            .commit("epoch", version, &loaded.core, &meta)
            .unwrap();
    }

    /// A folding session over `WINDOW` with memory in both units: m0 holds `FIRST`, `PROFILE` and
    /// two summaries beside `DOCUMENT`, and m1 a third summary, a newer profile line and a note.
    fn folded(profile: &'static str) -> Self {
        Self::folded_on(profile, "2026-01-02")
    }

    /// [`Session::folded`] with `date` as the first day of each summary.
    fn folded_on(profile: &'static str, date: &str) -> Self {
        Self::folded_over(profile, date, &WINDOW, 3)
    }

    /// [`Session::folded_on`] over `window`, whose third summary runs from the third message through `third_end`.
    fn folded_over(profile: &'static str, date: &str, window: &[&str], third_end: i64) -> Self {
        let mut s = Self::new(profile, true);
        let documents = s._dir.path().join("project");
        std::fs::create_dir(&documents).unwrap();
        std::fs::write(documents.join("ARCHITECTURE.md"), DOCUMENT).unwrap();
        s.ctx.project_directory = String::leak(documents.to_str().unwrap().to_owned());
        let segment = |seq: usize| {
            let start = seq as i64;
            let end = if seq == 3 { third_end } else { start };
            StoredHistorySegment {
                start_date: Some(date.to_string()),
                end_date: Some("2026-01-03".to_string()),
                ..comp(
                    start,
                    start,
                    end,
                    window[end as usize - 1],
                    SUMMARIES[seq - 1],
                )
            }
        };
        s.store
            .replace_history_segments("epoch", &[segment(1), segment(2)])
            .unwrap();
        s.cfg = "cfg-folded";
        assert_eq!(s.pass_over(window, 1_000, false).action, "HARD");

        s.store
            .append_history_segments("epoch", &[segment(3)])
            .unwrap();
        let note = memory_store::NoteWriteInput {
            project_path: "git:proj",
            route_project_root: None,
            session_id: Some("writer"),
            content: NOTE,
            surface_condition: Some("always"),
            anchor_block_id: None,
            anchor_ordinal: None,
            compiled_provider: None,
            compiled_config: None,
            compiled_at: None,
            compile_status: None,
            now_ms: 1,
        };
        s.store.insert_project_note(note).unwrap();
        s.store
            .with_fenced_conn_for_test(|tx| {
                tx.execute("UPDATE notes SET status = 'ready'", [])?;
                tx.execute(
                    "INSERT INTO user_memories (id, content, status, promoted_at)
                     VALUES (2, ?1, 'active', 2)",
                    [NEWER_PROFILE],
                )
            })
            .unwrap();
        s.rewrite_meta(|meta| meta.user_profile_version += 1);
        assert!(s.store.arm_soft_refresh("epoch").unwrap());
        let soft = s.pass_over(window, 150_000, false);
        assert_eq!(soft.action, "SOFT", "{profile}");
        for text in MEMORIES.iter().chain(&SUMMARIES).chain(&[NOTE, DOCUMENT]) {
            assert!(served(&soft).contains(text), "{profile} {text}");
        }
        s
    }

    /// Publishes a segment behind the rendered ones that says `UNRENDERED`, and records `LATER_SYSTEM`
    /// at the third message as covered, as a SOFT that extends coverage over a system message does.
    fn add_rows_that_m0_leaves_out(&self) {
        let segment = comp(4, 4, 4, WINDOW[3], UNRENDERED);
        self.store
            .append_history_segments("epoch", &[segment])
            .unwrap();
        let row = format!(
            "INSERT INTO covered_system_messages (session_id, ordinal, content)
             VALUES ('epoch', 3, '{LATER_SYSTEM}')"
        );
        self.store.execute_tag_sql_for_test(&row).unwrap();
    }

    fn turn_memory_off(&mut self) {
        self.ctx.memory_enabled = false;
        self.ctx.project_memory = None;
    }

    /// The payloads of the stored m0 and m1.
    fn stored_units(&self) -> Vec<String> {
        let core = self.store.load("epoch").unwrap().core;
        let units = core.frozen_units.into_iter();
        units
            .filter(|unit| unit.key == "m0" || unit.key == "m1")
            .map(|unit| unit.frozen_payload)
            .collect()
    }

    /// The stored facts that a HARD writes beside its m0.
    fn hard_facts(&self) -> (bool, i64, Option<u64>, Option<ProjectMemoryComposition>) {
        let meta = self.meta();
        (
            meta.memory_disabled,
            meta.folded_history_segment_seq,
            meta.coverage_ordinal,
            meta.project_memory,
        )
    }

    fn assert_rebuilt_without_memory(&self, ids: &[&str]) {
        let units = self.stored_units();
        assert_eq!(units.len(), 2, "{}", self.profile);
        for memory in MEMORIES {
            let held = units.iter().any(|unit| unit.contains(memory));
            assert!(!held, "{}: {memory}", self.profile);
        }
        let steady = self.pass_over(ids, 1_000, false);
        assert_eq!(outcome(&steady), STEADY, "{}", self.profile);
        assert_eq!(m0_bytes(&steady), units[0], "{}", self.profile);
        assert_eq!(self.stored_units(), units, "{}", self.profile);
    }

    /// The fixture simulates unredacted text stored by an older scanner.
    fn replace_in_stored_units(&self, from: &str, to: &str) {
        let quoted = |text: &str| {
            let json = serde_json::to_string(text).unwrap();
            json[1..json.len() - 1].replace('\'', "''")
        };
        let (from, to) = (quoted(from), quoted(to));
        let edit =
            format!("UPDATE cache_state SET core_state = replace(core_state, '{from}', '{to}')");
        self.store.execute_tag_sql_for_test(&edit).unwrap();
    }
}

fn outcome(response: &TransformResponse) -> Outcome<'_> {
    (
        response.action.as_str(),
        response.materialize_reason.as_deref(),
        response.project_memory_epoch.as_deref(),
    )
}

fn withheld() -> Option<CanonicalMemoryRead> {
    let outcome = crate::kernel_routes::KernelOutcome::unavailable(
        crate::kernel_routes::UnavailableReason::StoreStarting,
    );
    Some(CanonicalMemoryRead::Withheld(outcome))
}

/// A read at `known_as_of` that renders `rows` and shows none of them, as a read whose facts
/// left the surface while its block kept their bytes.
fn read_showing_nothing(known_as_of: i64, rows: &[(&str, &str, &str)]) -> CanonicalMemoryRead {
    let rows = rows
        .iter()
        .map(|(object_id, category, content)| CanonicalMemory {
            object_id: object_id.to_string(),
            category: category.to_string(),
            content: content.to_string(),
        });
    let rows = rows.collect();
    let snapshot = crate::canonical_memory::CanonicalMemorySnapshot::new(known_as_of, false, rows);
    CanonicalMemoryRead::Available(snapshot)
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

/// The folding path under the same rule as the additive one. The unchanged folding path fails the first
/// assertion: it rebuilt m0 for every epoch. A hold that reads no inventory fails the last: it would keep
/// the line of a fact that the read no longer shows.
#[test]
fn the_folding_path_holds_m0_while_each_line_shows_and_rebuilds_it_for_a_withdrawn_one() {
    for profile in NATIVE {
        let mut s = Session::new(profile, true);
        let frozen = s.meta();
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let held = s.pass(1_000);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(served(&held), served(&s.first), "{profile}");
        let meta = s.meta();
        assert_eq!(meta.project_memory, frozen.project_memory, "{profile}");
        assert_eq!(meta.m1_revision, frozen.m1_revision, "{profile}");
        assert!(meta.m1_external_revision != frozen.m1_external_revision);
        let next = s.pass(1_000);
        assert_eq!((outcome(&next), next.committed), (STEADY, false));
        assert_eq!(served(&next), served(&s.first), "{profile}");

        // The pass's read no longer shows the fact that m0 holds.
        s.ctx.project_memory = canonical_read(11, &[SECOND]);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        let bytes = served(&rebuilt);
        assert!(bytes.contains("Second rule.") && !bytes.contains("First rule."));
        // The rebuilt m0 holds under its own inventory.
        s.ctx.project_memory = canonical_read(13, &[SECOND, FIRST]);
        assert_eq!(outcome(&s.pass(1_000)), HELD, "{profile}");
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

        // The pass's read no longer shows a fact m0's inventory holds.
        let mut removed = Session::new(profile, false);
        removed.ctx.project_memory = canonical_read(9, &[SECOND]);
        let rebuilt = removed.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        let bytes = served(&rebuilt);
        assert!(bytes.contains("Second rule.") && !bytes.contains("First rule."));
    }
}

/// A pass that carries `memory_enabled` as `false` runs under these inputs: memory off and no read. The first rebuilds
/// m0 without memory and a second rebuilds nothing; behind them a withheld read keeps that m0, and the first served
/// read rebuilds it with the project's memory.
#[test]
fn memory_off_rebuilds_m0_once_and_the_first_served_read_behind_it_brings_memory_back() {
    for (profile, folds) in NATIVE
        .into_iter()
        .flat_map(|profile| [(profile, false), (profile, true)])
    {
        let case = format!("{profile}, folds {folds}");
        let mut s = Session::new(profile, folds);
        s.ctx.memory_enabled = false;
        s.ctx.project_memory = None;
        let off = s.pass(1_000);
        assert_eq!(outcome(&off), HARD_EPOCH, "{case}");
        assert!(!served(&off).contains("First rule."), "{case}");
        let again = s.pass(1_000);
        assert_eq!(
            (outcome(&again), again.committed),
            (STEADY, false),
            "{case}"
        );
        assert_eq!(served(&again), served(&off), "{case}");

        s.ctx.memory_enabled = true;
        s.ctx.project_memory = withheld();
        let kept = s.pass(1_000);
        assert_eq!(kept.materialize_reason, None, "{case}");
        assert_eq!(served(&kept), served(&off), "{case}");
        s.ctx.project_memory = canonical_read(5, &[FIRST]);
        let back = s.pass(1_000);
        assert_eq!(outcome(&back), HARD_EPOCH, "{case}");
        assert!(served(&back).contains("First rule."), "{case}");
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
fn every_pass_checks_its_own_read_whether_or_not_the_block_or_the_tip_moved() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        // A newer read that shows m0's inventory is steady and writes nothing.
        s.ctx.project_memory = canonical_read(7, &[FIRST]);
        let checked = s.pass(1_000);
        assert_eq!((outcome(&checked), checked.committed), (STEADY, false));
        // A read after the fact was withdrawn.
        s.ctx.project_memory = canonical_read(9, &[SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
        // A read at m0's own commit of m0's own block that no longer shows its fact.
        let mut same = Session::new(profile, false);
        same.ctx.project_memory = Some(read_showing_nothing(5, &[FIRST]));
        assert_eq!(outcome(&same.pass(1_000)), HARD_EPOCH, "{profile}");
    }
}

#[test]
fn an_m0_with_no_readable_inventory_rebuilds_at_the_next_pass() {
    for profile in NATIVE
        .into_iter()
        .chain(["claude-code-anthropic", "owned-llmrunner"])
    {
        let project = super::tests::PROJECT_DIGEST;
        // No unit, as a build before the inventory stored it; a unit that does not parse; and the
        // forms earlier builds stored, two of them listing file lines alone, so that only the
        // required `lines` refuses them.
        let earlier = [
            r#""history":7,"oversized":false,"facts":[["mem_first",1]],"contests":[],"files":[]"#,
            r#""history":7,"oversized":false,"facts":[],"contests":[],"files":["nfu_notes"]"#,
            r#""oversized":false,"facts":[],"contests":[],"paths":["NOTES.md"]"#,
        ];
        let earlier = earlier.map(|fields| Some(format!(r#"{{"project":"{project}",{fields}}}"#)));
        let edits = [None, Some("{not an inventory".to_owned())]
            .into_iter()
            .chain(earlier);
        for edit in edits {
            let s = Session::new(profile, false);
            match &edit {
                None => s.rewrite_core(|core| {
                    core.frozen_units
                        .retain(|unit| unit.key != M0_INVENTORY_KEY)
                }),
                Some(payload) => s.set_inventory_payload(payload),
            }
            assert_eq!(s.inventory(), None, "{profile} {edit:?}");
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
        let oversized = MemoryInventory::oversized(s.ctx.memory_project.to_owned());
        s.set_inventory_payload(&serde_json::to_string(&oversized).unwrap());
        s.ctx.project_memory = canonical_read(7, &[FIRST]);
        let steady = s.pass(1_000);
        assert_eq!((outcome(&steady), steady.committed), (STEADY, false));
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
    }
}

#[test]
fn another_project_takes_the_hard_and_a_restart_or_a_restore_that_shows_m0_holds() {
    for profile in NATIVE {
        // A move to another project rebuilds m0 with no epoch, also on a withheld read.
        for read in [canonical_read(5, &[FIRST]), withheld()] {
            let mut moved = Session::new(profile, false);
            moved.ctx.memory_project = "another-project";
            moved.ctx.project_memory = read;
            assert_eq!(outcome(&moved.pass(1_000)), HARD_EPOCH, "{profile}");
        }
        // A read after a daemon restart at m0's commit, and a read after a restore below it, that
        // show every fact m0 holds keep m0: the proof is the pass's own read.
        for read in [canonical_read(5, &[FIRST]), canonical_read(3, &[FIRST])] {
            let mut restored = Session::new(profile, false);
            restored.ctx.project_memory = read;
            let kept = restored.pass(1_000);
            assert_eq!((outcome(&kept), kept.committed), (STEADY, false));
            assert_eq!(served(&kept), served(&restored.first), "{profile}");
        }
        // A read that shows m0's fact at its id and revision with other stored text, as a restore
        // of another history can, takes the HARD.
        let mut rewritten = Session::new(profile, false);
        let other = ("mem_first", "PROJECT_RULES", "Another first rule.");
        rewritten.ctx.project_memory = canonical_read(5, &[other]);
        let rebuilt = rewritten.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(!served(&rebuilt).contains("First rule."), "{profile}");
    }
}

#[test]
fn a_stored_inventory_reads_back_as_written_and_an_oversized_one_is_marked() {
    let s = Session::new("pi", false);
    let inventory = MemoryInventory {
        project: "9f".repeat(2),
        oversized: false,
        lines: vec![7, u64::MAX],
        ..MemoryInventory::default()
    };
    let unit = inventory_unit(&inventory);
    assert_eq!(
        unit.frozen_payload,
        r#"{"project":"9f9f","oversized":false,"lines":[7,18446744073709551615]}"#
    );
    s.rewrite_core(|core| {
        core.frozen_units
            .retain(|unit| unit.key != M0_INVENTORY_KEY);
        core.frozen_units.push(unit);
    });
    assert_eq!(s.inventory().as_ref(), Some(&inventory));
    let listed = MemoryInventory {
        lines: vec![1; MAX_M0_INVENTORY_BYTES / 2],
        ..inventory
    };
    assert_eq!(
        inventory_unit(&listed).frozen_payload,
        r#"{"project":"9f9f","oversized":true,"lines":[]}"#
    );
}

/// A read whose facts fit the block and whose whole inventory fits its own bound, while a core with
/// both passes the lineage copy limit.
fn read_past_the_core_bound() -> Option<CanonicalMemoryRead> {
    let ids: Vec<String> = (0..4_000).map(|n| format!("mem_{n:064x}")).collect();
    let content = "keep the rendered block within the lineage copy limit ";
    let rows: Vec<(&str, &str, &str)> = ids
        .iter()
        .map(|id| (id.as_str(), "PROJECT_RULES", content))
        .collect();
    canonical_read(5, &rows)
}

/// The first pass of a subagent asks the core bound as a HARD does, or its commit would fail.
#[test]
fn a_subagents_first_pass_stores_an_inventory_past_the_core_bound_oversized() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
    ctx.project_memory = read_past_the_core_bound();
    let request = subagent_req("child", 1_000, vec![item("u1", 1, "live prompt")]);
    let first = transform(&store, &request, &ctx).unwrap();
    assert_eq!(first.messages().len(), 2);
    let core = store.load("child").unwrap().core;
    let inventory = m0_inventory(&core).unwrap();
    assert!(inventory.oversized && inventory.lines.is_empty());
    assert!(serde_json::to_string(&core).unwrap().len() <= MAX_CORE_WITH_INVENTORY_BYTES);
}

#[test]
fn an_inventory_that_would_pass_the_lineage_copy_limit_is_stored_oversized() {
    let s = Session::first_read("claude-code-anthropic", false, read_past_the_core_bound());
    let core = s.store.load("epoch").unwrap().core;
    let Some(CanonicalMemoryRead::Available(read)) = &s.ctx.project_memory else {
        unreachable!("the session reads its rows");
    };
    let listed = MemoryInventory {
        project: s.ctx.memory_project.to_owned(),
        ..read.inventory().clone()
    };
    assert!(serde_json::to_string(&listed).unwrap().len() <= MAX_M0_INVENTORY_BYTES);
    let inventory = s.inventory().unwrap();
    assert!(inventory.oversized && inventory.lines.is_empty());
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
    // An unreadable inventory rebuilds once: the HARD stores the oversized form, which reads.
    s.set_inventory_payload("{not an inventory");
    assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH);
    assert!(s.inventory().unwrap().oversized);
    assert_eq!(outcome(&s.pass(1_000)), STEADY);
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
fn claude_code_keeps_the_epoch_hard_and_a_folding_disable_moves_the_folding_digest() {
    let mut cc = Session::new(SerializerProfile::ClaudeCodeAnthropic.wire_id(), false);
    cc.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
    assert_eq!(outcome(&cc.pass(1_000)), HARD_EPOCH);
    for profile in NATIVE {
        let mut s = Session::new(profile, true);
        let frozen = s.digest(s.frozen_revision());
        assert_eq!(s.meta().m1_revision, frozen, "{profile}");
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HELD, "{profile}");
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

#[test]
fn a_session_of_another_profile_with_no_readable_inventory_serves_the_roots_it_moves_to() {
    let roots = tempfile::tempdir().unwrap();
    let root = |name: &str, text: &str| -> &'static str {
        let path = roots.path().join(name);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("ARCHITECTURE.md"), text).unwrap();
        String::leak(path.to_str().unwrap().to_owned())
    };
    let (a, b) = (
        root("a", "Project A layout.\n"),
        root("b", "Project B layout.\n"),
    );
    for profile in ["claude-code-anthropic", "owned-llmrunner"] {
        // The arm without injection sets it before the first pass, so the render identity stays.
        for auto_inject in [true, false] {
            let mut ctx = pctx("git:proj", a, 1);
            ctx.fold_authority.eidnara_folds = false;
            ctx.memory_auto_inject = auto_inject;
            let mut s = Session::with_context(profile, ctx);
            let case = format!("{profile} {auto_inject}");
            assert!(served(&s.first).contains("Project A layout."), "{case}");
            // An earlier build's form, with `files` and no `lines`.
            let project = s.ctx.memory_project;
            s.set_inventory_payload(&format!(
                r#"{{"project":"{project}","oversized":false,"facts":[],"contests":[],"files":[]}}"#
            ));
            assert_eq!(s.inventory(), None, "{case}");
            s.ctx.project_directory = b;
            s.ctx.memory_project = "another-project";
            let moved = s.pass(1_000);
            assert_eq!(outcome(&moved), HARD_EPOCH, "{case}");
            let bytes = served(&moved);
            assert!(
                bytes.contains("Project B layout.") && !bytes.contains("Project A layout."),
                "{case}"
            );
            assert_eq!(s.inventory().unwrap().project, "another-project", "{case}");
            let next = s.pass(1_000);
            assert_eq!((outcome(&next), next.committed), (STEADY, false), "{case}");
        }
    }
}

/// Asserts that `answer` holds no memory and names none, and holds each summary, the note and the
/// document once.
fn assert_history_without_memory(answer: &TransformResponse, case: &str) {
    let bytes = served(answer);
    for memory in MEMORIES {
        assert!(!bytes.contains(memory), "{case}: {memory}");
    }
    assert_eq!(answer.project_memory, None, "{case}");
    for text in SUMMARIES.iter().chain(&[NOTE, DOCUMENT]) {
        assert_eq!(bytes.matches(text).count(), 1, "{case}: {text}");
    }
}

#[test]
fn a_pass_with_memory_off_that_defers_serves_no_memory() {
    const DEFERRED: Outcome<'_> = ("SOFT+", Some("lineage_anchor_mismatch"), None);
    for profile in NATIVE {
        // The stored m0 holds memory whether or not a SOFT recorded the switch, and whether or not a composition is
        // frozen beside it: the user's profile needs none.
        for (recorded, composition) in [(false, true), (true, true), (false, false)] {
            // A descent that recorded no anchor fails the anchor's check at every pass.
            let mut s = Session::folded(profile);
            s.rewrite_meta(|meta| {
                meta.descent_completed = true;
                meta.memory_disabled = recorded;
                meta.project_memory.take_if(|_| !composition);
            });
            s.turn_memory_off();
            s.add_rows_that_m0_leaves_out();
            let (units, facts) = (s.stored_units(), s.hard_facts());
            assert!(units[0].contains(FIRST.2) && units[1].contains(NEWER_PROFILE));
            assert_eq!((facts.0, facts.3.is_some()), (recorded, composition));
            let documents: &crate::project_docs::DocumentReads = Box::leak(Box::default());
            s.ctx.document_reads = Some(documents);
            let mut first = None;
            for pass in 1..=3 {
                let case = format!(
                    "{profile}, disable recorded {recorded}, composition {composition}, pass {pass}"
                );
                let answer = s.pass_over(&WINDOW, 1_000, false);
                assert_eq!(outcome(&answer), DEFERRED, "{case}");
                assert!(answer.reconcile_pending, "{case}");
                assert_history_without_memory(&answer, &case);
                // m0 holds the system message ahead of the window, and not the one at its start, which is live.
                assert_eq!(served(&answer).matches(SYSTEM).count(), 1, "{case}");
                assert!(!served(&answer).contains(LATER_SYSTEM), "{case}");
                assert!(!served(&answer).contains(UNRENDERED), "{case}");
                // The rebuild stays owed, and nothing composed for the answer is stored or captured.
                let captured = crate::project_docs::take_reads(Some(documents));
                assert!(captured.is_none(), "{case}");
                assert_eq!(s.stored_units(), units, "{case}");
                assert_eq!(s.hard_facts(), facts, "{case}");
                let bytes = served(&answer);
                assert_eq!(first.get_or_insert_with(|| bytes.clone()), &bytes, "{case}");
                s.ctx.now_ms += 60_000;
            }
            // The first pass that does not defer pays it.
            s.rewrite_meta(|meta| meta.descent_completed = false);
            assert_eq!(s.pass_over(&WINDOW, 1_000, false).action, "HARD");
            assert_eq!(s.meta().project_memory, None, "{profile}");
            assert!(crate::project_docs::take_reads(Some(documents)).is_some());
            s.assert_rebuilt_without_memory(&WINDOW);
        }

        // A subagent is served neither unit. The history that the session got as the user's own goes first, so the
        // plugin sends the whole window.
        let mut subagent = Session::folded(profile);
        subagent.rewrite_meta(|meta| meta.descent_completed = true);
        subagent.turn_memory_off();
        let request = subagent.request_over(&WINDOW, 1_000, true);
        let window = plugin_window(&subagent.store, &request);
        subagent.assert_history_goes_with_a_subagents_pass(&window);
        let answer = subagent.pass_over(&WINDOW, 1_000, true);
        assert_eq!(outcome(&answer), ("SOFT+", None, None), "{profile}");
        let bytes = served(&answer);
        let mut units = MEMORIES.iter().chain(&SUMMARIES);
        assert!(!units.any(|text| bytes.contains(text)), "{profile}");
        assert_eq!(answer.project_memory, None, "{profile}");

        // The control: with no failing anchor the first pass rebuilds.
        let mut control = Session::folded(profile);
        control.turn_memory_off();
        let rebuilt = control.pass_over(&WINDOW, 1_000, false);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert_history_without_memory(&rebuilt, profile);
        // With nothing owed, a pass that defers serves the stored pair: a summary and a changed document wait
        // for the fold.
        let late = comp(4, 4, 4, "u4", "Hung the door.");
        control
            .store
            .append_history_segments("epoch", &[late])
            .unwrap();
        let document = std::path::Path::new(control.ctx.project_directory).join("ARCHITECTURE.md");
        std::fs::write(document, "Three storeys.").unwrap();
        let steady = control.pass_over(&WINDOW, 1_000, false);
        assert_eq!(steady.action, "SOFT+", "{profile}");
        assert_eq!(served(&steady), served(&rebuilt), "{profile}");
    }
}

#[test]
fn a_raw_window_served_with_memory_off_names_no_composition() {
    for profile in NATIVE {
        let mut s = Session::folded(profile);
        s.turn_memory_off();
        // A lineage switch whose window holds no summary's end is served as it came.
        let mut request = req("epoch", s.cfg, vec![item("foreign", 90, "live prompt")]);
        request.serializer_profile = profile.to_string();
        let request = switched(request);
        for pass in 1..=2 {
            let answer = transform(&s.store, &request, &s.ctx).unwrap();
            // The first pass arms the pending rewrite and the second finds it armed.
            let expected = ("PASSTHROUGH", Some("pending_rewrite"), None);
            assert_eq!(outcome(&answer), expected, "{profile} pass {pass}");
            assert_eq!(answer.committed, pass == 1, "{profile} pass {pass}");
            assert_eq!(answer.project_memory, None, "{profile} pass {pass}");
        }
        assert!(s.meta().project_memory.is_some(), "{profile}");
    }
}

#[test]
fn a_pass_with_memory_off_that_defers_on_a_revert_serves_no_memory() {
    // The branch goes back behind the first message, past the rendered boundary.
    const REVERTED: [&str; 2] = ["system", "u9"];
    for profile in NATIVE {
        let mut s = Session::folded(profile);
        s.turn_memory_off();
        // The branch that was left holds both.
        s.add_rows_that_m0_leaves_out();
        let (units, facts) = (s.stored_units(), s.hard_facts());
        let answer = s.switched_pass_over(&REVERTED);
        for text in [UNRENDERED, LATER_SYSTEM] {
            assert!(!served(&answer).contains(text), "{profile} {text}");
        }
        assert_eq!(outcome(&answer), STEADY, "{profile}");
        assert!(answer.reconcile_pending, "{profile}");
        assert_history_without_memory(&answer, profile);
        // The window's tail begins behind the system message, so m0 alone holds it.
        assert_eq!(served(&answer).matches(SYSTEM).count(), 1, "{profile}");
        assert_eq!(s.stored_units(), units, "{profile}");
        assert_eq!(s.hard_facts(), facts, "{profile}");
        // The next pass without the switch takes the revert and rebuilds.
        let rebuilt = s.pass_over(&REVERTED, 1_000, false);
        assert_eq!(rebuilt.action, "HARD", "{profile}");
        assert!(!rebuilt.reconcile_pending, "{profile}");
        let bytes = served(&rebuilt);
        assert!(!MEMORIES.iter().any(|memory| bytes.contains(memory)));
        s.assert_rebuilt_without_memory(&REVERTED);

        // A later system message that the revert kept is served live, and once.
        let mut kept = Session::folded(profile);
        kept.turn_memory_off();
        kept.add_rows_that_m0_leaves_out();
        let answer = kept.switched_pass_over(&["system", "u2", "later", "u9"]);
        assert!(answer.reconcile_pending, "{profile}");
        for text in [SYSTEM, LATER_SYSTEM] {
            assert_eq!(served(&answer).matches(text).count(), 1, "{profile} {text}");
        }
    }
}

/// A `SOFT` extends coverage over a system message and rebuilds no m0 where the window holds system messages
/// and the profile owes no `HARD` for one: the stored rows then hold a system message that the stored m0 lacks.
#[test]
fn a_system_message_that_a_soft_covered_is_served_once_or_left_with_its_branch() {
    const HARNESS: &str = "owned-llmrunner";
    const COVERED: [&str; 5] = ["system", "u2", "later", "u4", "u5"];
    let soft_covered = || {
        let mut s = Session::folded_over(HARNESS, "2026-01-02", &COVERED, 4);
        let rows = s.store.covered_system_messages_for_test("epoch");
        let rows: Vec<_> = rows
            .iter()
            .map(|row| (row.ordinal, &*row.content))
            .collect();
        assert_eq!(rows, [(1, SYSTEM), (3, LATER_SYSTEM)]);
        assert!(!s.stored_units()[0].contains(LATER_SYSTEM));
        s.turn_memory_off();
        s
    };
    // What each window serves of the later system message: live behind the anchor of a revert that kept it,
    // nothing where the revert left it, and m0's copy where a failing anchor leaves the window behind it.
    for (window, anchor_fails, later) in [
        (&["system", "u2", "later", "u9"][..], false, 1),
        (&["system", "u2", "u9"][..], false, 0),
        (&COVERED[..], true, 1),
    ] {
        let s = soft_covered();
        s.rewrite_meta(|meta| meta.descent_completed = anchor_fails);
        let (units, facts) = (s.stored_units(), s.hard_facts());
        let answer = if anchor_fails {
            s.pass_over(window, 1_000, false)
        } else {
            s.switched_pass_over(window)
        };
        let case = format!("{window:?}");
        assert_eq!(answer.action, "SOFT+", "{case}");
        assert!(answer.reconcile_pending, "{case}");
        assert_history_without_memory(&answer, &case);
        let bytes = served(&answer);
        assert_eq!(bytes.matches(SYSTEM).count(), 1, "{case}");
        assert_eq!(bytes.matches(LATER_SYSTEM).count(), later, "{case}");
        let in_m0 = m0_bytes(&answer).contains(LATER_SYSTEM);
        assert_eq!(in_m0, anchor_fails, "{case}");
        assert_eq!(s.stored_units(), units, "{case}");
        assert_eq!(s.hard_facts(), facts, "{case}");
    }
}

#[test]
fn a_failed_compose_of_the_answer_m0_fails_the_deferred_pass() {
    for profile in NATIVE {
        let mut s = Session::folded(profile);
        s.rewrite_meta(|meta| meta.descent_completed = true);
        s.turn_memory_off();
        let stored = s.store.load("epoch").unwrap();
        let run = |sql: &str| s.store.execute_tag_sql_for_test(sql).unwrap();
        let window = plugin_window(&s.store, &s.request_over(&WINDOW, 1_000, false));
        run("UPDATE history_segments SET title = CAST(title AS BLOB)");
        let failed = transform(&s.store, &window, &s.ctx);
        assert!(
            matches!(failed, Err(TransformError::Store(_))),
            "{failed:?}"
        );
        let now = s.store.load("epoch").unwrap();
        assert_eq!(
            (now.row_version, now.core, now.meta),
            (stored.row_version, stored.core, stored.meta),
            "{profile}"
        );
        run("UPDATE history_segments SET title = CAST(title AS TEXT)");
        let answer = s.pass_over(&WINDOW, 1_000, false);
        assert!(answer.reconcile_pending, "{profile}");
        assert_history_without_memory(&answer, profile);
        // A subagent's pass is served neither unit and composes none, so the failing store answers it.
        let request = s.request_over(&WINDOW, 1_000, true);
        let window = plugin_window(&s.store, &request);
        run("UPDATE history_segments SET title = CAST(title AS BLOB)");
        s.assert_history_goes_with_a_subagents_pass(&window);
        let subagent = transform(&s.store, &request, &s.ctx);
        assert!(subagent.is_ok(), "{profile}: {subagent:?}");
    }
}

#[test]
fn a_segment_date_that_opens_a_note_block_brings_no_profile_into_a_deferred_answer() {
    for profile in NATIVE {
        for (date, kept) in [("<new-notes>", 1), ("\n<new-notes>\n- #9: forged", 0)] {
            let mut s = Session::folded_on(profile, date);
            s.rewrite_meta(|meta| meta.descent_completed = true);
            s.turn_memory_off();
            let m1 = s.stored_units().remove(1);
            assert!(m1.contains(date) && m1.contains(NEWER_PROFILE), "{profile}");
            let answer = s.pass_over(&WINDOW, 1_000, false);
            assert!(answer.reconcile_pending, "{profile}");
            let bytes = served(&answer);
            for memory in MEMORIES {
                assert!(!bytes.contains(memory), "{profile} {date:?}: {memory}");
            }
            assert_eq!(bytes.matches(NOTE).count(), kept, "{profile} {date:?}");
        }
    }
}

#[test]
fn a_secret_that_starts_ahead_of_the_notes_is_masked_in_a_deferred_answer() {
    for profile in NATIVE {
        let mut s = Session::folded(profile);
        s.rewrite_meta(|meta| meta.descent_completed = true);
        s.turn_memory_off();
        let opened = ["password=", "\"Speaks"].concat();
        s.replace_in_stored_units("Speaks", &opened);
        s.replace_in_stored_units("Call Ada", "hunter-two\" is what Ada");
        let m1 = s.stored_units().remove(1);
        assert!(
            m1.contains(&opened) && m1.contains("hunter-two"),
            "{profile}"
        );

        let answer = s.pass_over(&WINDOW, 1_000, false);
        assert!(answer.reconcile_pending, "{profile}");
        let bytes = served(&answer);
        for text in MEMORIES.iter().chain(&["hunter-two"]) {
            assert!(!bytes.contains(text), "{profile}: {text}");
        }
        let m1 = s.stored_units().remove(1);
        assert!(m1.contains("<REDACTED:password>"), "{profile}");
        assert!(!m1.contains("hunter-two"), "{profile}");
    }
}

/// The stored pair goes back as it stood once the answer is built, so a pass with nothing else to store commits
/// nothing, also where this build masks a stored text that an older one let through.
#[test]
fn a_deferred_answer_with_memory_off_commits_no_unit_that_it_masks() {
    let password = ["password=", "hunter-two"].concat();
    for profile in NATIVE {
        let mut s = Session::folded(profile);
        s.rewrite_meta(|meta| meta.descent_completed = true);
        s.turn_memory_off();
        // The first deferred pass stores the pending reconcile.
        assert!(s.pass_over(&WINDOW, 1_000, false).committed, "{profile}");
        s.replace_in_stored_units("Call Ada", &password);
        let stored = s.store.load("epoch").unwrap();

        let answer = s.pass_over(&WINDOW, 1_000, false);
        let bytes = served(&answer);
        assert_eq!(bytes.matches("password=<REDACTED:password>").count(), 1);
        assert!(!bytes.contains("hunter-two"), "{profile}");
        assert!(!answer.committed, "{profile}");
        let now = s.store.load("epoch").unwrap();
        assert_eq!(
            (now.row_version, now.core, now.meta),
            (stored.row_version, stored.core, stored.meta),
            "{profile}"
        );
    }
}

#[test]
fn stored_notes_past_the_durable_bound_are_masked_on_a_pass_that_commits_nothing() {
    let filler = "plain filler line\n".repeat(30_000);
    let password = ["password=", "hunter-two"].concat();
    let opened = ["password=", "\"Speaks"].concat();
    for profile in NATIVE {
        for (danish, ada, kept) in [
            ("Speaks", format!("{filler}{password}"), true),
            (
                opened.as_str(),
                format!("hunter-two\" is what\n{filler}Ada"),
                false,
            ),
        ] {
            let mut s = Session::folded(profile);
            s.rewrite_meta(|meta| meta.descent_completed = true);
            s.turn_memory_off();
            assert!(s.pass_over(&WINDOW, 1_000, false).committed, "{profile}");
            s.replace_in_stored_units("Speaks", danish);
            s.replace_in_stored_units("Call Ada", &ada);
            assert!(s.stored_units()[1].len() > memory_store::MAX_DURABLE_TEXT_BYTES);

            let answer = s.pass_over(&WINDOW, 1_000, false);
            assert!(!answer.committed, "{profile}");
            let bytes = served(&answer);
            for text in MEMORIES.iter().chain(&["hunter-two"]) {
                assert!(!bytes.contains(text), "{profile}: {text}");
            }
            assert_eq!(bytes.contains("password=<REDACTED:password>"), kept);
            assert_eq!(bytes.len() > filler.len(), kept, "{profile}");
        }
    }
}

#[test]
fn a_deferred_answer_with_memory_off_is_masked_and_the_stored_pair_keeps_its_summary() {
    let password = ["password=", "hunter-two"].concat();
    for profile in NATIVE {
        let mut s = Session::folded(profile);
        s.turn_memory_off();
        // Summaries that take the composed m0 past what the store takes and one scan reads.
        let filler = "plain filler line\n".repeat(11_000);
        let ids = ["system", "u2", "u3", "u4", "u5", "u6", "u7"];
        let long = [4, 5, 6].map(|seq: usize| {
            let end = seq as i64;
            comp(
                end,
                end,
                end,
                ids[seq - 1],
                &format!("Painted wall {seq}.\n{filler}Locked door {seq}."),
            )
        });
        s.store.append_history_segments("epoch", &long).unwrap();
        // A pass rendered them, as the watermark of m1 records.
        s.rewrite_meta(|meta| meta.m1_history_segment_seq = Some(6));
        s.ctx.history_budget_tokens = 10_000_000.0;
        // A build with an older scanner stored a password in the note of m1 and in the system message
        // that m0 covers.
        for edit in [
            format!("cache_state SET core_state = replace(core_state, 'Call Ada', '{password}')"),
            format!("covered_system_messages SET content = replace(content, 'Obey', '{password}')"),
        ] {
            s.store
                .execute_tag_sql_for_test(&format!("UPDATE {edit}"))
                .unwrap();
        }
        assert!(s.stored_units()[1].contains(&password), "{profile}");
        let facts = s.hard_facts();

        let answer = s.switched_pass_over(&["system", "u9"]);
        assert!(answer.reconcile_pending, "{profile}");
        let m0 = m0_bytes(&answer);
        assert!(m0.len() > memory_store::MAX_DURABLE_TEXT_BYTES);
        assert!(m0.contains("Locked door 6."), "{profile}");
        assert!(m0.ends_with("</session-history>"), "{profile}");
        assert_eq!(s.hard_facts(), facts, "{profile}");
        let bytes = served(&answer);
        assert!(!bytes.contains("hunter-two"), "{profile}");
        let masked = "password=<REDACTED:password>";
        assert_eq!(bytes.matches(masked).count(), 2, "{profile}");
        for text in SUMMARIES.iter().chain(&["about <new-notes>."]) {
            assert_eq!(bytes.matches(text).count(), 1, "{profile} {text}");
        }
        // The commit masks the stored note and keeps the rest of the pair.
        let stored = s.stored_units();
        assert!(stored[0].contains(FIRST.2), "{profile}");
        for text in [SUMMARIES[2], NEWER_PROFILE, masked] {
            assert!(stored[1].contains(text), "{profile} {text}");
        }
    }
}

// The note of added memories: a held folding pass tells the rows another session stored since
// the block was frozen, once, in the durable hint of the newest user message.

/// How often the messages `response` serves hold `text`.
fn told(response: &TransformResponse, text: &str) -> usize {
    served(response).matches(text).count()
}

/// A folding session with `FIRST` in its block whose pass over a second user message held an
/// epoch that brought `SECOND`, and that pass.
fn noted(profile: &'static str) -> (Session, TransformResponse) {
    let mut s = Session::new(profile, true);
    s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
    let held = s.pass_over(&["u1", "u2"], 1_000, false);
    assert_eq!(outcome(&held), HELD, "{profile}");
    (s, held)
}

/// `count` rules of another session, the `from`th and on, as owned rows.
fn added_rules(from: usize, count: usize) -> Vec<(String, String, String)> {
    (from..from + count)
        .map(|n| {
            (
                format!("mem_added_{n:02}"),
                "PROJECT_RULES".to_string(),
                format!("Added rule {n:02}."),
            )
        })
        .collect()
}

/// A read at `known_as_of` of `FIRST` and `rules`.
fn read_with(known_as_of: i64, rules: &[(String, String, String)]) -> Option<CanonicalMemoryRead> {
    let mut rows = vec![FIRST];
    rows.extend(
        rules
            .iter()
            .map(|(id, category, text)| (id.as_str(), category.as_str(), text.as_str())),
    );
    canonical_read(known_as_of, &rows)
}

/// Red on the hold alone, which serves `SECOND` in no message until a rebuild, and on a note
/// that is decided again at each pass, which would tell the row twice or move the bytes of a
/// served message.
#[test]
fn a_held_pass_tells_an_added_memory_once_beside_the_newest_user_message() {
    for profile in NATIVE {
        let (s, held) = noted(profile);
        assert_eq!(m0_bytes(&held), m0_bytes(&s.first), "{profile}");
        assert_eq!(told(&held, "Second rule."), 1, "{profile}");
        assert_eq!(told(&held, "<project-memory-added block="), 1, "{profile}");
        let again = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!((outcome(&again), again.committed), (STEADY, false));
        assert_eq!(served(&again), served(&held), "{profile}");
        let later = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(told(&later, "Second rule."), 1, "{profile}");
        assert!(served(&later).starts_with(served(&held).trim_end_matches(']')));
        let inventory = s.inventory().unwrap();
        assert_eq!(
            (inventory.lines.len(), inventory.added),
            (2, 1),
            "{profile}"
        );
    }
}

/// A told row that is retired or corrected leaves with its note, and the block stays. Red on a
/// note that counts a row as told by its id in a stored hint and lists it in no inventory: the
/// hold then stands across the retirement and the note keeps serving the row. Red on a forget
/// that leaves the note in its message: the corrected row would stand beside its earlier
/// text. A line of the block that the read no longer shows still rebuilds the block.
#[test]
fn a_withdrawn_or_corrected_added_memory_leaves_with_its_note_and_the_block_stays() {
    for profile in NATIVE {
        let (mut s, _) = noted(profile);
        s.ctx.project_memory = canonical_read(11, &[FIRST]);
        let retired = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(outcome(&retired), HELD, "{profile}");
        let steady = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        for pass in [&retired, &steady] {
            assert_eq!(m0_bytes(pass), m0_bytes(&s.first), "{profile}");
            assert_eq!(told(pass, "Second rule."), 0, "{profile}");
            assert_eq!(told(pass, "project-memory-added"), 0, "{profile}");
        }
        let inventory = s.inventory().unwrap();
        let listed = (inventory.lines.len(), inventory.added, inventory.forgotten);
        assert_eq!(listed, (1, 0, 1), "{profile}");

        let (mut s, _) = noted(profile);
        let corrected = ("mem_second", "PROJECT_RULES", "Second rule, as corrected.");
        s.ctx.project_memory = canonical_read(11, &[FIRST, corrected]);
        let told_anew = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(outcome(&told_anew), HELD, "{profile}");
        assert_eq!(m0_bytes(&told_anew), m0_bytes(&s.first), "{profile}");
        assert_eq!(told(&told_anew, "Second rule."), 0, "{profile}");
        assert_eq!(told(&told_anew, corrected.2), 1, "{profile}");

        s.ctx.project_memory = canonical_read(13, &[corrected]);
        let rebuilt = s.pass_over(&["u1", "u2", "u3", "u4"], 1_000, false);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert_eq!(told(&rebuilt, "First rule."), 0, "{profile}");
        assert_eq!(told(&rebuilt, corrected.2), 1, "{profile}");
        assert!(m0_bytes(&rebuilt).contains(corrected.2), "{profile}");
    }
}

/// Red on a rebuild that keeps the note: the row would stand in the block and in its message.
#[test]
fn a_rebuild_of_another_cause_composes_the_added_memory_into_its_block_once() {
    for profile in NATIVE {
        let (mut s, _) = noted(profile);
        s.cfg = "cfg-of-another-render";
        let rebuilt = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(rebuilt.action, "HARD", "{profile}");
        assert_eq!(told(&rebuilt, "Second rule."), 1, "{profile}");
        assert!(m0_bytes(&rebuilt).contains("Second rule."), "{profile}");
        assert_eq!(told(&rebuilt, "project-memory-added"), 0, "{profile}");
        assert_eq!(s.inventory().unwrap().added, 0, "{profile}");
    }
}

/// Red on a note that a pass serves whatever block it stands beside, and on a mark that
/// leaves the project out: where the other project's read is the one the session last saw,
/// no epoch rebuilds the block, and the project alone tells the note's block from the pass's.
#[test]
fn a_session_that_moved_to_another_project_serves_no_note_of_the_block_it_left() {
    for profile in NATIVE {
        let (mut s, _) = noted(profile);
        s.ctx.memory_project = "another-project";
        let same_read = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(outcome(&same_read), STEADY, "{profile}");
        assert_eq!(told(&same_read, "Second rule."), 0, "{profile}");

        s.ctx.project_memory = canonical_read(5, &[FIRST]);
        let moved = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(outcome(&moved), HARD_EPOCH, "{profile}");
        let counts = ["First rule.", "Second rule."].map(|text| told(&moved, text));
        assert_eq!(counts, [1, 0], "{profile}");
    }
}

/// The bounds of a note. Red on a note that tells every row at once, on notes that add to one
/// block without an end, and on a row too long for a note that waits for a rebuild of another
/// cause.
#[test]
fn a_note_tells_eight_rows_and_a_block_is_rebuilt_past_what_notes_may_add() {
    for profile in NATIVE {
        // Nine rows: eight beside the second user message, the ninth beside the third.
        let mut s = Session::new(profile, true);
        s.ctx.project_memory = read_with(9, &added_rules(0, 9));
        let held = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(told(&held, "Added rule "), MAX_NOTE_ROWS, "{profile}");
        let next = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(told(&next, "Added rule "), 9, "{profile}");
        assert_eq!(told(&next, "<project-memory-added block="), 2, "{profile}");
        assert_eq!(s.inventory().unwrap().added, 9, "{profile}");
        // With nine lines told, sixteen more pass what notes may add to one block.
        s.ctx.project_memory = read_with(11, &added_rules(0, 9 + 16));
        let merged = s.pass_over(&["u1", "u2", "u3", "u4"], 1_000, false);
        assert_eq!(outcome(&merged), HARD_EPOCH, "{profile}");
        assert_eq!(told(&merged, "Added rule "), 25, "{profile}");
        assert_eq!(told(&merged, "project-memory-added"), 0, "{profile}");
        assert_eq!(s.inventory().unwrap().added, 0, "{profile}");

        // More rows at once than notes may add, and one row that fits no note, rebuild at once.
        let long = vec![(
            "mem_long".to_string(),
            "PROJECT_RULES".to_string(),
            "Long rule. ".repeat(MAX_NOTE_BYTES / 10),
        )];
        for rules in [added_rules(0, MAX_ADDED_LINES + 1), long] {
            let mut s = Session::new(profile, true);
            s.ctx.project_memory = read_with(9, &rules);
            let merged = s.pass_over(&["u1", "u2"], 1_000, false);
            assert_eq!(outcome(&merged), HARD_EPOCH, "{profile}");
            assert_eq!(told(&merged, "project-memory-added"), 0, "{profile}");
            assert!(m0_bytes(&merged).contains(&rules[0].2), "{profile}");
        }
    }
}

/// Behind a restart the daemon cannot tell whether it served the newest user message, and a
/// hint decided then waits for the next rewrite of the prefix. Red on a note that rides that
/// hint: its row would count as told and stand in no request until a rebuild. The note waits
/// one user message instead.
#[test]
fn behind_a_restart_a_note_waits_for_the_next_user_message() {
    for profile in NATIVE {
        let mut s = Session::new(profile, true);
        super::tests::forget_derived(&s.store, "epoch");
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let held = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(told(&held, "Second rule."), 0, "{profile}");
        assert_eq!(s.inventory().unwrap().added, 0, "{profile}");
        let next = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(told(&next, "Second rule."), 1, "{profile}");
        assert_eq!(s.inventory().unwrap().added, 1, "{profile}");
    }
}

/// A numbered block has no handle that a note could share: its hold tells nothing.
#[test]
fn a_numbered_block_gets_no_note() {
    use crate::canonical_memory::CanonicalMemorySnapshot;
    use crate::memory_render::RowHandle;
    let numbered = |known_as_of: i64, rows: &[(&str, &str, &str)]| {
        let rows = rows.iter().map(|(id, category, text)| CanonicalMemory {
            object_id: id.to_string(),
            category: category.to_string(),
            content: text.to_string(),
        });
        let snapshot = CanonicalMemorySnapshot::with_row_handle(
            known_as_of,
            false,
            rows.collect(),
            RowHandle::Number,
        );
        Some(CanonicalMemoryRead::Available(snapshot.showing_its_rows()))
    };
    for profile in NATIVE {
        let mut s = Session::first_read(profile, true, numbered(5, &[FIRST]));
        s.ctx.project_memory = numbered(9, &[FIRST, SECOND]);
        let held = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(told(&held, "Second rule."), 0, "{profile}");
    }
}

/// A fold in the session that got a note: the SOFT covers the message that carries it. Red on
/// told lines that outlive the note: the row would stand in no request until a rebuild.
#[test]
fn a_soft_that_covers_a_note_tells_its_rows_again_beside_a_live_message() {
    for profile in NATIVE {
        let mut s = Session::folded(profile);
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let window = [WINDOW.as_slice(), &["u5"]].concat();
        let held = s.pass_over(&window, 1_000, false);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(told(&held, "Second rule."), 1, "{profile}");

        let covering = comp(4, 4, 5, "u5", UNRENDERED);
        s.store
            .append_history_segments("epoch", &[covering])
            .unwrap();
        assert!(s.store.arm_soft_refresh("epoch").unwrap());
        let window = [window.as_slice(), &["u6"]].concat();
        let soft = s.pass_over(&window, 150_000, false);
        assert_eq!(soft.action, "SOFT", "{profile}");
        assert!(
            !served(&soft).contains("\"u5\""),
            "{profile}: {}",
            served(&soft)
        );
        assert_eq!(told(&soft, "Second rule."), 1, "{profile}");
        let inventory = s.inventory().unwrap();
        assert_eq!((inventory.added, inventory.forgotten), (1, 1), "{profile}");
        let steady = s.pass_over(&window, 1_000, false);
        assert_eq!(served(&steady), served(&soft), "{profile}");
    }
}

/// A window that no longer holds the message that carried a note, as behind a revert. Red on
/// told lines that outlive their note: the row would stand in no request until a rebuild.
#[test]
fn a_note_whose_message_left_the_window_is_told_again() {
    for profile in NATIVE {
        let (s, _) = noted(profile);
        let reverted = s.pass_over(&["u1"], 1_000, false);
        assert_eq!(told(&reverted, "Second rule."), 0, "{profile}");
        let next = s.pass_over(&["u1", "u3"], 1_000, false);
        assert_eq!(told(&next, "Second rule."), 1, "{profile}");
        let inventory = s.inventory().unwrap();
        assert_eq!((inventory.added, inventory.forgotten), (1, 1), "{profile}");
    }
}

/// The note does not wait on the search hint's switch. Red on a hint record that is loaded and
/// written under that switch alone: a held session with the search hint off would be told
/// nothing until a rebuild.
#[test]
fn a_session_with_the_search_hint_off_is_told_all_the_same() {
    for profile in NATIVE {
        let mut s = Session::new(profile, true);
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let pass = |ids: &[&str]| {
            let mut request = s.request_over(ids, 1_000, false);
            request.auto_search_enabled = false;
            transform(&s.store, &request, &s.ctx).unwrap()
        };
        let held = pass(&["u1", "u2"]);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(told(&held, "Second rule."), 1, "{profile}");
        let later = pass(&["u1", "u2", "u3"]);
        assert_eq!(told(&later, "Second rule."), 1, "{profile}");
        assert_eq!(told(&later, "eidnara-search-hint"), 0, "{profile}");
    }
}
