//! The portable contract: the messages of Bind, Find and Read, which version 1 defines, and what version 2 adds: `reach`,
//! `end`, `write` and `capture`, and in the answers of Find and Read who wrote a record, who reads it and whom it applies
//! to.
//!
//! `docs/portable-contract.md` is the normative text; this crate holds the same messages as types, and they change only
//! together with it. Requests are closed: [`decode_request`],
//! whose check of a line's shape and ranges every
//! entry point shares, refuses every line the contract does not define, and nothing is clamped; its documentation
//! names the checks that it leaves to a provider. Answers are open:
//! [`decode_answer`], the one entry point for an answer line's own bytes, ignores unknown fields and capabilities
//! and reads each unknown word as its documented fallback.
//!
//! The word enums of answers, [`Operation`] among them, are `#[non_exhaustive]`, since a later build adds words
//! within one version. An answer field added within a version decodes when it is absent, since an earlier build
//! of the version never sends it. A release of this crate that adds a public field raises the minor version;
//! below 1.0 it may break Rust source that builds or destructures the type, though the wire stays compatible. The
//! client's reply enums, [`Reply`] and [`BindReply`], are closed, since each variant asks its own act of the
//! caller; a release that adds a variant raises the minor version too. [`Request`] is closed as well, and a release
//! that defines another operation adds a variant to it and raises the minor version.
//!
//! Beside the messages the crate holds a client of one gateway process, [`Client`], and two pure functions: the
//! expiry rule of Find, [`expired`], and the reference ranking, [`rank`], whose order is outside the contract,
//! since scoring is each provider's own. The shared fixture, `tests/fixtures/plugin-parity.json`, holds the two and the
//! plugins' search to one set of vectors, and no other provider. In this tree the crate's own
//! tests, the conformance crate's scripted provider and a test of the gateway's scan call them. The gateway applies
//! [`expired`], takes the terms it ranks by from the query's under a rule of its own, counts them with a
//! [`TermMatcher`], which answers the reference count of [`matched_terms`], and orders with [`rank_counted`]; the
//! conformance crate's test stub and the TypeScript plugins rank with their own code. The daemon's matching page of
//! `kernel.read` counts a decision's terms with a [`TermMatcher`], or for some payloads in their stored bytes, to
//! choose the candidates it reads, and orders with
//! [`rank_counted`] the rows a scan counts, as [`ScannedRow`] states them, where it is asked for its best rows, as
//! the host wire document defines. The daemon's ranked search takes [`expired`] alone.
//!
//! For a provider's log, which the contract does not define, [`decode_request_or_fault`] gives beside the refusal why
//! the line was refused, and [`request_fault`] gives it alone: a [`Rule`] and a member of the request tables, never
//! text of the line.

#![forbid(unsafe_code)]

mod answer;
mod client;
mod expiry;
mod held;
mod json;
mod rank;
mod request;

pub use answer::{
    Answer, Attribution, BindAnswer, BindBody, BindingScope, Capability, CaptureAnswer,
    CaptureBody, CaptureOutcome, Coverage, EndAnswer, EndBody, EndOutcome, FindAnswer, FindBody,
    FindResult, Freshness, Gap, Label, LeasedWork, MemoryContent, Pair, Provenance, ReachAnswer,
    ReachBody, ReachOutcome, ReadAnswer, ReadBody, ReadOutcome, Refusal, Retention, Scope,
    SourceReport, Unsupported, UnsupportedReason, WriteAnswer, WriteBody, WriteOutcome,
    decode_answer,
};
pub use client::{BindReply, Canceller, Client, Reply};
pub use expiry::{REJECTED_APPROACH, expired};
pub use held::HeldContent;
pub use rank::{
    AUTOMATON_TERMS, Counted, RankEntry, ScannedRow, TermMatcher, ascii_lowering_suffices,
    matched_terms, query_terms, rank, rank_counted,
};
pub use request::{
    Author, BindRequest, Candidate, CaptureForm, CaptureRequest, CorrectForm, EndRequest, Fault,
    FindRequest, Malformed, OfferForm, Operation, Part, PutForm, ReachRequest, ReachSource,
    ReadRequest, ReferForm, Request, ResultForm, RetireForm, Rule, WorkForm, WorkOutcome,
    WorkResult, WriteForm, WriteRequest, decode_request, decode_request_or_fault, request_fault,
};

