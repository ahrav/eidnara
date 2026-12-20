//! The conformance suite of the portable contract: its provider interface and its case format.
//!
//! A case file states setup statements, Bind, Find and Read calls and the answers it expects, by case-local
//! names alone. [`load_cases`] reads the case files of a directory and refuses the whole set at the first file
//! with an unknown statement, an unknown field or word, or an expectation that no answer can meet. A
//! [`Provider`] stands for a store and the gateways a case starts over it: a scripted peer, a real build or a
//! test stub.

mod case;
mod provider;

use std::path::{Path, PathBuf};

pub use case::{
    BindCall, BindExpect, Case, CaseError, CloseCall, CorrectStatement, FindCall, FindExpect,
    KeyRef, Needed, PutStatement, ReadCall, ReadExpect, ReadWord, RetireStatement, Step,
    WorkspaceStatement, load_cases,
};
pub use provider::{
    MAX_ROOT_BYTES, Memory, Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored,
};

/// The directory of this crate's own case files, the cases of the contract's release. A repository that takes
/// this crate as a dependency reads its cases from this path.
///
/// The path is `fixtures/` of the crate's manifest directory, fixed when the crate is built; the directory may be
/// absent (`the_fixtures_path_is_the_crates_own_and_every_case_file_there_loads`).
#[must_use]
pub fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}
