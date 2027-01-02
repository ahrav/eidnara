//! The conformance suite of the portable contract.
//!
//! A case file states setup statements, Bind, `reach`, `end`, `write`, `capture`, Find and Read calls and the answers it
//! expects, by case-local names alone. [`load_cases`] reads the case files of a directory and refuses the whole set at the first file
//! with an unknown statement, an unknown field or word, an expectation that no answer can meet, or a fifth gateway
//! bound at once. The suite
//! runs the cases against any [`Provider`]: a scripted peer, a real build or a test stub. Each case passes,
//! fails or is not served, and the [`Report`] names the contract version, the build identity and the program the provider
//! supplied, the case files and the host revision its caller passed in. [`ScriptedProvider`] serves every case of
//! [`fixtures_dir`], the cases of the release, from statements it holds in memory, and [`BuildProvider`] runs them
//! against a build of the product started as child processes.
//!
//! A case needs the capability it names and the operation of each Find and Read on each source that the Bind
//! request of the call's own binding allows, unless the call's line is malformed or the case expects the call
//! refused, or a call joined to it forces that source `denied`, and `write` or `capture` where a binding allows one, and each
//! operation that a Bind expects under `unsupported`, and Find on each source but `memory` that an `offer` names which is to be
//! refused with `unsupported_use`
//! ([`Case::capability`]). The first accepted Bind
//! answer of the case classes it: the case is not served when that answer's capabilities lack one it
//! needs. A case that fails at a step on a build which serves none of the versions that the case needs is not served, with
//! that version in the capability's place. The run's own answers tell it: a failed case whose versions no answer told of
//! stays failed. A run fails when one of its Bind answers lists a capability that a case not
//! served lacked under the same version. A case that
//! states a caution or hides a memory needs Find on [`CAUTIONED_SOURCE`] besides, so a provider whose Bind answer
//! does not list it is sent neither statement: three files of the release set hold a hidden record (`hide.json`,
//! `host-records-beside-hidden.json` and `shared-case-3-fresh-run-behind-a-hide.json`), and the release 1 build serves
//! none of them in a [`run`]; [`run_with_marks`] leaves that need out, for a provider that states both itself. No case holds what a merged or folded key answers, since no statement merges or
//! folds a record; the gateway's own tests hold that rule against a fixture daemon.
//!
//! A case of version 2 of the contract can send `reach` ([`ReachCall`]) on a binding of that version, and name a memory
//! of a workspace it mapped under the alias that reaches it, or state in whose name a memory is written and who alone
//! reads it. It can send `end` ([`EndCall`]) there too, behind which a
//! source it ended is held to reach nothing, and `write` ([`WriteCall`]) and `capture` ([`CaptureCall`]), each of which is
//! held to `denied` wherever its binding does not allow it, and each later step to the record as a `write` that is `written`
//! left it. A `write` step can send an earlier one of `memory` that was `written` again ([`AgainCall`]), which is held to the
//! first answer where its binding allows it and the store stands, or one that met a paused store, which that send settles.
//! What this page says of version 2 holds for version 3, whose own cases are those of `host_references`. A `write` of that
//! source states the host's own key and revision,
//! and so may a Read; a Find then states the pairs it finds, under [`FindExpect`]'s `references`. The run holds each result
//! of that source to a pair that stands for its binding's workspace and principal, with no label and no provenance.
//! A `capture` that asks for work may name the piece it is answered, and a later one hands back what the host's model
//! answers of it, which the provider's own stand-in writes ([`Provider::infer`]), or the word of an outcome in its place; a
//! `lapse` ends the lease of a named piece ([`Provider::lapse`]); and a Find counts the statements that
//! read as the user's own ([`FindExpect::user_stated`]). Each part that a case expects taken in was said at the end of the
//! range that the contract gives `said_at_ms`, so it is dated by its arrival. No statement changes the user's settings, so no
//! case here holds what an `offer` is answered for the time of a part or beside a listed tool. A case of a caller's own can
//! expect either word, and the gateway's own tests hold both against a fixture daemon. A build lists its capabilities for each version alone, so the
//! run compares a Bind answer's list with those of its own version, with every other of the case in the sources that
//! take candidates, which are the same under each version, and with the run's first in the operations of `memory` beside
//! Find and Read, which a build lists for every binding of either version. No case of the release is one:
//! [`ScriptedProvider::optional_operations`] serves this crate's own once [`ScriptedProvider::with_write`] lets it serve a
//! `write`. [`ScriptedProvider::both_versions`] serves those
//! whose binding allows no `write` and that need none of `capture`, `select`, `summarize` and `edit`, words that a build
//! lists for `memory` once it serves them, and no `host_references`, and the gateway of the same commit, which serves a
//! `write` of `memory` under version 2 and `capture` and a `write` of `host_references` under version 3, those that need none of `select`, `summarize`
//! and `edit`; a case of these words holds what Bind's answer
//! names under `unsupported`
//! ([`BindExpect::Bound`]). [`ThroughProgram`] carries every case of version 2, within the limits that its page lists. No
//! case that binds version 2 or sends a `reach`, an `end`, a `write` or a `capture` passes behind [`ThroughClient`], which
//! carries version 1 alone. A case that
//! expects a result takes each word of its query as a term, which the contract leaves to the provider, and forty-seven of
//! the cases of versions 2 and 3 ask more beside. `four-workspaces`, `end-of-an-alias`, `shared-case-1-ranking-over-host-records` and
//! `host-records-change-between-finds` rank records
//! by their count of terms, where the contract leaves scoring to the provider. The last of these and
//! `host-records-key-and-revision` expect no result for a candidate that holds no term, which the contract says of a
//! record of `memory` and of a reference.
//! `class-of-each-source`, `shared-case-3-transient-input` and `reference-capability` expect a
//! retention class of a capability, which a build may leave out, and `capture-of-a-transient-source` the refusal that follows
//! from the class of `host_records`. `write-put`, `write-correct`, `write-retire`,
//! `write-at-an-older-revision`, `shared-case-2-second-harness-write`, each `write-again-*` but
//! `write-again-by-two-principals`, each `write-acceptance-*` and `shared-case-4-deletion-stays-absent` correct or retire
//! records that a provider may protect. A
//! Find behind the `write`s of each of these but `shared-case-2-second-harness-write`, and of `write-again-by-two-principals`
//! and `shared-case-4-write-of-unknown-outcome`, expects `current`,
//! where a source of derived state may answer `stale`. `coverage-of-each-source` and
//! `shared-case-2-in-a-repository-under-a-scan-bound` expect the latest write of a source that the scan bound cuts, where
//! the contract leaves the order of a scan to the provider. `capture-of-an-alias-binding` expects the label `inferred`,
//! which a build may leave out. `erased-behind-a-restart` needs an operator's erase of one memory, and
//! `deleted-beside-a-workspace` and `reference-behind-a-delete` a delete of one workspace's, and `capture-late-result` and
//! `capture-second-lease` a `lapse`, and the three files of `shared-case-4-*` a pause of the store
//! ([`StoreState::Paused`]), which are no operations of the
//! contract, so a provider without them fails each.
//! A case that expects `work` expects it at the first ask behind an `offer` or behind a `lapse`, or within
//! [`Provider::work_wait`] of it, where a
//! provider may answer `idle`: `capture-by-tool-and-assistant`, `capture-answered`,
//! `capture-by-user`, `capture-result-twice`, `capture-offer-twice`, `capture-work-behind-a-reach`,
//! `capture-quoting-another-part`, `capture-work-of-another-binding`, `capture-second-lease`, `capture-refused`,
//! `capture-cancelled`, `capture-failed`, `capture-late-result`, `capture-of-a-transient-source`,
//! `capture-by-the-assistant-behind-a-reach` and `capture-whole-output`. That last one holds an `output` word for word, in
//! the form that the build of this source asks for, and expects what it states to be stored: a provider whose `system` asks
//! for another form fails it. The second to the
//! fourth, the sixth and the ninth
//! expect one statement, which opens with `User stated:`, of an output that quotes one part, where a `taken` says
//! nothing of what was stored. Those five, and `capture-by-tool-and-assistant` and `capture-quoting-another-part`, which
//! expect none, take the opening
//! `User stated:` of a summary as the mark of a statement that is stored as the user's own; the contract names the opening
//! and asks no provider to write it. Those that expect `idle` behind a `taken` expect one piece of one `offer`, and
//! `capture-work-of-another-binding` and `capture-second-lease` one
//! lease of a workspace at a time; the contract leaves both to the provider. `capture-refused` expects that a provider does
//! not hand a refused piece out again at once, which it may; the gateway's daemon holds one back for a second, within which the
//! next step has to reach it. Each case that quotes a part expects its words
//! in the piece as they stand, where the contract gives a `prompt` no form.
//!
//! [`ThroughClient`] runs the cases through a client in front of any provider: a client that implements
//! [`CaseClient`], such as the contract crate's own, speaks to each gateway over pipes whose far end the wrapped
//! provider serves. With a client between, the check a provider over a process makes on each answer line no longer
//! stands between the suite and what it judges, and a step out of range holds the client, not the provider. So a
//! run through a client is a second run beside the run at the interface, and [`comparison`] names the cases whose
//! results differ; a client is asked for both runs, on the scripted provider and on a real build.
//! Behind [`ThroughClient::varied`] the far ends write each answer line under the [`Variation`]s given, most as a
//! later build of version 1 may send it, and some with lines ahead of it that the contract has a client discard; a
//! client that keeps the contract's rules reads each answer as it stands.
//!
//! [`ThroughProgram`] asks the same of a client that is a program, in any language, that speaks the contract on
//! both sides as the example `client_filter`, a client of version 1, does; the same program stands in a gateway's place on
//! a real build, behind a launcher of [`BuildProvider`], whose calls [`Launch`] lists. The page of [`ThroughProgram`] has
//! its rules and its limits: Unix hosts (`sh`, `cat`, `mkfifo`,
//! `kill`); the lines the contract's decoding refuses are the program's own, so they reach no provider; nothing
//! checks the request id it uses inside, or the lines it writes to its gateway, which [`ThroughClient`] lists for a
//! client it holds; the wait for its gateway command is bounded; and in a gateway's place the
//! build identity is the launcher's digest, and the program ends as a gateway ends, with 0 at the end of its input
//! and 1 behind a lost daemon. Like [`ThroughClient`]'s client, the program's client measures each request's
//! deadline from relay hand-off, so the time of the wrapped provider's call counts.