/// The contract version that release 1 states and serves.
pub const CONTRACT_VERSION: u32 = 1;

/// The contract version that adds `reach`, `end`, `write`, `capture` and the [`Attribution`] of a record, the words `capture`,
/// `select`, `summarize`, `edit` and `infer` of Bind's `operations`, and to Bind's answer a capability's retention class
/// and `unsupported`.
pub const CONTRACT_VERSION_2: u32 = 2;

/// The contract version that is version 2 with each [`Addition`].
pub const CONTRACT_VERSION_3: u32 = 3;

/// The versions a provider built on this crate serves.
pub const SERVED_VERSIONS: &[u32] = &[CONTRACT_VERSION, CONTRACT_VERSION_2, CONTRACT_VERSION_3];

/// Whether `version` has the rules of version 2: that version, and version 3, which adds to it.
#[must_use]
pub const fn has_rules_of_2(version: u32) -> bool {
    matches!(version, CONTRACT_VERSION_2 | CONTRACT_VERSION_3)
}

/// What a version behind the second adds to the one ahead of it: a source, an operation, or a member of a request or an
/// answer. A later version keeps it. Under an earlier one a request that holds it is refused or denied, as the request's own
/// check says, and no capability and no answer names it; but a Bind that lists a later version's word is no such request,
/// and the word asks for nothing there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Addition {
    /// The source [`HOST_REFERENCES_SOURCE`], a `write` of the form `refer` and the `order` of a `retire`.
    References,
    /// The operation `capture` of `memory` as builds of this source serve it. Version 2 defines the request too, and they
    /// serve it under no binding of that version.
    Capture,
    /// The `source` of a part of an `offer`, and the refusal of a part of `assistant` that states none on a binding that a
    /// `reach` has mapped.
    PartSource,
    /// The refusal of a `write` whose `category` is white space alone.
    CategoryOfText,
    /// The word [`SINCE`] of Bind's `operations` and the member of a Read's answer that it asks for.
    Since,
}

impl Addition {
    /// Whether the contract's `version` has the addition.
    #[must_use]
    pub const fn is_in(self, version: u32) -> bool {
        let first = match self {
            Self::References
            | Self::Capture
            | Self::PartSource
            | Self::CategoryOfText
            | Self::Since => CONTRACT_VERSION_3,
        };
        first <= version && version <= CONTRACT_VERSION_3
    }
}

/// The source of the records a host sends in a Find's `candidates`, one fixed name for every host. A build serves it
/// only where its capabilities list it.
pub const HOST_RECORDS_SOURCE: &str = "host_records";

/// The source of the references that a host hands in to records of its own, by a `write` of the form `refer`, one fixed
/// name for every host. Version 3 defines it, and a build serves it only where its capabilities list it: there a `reach`
/// that names it is denied. Under version 2 it is an alias of the host's, as every source name but `memory` and
/// [`HOST_RECORDS_SOURCE`] is.
pub const HOST_REFERENCES_SOURCE: &str = "host_references";

/// A line holds fewer bytes than this before its line feed, and a last line with no line feed the same.
pub const MAX_LINE_BYTES: usize = 16 * 1024 * 1024;

/// The fewest and most bytes of a request id.
pub const REQUEST_ID_BYTES: (usize, usize) = (1, 128);

/// The fewest and most bytes of a handle.
pub const HANDLE_BYTES: (usize, usize) = (1, 128);

/// The fewest and most bytes of a workspace id, a principal and a host session.
pub const NAME_BYTES: (usize, usize) = (1, 256);

/// The fewest and most bytes of a source name or an operation word, which holds lower-case ASCII letters, digits
/// and `_` alone.
pub const WORD_BYTES: (usize, usize) = (1, 64);

/// The most bytes of a directory, which starts with `/`.
pub const MAX_DIRECTORY_BYTES: usize = 4096;

/// The most entries of `versions`, `sources` and `operations`, and of the `sources` of a `reach`.
pub const MAX_LIST_ENTRIES: usize = 16;

