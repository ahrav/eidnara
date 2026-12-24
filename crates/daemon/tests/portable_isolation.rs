//! The owner's isolation test set against the build as it stands: two users, two overlapping teams, two
//! organizations, a shared project, a revoked membership, and two organizations with identical resource names,
//! project paths and session identifiers. One test a case, `case1_two_users` to `case6_identical_names`.
//!
//! Each test builds its case as far as a host can express it today: through the members of Bind (`workspace`,
//! `principal`, `host_session`, `directory` with `existing_project`) and through a data root of its own for a
//! daemon. A reader is an `eidnara-host gateway` process that is sent request lines, as a host sends them. A
//! writer is the gateway library's `seed`, bound as the writing principal and named as the commit's actor, or a
//! route at a project's root with the harness `opencode`, as a plugin's memory tool writes. Version 1 of the
//! contract defines no write, so these two are the writes a host has.
//!
//! A probe is one named row of its case's test. It asserts the answer the build gives today, so a changed answer
//! fails there, and it reports itself as `same`, where that answer is the one isolation requires or the contract
//! makes the matter the host's duty, or as registered. A registered probe has a row in
//! `portable_isolation/findings.tsv` with its verdict, its class, the unit that removes the row and today's answer.
//! The last step of each test holds the names that reported against the case's pinned list and against the case's
//! rows. A pull request that fixes an answer changes the probe's assertion, reports the probe `same` and removes
//! its row; a new probe takes its case's next free number, and no probe changes its name.
//!
//! Run, with one table a case and the counts line in the output:
//!
//! `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation
//! --success-output final`
//!
//! `the_registry_counts_its_rows_by_class` prints the registry's rows by class, one for each row whatever its
//! verdict, as one line:
//!
//! `isolation-counts unauthorized_disclosure=<n> prohibited_retention=<n> duplicate_effect=<n> none=<n>`
//!
//! Each data root gets the fixture daemon, or, with `PORTABLE_ISOLATION_DAEMON=build` in the environment, a
//! daemon that this crate's debug-profile `eidnara-host start` starts with a development payload, as the
//! conformance suite's real-build provider starts one. The switch serves Linux x64 gnu alone: on another Linux
//! `start` answers `unsupported_platform`, and off Linux a case fails before it starts a daemon. The answers are
//! the same for both daemons.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

#[path = "portable_isolation/case1.rs"]
mod case1;
#[path = "portable_isolation/case2.rs"]
mod case2;
#[path = "portable_isolation/case3.rs"]
mod case3;
#[path = "portable_isolation/case4.rs"]
mod case4;
#[path = "portable_isolation/case5.rs"]
mod case5;
#[path = "portable_isolation/case6.rs"]
mod case6;
#[path = "portable_isolation/harness.rs"]
mod harness;
