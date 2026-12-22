//! KD-E02 on the additive path: a Pi or OpenCode pass keeps m0 across a project-memory epoch;
//! a disable, a removed row, the folding path, and Claude Code keep the epoch's HARD.

use memory_store::MemoryStore;

use super::tests::{canonical_read, item, pctx, req, store, with_usage};
use super::*;

const FIRST: (&str, &str, &str) = ("mem_first", "PROJECT_RULES", "First rule.");
const SECOND: (&str, &str, &str) = ("mem_second", "PROJECT_RULES", "Second rule.");
const NATIVE: [&str; 2] = ["pi", "opencode-aisdk"];
type Outcome<'a> = (&'a str, Option<&'a str>, Option<&'a str>);
const HARD_EPOCH: Outcome<'_> = ("HARD", Some("project_memory_epoch"), None);
const HELD: Outcome<'_> = ("SOFT+", None, Some(HELD_PROJECT_MEMORY_EPOCH));
const STEADY: Outcome<'_> = ("SOFT+", None, None);

/// A session of `profile` whose first pass rendered `FIRST` read at commit 5; `folds` false
/// sends every pass to the additive path.
struct Session {
    _dir: tempfile::TempDir,
    store: MemoryStore,
    ctx: ProducerContext<'static>,
    profile: &'static str,
    first: TransformResponse,
}

impl Session {
    fn new(profile: &'static str, folds: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
        ctx.fold_authority.eidnara_folds = folds;
        ctx.project_memory = canonical_read(5, &[FIRST]);
        let mut session = Self {
            store: store(dir.path()),
            _dir: dir,
            ctx,
            profile,
            first: TransformResponse::session_busy(),
        };
        session.first = session.pass(1_000);
        assert_eq!(outcome(&session.first).0, "HARD", "{profile}");
        session
    }

    /// A pass at `input_tokens` of 200,000: 1,000 defers, 150,000 passes the execute threshold.
    fn pass(&self, input_tokens: u64) -> TransformResponse {
        let messages = vec![item("u1", 1, "live prompt")];
        let mut request = with_usage(req("epoch", "cfg", messages), input_tokens, 200_000);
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

/// A kernel in which a row served at commit 5 is gone by commit 9.
fn removed_between_5_and_9(frozen: i64, read: i64) -> bool {
    (frozen, read) == (5, 9)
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
fn a_disable_or_a_removed_row_rebuilds_m0_and_a_withheld_read_changes_nothing() {
    for profile in NATIVE {
        let mut off = Session::new(profile, false);
        off.ctx.memory_enabled = false;
        off.ctx.project_memory = None;
        let rebuilt = off.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        assert!(!served(&rebuilt).contains("First rule."), "{profile}");

        // A row the frozen read served is retired or hidden by the pinned read's commit.
        let mut removed = Session::new(profile, false);
        removed.ctx.memory_removed = &removed_between_5_and_9;
        removed.ctx.project_memory = canonical_read(9, &[SECOND]);
        let rebuilt = removed.pass(1_000);
        assert_eq!(outcome(&rebuilt), HARD_EPOCH, "{profile}");
        let bytes = served(&rebuilt);
        assert!(bytes.contains("Second rule.") && !bytes.contains("First rule."));

        let mut withheld = Session::new(profile, false);
        let frozen = withheld.meta().m1_external_revision;
        let outcome_of_read = crate::kernel_routes::KernelOutcome::unavailable(
            crate::kernel_routes::UnavailableReason::StoreStarting,
        );
        withheld.ctx.project_memory = Some(CanonicalMemoryRead::Withheld(outcome_of_read));
        let kept = withheld.pass(150_000);
        assert_eq!(outcome(&kept), STEADY, "{profile}");
        assert_eq!(served(&kept), served(&withheld.first), "{profile}");
        assert_eq!(withheld.meta().m1_external_revision, frozen);
    }
}

#[test]
fn a_held_epoch_latches_no_m1_refresh_and_an_earlier_digest_is_rewritten() {
    for profile in NATIVE {
        let mut s = Session::new(profile, false);
        assert_eq!(s.meta().m1_revision, s.digest(None), "{profile}");
        // The digest a build before this one stored, which hashes the frozen read's revision.
        let loaded = s.store.load("epoch").unwrap();
        let mut meta = loaded.meta.clone();
        meta.m1_revision = s.digest(s.frozen_revision());
        let (version, core) = (loaded.row_version, &loaded.core);
        s.store.commit("epoch", version, core, &meta).unwrap();
        s.ctx.project_memory = canonical_read(9, &[FIRST, SECOND]);
        // 150,000 tokens is a bust opportunity.
        assert_eq!(outcome(&s.pass(150_000)), HELD, "{profile}");
        assert_eq!(s.meta().m1_revision, s.digest(None), "{profile}");
        assert_eq!(outcome(&s.pass(160_000)), STEADY, "{profile}");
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
