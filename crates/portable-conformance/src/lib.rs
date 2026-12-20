//! The conformance suite of the portable contract.
//!
//! A case file states setup statements, Bind, Find and Read calls and the answers it expects, by case-local
//! names alone. [`load_cases`] reads the case files of a directory and refuses the whole set at the first file
//! with an unknown statement, an unknown field or word, or an expectation that no answer can meet. The suite
//! runs the cases against any [`Provider`]: a scripted peer, a real build or a test stub. Each case passes,
//! fails or is not served, and the [`Report`] names the contract version, the build identity the provider
//! supplied and the host revision its caller passed in. [`ScriptedProvider`] serves every case of
//! [`fixtures_dir`], the cases of the release, from statements it holds in memory.
//!
//! A case that names a capability is classed by the first accepted Bind answer of that case: it is not served
//! exactly when that answer's capabilities do not list the capability. A run in which another Bind answer lists
//! the capability of a case that was not served fails.

mod case;
mod provider;
mod scripted;
mod suite;

use std::path::{Path, PathBuf};

pub use case::{
    BindCall, BindExpect, Case, CaseError, CloseCall, CorrectStatement, FindCall, FindExpect,
    KeyRef, Needed, PutStatement, ReadCall, ReadExpect, ReadWord, RetireStatement, Step,
    WorkspaceStatement, load_cases,
};
pub use provider::{
    MAX_ROOT_BYTES, Memory, Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored,
};
pub use scripted::{DERIVED_SOURCE, ScriptedProvider};
pub use suite::{
    CaseReport, CaseResult, MEMORY_SOURCE, NO_BINDING, NotServed, Report, UNWRITTEN_KEY, run,
    run_dir,
};

/// The directory of this crate's own case files, the cases of the contract's release. A repository that takes
/// this crate as a dependency passes this path to [`run_dir`].
#[must_use]
pub fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}
