//! KD-E05 on the additive path: a Pi or OpenCode pass keeps m0 across a project-memory epoch
//! while the pass's own read shows each line of m0's inventory; a disable, a line the read does
//! not show, a missing or unreadable inventory on any profile, a withheld read of an m0 that holds
//! kernel memory, a project move, the folding path, and every profile other than Pi and OpenCode
//! keep the epoch's HARD.
//! When memory or its automatic injection is off, the folding path omits memory from both deferred and raw pending-rewrite
//! answers.

use memory_store::{MemoryStore, StoredHistorySegment};

use super::tests::{
    canonical_read, comp, item, m0_bytes, m1_bytes, pctx, plugin_window, req,
    served_bytes as served, store, subagent_req, switched, system_item, with_usage,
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
/// What takes memory out of a session's messages.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Off {
    Memory,
    Injection,
}
const SWITCHES: [Off; 2] = [Off::Memory, Off::Injection];
/// A pass whose descent recorded no anchor: it fails the anchor's check and defers, whatever it owes.
const DEFERRED: Outcome<'_> = ("SOFT+", Some("lineage_anchor_mismatch"), None);
const HARD_EPOCH: Outcome<'_> = ("HARD", Some("project_memory_epoch"), None);
/// The rebuild for automatic injection that was switched while memory is on: the render configuration holds the switch.
const INJECTION_SWITCHED: Outcome<'_> = ("HARD", Some("epoch_change"), None);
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
        session.first = session.pass(1_000);
        assert_eq!(outcome(&session.first).0, "HARD", "{profile}");
        session
    }

    /// Lays the user's profile in the stored units as an earlier build composed it: `PROFILE` in m0, and `NEWER_PROFILE`
    /// as a delta ahead of m1's notes, where it has any.
    fn lay_profile(&self) {
        super::tests::lay_profile_in_stored_m0(&self.store, "epoch", PROFILE);
        self.rewrite_core(|core| {
            let mut units = core.frozen_units.iter_mut();
            let m1 = units.find(|unit| unit.key == "m1").unwrap();
            if let Some(at) = m1.frozen_payload.rfind("<new-notes>\n- #") {
                let delta = format!("<new-user-profile>\n- {NEWER_PROFILE}\n</new-user-profile>\n");
                m1.frozen_payload.insert_str(at, &delta);
            }
        });
    }

    /// Takes what [`Session::lay_profile`] laid out of the stored units again, as this build composes them.
    fn take_profile_out(&self) {
        self.rewrite_core(|core| {
            for unit in &mut core.frozen_units {
                let profile = format!("<user-profile>\n- {PROFILE}\n</user-profile>\n\n");
                let delta = format!("<new-user-profile>\n- {NEWER_PROFILE}\n</new-user-profile>\n");
                let kept = unit.frozen_payload.replacen(&profile, "", 1);
                unit.frozen_payload = kept.replacen(&delta, "", 1);
            }
        });
        let stored = self.stored_units().concat();
        assert!(!stored.contains(PROFILE) && !stored.contains(NEWER_PROFILE));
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
        self.digest_at(0, memory)
    }

    fn digest_at(&self, version: u64, memory: Option<u64>) -> u64 {
        crate::m1_compose::m1_revision_signal_timed(
            &self.store,
            "git:proj",
            "epoch",
            version,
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

    /// A folding session over `WINDOW` with memory in both units, as an earlier build stored it: m0 holds `FIRST`,
    /// `PROFILE` and two summaries beside `DOCUMENT`, and m1 a third summary, a newer profile line and a note.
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
        // The first pass ran at another directory, and the session is of one root.
        let forget = "DELETE FROM transform_session_roots";
        s.store.execute_tag_sql_for_test(forget).unwrap();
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
        super::deferred_notes::ready_note(&s.store, "git:proj", NOTE);
        // A version other than 0, which the digest of the stored m1 holds, as the earlier build's state-sync left it.
        s.rewrite_meta(|meta| meta.user_profile_version += 1);
        assert!(s.store.arm_soft_refresh("epoch").unwrap());
        let soft = s.pass_over(window, 150_000, false);
        assert_eq!(soft.action, "SOFT", "{profile}");
        assert!(!served(&soft).contains(NOTE), "{profile}");
        assert_eq!(s.meta().m1_user_profile_version, 1, "{profile}");
        s.lay_profile();
        let stored = s.stored_units().concat();
        let beside = [SHOWN_NOTE, DOCUMENT];
        for text in MEMORIES.iter().chain(&SUMMARIES).chain(&beside) {
            assert!(stored.contains(text), "{profile} {text}");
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
        self.turn_off(Off::Memory);
    }

    /// As the daemon hands it over, a pass with either switch off holds no read of the project's memory.
    fn turn_off(&mut self, switch: Off) {
        self.ctx.project_memory = None;
        match switch {
            Off::Memory => self.ctx.memory_enabled = false,
            Off::Injection => self.ctx.memory_auto_inject = false,
        }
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
/// colon from its next HARD on. The folding path and the other profiles rebuild m0 once.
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
    let native = NATIVE.map(|profile| (profile, false));
    let folding = NATIVE.map(|profile| (profile, true));
    for (profile, folds) in native
        .into_iter()
        .chain(folding)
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
        if native.contains(&(profile, folds)) {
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
        own: Vec::new(),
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

/// A fold of a route whose path was turned asks the core bound with the hold off as well, and keeps the project's name.
#[test]
fn a_fold_through_a_turned_path_stores_an_inventory_past_the_core_bound_oversized() {
    let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
    ctx.root_moved = true;
    ctx.project_memory = read_past_the_core_bound();
    let s = Session::with_context(NATIVE[0], ctx);
    let expected = MemoryInventory::oversized(s.ctx.memory_project.to_owned());
    assert_eq!(s.inventory(), Some(expected));
    let core = s.store.load("epoch").unwrap().core;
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
        s.lay_profile();
        let stored = s.pass(1_000);
        assert_ne!(stored.action, "HARD", "{profile} {folds}");
        assert!(served(&stored).contains(PROFILE), "{profile} {folds}");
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

/// Memory that is off and automatic injection that is off each owe a rebuild of m0. Rejects a build that serves the stored
/// block, the user's profile and its delta for as long as a pass has to defer that rebuild, for the one switch or the other.
#[test]
fn a_pass_with_memory_off_that_defers_serves_no_memory() {
    for (profile, switch) in NATIVE
        .into_iter()
        .flat_map(|profile| SWITCHES.map(|switch| (profile, switch)))
    {
        // The stored m0 holds memory whether or not a pass recorded the switch and built no m0, and whether or not a
        // composition is frozen beside it: the user's profile needs none. A pass that names the session's first provider
        // records its render configuration, which holds the switch for injection, also where it defers.
        for (recorded, composition) in [(false, true), (true, true), (false, false), (true, false)]
        {
            let mut s = Session::folded(profile);
            s.rewrite_meta(|meta| {
                meta.descent_completed = true;
                meta.lineage_descent_materialized = true;
                meta.memory_disabled = recorded && switch == Off::Memory;
                meta.project_memory.take_if(|_| !composition);
            });
            let mut request = s.request_over(&WINDOW, 1_000, false);
            request.provider_id =
                (recorded && switch == Off::Injection).then(|| "anthropic".to_owned());
            s.turn_off(switch);
            s.add_rows_that_m0_leaves_out();
            let (units, facts) = (s.stored_units(), s.hard_facts());
            assert!(units[0].contains(FIRST.2) && units[1].contains(NEWER_PROFILE));
            assert_eq!(facts.3.is_some(), composition);
            let documents: &crate::project_docs::DocumentReads = Box::leak(Box::default());
            s.ctx.document_reads = Some(documents);
            let mut first = None;
            for pass in 1..=3 {
                let case = format!(
                    "{profile}, {switch:?} off, recorded {recorded}, composition {composition}, pass {pass}"
                );
                let answer = transform(&s.store, &request, &s.ctx).unwrap();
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
        subagent.turn_off(switch);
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
        control.turn_off(switch);
        let rebuilt = control.pass_over(&WINDOW, 1_000, false);
        let cause = match switch {
            Off::Memory => HARD_EPOCH,
            Off::Injection => INJECTION_SWITCHED,
        };
        assert_eq!(outcome(&rebuilt), cause, "{profile}");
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

/// With automatic injection alone off, a pass that defers serves the stored opening without its block, byte for byte: a
/// document that changes reaches the answer with the rebuild, and not before. Where the session's root is another one, that
/// opening can hold the other's documents, and the answer holds the route's own. Rejects an opening of its own root that is
/// composed anew, and one of another root that is cut.
#[test]
fn a_pass_with_injection_off_that_defers_serves_the_stored_opening_without_its_block() {
    for profile in NATIVE {
        let mut s = Session::folded(profile);
        s.take_profile_out();
        s.rewrite_meta(|meta| {
            meta.descent_completed = true;
            meta.lineage_descent_materialized = true;
        });
        let on = s.pass_over(&WINDOW, 1_000, false);
        assert_eq!(outcome(&on), DEFERRED, "{profile}");
        let (kept, block) = m0_bytes(&on).split_once("\n\n<project-memory>\n").unwrap();
        assert!(
            block.contains(FIRST.2) && kept.contains(DOCUMENT),
            "{profile}"
        );
        s.turn_off(Off::Injection);
        let document = std::path::Path::new(s.ctx.project_directory).join("ARCHITECTURE.md");
        let units = s.stored_units();
        for text in ["Three storeys.", "Four storeys."] {
            std::fs::write(&document, text).unwrap();
            let answer = s.pass_over(&WINDOW, 1_000, false);
            assert_eq!(outcome(&answer), DEFERRED, "{profile}");
            assert_eq!(m0_bytes(&answer), kept, "{profile}");
            let behind = |answer: &TransformResponse| {
                serde_json::to_string(&answer.messages()[1..]).unwrap()
            };
            assert_eq!(behind(&answer), behind(&on), "{profile}");
            assert_eq!(answer.project_memory, None, "{profile}");
            assert_eq!(s.stored_units(), units, "{profile}");
        }
        let elsewhere = "UPDATE transform_session_roots SET project_root = '/elsewhere'";
        s.store.execute_tag_sql_for_test(elsewhere).unwrap();
        let answer = s.pass_over(&WINDOW, 1_000, false);
        assert_eq!(outcome(&answer), DEFERRED, "{profile}");
        let m0 = m0_bytes(&answer);
        assert!(
            m0.contains("Four storeys.") && !m0.contains(DOCUMENT) && !m0.contains(FIRST.2),
            "{profile}"
        );
        s.rewrite_meta(|meta| meta.descent_completed = false);
        let rebuilt = s.pass_over(&WINDOW, 1_000, false);
        assert_eq!(outcome(&rebuilt), INJECTION_SWITCHED, "{profile}");
        assert!(served(&rebuilt).contains("Four storeys."), "{profile}");
        s.assert_rebuilt_without_memory(&WINDOW);
    }
}

/// A release froze the profile beside an inventory of the session's own statements, in m0 and as later lines in m1. Rejects
/// an opening that is cut of its block with a look at one of the two alone.
#[test]
fn a_profile_in_either_stored_unit_is_served_to_no_pass_with_injection_off() {
    for (at, line) in [PROFILE, NEWER_PROFILE].into_iter().enumerate() {
        let mut s = Session::folded(NATIVE[0]);
        let laid = s.stored_units().swap_remove(at);
        s.take_profile_out();
        let key = ["m0", "m1"][at];
        s.rewrite_core(|core| {
            let mut units = core.frozen_units.iter_mut();
            units.find(|unit| unit.key == key).unwrap().frozen_payload = laid;
        });
        s.rewrite_meta(|meta| {
            meta.descent_completed = true;
            meta.lineage_descent_materialized = true;
        });
        let on = s.pass_over(&WINDOW, 1_000, false);
        assert!(served(&on).contains(line), "{key}");
        s.turn_off(Off::Injection);
        let answer = s.pass_over(&WINDOW, 1_000, false);
        assert_eq!(outcome(&answer), DEFERRED, "{key}");
        assert_history_without_memory(&answer, key);
    }
}

/// A descent copies a subagent's block into a session of the user's own, which then has an m0 and no first `HARD` of its
/// own yet. Rejects a build that asks whether the session ever composed one.
#[test]
fn a_block_that_came_with_a_descent_is_served_to_no_pass_with_memory_off() {
    for (profile, switch) in NATIVE
        .into_iter()
        .flat_map(|profile| SWITCHES.map(|switch| (profile, switch)))
    {
        let case = format!("{profile} {switch:?}");
        let mut s = Session::folded(profile);
        let child = s.request_over(&WINDOW, 1_000, true);
        let blank = s.store.load("a-fresh-row").unwrap();
        let version = s.store.load("epoch").unwrap().row_version;
        s.store
            .commit("epoch", version, &blank.core, &blank.meta)
            .unwrap();
        let block = transform(&s.store, &child, &s.ctx).unwrap();
        assert!(m0_bytes(&block).contains(FIRST.2), "{case}");
        s.rewrite_meta(|meta| meta.descent_completed = true);
        assert!(
            !s.meta().initialized && !s.stored_units().is_empty(),
            "{case}"
        );
        s.turn_off(switch);
        for _ in 0..2 {
            let answer = s.pass_over(&WINDOW, 1_000, false);
            assert_eq!(outcome(&answer), DEFERRED, "{case}");
            assert!(!served(&answer).contains(FIRST.2), "{case}");
            assert!(m0_bytes(&answer).contains(DOCUMENT), "{case}");
            assert_eq!(answer.project_memory, None, "{case}");
        }
        assert!(s.stored_units()[0].contains(FIRST.2), "{case}");
    }
}

#[test]
fn a_raw_window_served_with_memory_off_names_no_composition() {
    for (profile, switch) in NATIVE
        .into_iter()
        .flat_map(|profile| SWITCHES.map(|switch| (profile, switch)))
    {
        let mut s = Session::folded(profile);
        s.turn_off(switch);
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
    for (profile, switch) in NATIVE
        .into_iter()
        .flat_map(|profile| SWITCHES.map(|switch| (profile, switch)))
    {
        let mut s = Session::folded(profile);
        s.turn_off(switch);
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
        kept.turn_off(switch);
        kept.add_rows_that_m0_leaves_out();
        let answer = kept.switched_pass_over(&["system", "u2", "later", "u9"]);
        assert!(answer.reconcile_pending, "{profile}");
        for text in [SYSTEM, LATER_SYSTEM] {
            assert_eq!(served(&answer).matches(text).count(), 1, "{profile} {text}");
        }
    }
}

/// A `SOFT` extends coverage over a system message and rebuilds no m0 where the window holds system messages
/// and the profile owes no `HARD` for one: the stored rows then hold a system message that the stored m0 lacks. Where a fold
/// behind it took the message into m0, a revert leaves it behind there. Rejects, with injection alone off, a stored m0 that is
/// cut without a look at the system messages in it.
#[test]
fn a_system_message_that_a_soft_covered_is_served_once_or_left_with_its_branch() {
    const HARNESS: &str = "owned-llmrunner";
    let soft_covered = |switch, folds_again, first| {
        let covered = [first, "u2", "later", "u4", "u5"];
        let mut s = Session::folded_over(HARNESS, "2026-01-02", &covered, 4);
        let rows = s.store.covered_system_messages_for_test("epoch");
        let rows: Vec<_> = rows
            .iter()
            .map(|row| (row.ordinal, &*row.content))
            .collect();
        let leads = usize::from(first != "system");
        assert_eq!(rows, [(1, SYSTEM), (3, LATER_SYSTEM)][leads..]);
        assert!(!s.stored_units()[0].contains(LATER_SYSTEM));
        s.take_profile_out();
        if folds_again {
            s.cfg = "cfg-folded-again";
            assert_eq!(s.pass_over(&covered, 1_000, false).action, "HARD");
            assert!(s.stored_units()[0].contains(LATER_SYSTEM));
        }
        s.turn_off(switch);
        s
    };
    // What each window serves of the later system message: live behind the anchor of a revert that kept it,
    // nothing where the revert left it, and m0's copy where a failing anchor leaves the window behind it.
    for ((((behind, anchor_fails, later), folds_again), first), switch) in [
        (&["u2", "later", "u9"][..], false, 1),
        (&["u2", "u9"][..], false, 0),
        (&["u2", "later", "u4", "u5"][..], true, 1),
    ]
    .into_iter()
    .flat_map(|case| [false, true].map(|folds_again| (case, folds_again)))
    .flat_map(|case| ["system", "u1"].map(|first| (case, first)))
    .flat_map(|case| SWITCHES.map(|switch| (case, switch)))
    {
        let window = &[&[first], behind].concat()[..];
        let s = soft_covered(switch, folds_again, first);
        s.rewrite_meta(|meta| {
            meta.descent_completed = anchor_fails;
            meta.lineage_descent_materialized = true;
        });
        let (units, facts) = (s.stored_units(), s.hard_facts());
        let answer = if anchor_fails {
            s.pass_over(window, 1_000, false)
        } else {
            s.switched_pass_over(window)
        };
        let case = format!("{window:?}, {switch:?} off, folds again {folds_again}");
        assert_eq!(answer.action, "SOFT+", "{case}");
        assert!(answer.reconcile_pending, "{case}");
        assert_history_without_memory(&answer, &case);
        let bytes = served(&answer);
        let leads = usize::from(first == "system");
        assert_eq!(bytes.matches(SYSTEM).count(), leads, "{case}");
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

/// A line that an earlier build's `state_sync` left in the table `user_memories`.
const ROW: &str = "Answers in French.";

fn lay_row(store: &MemoryStore) {
    let row = format!("INSERT INTO user_memories (content, promoted_at) VALUES ('{ROW}', 1)");
    store.execute_tag_sql_for_test(&row).unwrap();
}

/// Rejects a removal of the table's writer alone, also where the read that stays stands behind a document of the project
/// or in the first pass of a subagent.
#[test]
fn a_store_with_rows_of_an_earlier_builds_profile_opens_no_session_with_them() {
    let documented = tempfile::tempdir().unwrap();
    std::fs::write(documented.path().join("ARCHITECTURE.md"), DOCUMENT).unwrap();
    let documented = documented.path().to_str().unwrap();
    for (profile, folds, documents) in NATIVE
        .into_iter()
        .chain(["owned-llmrunner"])
        .flat_map(|profile| [(profile, false), (profile, true)])
        .flat_map(|(profile, folds)| {
            ["/nonexistent-docs", documented].map(|at| (profile, folds, at))
        })
    {
        let case = format!("{profile}, folds {folds}, documents at {documents}");
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        lay_row(&store);
        let mut ctx = pctx("git:proj", documents, 1);
        ctx.fold_authority.eidnara_folds = folds;
        ctx.project_memory = canonical_read(5, &[FIRST]);
        let mut request = req("new", "cfg", vec![item("u1", 1, "live prompt")]);
        request.serializer_profile = profile.to_string();
        let first = transform(&store, &request, &ctx).unwrap();
        assert_eq!(first.action, "HARD", "{case}");
        let bytes = served(&first);
        assert!(bytes.contains(FIRST.2), "{case}: {bytes}");
        assert_eq!(
            bytes.contains(DOCUMENT),
            documents == documented,
            "{case}: {bytes}"
        );
        assert!(!bytes.contains(ROW), "{case}: {bytes}");
        assert!(!bytes.contains("user-profile>"), "{case}: {bytes}");

        let mut child = subagent_req("child", 1_000, vec![item("u1", 1, "live prompt")]);
        child.serializer_profile = profile.to_string();
        let child = transform(&store, &child, &ctx).unwrap();
        let bytes = served(&child);
        assert!(bytes.contains(FIRST.2), "{case}: {bytes}");
        assert!(!bytes.contains(ROW), "{case}: {bytes}");
        assert!(!bytes.contains("user-profile>"), "{case}: {bytes}");
    }
}

/// A session goes on with what an earlier build stored of the profile, byte for byte, until the message that holds it is
/// composed anew: m1 at its next `SOFT`, which a flush asks for here and a note gives a text, and m0 at its next `HARD`.
#[test]
fn a_stored_profile_is_served_until_its_message_is_composed_anew() {
    for profile in NATIVE {
        let mut s = Session::folded(profile);
        lay_row(&s.store);
        let units = s.stored_units();
        let steady = s.pass_over(&WINDOW, 1_000, false);
        assert_eq!(outcome(&steady), STEADY, "{profile}");
        for text in [PROFILE, NEWER_PROFILE] {
            assert!(served(&steady).contains(text), "{profile} {text}");
        }
        assert_eq!(m0_bytes(&steady), units[0], "{profile}");
        assert_eq!(super::tests::m1_bytes(&steady), units[1], "{profile}");
        assert_eq!(s.stored_units(), units, "{profile}");

        // The versions differ, on which an earlier build's `SOFT` rendered a delta of the rows.
        s.rewrite_meta(|meta| meta.m1_user_profile_version = 0);
        add_ready_note(&s);
        let soft = s.pass_over(&WINDOW, 150_000, false);
        assert_eq!(soft.action, "SOFT", "{profile}");
        assert_eq!(s.stored_units()[0], units[0], "{profile}");
        let bytes = served(&soft);
        assert!(bytes.contains(PROFILE) && bytes.contains(SHOWN_NOTE));
        for text in [NEWER_PROFILE, ROW, "new-user-profile"] {
            assert!(!bytes.contains(text), "{profile} {text}");
        }

        s.cfg = "cfg-2";
        let hard = s.pass_over(&WINDOW, 1_000, false);
        assert_eq!(hard.action, "HARD", "{profile}");
        let bytes = served(&hard);
        assert!(bytes.contains(FIRST.2), "{profile}");
        for text in [PROFILE, ROW, "user-profile>"] {
            assert!(!bytes.contains(text), "{profile} {text}");
        }
    }
}

/// The in-session digest of m1's inputs as commit `f33db02f65` hashed them, written out so that a test holds it for a
/// version that no recorded number covers.
fn digest_of_earlier_builds(
    memory: Option<u64>,
    newest_segment: i64,
    notes: i64,
    version: u64,
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    "eidnara-m1-claim-in-session-v1".hash(&mut hasher);
    memory.hash(&mut hasher);
    newest_segment.hash(&mut hasher);
    notes.hash(&mut hasher);
    version.hash(&mut hasher);
    hasher.finish() | 1
}

/// The digests are those that commit `f33db02f65` stored for these sessions, whose profile version is 1, and those that its
/// hash gives the same sessions at version 7; the recorded number holds the hash as it is written out here. The versions
/// of each second session differ, as behind a delta that was empty. Rejects a digest that leaves the version out, that
/// takes another in its place, or that holds only whether there is one: each stored session would render its m1 once
/// more. The number also pins what std's `DefaultHasher` gives, which no Rust release promises to the next, so behind a new
/// toolchain a failure can mean another hasher.
#[test]
fn a_stored_profile_version_renders_no_m1_anew() {
    const EARLIER: u64 = 11_430_101_765_323_986_957;
    for profile in NATIVE {
        for (version, rendered) in [(1, 1), (1, 0), (7, 7), (7, 1)] {
            let case = format!("{profile}, version {version}, rendered {rendered}");
            let s = Session::folded(profile);
            lay_row(&s.store);
            let inputs = s.store.load_m1_revision_snapshot("git:proj", "epoch");
            let inputs = inputs.unwrap();
            let digest = |version| {
                digest_of_earlier_builds(
                    s.frozen_revision(),
                    inputs.max_history_segment_seq,
                    inputs.note_status_version.unwrap_or(0),
                    version,
                )
            };
            let stored = s.meta();
            assert_eq!(
                (stored.m1_revision, stored.user_profile_version, digest(1)),
                (EARLIER, 1, EARLIER),
                "{case}"
            );
            s.rewrite_meta(|meta| {
                meta.user_profile_version = version;
                meta.m1_revision = digest(version);
                meta.m1_user_profile_version = rendered;
            });
            let units = s.stored_units();
            let versions = |s: &Session| {
                let meta = s.meta();
                (
                    meta.m1_revision,
                    meta.user_profile_version,
                    meta.m1_user_profile_version,
                )
            };
            // 150,000 tokens is a bust opportunity, which a moved digest takes for a `SOFT`.
            let pass = s.pass_over(&WINDOW, 150_000, false);
            assert_eq!(outcome(&pass), STEADY, "{case}");
            assert_eq!(s.stored_units(), units, "{case}");
            assert_eq!(versions(&s), (digest(version), version, rendered), "{case}");
        }
    }
}

/// Each path that hashes the stored version, and each setting under which it hashes another. The stored digest is of the
/// value that the third column names, as earlier builds chose it; the test above holds the hash itself. A `HARD` stores the
/// same. Rejects a path or a setting that hashes another value.
#[test]
fn a_stored_digest_stands_on_either_path_whatever_the_memory_settings() {
    for (profile, folds) in NATIVE
        .into_iter()
        .flat_map(|profile| [(profile, false), (profile, true)])
    {
        for (memory, inject, hashed) in [
            (true, true, 1),
            (true, false, 0),
            (false, true, 1),
            (false, false, 1),
        ] {
            let case = format!("{profile}, folds {folds}, memory {memory}, inject {inject}");
            let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
            ctx.fold_authority.eidnara_folds = folds;
            ctx.memory_enabled = memory;
            ctx.memory_auto_inject = inject;
            ctx.project_memory = canonical_read(5, &[FIRST]).filter(|_| memory);
            let mut s = behind_a_fold(Session::with_context(profile, ctx));
            let digest = s.digest_at(hashed, s.frozen_revision());
            s.rewrite_meta(|meta| {
                meta.user_profile_version = 1;
                meta.m1_revision = digest;
            });
            // 150,000 tokens is a bust opportunity, which a moved digest takes for a `SOFT`.
            let pass = s.pass_over(&FOLDED_WINDOW, 150_000, false);
            assert_eq!(outcome(&pass), STEADY, "{case}");
            assert_eq!(s.meta().m1_revision, digest, "{case}");

            s.rewrite_meta(|meta| meta.m1_revision = digest ^ 2);
            s.cfg = "cfg-2";
            let hard = s.pass_over(&FOLDED_WINDOW, 1_000, false);
            assert_eq!(hard.action, "HARD", "{case}");
            assert_eq!(s.meta().m1_revision, digest, "{case}");
            let behind = s.pass_over(&FOLDED_WINDOW, 150_000, false);
            assert_eq!(outcome(&behind), STEADY, "{case}");
        }
    }
}

/// A version that an earlier build's `state_sync` raised behind the session's last pass: its m1 is rendered at the next
/// bust, as that build did, and once, with rows in its table and with none, where that build rendered it at every bust.
/// So is that of a digest behind a version that reads as settled. Rejects a digest that stays behind, by which each later
/// bust renders m1 again.
#[test]
fn a_version_raised_behind_the_last_pass_renders_m1_once() {
    for (profile, folds, rows, settled) in NATIVE.into_iter().flat_map(|profile| {
        [
            (false, true, 0),
            (true, true, 0),
            (true, false, 0),
            (true, false, 1),
        ]
        .map(|(folds, rows, settled)| (profile, folds, rows, settled))
    }) {
        let case = format!("{profile}, folds {folds}, rows {rows}, settled {settled}");
        let s = behind_a_fold(Session::new(profile, folds));
        if rows {
            lay_row(&s.store);
        }
        s.rewrite_meta(|meta| {
            meta.user_profile_version = 1;
            meta.m1_user_profile_version = settled;
        });
        let units = s.stored_units();
        let pass = || s.pass_over(&FOLDED_WINDOW, 150_000, false);
        assert_eq!(outcome(&pass()).0, "SOFT", "{case}");
        assert_eq!(s.stored_units(), units, "{case}");
        assert!(
            !folds || s.meta().m1_user_profile_version == 1,
            "{case}: the version is settled"
        );
        assert_eq!(outcome(&pass()), STEADY, "{case}");
    }
}

/// Automatic injection that is switched off rebuilds m0 once, and for a subagent's session too, where Eidnara does not hold
/// its fold. With memory off already m0 holds neither block, and the switch rebuilds nothing, to either side. Rejects a
/// switch that rebuilds at each later pass too, and one that rebuilds under memory that is off.
#[test]
fn injection_switched_off_rebuilds_m0_once_and_nothing_where_memory_is_off() {
    for (profile, folds, memory, subagent) in NATIVE.into_iter().flat_map(|profile| {
        [
            (false, false, false),
            (false, true, false),
            (false, true, true),
            (true, false, false),
            (true, true, false),
        ]
        .map(|(folds, memory, subagent)| (profile, folds, memory, subagent))
    }) {
        let case = format!("{profile}, folds {folds}, memory {memory}, subagent {subagent}");
        let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
        ctx.fold_authority.eidnara_folds = folds;
        ctx.memory_enabled = memory;
        ctx.project_memory = canonical_read(5, &[FIRST]).filter(|_| memory);
        let mut s = behind_a_fold(Session::with_context(profile, ctx));
        assert_eq!(s.stored_units()[0].contains(FIRST.2), memory, "{case}");
        let units = s.stored_units();
        s.turn_off(Off::Injection);
        let switched = s.pass_over(&FOLDED_WINDOW, 1_000, subagent);
        let cause = if memory { INJECTION_SWITCHED } else { STEADY };
        assert_eq!(outcome(&switched), cause, "{case}");
        assert!(!served(&switched).contains(FIRST.2), "{case}");
        for _ in 0..2 {
            let next = s.pass_over(&FOLDED_WINDOW, 1_000, subagent);
            assert_eq!(outcome(&next), STEADY, "{case}");
        }
        if !memory {
            s.ctx.memory_auto_inject = true;
            let back = s.pass_over(&FOLDED_WINDOW, 1_000, subagent);
            assert_eq!(outcome(&back), STEADY, "{case}");
            assert_eq!(s.stored_units(), units, "{case}");
        }
    }
}

/// Automatic injection was off before, and an earlier build left a row, a delta in m1 and a version that no m1 rendered. A
/// `SOFT` that a flush asks for, with a new note ready, composes m1 with that note and without the delta.
#[test]
fn a_soft_with_injection_off_composes_m1_without_a_stored_delta() {
    const LATER_NOTE: &str = "Call Grace.";
    for (profile, folds) in NATIVE
        .into_iter()
        .flat_map(|profile| [(profile, false), (profile, true)])
    {
        let case = format!("{profile}, folds {folds}");
        let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
        ctx.fold_authority.eidnara_folds = folds;
        ctx.memory_auto_inject = false;
        let s = behind_a_fold(Session::with_context(profile, ctx));
        lay_row(&s.store);
        add_ready_note(&s);
        let soft = || s.pass_over(&FOLDED_WINDOW, 150_000, false);
        assert_eq!(soft().action, "SOFT", "{case}");
        s.lay_profile();
        s.rewrite_meta(|meta| meta.user_profile_version = 1);
        let m1 = s.stored_units().remove(1);
        assert!(
            m1.contains(NEWER_PROFILE) && m1.contains(SHOWN_NOTE),
            "{case}"
        );

        super::deferred_notes::ready_note(&s.store, "git:proj", LATER_NOTE);
        assert!(s.store.arm_soft_refresh("epoch").unwrap(), "{case}");
        let answer = soft();
        assert_eq!(answer.action, "SOFT", "{case}");
        let m1 = s.stored_units().remove(1);
        assert_eq!(super::tests::m1_bytes(&answer), m1, "{case}");
        assert!(m1.contains(LATER_NOTE), "{case}: {m1}");
        for text in [NEWER_PROFILE, ROW, "new-user-profile"] {
            assert!(!m1.contains(text), "{case} {text}: {m1}");
        }
    }
}

/// A note turns ready once a `SOFT` has asked for the ready ones and found none. Its m1 is empty, and the next bust brings
/// the note with no flush. The session's two profile versions are equal, as every new session's are, or an earlier build's
/// `state_sync` raised one ahead of that `SOFT`. Rejects a digest read behind the claim, at each `SOFT`, only where the
/// versions are equal or only where they differ: it counts the note as shown.
#[test]
fn a_note_that_turns_ready_behind_an_empty_claim_is_delivered_at_the_next_bust() {
    const ID: &str = "ready-behind-the-claim";
    for (profile, raised) in NATIVE
        .into_iter()
        .flat_map(|profile| [(profile, false), (profile, true)])
    {
        let case = format!("{profile}, raised {raised}");
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        store
            .replace_history_segments(ID, &[comp(1, 1, 1, "u1", SUMMARIES[0])])
            .unwrap();
        let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
        ctx.project_memory = canonical_read(5, &[FIRST]);
        let pass = |input_tokens: u64| {
            let window = (1..).zip(FOLDED_WINDOW);
            let window = window.map(|(ordinal, id)| item(id, ordinal, "live prompt"));
            let request = req(ID, "cfg", window.collect());
            let mut request = with_usage(request, input_tokens, 200_000);
            request.serializer_profile = profile.to_string();
            transform(&store, &request, &ctx).unwrap()
        };
        assert_eq!(pass(1_000).action, "HARD", "{case}");
        super::deferred_notes::ready_note(&store, "git:proj", NOTE);
        store
            .execute_tag_sql_for_test("UPDATE notes SET status = 'pending'")
            .unwrap();
        if raised {
            let loaded = store.load(ID).unwrap();
            let mut meta = loaded.meta.clone();
            meta.user_profile_version = 1;
            meta.soft_refresh_pending = true;
            store
                .commit(ID, loaded.row_version, &loaded.core, &meta)
                .unwrap();
        } else {
            assert!(store.arm_soft_refresh(ID).unwrap(), "{case}");
        }
        let versions = store.load(ID).unwrap().meta;
        assert_eq!(
            versions.user_profile_version != versions.m1_user_profile_version,
            raised,
            "{case}"
        );
        let turns_ready = std::sync::Arc::clone(&store);
        install_transform_attempt_hook(&format!("m1_composed:{ID}"), move || {
            turns_ready
                .execute_tag_sql_for_test(
                    "UPDATE notes SET status = 'ready', status_version = status_version + 1",
                )
                .unwrap();
        });
        let empty = pass(150_000);
        assert_eq!(empty.action, "SOFT", "{case}");
        assert!(!served(&empty).contains(SHOWN_NOTE), "{case}");
        let meta = store.load(ID).unwrap().meta;
        assert!(!meta.soft_refresh_pending, "{case}");
        let next = pass(150_000);
        assert_eq!(next.action, "SOFT", "{case}");
        assert!(served(&next).contains(SHOWN_NOTE), "{case}");
    }
}

/// `s` with a summary of its first message, which a folding session has in m0: such a session refreshes m1 only behind a
/// fold.
fn behind_a_fold(s: Session) -> Session {
    s.store
        .replace_history_segments("epoch", &[comp(1, 1, 1, "u1", SUMMARIES[0])])
        .unwrap();
    let pass = s.pass_over(&FOLDED_WINDOW, 1_000, false);
    let folds = s.ctx.fold_authority.eidnara_folds;
    assert_eq!(pass.action == "HARD", folds, "{}", s.profile);
    s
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
        // check stays due.
        let mut s = held_behind_a_newer_block(profile);
        s.rewrite_meta(|meta| {
            meta.descent_completed = true;
            meta.lineage_descent_materialized = true;
        });
        s.ctx.project_memory = canonical_read(9, &[SECOND]);
        for _ in 0..2 {
            let deferred = s.pass(1_000);
            let expected = ("SOFT+", Some("lineage_anchor_mismatch"), None);
            assert_eq!(outcome(&deferred), expected, "{profile}");
            assert!(served(&deferred).contains(FIRST.2), "{profile}");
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
        // An earlier build stored none. The first pass makes m0 anew with one, whatever the switch says.
        let mut s = Session::new(profile, true);
        let as_stored = |s: &Session| {
            s.rewrite_core(|core| (core.frozen_units).retain(|unit| unit.key != M0_INVENTORY_KEY));
            assert_eq!(keys(s), ["m0", "m1"], "{profile}");
        };
        as_stored(&s);
        let anew = s.pass(1_000);
        assert_eq!(outcome(&anew), HARD_EPOCH, "{profile}");
        assert_steady(&s, &anew);

        as_stored(&s);
        s.ctx.folding_epoch_hold = true;
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        let rebuilt = s.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(served(&rebuilt).contains(SECOND.2), "{profile}");
        assert_eq!(keys(&s), ["m0", "m1", M0_INVENTORY_KEY], "{profile}");
        s.ctx.project_memory = canonical_read(11, &[FIRST, SECOND, THIRD]);
        let held = s.pass(1_000);
        assert_eq!(outcome(&held), HELD, "{profile}");
        assert_eq!(served(&held), served(&rebuilt), "{profile}");

        // With the switch off again a stored inventory holds nothing.
        s.ctx.folding_epoch_hold = false;
        assert_steady(&s, &held);
        s.ctx.project_memory = canonical_read(13, &[FIRST, SECOND]);
        assert_eq!(outcome(&s.pass(1_000)), HARD_EPOCH, "{profile}");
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
        let known_late = held(profile);
        known_late.lay_profile();
        let known_late = known_late.pass_over(&["u1"], 1_000, true);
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

        // The rule of a second root does not ask for the switch.
        s.ctx.folding_epoch_hold = false;
        let switched_off = transform(&s.store, &deferred, &s.ctx).unwrap();
        let m0 = m0_bytes(&switched_off);
        let held = ["Layout of B.", SECOND.2, DOCUMENT, FIRST.2].map(|text| m0.contains(text));
        assert_eq!(held, [true, true, false, false], "{case}");
        let own = s.ctx.project_memory_composition();
        assert_eq!(switched_off.project_memory, own, "{case}");
        // The rule of the moved project, which leaves the notes of m1 alone, does ask for it.
        assert!(m1_bytes(&switched_off).contains(SUMMARIES[2]), "{case}");

        s.ctx.folding_epoch_hold = true;
        let mut first = None;
        for pass in 1..=2 {
            let answer = transform(&s.store, &deferred, &s.ctx).unwrap();
            assert_eq!(answer.action, "SOFT+", "{case} {pass}");
            let own = s.ctx.project_memory_composition();
            assert_eq!(answer.project_memory, own, "{case} {pass}");
            let bytes = served(&answer);
            for text in MEMORIES.iter().chain(&[DOCUMENT, NOTE, SHOWN_NOTE]) {
                assert!(!bytes.contains(text), "{case} {pass}: {text}");
            }
            let kept = [SECOND.2, "Layout of B."];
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

        // With the switch off a refold leaves one as well, also through a turned path.
        for root_moved in [false, true] {
            let mut s = holding_behind_a_fold(profile);
            s.ctx.folding_epoch_hold = false;
            s.ctx.root_moved = root_moved;
            s.ctx.project_memory = canonical_read(5, &[FIRST]);
            s.ctx.history_budget_tokens = 1.0;
            add_ready_note(&s);
            let refolded = s.pass_over(&FOLDED_WINDOW, 150_000, false);
            assert_eq!(outcome(&refolded), expected, "{profile}");
            assert_eq!(s.inventory().unwrap().project, s.ctx.memory_project);
        }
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
    for profile in NATIVE {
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
        add_ready_note(&s);
        assert_eq!(outcome(&pass()).0, "SOFT", "{profile}");
        assert!(s.inventory().unwrap().oversized, "{profile}");
        // The same read moves no revision: m0 holds that of commit 5, and the read is of commit 9.
        let rebuilt = pass();
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(served(&rebuilt).contains(SECOND.2), "{profile}");
        steady_pass(&s, &FOLDED_WINDOW, 150_000);
    }
}