/// The most bytes of a query; an empty query is allowed.
pub const MAX_QUERY_BYTES: usize = 4096;

/// The fewest and most results a Find asks for.
pub const LIMIT: (u32, u32) = (1, 32);

/// The shortest and longest deadline, in milliseconds of an elapsed clock that setting the date does not move.
pub const DEADLINE_MS: (u32, u32) = (1, 5000);

/// The fewest and most bytes of a key.
pub const KEY_BYTES: (usize, usize) = (1, 512);

/// The highest revision, 2^53 - 1; the lowest is 0.
pub const MAX_REVISION: u64 = (1 << 53) - 1;

/// The most candidates one Find carries.
pub const MAX_CANDIDATES: usize = 1024;

/// The most search fields of one candidate and of one reference.
pub const MAX_CANDIDATE_FIELDS: usize = 16;

/// The most bytes of one candidate's search fields together.
pub const MAX_CANDIDATE_FIELDS_TOTAL_BYTES: usize = 4096;

/// The most bytes of one reference's fields together.
pub const MAX_REFERENCE_FIELDS_TOTAL_BYTES: usize = 512;

/// The most bytes of one text field of a memory's content.
pub const MAX_TEXT_FIELD_BYTES: usize = 512 * 1024;

/// The fewest and most bytes of a `write_id`.
pub const WRITE_ID_BYTES: (usize, usize) = (1, 128);

/// The fewest and most bytes of the category that a `write` sends.
pub const WRITE_CATEGORY_BYTES: (usize, usize) = (1, 256);

/// The most bytes of the three texts of a `write`'s content together.
pub const MAX_WRITE_CONTENT_BYTES: usize = 128 * 1024;

/// The most parts of an `offer`, which holds one at least.
pub const MAX_OFFER_PARTS: usize = 32;

/// The fewest and most bytes of a part's id.
pub const PART_ID_BYTES: (usize, usize) = (1, 128);

/// The most bytes of the texts of one `offer` together. Each text holds one byte at least.
pub const MAX_OFFER_TEXT_BYTES: usize = 64 * 1024;

/// The fewest and most bytes of a `work_id`.
pub const WORK_ID_BYTES: (usize, usize) = (1, 128);

/// The most bytes of the `system` of leased work.
pub const MAX_WORK_SYSTEM_BYTES: usize = 64 * 1024;

/// The most bytes of the `prompt` of leased work.
pub const MAX_WORK_PROMPT_BYTES: usize = 256 * 1024;

/// The most bytes of the `output` that a `result` hands back.
pub const MAX_WORK_OUTPUT_BYTES: usize = 128 * 1024;

/// The most bytes of a provenance's source kind.
pub const MAX_SOURCE_KIND_BYTES: usize = 4096;

/// The most bytes of a provenance's lineage.
pub const MAX_LINEAGE_BYTES: usize = 4096;

/// The client answers a pending Find, Read, `write` or `capture` `unavailable` itself at its deadline plus
/// `CLIENT_GRACE_MS` milliseconds on a monotonic clock, measured from the client's handoff of the line for writing,
/// whether or not the write has ended, and drops a later answer.
pub const CLIENT_GRACE_MS: u32 = 250;

/// The most times a client follows `changed` for one Read of its caller's, whatever keys the answers name.
pub const MAX_CHANGED_FOLLOWS: u32 = 3;

/// The word of Bind's `operations` by which a host has each Read tell which records the store took behind the revision it
/// names, on a binding of a version that has [`Addition::Since`]. It is no request, and no capability lists it.
pub const SINCE: &str = "since";

/// The most pairs of a Read's `since`.
pub const MAX_SINCE: usize = 32;

/// The corrections the build that release 1 pins promises to follow from a record's first version to the head it leads
/// to, merges on the way included. It is that build's figure, not a bound every provider keeps: each chooses its own.
pub const RELEASE_1_CORRECTIONS_BOUND: u32 = 65_000;

/// The highest version both lists hold, or `None` when they share none.
///
/// Every provider puts this version in Bind's answer; this function is the reference implementation of that rule.
#[must_use]
pub fn choose_version(host: &[u32], provider: &[u32]) -> Option<u32> {
    host.iter().copied().filter(|v| provider.contains(v)).max()
}
