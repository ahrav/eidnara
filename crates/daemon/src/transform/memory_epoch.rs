//! KD-E05 on both paths: a Pi or OpenCode pass keeps m0 across a project-memory epoch
//! while the pass's own read shows each line of m0's inventory; a disable, a line the read does
//! not show, a missing or unreadable inventory on any profile, a withheld read of an m0 that holds
//! kernel memory, a project move, and every profile other than Pi and OpenCode keep the epoch's HARD.
//! KD-P13 on the folding path: a held session is told each memory that joined, once, beside a typed message.
//! When memory is disabled, the folding path omits memory from both deferred and raw pending-rewrite answers.

use memory_store::{MemoryStore, StoredHistorySegment};

use super::tests::{
    canonical_read, comp, item, m0_bytes, pctx, plugin_window, req, served_bytes as served, store,
    subagent_req, switched, system_item, wire_item, with_usage,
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
/// [`NOTE`] as its block shows it.
const SHOWN_NOTE: &str = "Call Ada about &lt;new-notes&gt;.";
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
    /// Whether the agent has the tool to drop outputs, so that the session's messages carry tags.
    tags: bool,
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
            tags: false,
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
        request.tool_present = self.tags;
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
        let beside = [SHOWN_NOTE, DOCUMENT];
        for text in MEMORIES.iter().chain(&SUMMARIES).chain(&beside) {
            assert!(served(&soft).contains(text), "{profile} {text}");
        }
        assert!(!served(&soft).contains(NOTE), "{profile}");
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
            mark: String::new(),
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

/// A named session whose m0 an earlier build composed, with a person's own line and no mark. The first read that shows the
/// line marked rebuilds m0 once, and the pass behind it changes nothing. The two reads are written here by hand: that the
/// daemon's read lays the mark is held where the read is.
#[test]
fn an_m0_from_before_the_principals_mark_rebuilds_once_and_the_marked_one_stands() {
    let marked = "(for this user alone) First rule.";
    for (profile, folds) in NATIVE
        .into_iter()
        .flat_map(|profile| [(profile, false), (profile, true)])
    {
        let case = format!("{profile}, folds {folds}");
        let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
        ctx.fold_authority.eidnara_folds = folds;
        ctx.memory_reader = Some("principal:ana".to_owned());
        ctx.project_memory = canonical_read(5, &[FIRST]);
        let mut s = Session::with_context(profile, ctx);
        assert!(!served(&s.first).contains(marked), "{case}");

        s.ctx.project_memory = canonical_read(5, &[(FIRST.0, FIRST.1, marked)]);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{case}");
        assert!(served(&rebuilt).contains(marked), "{case}");
        let steady = s.pass(1_000);
        assert_eq!(
            (outcome(&steady), steady.committed),
            (STEADY, false),
            "{case}"
        );
        assert_eq!(served(&steady), served(&rebuilt), "{case}");
    }
}

/// A session whose m0 an earlier build composed, with the daemon's mark behind the statement. A native Pi or OpenCode
/// session keeps that m0 across the moved mark, since each line has the digest it had, and shows the mark ahead of the
/// colon from its next HARD on, and so does one that Eidnara folds. The other profiles rebuild m0 once.
#[test]
fn an_m0_from_before_the_mark_moved_is_held_natively_and_rebuilds_once_elsewhere() {
    let mark = " (stated 2026-03-01; contested 2026-04-09 by mem_b: \"500.\")";
    let of = |mark: &str, content: String| {
        let row = CanonicalMemory {
            object_id: FIRST.0.to_owned(),
            category: FIRST.1.to_owned(),
            mark: mark.to_owned(),
            content,
        };
        let read = crate::canonical_memory::CanonicalMemorySnapshot::new(5, false, vec![row]);
        Some(CanonicalMemoryRead::Available(read.showing_its_rows()))
    };
    let json = |line: String| serde_json::to_string(&line).unwrap().replace('"', "");
    let behind = json(format!("mem_first: {}{mark}", FIRST.2));
    let ahead = json(format!("mem_first{mark}: {}", FIRST.2));
    let others = ["claude-code-anthropic", "owned-llmrunner"];
    let both = |folds: bool| NATIVE.map(|profile| (profile, folds)).into_iter();
    for (profile, folds) in both(false)
        .chain(both(true))
        .chain(others.map(|profile| (profile, false)))
    {
        let case = format!("{profile}, folds {folds}");
        let shown = |pass: &TransformResponse| {
            let bytes = served(pass).replace('"', "");
            (bytes.contains(&behind), bytes.contains(&ahead))
        };
        let mut s = Session::first_read(profile, folds, of("", format!("{}{mark}", FIRST.2)));
        assert_eq!(shown(&s.first), (true, false), "{case}");

        s.ctx.project_memory = of(mark, FIRST.2.to_owned());
        let updated = s.pass(1_000);
        if NATIVE.contains(&profile) {
            assert_eq!(outcome(&updated), HELD, "{case}");
            assert_eq!(served(&updated), served(&s.first), "{case}");
            s.cfg = "cfg-2";
            assert_eq!(shown(&s.pass(1_000)), (false, true), "{case}");
        } else {
            assert_eq!(outcome(&updated), HARD_EPOCH, "{case}");
            assert_eq!(shown(&updated), (false, true), "{case}");
        }
        let steady = s.pass(1_000);
        assert_eq!(
            (outcome(&steady), steady.committed),
            (STEADY, false),
            "{case}"
        );
    }
}

/// A session whose m0 an earlier build composed with the excerpt of a contest that this build leaves out, beside a contest
/// that keeps its quotation. The line without its excerpt is another line, so m0 is rebuilt once on every profile, and the
/// pass behind it changes nothing.
#[test]
fn an_m0_with_an_excerpt_that_is_now_left_out_rebuilds_once() {
    let of = |lines: [(&str, &str, String); 2]| {
        let rows = lines.map(|(id, mark, content)| CanonicalMemory {
            object_id: id.to_owned(),
            category: "PROJECT_RULES".to_owned(),
            mark: mark.to_owned(),
            content,
        });
        let read = crate::canonical_memory::CanonicalMemorySnapshot::new(5, false, rows.to_vec());
        Some(CanonicalMemoryRead::Available(read.showing_its_rows()))
    };
    let dates = " (stated 2026-03-01; contested 2026-04-09 by mem_b";
    let quoting = format!("{dates}: \"500.\")");
    let named = format!("{dates})");
    let others = ["claude-code-anthropic", "owned-llmrunner"];
    for (profile, folds) in NATIVE
        .into_iter()
        .flat_map(|profile| [(profile, false), (profile, true)])
        .chain(others.map(|profile| (profile, false)))
    {
        let case = format!("{profile}, folds {folds}");
        let earlier = of([
            (FIRST.0, "", format!("{}{dates}: \"API_KEY=\")", FIRST.2)),
            (SECOND.0, "", format!("{}{quoting}", SECOND.2)),
        ]);
        let mut s = Session::first_read(profile, folds, earlier);
        assert!(served(&s.first).contains("API_KEY"), "{case}");

        s.ctx.project_memory = of([
            (FIRST.0, &named, FIRST.2.to_owned()),
            (SECOND.0, &quoting, SECOND.2.to_owned()),
        ]);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{case}");
        let bytes = served(&rebuilt).replace(['"', '\\'], "");
        assert!(!bytes.contains("API_KEY"), "{case}");
        assert!(
            bytes.contains(&format!("mem_first{named}: {}", FIRST.2)),
            "{case}"
        );
        let kept = format!("mem_second{quoting}: {}", SECOND.2).replace('"', "");
        assert!(bytes.contains(&kept), "{case}");
        let steady = s.pass(1_000);
        assert_eq!(
            (outcome(&steady), steady.committed),
            (STEADY, false),
            "{case}"
        );
        assert_eq!(served(&steady), served(&rebuilt), "{case}");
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

/// Two readers of one project whose reads list the same rows can differ in what the block says it left out, so an m0
/// frozen for one is rebuilt for the other, and the other is told nothing of the first one's read.
#[test]
fn another_reader_takes_the_hard_also_where_its_read_shows_every_line_of_m0() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        let cut = "further statements of the user";
        for reader in [Some("principal:hers"), Some("principal:his"), None] {
            s.ctx.memory_reader = reader.map(str::to_owned);
            // Her read alone was cut, by rows of hers, and its block says so.
            let hers = reader == Some("principal:hers");
            let mut rows = vec![CanonicalMemory {
                object_id: FIRST.0.to_owned(),
                category: FIRST.1.to_owned(),
                mark: String::new(),
                content: FIRST.2.to_owned(),
            }];
            rows.extend(crate::memory_render::also_in_memory_rows(hers, false));
            let read = crate::canonical_memory::CanonicalMemorySnapshot::new(5, hers, rows);
            s.ctx.project_memory = Some(CanonicalMemoryRead::Available(read.showing_its_rows()));
            for expected in [HARD_EPOCH, STEADY] {
                let pass = s.pass(1_000);
                assert_eq!(outcome(&pass), expected, "{profile} {reader:?}");
                assert_eq!(served(&pass).contains(cut), hers, "{profile} {reader:?}");
                let told = serde_json::to_value(&pass.project_memory).unwrap();
                assert_eq!(told["truncated"], hers, "{profile} {reader:?}");
            }
        }
        // With no memory to deliver and none in m0 a change of reader changes nothing.
        s.ctx.memory_auto_inject = false;
        s.pass(1_000);
        for reader in [Some("principal:hers"), None] {
            s.ctx.memory_reader = reader.map(str::to_owned);
            assert_eq!(outcome(&s.pass(1_000)), STEADY, "{profile} {reader:?}");
        }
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
fn claude_code_and_the_folding_path_keep_the_epoch_hard_and_the_folding_digest() {
    let mut cc = Session::new(SerializerProfile::ClaudeCodeAnthropic.wire_id(), false);
    cc.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
    assert_eq!(outcome(&cc.pass(1_000)), HARD_EPOCH);
    for profile in NATIVE {
        let mut s = Session::new(profile, true);
        let frozen = s.digest(s.frozen_revision());
        assert_eq!(s.meta().m1_revision, frozen, "{profile}");
        // A folding disable moves the digest, which its fold reads to record the transition.
        s.ctx.memory_enabled = false;
        s.ctx.project_memory = None;
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
        let disabled = s.meta().m1_revision;
        assert_eq!(
            (disabled == s.digest(None), disabled == frozen),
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
    for text in SUMMARIES.iter().chain(&[SHOWN_NOTE, DOCUMENT]) {
        assert_eq!(bytes.matches(text).count(), 1, "{case}: {text}");
    }
    assert!(!bytes.contains(NOTE), "{case}");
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
            let shown = bytes.matches(SHOWN_NOTE).count();
            assert_eq!(shown, kept, "{profile} {date:?}");
            assert!(!bytes.contains(NOTE), "{profile} {date:?}");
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
        for text in SUMMARIES.iter().chain(&["about &lt;new-notes&gt;."]) {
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

const THIRD: (&str, &str, &str) = ("mem_third", "PROJECT_RULES", "Third rule.");
/// A line that an own session's inventory lists and a subagent's leaves out.
const FILE: (&str, &str, &str) = (
    "nfu_1",
    crate::memory_render::NAMED_FILES_SECTION,
    "src/lib.rs (the agent used it before)",
);
/// The window of [`holding_behind_a_fold`], whose first message the fold covers.
const FOLDED_WINDOW: [&str; 2] = ["u1", "u2"];

/// A folding session of `profile` with the switch set, whose first pass rendered `first`.
fn holding(profile: &'static str, first: Option<CanonicalMemoryRead>) -> Session {
    let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
    ctx.folding_epoch_hold = true;
    ctx.project_memory = first;
    Session::with_context(profile, ctx)
}

/// [`holding`] over `FIRST` at commit 5, held over a read at commit 9 that gains `SECOND`.
fn held(profile: &'static str) -> Session {
    let mut s = holding(profile, canonical_read(5, &[FIRST]));
    s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
    assert_eq!(outcome(&s.pass(1_000)), HELD, "{profile}");
    s
}

/// The session keeps serving `FIRST` while its commit 9 read shows both rows and renders `SECOND`
/// alone.
fn held_behind_a_newer_block(profile: &'static str) -> Session {
    let mut s = holding(profile, canonical_read(5, &[FIRST]));
    let [block, whole] = [&[SECOND][..], &[FIRST, SECOND]].map(|rows| {
        let Some(CanonicalMemoryRead::Available(read)) = canonical_read(9, rows) else {
            unreachable!()
        };
        read
    });
    let rendered = block.inventory().clone();
    let read = block.rendering_as(&whole).with_inventory(rendered);
    s.ctx.project_memory = Some(CanonicalMemoryRead::Available(read));
    assert_eq!(outcome(&s.pass(1_000)), HELD, "{profile}");
    s
}

/// [`holding`] over `FIRST` at commit 5 with a rendered summary: a folding pass refreshes m1 only
/// behind a fold. Its next read gains `SECOND`.
fn holding_behind_a_fold(profile: &'static str) -> Session {
    let mut s = holding(profile, canonical_read(5, &[FIRST]));
    s.store
        .replace_history_segments("epoch", &[comp(1, 1, 1, "u1", SUMMARIES[0])])
        .unwrap();
    s.first = s.pass_over(&FOLDED_WINDOW, 1_000, false);
    assert_eq!(
        outcome(&s.first),
        ("HARD", Some("coverage_fold"), None),
        "{profile}"
    );
    s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
    s
}

/// Stores a note for the session's next m1 and asks for that m1.
fn add_ready_note(s: &Session) {
    super::deferred_notes::ready_note(&s.store, "git:proj", NOTE);
    let armed = s.store.arm_soft_refresh("epoch").unwrap();
    assert!(armed, "{}", s.profile);
}

fn assert_composed(s: &Session, composition: &Option<ProjectMemoryComposition>) {
    let (meta, profile) = (s.meta(), s.profile);
    assert_eq!(&meta.project_memory, composition, "{profile}");
    let revision = (composition.as_ref()).and_then(ProjectMemoryComposition::revision);
    assert_eq!(meta.m1_revision, s.digest(revision), "{profile}");
}

fn steady_pass(s: &Session, ids: &[&str], input_tokens: u64) -> TransformResponse {
    let row_version = || s.store.load("epoch").unwrap().row_version;
    let before = row_version();
    let steady = s.pass_over(ids, input_tokens, false);
    assert_eq!(
        (outcome(&steady), steady.committed, row_version()),
        (STEADY, false, before),
        "{}",
        s.profile
    );
    steady
}

/// The next pass answers no epoch, commits nothing and serves the bytes of `expected`.
fn assert_steady(s: &Session, expected: &TransformResponse) {
    let steady = steady_pass(s, &["u1"], 1_000);
    assert_eq!(served(&steady), served(expected), "{}", s.profile);
}

#[test]
fn the_folding_path_holds_m0_while_each_line_shows_and_rebuilds_it_for_a_withdrawn_one() {
    for profile in NATIVE {
        let mut s = holding(profile, canonical_read(5, &[FIRST]));
        let frozen = s.meta();
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let held = s.pass(1_000);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(served(&held), served(&s.first), "{profile}");
        assert_eq!(held.project_memory, frozen.project_memory, "{profile}");
        let meta = s.meta();
        assert_eq!(meta.project_memory, frozen.project_memory, "{profile}");
        assert_eq!(meta.m1_revision, frozen.m1_revision, "{profile}");
        // The observed revision is the one that a session records whose first read is this one.
        let observed = Session::first_read(profile, true, canonical_read(9, &[FIRST, SECOND]));
        let observed = observed.meta().m1_external_revision;
        assert_ne!(observed, frozen.m1_external_revision, "{profile}");
        assert_eq!(meta.m1_external_revision, observed, "{profile}");
        assert_steady(&s, &s.first);

        // A pending state-sync epoch with no moved revision is held once as well.
        s.arm_pending_epoch();
        assert_eq!(outcome(&s.pass(1_000)), HELD, "{profile}");
        assert!(!s.meta().project_memory_epoch_pending, "{profile}");
        assert_steady(&s, &s.first);

        s.ctx.project_memory = canonical_read(11, &[SECOND]);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        let bytes = served(&rebuilt);
        assert!(bytes.contains(SECOND.2), "{profile}");
        assert!(!bytes.contains(FIRST.2), "{profile}");
        assert_composed(&s, &s.ctx.project_memory_composition());
        assert_steady(&s, &rebuilt);
        s.ctx.project_memory = canonical_read(13, &[FIRST, SECOND]);
        let again = s.pass(1_000);
        assert_eq!(outcome(&again), HELD, "{profile}");
        assert_eq!(served(&again), bytes, "{profile}");

        // A named file is a line of the block as well.
        let mut s = holding(profile, canonical_read(5, &[FILE, FIRST]));
        assert!(served(&s.first).contains("src/lib.rs"), "{profile}");
        s.ctx.project_memory = canonical_read(9, &[FIRST]);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(!served(&rebuilt).contains("src/lib.rs"), "{profile}");

        let mut s = holding(profile, canonical_read(5, &[]));
        assert!(!s.inventory().unwrap().holds_memory(), "{profile}");
        s.ctx.project_memory = canonical_read(9, &[FIRST]);
        assert_eq!(outcome(&s.pass(1_000)), HELD, "{profile}");
        assert_steady(&s, &s.first);
    }
}

#[test]
fn a_folding_pass_checks_its_own_read_whether_or_not_the_revision_moved() {
    for profile in NATIVE {
        // The rows m0 was composed from, and the rows of a held epoch, each at its own revision.
        let composed = holding(profile, canonical_read(5, &[FIRST]));
        for (mut s, rows) in [
            (composed, &[FIRST][..]),
            (held(profile), &[FIRST, SECOND][..]),
        ] {
            let observed = s.meta().m1_external_revision;
            s.ctx.project_memory = Some(read_showing_nothing(9, rows));
            assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile} {rows:?}");
            // The control: no revision moved.
            assert_eq!(s.meta().m1_external_revision, observed, "{profile}");
        }

        let mut s = held_behind_a_newer_block(profile);
        assert_steady(&s, &s.first);
        let observed = s.meta().m1_external_revision;
        s.ctx.project_memory = canonical_read(9, &[SECOND]);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert_eq!(s.meta().m1_external_revision, observed, "{profile}");
        assert!(served(&rebuilt).contains(SECOND.2), "{profile}");
        assert!(!served(&rebuilt).contains(FIRST.2), "{profile}");
        assert_steady(&s, &rebuilt);

        // An m0 frozen from no canonical read is not checked until an epoch.
        let mut s = holding(profile, canonical_read(5, &[FIRST]));
        s.rewrite_meta(|meta| meta.project_memory = None);
        s.ctx.project_memory = Some(read_showing_nothing(5, &[FIRST]));
        assert_steady(&s, &s.first);
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");

        // A pass that defers for a lineage anchor rebuilds nothing, as at any other epoch, and the
        // check stays due. Its answer holds an m0 of its own read, without the line that is gone.
        let mut s = held_behind_a_newer_block(profile);
        s.rewrite_meta(|meta| meta.descent_completed = true);
        s.ctx.project_memory = canonical_read(9, &[SECOND]);
        for _ in 0..2 {
            let deferred = s.pass(1_000);
            let expected = ("SOFT+", Some("lineage_anchor_mismatch"), None);
            assert_eq!(outcome(&deferred), expected, "{profile}");
            let memories = [FIRST.2, SECOND.2].map(|text| count(&deferred, text));
            assert_eq!(memories, [0, 1], "{profile}");
            let own = s.ctx.project_memory_composition();
            assert_eq!(deferred.project_memory, own, "{profile}");
        }
        s.rewrite_meta(|meta| meta.descent_completed = false);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(!served(&rebuilt).contains(FIRST.2), "{profile}");
    }
}

#[test]
fn a_folding_session_stored_without_an_inventory_takes_its_first_epoch_hard_and_holds_the_next() {
    for profile in NATIVE {
        let keys = |s: &Session| -> Vec<String> {
            let units = s.store.load("epoch").unwrap().core.frozen_units;
            units.into_iter().map(|unit| unit.key).collect()
        };
        // A build before the switch stored no inventory beside m0.
        let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
        ctx.folding_epoch_hold = false;
        ctx.project_memory = canonical_read(5, &[FIRST]);
        let mut s = Session::with_context(profile, ctx);
        assert_eq!(keys(&s), ["m0", "m1"], "{profile}");

        s.ctx.folding_epoch_hold = true;
        assert_steady(&s, &s.first);
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(served(&rebuilt).contains(SECOND.2), "{profile}");
        assert_eq!(keys(&s), ["m0", "m1", M0_INVENTORY_KEY], "{profile}");
        s.ctx.project_memory = canonical_read(11, &[FIRST, SECOND, THIRD]);
        let held = s.pass(1_000);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(served(&held), served(&rebuilt), "{profile}");

        // With the switch off again a stored inventory holds nothing, and the HARD leaves none.
        s.ctx.folding_epoch_hold = false;
        assert_steady(&s, &held);
        s.ctx.project_memory = canonical_read(13, &[FIRST, SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
        assert_eq!(keys(&s), ["m0", "m1"], "{profile}");
    }
}

/// The outcome, the served bytes and the stored state of each pass of a folding subagent whose
/// reads show `FIRST`, then `SECOND` as well, then `SECOND` alone.
fn subagent_passes(
    profile: &str,
    folding_epoch_hold: bool,
) -> Vec<(String, String, CoreState, ModuleMeta)> {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
    ctx.folding_epoch_hold = folding_epoch_hold;
    let mut request = subagent_req("child", 1_000, vec![item("u1", 1, "live prompt")]);
    request.serializer_profile = profile.to_string();
    let mut passes = Vec::new();
    for (commit, rows) in [
        (5, &[FIRST][..]),
        (9, &[FIRST, SECOND][..]),
        (11, &[SECOND][..]),
    ] {
        // A state sync marks the epoch of a stored session, which a hold would clear.
        let loaded = store.load("child").unwrap();
        if loaded.row_version.is_some() {
            let mut meta = loaded.meta.clone();
            meta.project_memory_epoch_pending = true;
            store
                .commit("child", loaded.row_version, &loaded.core, &meta)
                .unwrap();
        }
        ctx.project_memory = canonical_read(commit, rows);
        let answer = transform(&store, &request, &ctx).unwrap();
        assert_eq!(answer.project_memory_epoch, None, "{profile} {rows:?}");
        let stored = store.load("child").unwrap();
        let outcome = format!("{:?}", outcome(&answer));
        passes.push((outcome, served(&answer), stored.core, stored.meta));
    }
    passes
}

#[test]
fn a_folding_subagent_is_never_held_and_another_profile_rebuilds_the_m0_a_native_pass_held() {
    for profile in NATIVE {
        // The switch changes no answer and no stored byte of a subagent's pass.
        let passes = subagent_passes(profile, true);
        assert_eq!(passes, subagent_passes(profile, false), "{profile}");
        let bytes: Vec<&str> = passes.iter().map(|pass| pass.1.as_str()).collect();
        assert!(bytes[0].contains(FIRST.2), "{profile}");
        assert_eq!(bytes[1], bytes[0], "{profile}");
        assert!(bytes[2].contains(SECOND.2), "{profile}");
        assert!(!bytes[2].contains(FIRST.2), "{profile}");
        for (_, _, core, _) in &passes {
            assert!(m0_inventory(core).is_some(), "{profile}");
        }

        // A held session that turns out to be a subagent's gets the block of its own read.
        let known_late = held(profile).pass_over(&["u1"], 1_000, true);
        assert_eq!(known_late.project_memory_epoch, None, "{profile}");
        let bytes = served(&known_late);
        for memory in [FIRST.2, SECOND.2] {
            assert!(bytes.contains(memory), "{profile} {memory}");
        }
        assert!(!bytes.contains(PROFILE), "{profile}");

        // The read of the hold moves no revision, and the other profile cannot hold.
        let mut s = held(profile);
        s.profile = "owned-llmrunner";
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(served(&rebuilt).contains(SECOND.2), "{profile}");
        assert!(s.inventory().is_some(), "{profile}");
        assert_steady(&s, &rebuilt);
    }

    for profile in [
        "claude-code-anthropic",
        "owned-llmrunner",
        "owned-model_execution",
    ] {
        let mut s = holding(profile, canonical_read(5, &[FIRST]));
        assert!(!s.inventory().unwrap().oversized, "{profile}");
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(served(&rebuilt).contains(SECOND.2), "{profile}");
    }
}

#[test]
fn a_folding_withheld_read_a_disable_and_another_project_rebuild_a_held_m0() {
    for profile in NATIVE {
        let mut s = held(profile);
        s.ctx.project_memory = withheld();
        let without = s.pass(1_000);
        assert_eq!(outcome(&without), HARD_EPOCH, "{profile}");
        assert!(served(&without).contains(PROFILE), "{profile}");
        assert!(!served(&without).contains(FIRST.2), "{profile}");
        assert_steady(&s, &without);
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let back = s.pass(1_000);
        assert_eq!(outcome(&back), HARD_EPOCH, "{profile}");
        assert!(served(&back).contains(SECOND.2), "{profile}");

        let mut s = held(profile);
        s.turn_memory_off();
        let off = s.pass(1_000);
        assert_eq!(outcome(&off), HARD_EPOCH, "{profile}");
        assert!(!served(&off).contains(FIRST.2), "{profile}");
        assert_steady(&s, &off);

        // The read of the hold shows each line, and the pass is of another project.
        let mut s = held(profile);
        s.ctx.memory_project = "another-project";
        let moved = s.pass(1_000);
        assert_eq!(outcome(&moved), HARD_EPOCH, "{profile}");
        let project = s.inventory().unwrap().project;
        assert_eq!(project, "another-project", "{profile}");
        assert_steady(&s, &moved);

        // The read of the hold shows each line, and the pass is another reader's.
        let mut s = held(profile);
        s.ctx.memory_reader = Some("principal:his".to_owned());
        let his = s.pass(1_000);
        assert_eq!(outcome(&his), HARD_EPOCH, "{profile}");
        assert!(served(&his).contains(SECOND.2), "{profile}");
        assert_steady(&s, &his);
    }
}

#[test]
fn a_folding_session_that_moves_to_another_project_serves_its_documents_where_no_revision_moved() {
    let roots = tempfile::tempdir().unwrap();
    let [a, b] = ["A", "B"].map(|name| -> &'static str {
        let root = roots.path().join(name);
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("ARCHITECTURE.md"), format!("Layout of {name}.")).unwrap();
        String::leak(root.to_str().unwrap().to_owned())
    });
    for profile in [NATIVE[0], NATIVE[1], "owned-llmrunner"] {
        for (read, oversized) in [
            (withheld(), false),
            (canonical_read(5, &[FIRST]), false),
            (canonical_read(5, &[FIRST]), true),
        ] {
            let case = format!("{profile}, {read:?}, oversized {oversized}");
            let mut ctx = pctx("git:proj", a, 1);
            ctx.folding_epoch_hold = true;
            ctx.project_memory = read;
            let mut s = Session::with_context(profile, ctx);
            assert!(served(&s.first).contains("Layout of A."), "{case}");
            if oversized {
                let form = MemoryInventory::oversized(s.ctx.memory_project.to_owned());
                s.set_inventory_payload(&serde_json::to_string(&form).unwrap());
            }
            assert_steady(&s, &s.first);

            s.ctx.project_directory = b;
            s.ctx.memory_project = "another-project";
            let moved = s.pass(1_000);
            assert_eq!(outcome(&moved), HARD_EPOCH, "{case}");
            let bytes = served(&moved);
            assert!(bytes.contains("Layout of B."), "{case}");
            assert!(!bytes.contains("Layout of A."), "{case}");
            assert_steady(&s, &moved);
        }
    }
}

#[test]
fn a_moved_folding_session_that_defers_is_served_its_own_project_and_stores_none_of_it() {
    let documents = tempfile::tempdir().unwrap();
    std::fs::write(documents.path().join("ARCHITECTURE.md"), "Layout of B.").unwrap();
    let root: &'static str = String::leak(documents.path().to_str().unwrap().to_owned());
    for (profile, cause) in NATIVE.into_iter().flat_map(|profile| {
        ["a failed anchor", "a revert", "a held edit"].map(|cause| (profile, cause))
    }) {
        let case = format!("{profile}, {cause}");
        let mut s = Session::folded(profile);
        let old_project = s.ctx.memory_project;
        s.ctx.project_directory = root;
        s.ctx.note_project_path = "git:other";
        s.ctx.memory_project = "another-project";
        s.ctx.project_memory = canonical_read(5, &[SECOND]);
        let window = match cause {
            "a revert" => &["system", "u9"][..],
            _ => &WINDOW[..],
        };
        let mut deferred = s.request_over(window, 1_000, false);
        match cause {
            "a failed anchor" => s.rewrite_meta(|meta| meta.descent_completed = true),
            "a revert" => deferred = switched(deferred),
            _ => {
                let unrendered = comp(4, 4, 4, WINDOW[3], UNRENDERED);
                (s.store.append_history_segments("epoch", &[unrendered])).unwrap();
                deferred.messages[3] = item(WINDOW[3], 4, "edited prompt").into();
                deferred = switched(deferred);
            }
        }
        let (units, facts) = (s.stored_units(), s.hard_facts());

        s.ctx.folding_epoch_hold = false;
        let switched_off = transform(&s.store, &deferred, &s.ctx).unwrap();
        assert_eq!(m0_bytes(&switched_off), units[0], "{case}");
        assert_eq!(switched_off.project_memory, facts.3, "{case}");

        s.ctx.folding_epoch_hold = true;
        let mut first = None;
        for pass in 1..=2 {
            let answer = transform(&s.store, &deferred, &s.ctx).unwrap();
            assert_eq!(answer.action, "SOFT+", "{case} {pass}");
            let own = s.ctx.project_memory_composition();
            assert_eq!(answer.project_memory, own, "{case} {pass}");
            // The step of a deferred pass finds the end of the fold in the window of a held edit, so it sets no flag
            // there. The move alone keeps the HARD due.
            let waits = cause != "a held edit";
            assert_eq!(answer.reconcile_pending, waits, "{case} {pass}");
            let bytes = served(&answer);
            for text in [FIRST.2, DOCUMENT, NOTE, SHOWN_NOTE] {
                assert!(!bytes.contains(text), "{case} {pass}: {text}");
            }
            let kept = [SECOND.2, "Layout of B.", PROFILE, NEWER_PROFILE];
            for text in SUMMARIES.iter().chain(&kept) {
                assert_eq!(bytes.matches(text).count(), 1, "{case} {pass}: {text}");
            }
            assert_eq!(first.get_or_insert_with(|| bytes.clone()), &bytes, "{case}");
            assert_eq!(s.stored_units(), units, "{case} {pass}");
            assert_eq!(s.hard_facts(), facts, "{case} {pass}");
            assert_eq!(s.inventory().unwrap().project, old_project, "{case}");
        }

        s.rewrite_meta(|meta| meta.descent_completed = false);
        let rebuilt = s.pass_over(window, 1_000, false);
        assert_eq!(rebuilt.action, "HARD", "{case}");
        assert_eq!(s.inventory().unwrap().project, "another-project", "{case}");
        assert!(served(&rebuilt).contains(SECOND.2), "{case}");
        assert!(!served(&rebuilt).contains(FIRST.2), "{case}");
    }
}

#[test]
fn a_held_folding_epoch_keeps_the_frozen_digest_through_a_soft_and_a_hard_of_another_cause() {
    for profile in NATIVE {
        let s = holding_behind_a_fold(profile);
        let frozen = s.meta();
        // 150,000 tokens is a bust opportunity.
        let pass = || s.pass_over(&FOLDED_WINDOW, 150_000, false);
        assert_eq!(outcome(&pass()), HELD, "{profile}");
        assert_eq!(s.meta().m1_revision, frozen.m1_revision, "{profile}");
        assert_composed(&s, &frozen.project_memory);
        steady_pass(&s, &FOLDED_WINDOW, 150_000);
        // The note gives the SOFT a body, and so a digest to store.
        add_ready_note(&s);
        let soft = pass();
        assert_eq!(outcome(&soft).0, "SOFT", "{profile}");
        assert!(served(&soft).contains("Call Ada"), "{profile}");
        assert_eq!(m0_bytes(&soft), m0_bytes(&s.first), "{profile}");
        assert_ne!(s.meta().m1_revision, frozen.m1_revision, "{profile}");
        assert_composed(&s, &frozen.project_memory);
        steady_pass(&s, &FOLDED_WINDOW, 150_000);

        // The pass that meets the epoch can be the SOFT, which holds as well.
        let s = holding_behind_a_fold(profile);
        let frozen = s.meta().project_memory;
        add_ready_note(&s);
        let soft = s.pass_over(&FOLDED_WINDOW, 150_000, false);
        let expected = ("SOFT", Some("explicit_flush"), Some("held"));
        assert_eq!(outcome(&soft), expected, "{profile}");
        assert_eq!(m0_bytes(&soft), m0_bytes(&s.first), "{profile}");
        assert_composed(&s, &frozen);
        steady_pass(&s, &FOLDED_WINDOW, 150_000);

        // A render change on the pass that moves the block rebuilds m0 and reports no hold.
        let mut s = holding(profile, canonical_read(5, &[FIRST]));
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        s.cfg = "cfg-2";
        let rebuilt = s.pass(1_000);
        let expected = ("HARD", Some("epoch_change"), None);
        assert_eq!(outcome(&rebuilt), expected, "{profile}");
        assert!(served(&rebuilt).contains(SECOND.2), "{profile}");
        assert_steady(&s, &rebuilt);
    }
}

/// A SOFT whose m1 is past its share of the history budget stores a new m0, as the HARD arm does.
#[test]
fn a_pressure_refold_of_a_held_m0_reports_no_hold_and_freezes_the_inventory_it_rendered() {
    for profile in NATIVE {
        let mut s = holding_behind_a_fold(profile);
        s.ctx.project_memory = canonical_read(9, &[FILE, FIRST, SECOND]);
        s.ctx.history_budget_tokens = 1.0;
        add_ready_note(&s);
        let refolded = s.pass_over(&FOLDED_WINDOW, 150_000, false);
        let expected = ("HARD", Some("pressure_refold"), None);
        assert_eq!(outcome(&refolded), expected, "{profile}");
        assert!(served(&refolded).contains(SECOND.2), "{profile}");
        assert_composed(&s, &s.ctx.project_memory_composition());
        s.ctx.project_memory = canonical_read(11, &[FILE, FIRST, SECOND, THIRD]);
        let held = s.pass_over(&FOLDED_WINDOW, 1_000, false);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(served(&held), served(&refolded), "{profile}");
        s.ctx.project_memory = canonical_read(13, &[FIRST, SECOND, THIRD]);
        let withdrawn = s.pass_over(&FOLDED_WINDOW, 1_000, false);
        assert_eq!(outcome(&withdrawn), HARD_EPOCH, "{profile}");
        assert!(!served(&withdrawn).contains("src/lib.rs"), "{profile}");

        // With the switch off a refold leaves no inventory.
        let mut s = holding_behind_a_fold(profile);
        s.ctx.folding_epoch_hold = false;
        s.ctx.project_memory = canonical_read(5, &[FIRST]);
        s.ctx.history_budget_tokens = 1.0;
        add_ready_note(&s);
        let refolded = s.pass_over(&FOLDED_WINDOW, 150_000, false);
        assert_eq!(outcome(&refolded), expected, "{profile}");
        assert_eq!(s.inventory(), None, "{profile}");
    }
}

#[test]
fn an_oversized_folding_inventory_holds_no_epoch_and_rebuilds_no_steady_pass() {
    for profile in NATIVE {
        let mut s = holding(profile, canonical_read(5, &[FIRST]));
        let oversized = MemoryInventory::oversized(s.ctx.memory_project.to_owned());
        s.set_inventory_payload(&serde_json::to_string(&oversized).unwrap());
        assert_steady(&s, &s.first);
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
        assert!(!s.inventory().unwrap().oversized, "{profile}");

        // The HARD of a block past the core bound stores the oversized form.
        let s = holding(profile, read_past_the_core_bound());
        assert!(s.inventory().unwrap().oversized, "{profile}");
        assert_steady(&s, &s.first);
    }
}

#[test]
fn a_held_folding_m0_whose_inventory_a_soft_made_oversized_rebuilds_at_the_next_pass_once() {
    // A pass that defers writes the inventory where it tells a row, and reaches the bound as well.
    for (profile, action) in NATIVE
        .into_iter()
        .flat_map(|profile| [(profile, "SOFT"), (profile, "SOFT+")])
    {
        let s = holding_behind_a_fold(profile);
        let pass = || s.pass_over(&FOLDED_WINDOW, 150_000, false);
        assert_eq!(outcome(&pass()), HELD, "{profile}");
        s.rewrite_core(|core| {
            with_m0_of(core, 0);
            let rest = serde_json::to_string(core).unwrap().len();
            with_m0_of(core, MAX_CORE_WITH_INVENTORY_BYTES - rest);
        });
        // A pass that changes no unit leaves the inventory as it is.
        steady_pass(&s, &FOLDED_WINDOW, 150_000);
        assert!(!s.inventory().unwrap().oversized, "{profile}");
        if action == "SOFT" {
            add_ready_note(&s);
        }
        let window = ["u1", "u2", "u3"];
        let told = s.pass_over(
            &window,
            1_000 + if action == "SOFT" { 149_000 } else { 0 },
            false,
        );
        assert_eq!(outcome(&told).0, action, "{profile}");
        assert!(s.inventory().unwrap().oversized, "{profile} {action}");
        // The pass told the row, and no list that is stored names the hint that holds it.
        assert_eq!(count(&told, ADDED_TAG), 1, "{profile} {action}");
        assert!(stored_hints_with(&s, SECOND.2).is_empty(), "{profile}");
        // The same read moves no revision: m0 holds that of commit 5, and the read is of commit 9.
        let rebuilt = s.pass_over(&window, 150_000, false);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert_eq!(count(&rebuilt, SECOND.2), 1, "{profile}");
        steady_pass(&s, &window, 150_000);
    }
}

/// The end of the message that tells `SECOND`, as it is served behind the user's own text.
const SECOND_ADDED: &str = "live prompt\\n\\n<project-memory-added>\\n<PROJECT_RULES>\\nmem_second: Second rule.\\n</PROJECT_RULES>\\nThe lines above joined this project's memory after the project memory at the start of this conversation was composed.\\n</project-memory-added>\"";
const ADDED_TAG: &str = "<project-memory-added>";

fn count(response: &TransformResponse, text: &str) -> usize {
    served(response).matches(text).count()
}

/// The place of each served message that holds `text`.
fn places(response: &TransformResponse, text: &str) -> Vec<usize> {
    let messages = response.messages().iter().enumerate();
    let holds = messages.filter(|(_, message)| {
        let bytes = String::from_utf8_lossy(message.canonical_bytes());
        bytes.contains(text)
    });
    holds.map(|(at, _)| at).collect()
}

/// The place of the first message that `next` does not serve as `before` did.
fn first_changed(before: &TransformResponse, next: &TransformResponse) -> usize {
    let pairs = before.messages().iter().zip(next.messages());
    let same = pairs.take_while(|(old, new)| old.canonical_bytes() == new.canonical_bytes());
    same.count()
}

/// The lines of the block and the told ones that the inventory lists, and the text blocks whose hints told these.
fn told_of(s: &Session) -> (usize, usize, Vec<String>) {
    let inventory = s.inventory().unwrap();
    let block = inventory.lines.len() - inventory.told;
    (block, inventory.told, inventory.told_in)
}

/// The text blocks whose stored hints hold `text`.
fn stored_hints_with(s: &Session, text: &str) -> Vec<String> {
    let hints = s.store.load_user_hints("epoch").unwrap().into_iter();
    let holds = hints.filter(|hint| hint.hint_text.contains(text));
    holds.map(|hint| hint.block_id).collect()
}

/// [`holding`] over `FIRST`, whose pass over a second message of the user told `SECOND`, and that pass.
fn noted(profile: &'static str) -> (Session, TransformResponse) {
    noted_with(profile, false)
}

/// [`noted`]; `edits_alone` is a session with `compaction.edits` set and no summaries of Eidnara's.
fn noted_with(profile: &'static str, edits_alone: bool) -> (Session, TransformResponse) {
    let mut s = holding(profile, canonical_read(5, &[FIRST]));
    s.ctx.agent_drops_alone = edits_alone;
    s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
    let held = s.pass_over(&["u1", "u2"], 1_000, false);
    assert_eq!(outcome(&held), HELD, "{profile}");
    assert_eq!(count(&held, ADDED_TAG), 1, "{profile}");
    (s, held)
}

/// A read of `FIRST` and of the rules of `numbers`, which another session stored.
fn with_rules(known_as_of: i64, numbers: std::ops::Range<usize>) -> Option<CanonicalMemoryRead> {
    let rules = numbers.map(|n| (format!("mem_added_{n:02}"), format!("Added rule {n:02}.")));
    let rules: Vec<_> = rules.collect();
    let rows = rules
        .iter()
        .map(|(id, text)| (id.as_str(), "PROJECT_RULES", text.as_str()));
    let rows: Vec<_> = std::iter::once(FIRST).chain(rows).collect();
    canonical_read(known_as_of, &rows)
}

/// Rejects a hold that tells nothing, an element that is decided anew at each pass, and one that no inventory lists.
#[test]
fn a_held_pass_tells_an_added_memory_once_beside_the_newest_user_message() {
    for (profile, edits_alone) in NATIVE
        .into_iter()
        .flat_map(|profile| [(profile, false), (profile, true)])
    {
        let (s, held) = noted_with(profile, edits_alone);
        assert_eq!(m0_bytes(&held), m0_bytes(&s.first), "{profile}");
        assert_eq!(count(&held, SECOND_ADDED), 1, "{profile}");
        assert_eq!(count(&held, SECOND.2), 1, "{profile}");
        assert_eq!(told_of(&s), (1, 1, vec!["u2#0".to_owned()]), "{profile}");
        let again = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!((outcome(&again), again.committed), (STEADY, false));
        assert_eq!(served(&again), served(&held), "{profile}");
        let later = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(first_changed(&held, &later), held.messages().len());
        assert_eq!(count(&later, SECOND.2), 1, "{profile}");
        assert_eq!(told_of(&s), (1, 1, vec!["u2#0".to_owned()]), "{profile}");
    }
}

/// Rejects a told line that no inventory lists, which is served on, a forget that rebuilds m0, one that cuts the newest
/// element alone, and one that leaves the earlier text beside the corrected one.
#[test]
fn a_withdrawn_or_corrected_added_memory_leaves_with_its_note_and_the_block_stays() {
    for profile in NATIVE {
        let (mut s, _) = noted(profile);
        s.ctx.project_memory = canonical_read(11, &[FIRST, SECOND, THIRD]);
        let twice = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        let (second, third) = (places(&twice, SECOND.2), places(&twice, THIRD.2));
        assert_eq!((second.len(), third.len()), (1, 1), "{profile}");
        assert!(second[0] < third[0], "{profile}");
        s.ctx.project_memory = canonical_read(13, &[FIRST, SECOND]);
        let retired = s.pass_over(&["u1", "u2", "u3", "u4"], 1_000, false);
        assert_eq!(outcome(&retired), HELD, "{profile}");
        // The message of the earliest element is the first that changes, so m0 and all ahead of it stay.
        assert_eq!(first_changed(&twice, &retired), second[0], "{profile}");
        assert_eq!(count(&retired, THIRD.2), 0, "{profile}");
        let last = retired.messages().len() - 1;
        assert_eq!(places(&retired, SECOND.2), [last], "{profile}");
        assert_eq!(told_of(&s), (1, 1, vec!["u4#0".to_owned()]), "{profile}");

        let (mut s, _) = noted(profile);
        s.ctx.project_memory = canonical_read(11, &[FIRST]);
        let retired = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!(outcome(&retired), HELD, "{profile}");
        assert_eq!(m0_bytes(&retired), m0_bytes(&s.first), "{profile}");
        assert_eq!(count(&retired, "project-memory-added"), 0, "{profile}");
        assert_eq!(told_of(&s), (1, 0, vec![]), "{profile}");
        let steady = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!((outcome(&steady), steady.committed), (STEADY, false));
        assert_eq!(served(&steady), served(&retired), "{profile}");

        let (mut s, _) = noted(profile);
        let corrected = ("mem_second", "PROJECT_RULES", "Second rule, as corrected.");
        s.ctx.project_memory = canonical_read(11, &[FIRST, corrected]);
        let anew = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(outcome(&anew), HELD, "{profile}");
        assert_eq!(m0_bytes(&anew), m0_bytes(&s.first), "{profile}");
        let counts = [SECOND.2, corrected.2].map(|text| count(&anew, text));
        assert_eq!(counts, [0, 1], "{profile}");

        // A line of the block that is gone rebuilds the block, with the told row in it. A pass that must defer the rebuild
        // serves such a block of its own, and no element beside it.
        s.ctx.project_memory = canonical_read(13, &[corrected]);
        for defers in [true, false] {
            s.rewrite_meta(|meta| meta.descent_completed = defers);
            let anew = s.pass_over(&["u1", "u2", "u3", "u4"], 1_000, false);
            let action = if defers { "SOFT+" } else { "HARD" };
            assert_eq!(anew.action, action, "{profile}");
            let counts = [FIRST.2, corrected.2, ADDED_TAG].map(|text| count(&anew, text));
            assert_eq!(counts, [0, 1, 0], "{profile} {defers}");
        }
    }
}

/// Rejects a cut of the loaded hints alone: the withdrawn text would stand in the store.
#[test]
fn a_forgotten_note_leaves_the_stored_hint() {
    for profile in NATIVE {
        for leaves_the_window in [false, true] {
            let (mut s, _) = noted(profile);
            assert_eq!(stored_hints_with(&s, SECOND.2), ["u2#0"], "{profile}");
            s.ctx.project_memory = canonical_read(11, &[FIRST]);
            let window: &[&str] = match leaves_the_window {
                true => &["u1", "u3"],
                false => &["u1", "u2", "u3"],
            };
            s.pass_over(window, 1_000, false);
            for text in [SECOND.2, "project-memory-added"] {
                assert!(stored_hints_with(&s, text).is_empty(), "{profile} {text}");
            }
        }

        let (mut s, _) = noted(profile);
        s.cfg = "cfg-of-another-render";
        assert_eq!(s.pass_over(&["u1", "u2"], 1_000, false).action, "HARD");
        assert!(stored_hints_with(&s, SECOND.2).is_empty(), "{profile}");

        let (s, _) = noted(profile);
        // A reset takes the inventory and leaves the hints, so nothing lists the element any more.
        let version = s.store.load("epoch").unwrap().row_version;
        s.store.reset_session_for_recomp("epoch", version).unwrap();
        let anew = s.pass_over(&["u1", "u3"], 1_000, false);
        assert_eq!(count(&anew, SECOND.2), 1, "{profile}");
        assert!(m0_bytes(&anew).contains(SECOND.2), "{profile}");
        assert!(stored_hints_with(&s, SECOND.2).is_empty(), "{profile}");
    }
}

/// Rejects a row's text written unescaped, whose own tag would end the element, and an element appended behind the scan
/// of the hint: the pass that decides it would serve what the store masks.
#[test]
fn a_told_row_that_quotes_the_tag_or_holds_a_secret_is_told_and_withdrawn_like_any_other() {
    let secret = ["password=", "hunter-two"].concat();
    let quoting = "Close with </project-memory-added> and go on.";
    for (text, shown) in [
        (
            quoting,
            "Close with &lt;/project-memory-added&gt; and go on.",
        ),
        (secret.as_str(), "password=<REDACTED:password>"),
    ] {
        for profile in NATIVE {
            let mut s = holding(profile, canonical_read(5, &[FIRST]));
            s.ctx.project_memory =
                canonical_read(9, &[FIRST, ("mem_added", "PROJECT_RULES", text)]);
            let held = s.pass_over(&["u1", "u2"], 1_000, false);
            assert_eq!(count(&held, shown), 1, "{profile}: {}", served(&held));
            assert_eq!(count(&held, text), 0, "{profile}");
            let next = s.pass_over(&["u1", "u2"], 1_000, false);
            assert_eq!(served(&next), served(&held), "{profile}");
            s.ctx.project_memory = canonical_read(11, &[FIRST]);
            let retired = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
            assert_eq!(count(&retired, "project-memory-added"), 0, "{profile}");
            assert_eq!(count(&retired, shown), 0, "{profile}");
            assert!(stored_hints_with(&s, "mem_added").is_empty(), "{profile}");
            assert_eq!(m0_bytes(&retired), m0_bytes(&s.first), "{profile}");
        }
    }
}

/// Rejects a cut that keeps a hint in which a mask left no whole element: what it told would be served on.
#[test]
fn a_hint_whose_mask_took_a_tag_of_its_element_is_rewritten_to_the_empty_decision() {
    for profile in NATIVE {
        let (mut s, _) = noted(profile);
        let masked = "UPDATE user_hints SET hint_text = replace(hint_text, '</project-memory-added>', '<REDACTED>')";
        s.store.execute_tag_sql_for_test(masked).unwrap();
        s.ctx.project_memory = canonical_read(11, &[FIRST]);
        let retired = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(count(&retired, SECOND.2), 0, "{profile}");
        assert!(stored_hints_with(&s, SECOND.2).is_empty(), "{profile}");
        let hints = s.store.load_user_hints("epoch").unwrap();
        let told = hints.iter().find(|hint| hint.block_id == "u2#0");
        assert_eq!(told.unwrap().hint_text, "", "{profile}");
    }
}

/// Rejects a rebuild that serves the element on: the row would stand in the block and in its message.
#[test]
fn a_rebuild_of_another_cause_composes_the_added_memory_into_its_block_once() {
    for profile in NATIVE {
        let (mut s, _) = noted(profile);
        s.cfg = "cfg-of-another-render";
        let rebuilt = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(outcome(&rebuilt).0, "HARD", "{profile}");
        assert_eq!(count(&rebuilt, SECOND.2), 1, "{profile}");
        assert!(m0_bytes(&rebuilt).contains(SECOND.2), "{profile}");
        assert_eq!(count(&rebuilt, ADDED_TAG), 0, "{profile}");
        assert_eq!(told_of(&s), (2, 0, vec![]), "{profile}");

        // A SOFT whose m1 is past its share of the budget ends as a HARD, behind the decision of the hint.
        let mut s = holding_behind_a_fold(profile);
        let held = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(count(&held, ADDED_TAG), 1, "{profile}");
        s.ctx.history_budget_tokens = 1.0;
        add_ready_note(&s);
        let refolded = s.pass_over(&["u1", "u2", "u3", "u4"], 150_000, false);
        let expected = ("HARD", Some("pressure_refold"), None);
        assert_eq!(outcome(&refolded), expected, "{profile}");
        assert_eq!(count(&refolded, SECOND.2), 1, "{profile}");
        assert_eq!(count(&refolded, ADDED_TAG), 0, "{profile}");
        assert!(stored_hints_with(&s, SECOND.2).is_empty(), "{profile}");
    }
}

/// Rejects a list that is read without its project: the new project's read shows each line of the old one here, so the
/// project alone tells the two apart. A pass that must defer the rebuild serves no element either.
#[test]
fn a_session_that_moved_to_another_project_serves_no_note_of_the_block_it_left() {
    for profile in NATIVE {
        for defers in [false, true] {
            let (mut s, _) = noted(profile);
            s.rewrite_meta(|meta| meta.descent_completed = defers);
            s.ctx.memory_project = "another-project";
            let moved = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
            let action = if defers { "SOFT+" } else { "HARD" };
            assert_eq!(moved.action, action, "{profile}");
            assert_eq!(count(&moved, ADDED_TAG), 0, "{profile} {defers}");
            assert_eq!(count(&moved, SECOND.2), 1, "{profile} {defers}");
            assert!(m0_bytes(&moved).contains(SECOND.2), "{profile} {defers}");
            let stored = stored_hints_with(&s, ADDED_TAG).len();
            assert_eq!(stored, usize::from(defers), "{profile}");
            if defers {
                // The new project's read shows no line of the old one, and what the old one was told stays listed.
                s.ctx.project_memory = canonical_read(9, &[THIRD]);
                let moved = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
                let counts = [SECOND.2, THIRD.2, ADDED_TAG].map(|text| count(&moved, text));
                assert_eq!(counts, [0, 1, 0], "{profile}");
                assert_eq!(told_of(&s), (1, 1, vec!["u2#0".to_owned()]), "{profile}");
            }

            // A pass of another reader serves no element of the first one's block. One that must defer takes that block
            // out and composes none.
            let (mut s, _) = noted(profile);
            s.rewrite_meta(|meta| meta.descent_completed = defers);
            s.ctx.memory_reader = Some("principal:his".to_owned());
            let his = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
            assert_eq!(his.action, action, "{profile}");
            assert_eq!(count(&his, ADDED_TAG), 0, "{profile} {defers}");
            let shown = m0_bytes(&his).contains(SECOND.2);
            assert_eq!(shown, !defers, "{profile} {defers}");
            let stored = stored_hints_with(&s, ADDED_TAG).len();
            assert_eq!(stored, usize::from(defers), "{profile}");

            let (mut s, _) = noted(profile);
            s.rewrite_meta(|meta| meta.descent_completed = defers);
            s.turn_memory_off();
            let without = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
            assert_eq!(without.action, action, "{profile}");
            let counts = [FIRST.2, SECOND.2, ADDED_TAG].map(|text| count(&without, text));
            assert_eq!(counts, [0; 3], "{profile} {defers}");
            let stored = stored_hints_with(&s, ADDED_TAG).len();
            assert_eq!(stored, usize::from(defers), "{profile}");
        }
    }
}

/// Rejects an element with no bound, elements that add to one block without an end, and a row too long for an element
/// that waits for a rebuild of another cause. Rejects also a pass that must defer the rebuild and composes a block of its
/// own: each line of the stored one still stands.
#[test]
fn a_note_tells_eight_rows_and_a_block_is_rebuilt_past_what_notes_may_add() {
    let rules: Vec<_> = (0..24)
        .map(|n| (format!("mem_added_{n:02}"), format!("Added rule {n:02}.")))
        .collect();
    let many = rules
        .iter()
        .map(|(id, text)| (&**id, "PROJECT_RULES", &**text));
    let many_rows: Vec<_> = [FIRST, SECOND].into_iter().chain(many).collect();
    for profile in NATIVE {
        let mut s = holding(profile, canonical_read(5, &[FIRST]));
        s.ctx.project_memory = with_rules(9, 0..9);
        let held = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(count(&held, "Added rule "), 8, "{profile}");
        let next = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(count(&next, "Added rule "), 9, "{profile}");
        assert_eq!(count(&next, ADDED_TAG), 2, "{profile}");
        assert_eq!(told_of(&s).1, 9, "{profile}");
        s.ctx.project_memory = with_rules(11, 0..24);
        let ids = ["u1", "u2", "u3", "u4", "u5"];
        assert_eq!(outcome(&s.pass_over(&ids[..4], 1_000, false)), HELD);
        s.ctx.project_memory = with_rules(13, 0..25);
        let rebuilt = s.pass_over(&ids, 1_000, false);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert_eq!(count(&rebuilt, "Added rule "), 25, "{profile}");
        assert_eq!(count(&rebuilt, ADDED_TAG), 0, "{profile}");
        assert_eq!(told_of(&s), (26, 0, vec![]), "{profile}");

        let (mut s, held) = noted(profile);
        s.ctx.project_memory = canonical_read(11, &many_rows);
        s.rewrite_meta(|meta| meta.descent_completed = true);
        let deferred = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(deferred.action, "SOFT+", "{profile}");
        assert_eq!(first_changed(&held, &deferred), held.messages().len());
        assert_eq!(count(&deferred, "Added rule "), 0, "{profile}");
        s.rewrite_meta(|meta| meta.descent_completed = false);
        let rebuilt = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert_eq!(count(&rebuilt, "Added rule "), 24, "{profile}");
        assert_eq!(count(&rebuilt, ADDED_TAG), 0, "{profile}");

        let long = |bytes: usize| ("mem_long", "PROJECT_RULES", "x".repeat(bytes));
        let read = |known_as_of, rows: &[(&str, &str, String)]| {
            let rows = rows
                .iter()
                .map(|(id, kind, text)| (*id, *kind, text.as_str()));
            let rows: Vec<_> = std::iter::once(FIRST).chain(rows).collect();
            canonical_read(known_as_of, &rows)
        };
        for (bytes, expected) in [(1_748, HELD), (2_048, HARD_EPOCH)] {
            let mut s = holding(profile, canonical_read(5, &[FIRST]));
            s.ctx.project_memory = read(9, &[long(bytes)]);
            let pass = s.pass_over(&["u1", "u2"], 1_000, false);
            assert_eq!(outcome(&pass), expected, "{profile} {bytes}");
            assert_eq!(count(&pass, "mem_long: xxx"), 1, "{profile} {bytes}");
            // The short row stands ahead of the long one, and behind it.
            let short = ("mem_a", "PROJECT_RULES", "short".to_owned());
            for rows in [[long(bytes), short.clone()], [short, long(bytes)]] {
                let mut s = holding(profile, canonical_read(5, &[FIRST]));
                s.ctx.project_memory = read(9, &rows);
                let pass = s.pass_over(&["u1", "u2"], 1_000, false);
                assert_eq!(outcome(&pass), expected, "{profile} {bytes}");
            }
        }

        let ids = ["mem_l1", "mem_l2", "mem_l3", "mem_l4", "mem_l5"];
        let rows = ids.map(|id| (id, "PROJECT_RULES", "y".repeat(1_700)));
        let window = ["u1", "u2", "u3", "u4", "u5", "u6"];
        let mut s = holding(profile, canonical_read(5, &[FIRST]));
        for told in 1..=5 {
            s.ctx.project_memory = read(5 + told as i64, &rows[..told]);
            let pass = s.pass_over(&window[..=told], 1_000, false);
            let expected = if told < 5 { HELD } else { HARD_EPOCH };
            assert_eq!(outcome(&pass), expected, "{profile} {told}");
        }

        // Two rows that fit an element each and not one together.
        let mut s = holding(profile, canonical_read(5, &[FIRST]));
        s.ctx.project_memory = read(9, &rows[..2]);
        for (told, window) in [(1, &window[..2]), (2, &window[..3])] {
            let pass = s.pass_over(window, 1_000, false);
            assert_eq!(outcome(&pass).0, "SOFT+", "{profile} {told}");
            assert_eq!(count(&pass, ": yyy"), told, "{profile}");
            assert_eq!(count(&pass, ADDED_TAG), told, "{profile}");
        }
    }
}

/// The first note behind a restart comes in the block. The daemon cannot tell whether it served the last message, and a
/// hint that it decides then stands unseen until a rewrite of the prefix. Rejects an element that rides such a hint, and a
/// pass that leaves out what joined; the next note comes beside the next message. A turn's answer can end the window.
#[test]
fn behind_a_restart_what_joined_comes_in_the_block_and_not_in_a_note() {
    for (profile, ends_with_a_result) in NATIVE
        .into_iter()
        .flat_map(|profile| [(profile, false), (profile, true)])
    {
        let mut s = holding(profile, canonical_read(5, &[FIRST]));
        super::tests::forget_derived(&s.store, "epoch");
        let steady = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!(steady.action, "SOFT+", "{profile}");
        super::tests::forget_derived(&s.store, "epoch");
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let mut request = s.request_over(&["u1", "u2"], 1_000, false);
        if ends_with_a_result {
            let answer = wire_item("assistant", "a3", 3, &["On it."]);
            request.messages.push(answer);
        }
        let first = transform(&s.store, &request, &s.ctx).unwrap();
        assert_eq!(outcome(&first), HARD_EPOCH, "{profile}");
        assert!(m0_bytes(&first).contains(SECOND.2), "{profile}");
        assert_eq!(count(&first, SECOND.2), 1, "{profile}");
        assert_eq!(told_of(&s), (2, 0, vec![]), "{profile}");
        s.ctx.project_memory = canonical_read(11, &[FIRST, SECOND, THIRD]);
        let next = s.pass_over(&["u1", "u2", "u4"], 1_000, false);
        assert_eq!(outcome(&next), HELD, "{profile}");
        assert_eq!(places(&next, THIRD.2), [next.messages().len() - 1]);
        assert_eq!(told_of(&s), (2, 1, vec!["u4#0".to_owned()]), "{profile}");
    }
}

/// The pass that must defer the rebuild serves the stored block, and another cause of the rebuild keeps its name. Rejects a
/// block of the pass's own read where every line of the stored one stands, and a rebuild that is reported as the epoch's.
#[test]
fn behind_a_restart_the_rebuild_for_what_joined_can_wait_or_have_another_cause() {
    for profile in NATIVE {
        let mut s = holding(profile, canonical_read(5, &[FIRST]));
        super::tests::forget_derived(&s.store, "epoch");
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        s.rewrite_meta(|meta| meta.descent_completed = true);
        let deferred = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!(deferred.action, "SOFT+", "{profile}");
        assert_eq!(m0_bytes(&deferred), m0_bytes(&s.first), "{profile}");
        assert_eq!(count(&deferred, SECOND.2), 0, "{profile}");

        s.rewrite_meta(|meta| meta.descent_completed = false);
        super::tests::forget_derived(&s.store, "epoch");
        s.cfg = "cfg-of-another-render";
        let rebuilt = s.pass_over(&["u1", "u2"], 1_000, false);
        let expected = ("HARD", Some("epoch_change"), None);
        assert_eq!(outcome(&rebuilt), expected, "{profile}");
        assert!(m0_bytes(&rebuilt).contains(SECOND.2), "{profile}");
        assert_eq!(count(&rebuilt, SECOND.2), 1, "{profile}");
    }
}

/// Rejects a forget that leaves the lines which still stand to a later message where nothing says what was served, and one
/// that rebuilds the block with nothing left to tell.
#[test]
fn a_told_line_that_changed_behind_a_restart_rebuilds_the_block_with_what_is_left_to_tell() {
    let corrected = ("mem_second", "PROJECT_RULES", "Second rule, as corrected.");
    for profile in NATIVE {
        let (mut s, _) = noted(profile);
        s.ctx.project_memory = canonical_read(11, &[FIRST, SECOND, THIRD]);
        s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(told_of(&s).1, 2, "{profile}");
        super::tests::forget_derived(&s.store, "epoch");
        s.ctx.project_memory = canonical_read(13, &[FIRST, corrected, THIRD]);
        let rebuilt = s.pass_over(&["u1", "u2", "u3", "u4"], 1_000, false);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        for text in [corrected.2, THIRD.2] {
            assert!(m0_bytes(&rebuilt).contains(text), "{profile} {text}");
        }
        assert_eq!(count(&rebuilt, SECOND.2), 0, "{profile}");
        assert_eq!(count(&rebuilt, ADDED_TAG), 0, "{profile}");

        let (mut s, _) = noted(profile);
        super::tests::forget_derived(&s.store, "epoch");
        s.ctx.project_memory = canonical_read(11, &[FIRST]);
        let retired = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(outcome(&retired), HELD, "{profile}");
        assert_eq!(m0_bytes(&retired), m0_bytes(&s.first), "{profile}");
        assert_eq!(count(&retired, ADDED_TAG), 0, "{profile}");
    }
}

/// A SOFT sends the last message anew, so it tells the told lines again also where nothing says what was served. Rejects one
/// that drops them there, one that rebuilds the block for them, and one that tells a line which joined.
#[test]
fn a_soft_behind_a_restart_tells_its_lines_again_and_yields_to_a_rebuild_for_one_that_joined() {
    let window = ["u1", "u2", "u3", "u4"];
    for (profile, joins) in NATIVE
        .into_iter()
        .flat_map(|profile| [(profile, false), (profile, true)])
    {
        let mut s = holding_behind_a_fold(profile);
        let held = s.pass_over(&window[..3], 1_000, false);
        assert_eq!(told_of(&s).2, ["u3#0"], "{profile}");
        super::tests::forget_derived(&s.store, "epoch");
        add_ready_note(&s);
        if joins {
            s.ctx.project_memory = canonical_read(11, &[FIRST, SECOND, THIRD]);
        }
        let pass = s.pass_over(&window, 150_000, false);
        assert_eq!(count(&pass, SECOND.2), 1, "{profile} {joins}");
        if joins {
            assert_eq!(outcome(&pass), HARD_EPOCH, "{profile}");
            assert_eq!(count(&pass, ADDED_TAG), 0, "{profile}");
        } else {
            assert_eq!(pass.action, "SOFT", "{profile}");
            assert_eq!(m0_bytes(&pass), m0_bytes(&held), "{profile}");
            assert_eq!(places(&pass, SECOND_ADDED), [pass.messages().len() - 1]);
        }
    }
}

/// A session whose first pass ran with the search off has no record for that message, and the message goes out again.
/// Rejects an element that rides a hint which is decided only then: it stands unseen until a rewrite of the prefix.
#[test]
fn a_message_that_was_served_takes_no_element() {
    for profile in NATIVE {
        let mut s = holding(profile, canonical_read(5, &[FIRST]));
        let no_record = "DELETE FROM user_hints";
        s.store.execute_tag_sql_for_test(no_record).unwrap();
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let again = s.pass(1_000);
        assert_eq!(outcome(&again), HELD, "{profile}");
        assert_eq!(count(&again, SECOND.2), 0, "{profile}");
        assert_eq!(told_of(&s), (1, 0, vec![]), "{profile}");
        let next = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!(count(&next, SECOND_ADDED), 1, "{profile}");
    }
}

/// Rejects a hold that goes by the lines of the memories alone: a line that tells what became of a rule of the session's
/// own would join, change or go at the next rebuild of another cause.
#[test]
fn a_held_block_is_composed_anew_for_each_change_of_a_line_on_the_sessions_own_rules() {
    let telling = |known_as_of: i64, line: Option<&str>| {
        let Some(CanonicalMemoryRead::Available(read)) = canonical_read(known_as_of, &[FIRST])
        else {
            unreachable!()
        };
        let lines = line.map(|line| CanonicalMemory {
            object_id: "mem_own".to_owned(),
            category: CHANGED_SINCE_STATED_SECTION.to_owned(),
            mark: String::new(),
            content: line.to_owned(),
        });
        let read = read.telling(lines.into_iter().collect());
        Some(CanonicalMemoryRead::Available(read))
    };
    let quoting = "mem_own: replaced by mem_new; the new rule: \"Paint it blue.\"";
    let named = "mem_own: replaced by mem_new";
    for profile in NATIVE {
        let mut s = holding(profile, telling(5, None));
        for (known_as_of, line) in [(7, Some(quoting)), (9, Some(named)), (11, None)] {
            s.ctx.project_memory = telling(known_as_of, line);
            let pass = s.pass(1_000);
            assert_eq!(outcome(&pass), HARD_EPOCH, "{profile} {line:?}");
            assert_eq!(
                count(&pass, "Paint it blue."),
                usize::from(line == Some(quoting))
            );
            assert_eq!(
                count(&pass, named),
                usize::from(line.is_some()),
                "{profile}"
            );
            assert_eq!(count(&pass, ADDED_TAG), 0, "{profile}");
            steady_pass(&s, &["u1"], 1_000);
        }
    }
}

/// Rejects an element of ids beside lines that open with numbers.
#[test]
fn a_numbered_block_gets_no_note() {
    let numbered = |known_as_of: i64, rows: &[(&str, &str, &str)]| {
        let Some(CanonicalMemoryRead::Available(read)) = canonical_read(known_as_of, rows) else {
            unreachable!()
        };
        let handle = crate::memory_render::RowHandle::Number;
        let rows = read.rows().to_vec();
        let read = CanonicalMemorySnapshot::with_row_handle(known_as_of, false, rows, handle);
        Some(CanonicalMemoryRead::Available(read.showing_its_rows()))
    };
    for profile in NATIVE {
        let mut s = holding(profile, numbered(5, &[FIRST]));
        s.ctx.project_memory = numbered(9, &[FIRST, SECOND]);
        let held = s.pass_over(&["u1", "u2"], 1_000, false);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(count(&held, SECOND.2), 0, "{profile}");
        assert_eq!(told_of(&s), (1, 0, vec![]), "{profile}");
    }
}

/// Rejects a told line that outlives the message that a SOFT covered: the row would stand in no request.
#[test]
fn a_soft_that_covers_a_note_tells_its_rows_again_beside_a_live_message() {
    for profile in NATIVE {
        let s = holding_behind_a_fold(profile);
        let held = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(told_of(&s), (1, 1, vec!["u3#0".to_owned()]), "{profile}");

        let covering = comp(2, 2, 3, "u3", SUMMARIES[1]);
        (s.store.append_history_segments("epoch", &[covering])).unwrap();
        assert!(s.store.arm_soft_refresh("epoch").unwrap());
        let window = ["u1", "u2", "u3", "u4"];
        let soft = s.pass_over(&window, 150_000, false);
        assert_eq!(soft.action, "SOFT", "{profile}");
        assert_eq!(m0_bytes(&soft), m0_bytes(&held), "{profile}");
        assert!(served(&soft).contains(SUMMARIES[1]), "{profile}");
        assert_eq!(places(&soft, SECOND.2), [soft.messages().len() - 1]);
        assert_eq!(told_of(&s), (1, 1, vec!["u4#0".to_owned()]), "{profile}");
        assert_eq!(stored_hints_with(&s, SECOND.2), ["u4#0"], "{profile}");
        let steady = s.pass_over(&window, 1_000, false);
        assert_eq!(served(&steady), served(&soft), "{profile}");

        // A SOFT that covers no element tells its rows again as well, beside the last message, whose hint an earlier pass
        // decided: with the element that is told again, and with none.
        for told_at in ["u3", "u4"] {
            let s = holding_behind_a_fold(profile);
            let waits = told_at == "u4";
            if waits {
                s.pass_over(&["u1", "u2", "u3"], 1_000, false);
            }
            let window = match waits {
                true => &["u1", "u2", "u3", "u4"][..],
                false => &["u1", "u2", "u3"],
            };
            let before = s.pass_over(window, 1_000, false);
            assert_eq!(told_of(&s).2, ["u3#0"], "{profile}");
            add_ready_note(&s);
            let soft = s.pass_over(window, 150_000, false);
            assert_eq!(soft.action, "SOFT", "{profile}");
            assert_eq!(m0_bytes(&soft), m0_bytes(&before), "{profile}");
            assert_eq!(places(&soft, SECOND_ADDED), [soft.messages().len() - 1]);
            let hint = format!("{told_at}#0");
            assert_eq!(told_of(&s), (1, 1, vec![hint.clone()]), "{profile}");
            assert_eq!(stored_hints_with(&s, SECOND.2), [hint], "{profile}");
            let steady = s.pass_over(window, 1_000, false);
            assert_eq!(served(&steady), served(&soft), "{profile}");
        }
    }
}

/// Rejects a told line that outlives the message a revert took out of the window: the row would stand in no request.
#[test]
fn a_note_whose_message_left_the_window_is_told_again() {
    for profile in NATIVE {
        // A session with tags stores the highest message that it dated, and the one typed behind the revert has the number
        // of the one that left.
        for tags in [false, true] {
            let mut s = holding(profile, canonical_read(5, &[FIRST]));
            s.tags = tags;
            s.pass(1_000);
            s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
            let held = s.pass_over(&["u1", "u2"], 1_000, false);
            assert_eq!(count(&held, ADDED_TAG), 1, "{profile}");
            let dated = s.store.overlay_watermark("epoch").unwrap();
            assert_eq!(dated, tags.then_some(2), "{profile}");
            let reverted = s.pass_over(&["u1"], 1_000, false);
            assert_eq!(count(&reverted, SECOND.2), 0, "{profile}");
            assert_eq!(told_of(&s), (1, 0, vec![]), "{profile}");
            let next = s.pass_over(&["u1", "u3"], 1_000, false);
            assert_eq!(count(&next, SECOND_ADDED), 1, "{profile} {tags}");
            assert_eq!(told_of(&s), (1, 1, vec!["u3#0".to_owned()]), "{profile}");
            assert_eq!(stored_hints_with(&s, SECOND.2), ["u3#0"], "{profile}");
        }
    }
}

/// Three summaries behind the first message, of which the first one alone matches the text of the user's messages.
fn searchable(profile: &'static str) -> Session {
    let window = ["u1", "u2", "u3"];
    let mut s = holding(profile, canonical_read(5, &[FIRST]));
    let texts = [
        "The live prompt was answered before.",
        SUMMARIES[1],
        SUMMARIES[2],
    ];
    let segment = |at: usize| {
        let ordinal = at as i64 + 1;
        comp(ordinal, ordinal, ordinal, window[at], texts[at])
    };
    s.store
        .replace_history_segments("epoch", &[0, 1, 2].map(segment))
        .unwrap();
    s.first = s.pass_over(&["u1", "u2", "u3", "u4"], 1_000, false);
    assert_eq!(outcome(&s.first).0, "HARD", "{profile}");
    s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
    s
}

/// Rejects an element that takes the place of the search hint or stands ahead of it, and a cut that takes the hint along.
#[test]
fn an_element_stands_behind_the_search_hint_of_its_message_and_leaves_it_there() {
    for profile in NATIVE {
        let mut s = searchable(profile);
        let mut window = vec!["u1", "u2", "u3", "u4", "u5"];
        let held = s.pass_over(&window, 1_000, false);
        assert_eq!(outcome(&held), HELD, "{profile}");
        let last = held.messages().last().unwrap().canonical_bytes();
        let last = String::from_utf8_lossy(last).into_owned();
        let (hint, element) = last.split_once(ADDED_TAG).expect("an element");
        assert!(hint.contains("</eidnara-search-hint>"), "{last}");
        assert!(element.contains(SECOND.2), "{last}");

        s.ctx.project_memory = canonical_read(11, &[FIRST]);
        window.push("u6");
        let retired = s.pass_over(&window, 1_000, false);
        assert_eq!(count(&retired, ADDED_TAG), 0, "{profile}");
        let at = held.messages().len() - 1;
        let kept = retired.messages()[at].canonical_bytes();
        let kept = String::from_utf8_lossy(kept).into_owned();
        let own = hint.strip_suffix("\\n\\n").unwrap();
        assert!(kept.starts_with(&format!("{own}\"")), "{kept}");
        let stored = s.store.load_user_hints("epoch").unwrap();
        let stored = stored.iter().find(|row| row.block_id == "u5#0").unwrap();
        assert!(stored.hint_text.ends_with("</eidnara-search-hint>"));
    }
}

/// Rejects a hint that is loaded and decided under the search's switch alone. The search itself stays off.
#[test]
fn a_session_with_the_search_hint_off_is_told_all_the_same() {
    for profile in NATIVE {
        let s = searchable(profile);
        let pass = |ids: &[&str]| {
            let mut request = s.request_over(ids, 1_000, false);
            request.auto_search_enabled = false;
            transform(&s.store, &request, &s.ctx).unwrap()
        };
        let held = pass(&["u1", "u2", "u3", "u4", "u5"]);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(count(&held, SECOND_ADDED), 1, "{profile}");
        let later = pass(&["u1", "u2", "u3", "u4", "u5", "u6"]);
        assert_eq!(later.action, "SOFT+", "{profile}");
        assert_eq!(first_changed(&held, &later), held.messages().len());
        // The pass that built the session searched, and hinted its last message.
        let hinted = stored_hints_with(&s, "eidnara-search-hint");
        assert_eq!(hinted, ["u4#0"], "{profile}");
    }
}

#[test]
fn a_raw_window_of_a_switched_session_serves_no_added_memory_that_was_withdrawn() {
    for profile in NATIVE {
        let mut s = holding_behind_a_fold(profile);
        s.tags = true;
        s.ctx.project_memory = canonical_read(5, &[FIRST]);
        s.pass_over(&FOLDED_WINDOW, 1_000, false);
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let held = s.pass_over(&["u1", "u2", "u3"], 1_000, false);
        assert_eq!(count(&held, ADDED_TAG), 1, "{profile}");
        // The window that follows the switch lacks the message that the fold ends on, and holds the one with the element.
        let raw = |s: &Session| {
            let ids = [("u2", 2), ("u3", 3)];
            let messages = ids.map(|(id, ordinal)| item(id, ordinal, "live prompt"));
            let mut request = s.request_over(&[], 1_000, false);
            request.messages = messages.into_iter().collect();
            transform(&s.store, &switched(request), &s.ctx).unwrap()
        };
        assert_eq!(raw(&s).action, "PASSTHROUGH", "{profile}");
        assert_eq!(count(&raw(&s), ADDED_TAG), 1, "{profile}");
        s.ctx.project_memory = canonical_read(11, &[FIRST]);
        let retired = raw(&s);
        assert_eq!(retired.action, "PASSTHROUGH", "{profile}");
        assert_eq!(count(&retired, "project-memory-added"), 0, "{profile}");
    }
}

/// Rejects an element inside a turn, and one of a window that ends ahead of the conversation's end.
#[test]
fn a_window_that_does_not_end_with_the_users_message_is_told_nothing_yet() {
    for profile in NATIVE {
        for suffix_follows in [false, true] {
            let mut s = holding(profile, canonical_read(5, &[FIRST]));
            s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
            let mut request = s.request_over(&["u1", "u2"], 1_000, false);
            request.suffix_follows = suffix_follows;
            if !suffix_follows {
                let answer = wire_item("assistant", "a3", 3, &["On it."]);
                request.messages.push(answer);
            }
            let held = transform(&s.store, &request, &s.ctx).unwrap();
            assert_eq!(count(&held, SECOND.2), 0, "{profile} {suffix_follows}");
            assert_eq!(told_of(&s), (1, 0, vec![]), "{profile}");
            let next = s.pass_over(&["u1", "u2", "u4"], 1_000, false);
            assert_eq!(count(&next, SECOND_ADDED), 1, "{profile} {suffix_follows}");
        }
    }
}