#![forbid(unsafe_code)]

/// The product's own rule on the directories above a data root, compiled from its one source, since the suite links no
/// crate of the product.
#[cfg(unix)]
#[path = "../../lease/src/ancestry.rs"]
mod ancestry;
#[cfg(unix)]
mod build_provider;
mod case;
#[cfg(unix)]
mod decoded;
mod provider;
mod scripted;
mod suite;
mod through_client;
#[cfg(unix)]
mod through_program;

use std::path::{Path, PathBuf};
use std::time::Duration;

#[cfg(unix)]
pub use build_provider::{BuildProvider, Launch, extraction};
pub use case::{
    AgainCall, BindCall, BindExpect, CAUTIONED_SOURCE, CaptureCall, CaptureCallForm, CaptureExpect,
    Case, CaseError, CaseSet, CautionStatement, CloseCall, CorrectStatement, DeleteStatement,
    EndCall, EndExpect, EraseStatement, FindCall, FindExpect, HideStatement, HostPair, KeyRef,
    LabelWord, LapseStatement, Needed, PutStatement, Quotation, ReachCall, ReachEntry, ReachExpect,
    ReadCall, ReadExpect, ReadWord, RetireStatement, Speaker, Step, WorkspaceStatement, WriteCall,
    WriteCallForm, WriteExpect, WriteStep, load_cases,
};
pub use provider::{
    Caution, MAX_ROOT_BYTES, Memory, Opened, Provider, ProviderError, Sent, SentCapture, Statement,
    StoreState, Stored, make_directory,
};
pub use scripted::{DERIVED_SOURCE, ScriptedProvider};
pub use suite::{
    CaseReport, CaseResult, Lacked, NO_BINDING, NotServed, Report, UNWRITTEN_KEY, ahead_revision,
    run, run_dir, run_with_marks,
};
pub use through_client::{
    Answers, CaseClient, Requests, Route, Routed, Routes, ThroughClient, Variation, comparison,
};
#[cfg(unix)]
pub use through_program::ThroughProgram;

