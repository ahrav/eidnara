//! What an `erase_decision` takes and what it leaves (issue #1622, unit U13; `docs/host-wire-protocol.md`, Section
//! 7.16): LC1, no file under the data root holds the text of an erased record in any revision once the erase answers
//! `done`, but for what the section puts outside the operation; LC2, another workspace's rows and answers stand byte for byte; LC3, the key answers `missing`, and a
//! repeated erase or write takes effect once. `evidence` holds what the three ends of evidence, an erase among them, leave
//! in a rebuilt search family, in a copy of the data home and in another workspace (issue #2025), and what an erase and
//! a project's delete do with the source message that an erased record cited (issue #2286). `pages` holds what a workspace
//! past one file is answered in pages (`kernel.project.export_page`, Section 7.25), and the hand-over of its files.
//! `order` holds what the daemon does with an order of an operator's import (`kernel.project.import`, Section 7.26).
//!
//! These are not the daemon's own lifecycle tests (`lifecycle_cli.rs`, `lifecycle_status_query.rs`). Two daemons
//! serve them: the fixture daemon in a process of its own, with a gateway process or the operator's command beside it,
//! and a handler in the test's process where a test needs the daemon's open Kernel store. One test runs the command
//! against a host of its own that answers as told. A needle is a piece of the stored text as its row holds it ahead of
//! the erase. In `files` and `projection` each scan that must find nothing stands behind one that found the needles;
//! in `evidence` each search of a family's or a seed's cells does, and each search of files stands beside a text or a
//! digest that the same search finds.
//!
//! `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test workspace_lifecycle`
//!
//! The real path of the temporary directory (`TMPDIR`) has to be as `portable_isolation.rs` states for its fixture, and no
//! directory on it may hold a `.git`: a test's directory without one is a project of its own only then.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

#[path = "workspace_lifecycle/archive.rs"]
mod archive;
#[path = "workspace_lifecycle/claims.rs"]
mod claims;
#[path = "workspace_lifecycle/command.rs"]
mod command;
#[path = "workspace_lifecycle/delete.rs"]
mod delete;
#[path = "workspace_lifecycle/evidence.rs"]
mod evidence;
#[path = "workspace_lifecycle/export.rs"]
mod export;
#[path = "workspace_lifecycle/files.rs"]
mod files;
#[path = "workspace_lifecycle/import.rs"]
mod import;
#[path = "workspace_lifecycle/isolation.rs"]
mod isolation;
#[path = "workspace_lifecycle/memory_log.rs"]
mod memory_log;
#[path = "workspace_lifecycle/order.rs"]
mod order;
#[path = "workspace_lifecycle/pages.rs"]
mod pages;
#[path = "workspace_lifecycle/projection.rs"]
mod projection;
#[path = "workspace_lifecycle/references.rs"]
mod references;
#[path = "workspace_lifecycle/roots.rs"]
mod roots;
#[path = "workspace_lifecycle/route.rs"]
mod route;
#[path = "workspace_lifecycle/scene.rs"]
mod scene;
#[path = "workspace_lifecycle/show.rs"]
mod show;
#[path = "workspace_lifecycle/workspaces.rs"]
mod workspaces;
