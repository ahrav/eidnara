//! What stands in front of the rows of each durable-write family: the judge that a hand-in passes before the family's
//! first byte is written. A sibling of `row_ends`, which says what the rows hold and what ends them.
//!
//! [`DurableWriteFamily::admitted_by`] matches every family by name, so a family added later does not compile without
//! an answer. It judges nothing: each judge stands in the daemon, at the door that the entry names.
//!
//! A prototype of outside seat h330 (campaign eid-1), filled from the seat's run of 112 cells on `e35d9790b`
//! (`outside/h330/tables/`): a family that the run reached says what was measured, and [`RowJudge::NotFollowed`] marks
//! one whose writers the seat did not follow. No test holds it yet.

use crate::DurableWriteFamily;
use RowJudge::{Capture, Folding, Lineage, Memory, NotFollowed, SourceCapture, Unjudged, WithRow};

/// The judge in front of a family's write: what must say yes before the daemon writes a row of it.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowJudge {
    /// The route's memory switch, as the configuration that the route was opened with has it. A route opened under the
    /// harness `cli` passes it for `kernel.commit`, which the gateway's seeding mode uses.
    Memory,
    /// Capture's consent: the route's switches (memory, `memory.auto_promote`, `memory.auto_capture`) and a look at the
    /// user's own file at the hand-in. A waiting message is accepted under it and judged later by a model's hand-back,
    /// which the same consent stands in front of.
    Capture,
    /// `source_capture.enabled` of the user's own file, with memory on, read when a pass hands its results off. No
    /// subagent's pass and no route that names a principal passes it.
    SourceCapture,
    /// Eidnara's folding of the session (`compaction.enabled`), as the daemon's own user file has it.
    Folding,
    /// The session's lineage alone: the route holds the session and its root. No switch of memory, capture or folding
    /// is asked.
    Lineage,
    /// It follows the row whose text was scanned: a receipt is written where that row is.
    WithRow,
    /// No judge: the named wire call writes what it is handed, for the project or the store that its body names. The
    /// second name says who sends the call on the default branch.
    Unjudged(&'static str, &'static str),
    /// The seat did not follow this family's writers.
    NotFollowed,
}

const NO_SENDER: &str = "no plugin, command or gateway";
const E2E_ALONE: &str = "one helper of the e2e package";

impl DurableWriteFamily {
    /// The judges in front of this family's writes, one for each door by which a row of it is written.
    pub const fn admitted_by(self) -> &'static [RowJudge] {
        match self {
            // The stored session-start message, with the project's documents in it, is written in every arm, memory and
            // folding off among them; `todo_state.set` writes under the lineage too.
            Self::CacheState => &[Lineage],
            Self::Tags | Self::HistorySegments => &[Folding],
            // A session's note is written in every arm. `authority.seed` writes one into the list of a session that its
            // route does not hold.
            Self::Notes => &[Lineage, Unjudged("authority.seed", NO_SENDER)],
            Self::FacadeMutationLedger => &[Lineage],
            Self::MemoryCapture => &[Capture],
            // `state_sync` replaces the user's profile and the workspace's members; the profile then stands in every
            // session's first message.
            Self::WorkspaceProfileMemory => &[Unjudged("state_sync", NO_SENDER)],
            Self::AuthoritySeedRows => &[
                Unjudged("authority.seed", NO_SENDER),
                Unjudged("state_sync", NO_SENDER),
            ],
            Self::AuthorityRoutes | Self::AuthorityControl => {
                &[Unjudged("authority.prepare", E2E_ALONE)]
            }
            Self::KernelCommitEnvelope
            | Self::KernelDomainsRegistry
            | Self::KernelStaging
            | Self::KernelAlignmentProjection
            | Self::KernelConsumerControl => &[Memory, SourceCapture],
            Self::RedactionReceipts => &[WithRow],
            Self::TransformDiagnostics
            | Self::TransformOverlays
            | Self::CommandLedgers
            | Self::NoteEvaluationLedgers
            | Self::HistorySummarizerSideChannels
            | Self::LineageCopies
            | Self::MemoryReviewerJobs
            | Self::ContradictionCandidates => &[NotFollowed],
        }
    }
}