/// How long the reference client waits for a Bind's answer. The contract lets a Bind of the release's build take
/// the gateway's window of 60 ms and the internal client's bounds for a connect, a route's opening and a close,
/// 37.06 s together, besides the identity's resolutions; a host bounds its wait above that, and the reference client
/// waits this long.
pub const REFERENCE_BIND_WAIT: Duration = Duration::from_secs(60);

/// The directory of this crate's own case files, the cases of the contract's release. A repository that takes
/// this crate as a dependency passes this path to [`run_dir`].
///
/// The path is `fixtures/` of the crate's manifest directory, fixed when the crate is built, and the function checks
/// nothing: where the checkout has moved since, [`run_dir`] answers the unreadable directory with a [`CaseError`].
#[must_use]
pub fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// The directory of this crate's cases of version 2 of the contract, which no release names yet.
/// [`ScriptedProvider::optional_operations`] serves them in the mode of [`ScriptedProvider::with_write`], and the gateway
/// of the same commit those that need none of `select`, `summarize` and `edit`. A
/// repository that takes
/// this crate as a dependency passes this path to [`run_dir`] with a provider that binds version 2; the crate's page
/// names the cases that ask more than the contract.
///
/// The path is `fixtures-version-2/` of the crate's manifest directory, fixed and unchecked as [`fixtures_dir`]'s is.
#[must_use]
pub fn fixtures_version_2_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures-version-2")
}

/// The directory of this crate's cases of what version 3 of the contract adds, the source `host_references`, which no
/// release names yet. A case of [`fixtures_version_2_dir`] holds under version 3 too once its Binds offer that version.
/// [`ScriptedProvider::with_write`] and the gateway of the same commit serve them.
///
/// The path is `fixtures-version-3/` of the crate's manifest directory, fixed and unchecked as [`fixtures_dir`]'s is.
#[must_use]
pub fn fixtures_version_3_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures-version-3")
}
