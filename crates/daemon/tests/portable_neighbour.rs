//! The neighbour that should make no difference: a research prototype of the outside seat h275 (explore, fields). It
//! stands on the seat's own branch and is written for no landing.
//!
//! The relation is noninterference as security research states it (Goguen and Meseguer 1982): take the other tenant's
//! commands out of a run, and what this tenant is answered must not change. A seeded generator draws two short lives
//! whose principals, host sessions, memory names, texts, queries and keys come from one small pool, and lays them
//! between each other in one schedule. Each life is played alone on a data root of its own, then the whole schedule on
//! a third, and every answer a tenant was given is held equal in both plays. A difference is cut down to the shortest
//! schedule that still shows it, as a differential compiler test is reduced.
//!
//! What may differ, named ahead with the sentence of `docs/portable-contract.md` that allows it:
//!
//! - a Bind answer's `handle`: "A provider draws a handle's 256 bits from the operating system's random source,
//!   independent of Bind's inputs";
//! - an answer at a deadline (`unavailable`, or `partial` with the gap `deadline`): "One is time: how long the work
//!   takes, and so whether the deadline ends it, or a later line is shed for its wait, can depend on such records";
//! - a Bind's or a `reach`'s `daemon_busy` and `daemon_unreachable`: "The daemon admits a bounded number of connections
//!   for all of its clients"; the player sends such a Bind again, as the word's row allows, and counts it;
//! - the `state` and `cause` of `erase-record` and `delete-memory`, which Deployment defines over the whole data root:
//!   "the Kernel's write-ahead log is empty, and every search projection family file under the data root belongs to a
//!   family the daemon can tell was built from Kernel state at or after the erase commit", and of a delete "no live
//!   row, of this workspace or of another, cites what the daemon published from the records".
//!
//! Run the small fixed form, 3 schedules a kind:
//!
//! `cargo test -p daemon --all-features --locked --test portable_neighbour -- --nocapture`
//!
//! Run a campaign: `NEIGHBOUR_PAIRS=<n>` schedules a kind from `NEIGHBOUR_SEED=<s>` on `NEIGHBOUR_WORKERS=<w>`
//! threads, one JSON line a schedule into the file `NEIGHBOUR_OUT` names. `NEIGHBOUR_REPLAY=<file>` plays one
//! schedule that an earlier run wrote (the member `schedule` of a line, with its `kind`), and prints both transcripts.
//!
//! What else the environment turns:
//!
//! - `NEIGHBOUR_KINDS=<names with commas between>`: the kinds of `lives::Kind` to run, all five without it.
//! - `NEIGHBOUR_DAEMON=build`: each data root gets a daemon that this crate's `eidnara-host start` starts with a
//!   development payload, in place of the fixture daemon.
//! - `NEIGHBOUR_PLUGIN=1`: a life also holds the calls of a plugin's route (a typed message handed to capture, the
//!   capture work, the session's delete, a pass), for the kinds whose tenants have a root each. `NEIGHBOUR_SESSIONS=apart`
//!   then gives the two tenants' plugins session ids of their own, and `NEIGHBOUR_RESTARTS=none` leaves each restart out.
//!   `NEIGHBOUR_PROFILE=opencode` sends the plugin's calls under the OpenCode plugin's harness name and profile, in
//!   place of the Pi plugin's.
//! - `NEIGHBOUR_CONTROL=<n>`: every nth seed plays the first life alone a second time.
//! - `NEIGHBOUR_SHRINK=<checks>`: the most checks, of two plays each, that a difference is cut down in; 120 without it.
//! - `NEIGHBOUR_HEAVY=<count>`: the second tenant also writes a block of `count` records.
//! - `NEIGHBOUR_BESIDE=1`: the neighbour's life runs on a thread of its own at the same time as the first tenant's,
//!   over and over, in place of being laid between its operations; no life then holds a restart.
//! - `NEIGHBOUR_FLOOD=<queues>` and `NEIGHBOUR_GATE=<deletes>`: the two directed runs of `campaign::flood` and
//!   `campaign::gate`, which show the two bounds of the capture path that every project of a data root shares.
//! - `NEIGHBOUR_CLOCK=1`: a clock that moves a day. Each tenant's gateway is the gateway library inside the test, which
//!   takes a request's wall time from its caller; each tenant has a clock of its own, which starts at one fixed
//!   instant and moves a day on at three places of a schedule, and a third of the puts and corrections take a text
//!   that expires 12 or 36 hours in. No clock of the host and of a daemon moves. `NEIGHBOUR_CLOCK=shared` plants a
//!   fault in the player, one tenant's day moving the neighbour's clock, which the relation has to notice.
//! - `NEIGHBOUR_PLANT=1` and `NEIGHBOUR_GATEWAY_ID=1`: the directed runs of `campaign::plant` and
//!   `campaign::gateway_id`.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

#[path = "portable_neighbour/campaign.rs"]
mod campaign;
#[path = "portable_neighbour/lives.rs"]
mod lives;
#[path = "portable_neighbour/play.rs"]
mod play;
#[path = "portable_neighbour/site.rs"]
mod site;

/// The small fixed form, or the campaign that the environment names.
#[test]
fn the_neighbour_makes_no_difference() {
    let found = campaign::run();
    assert_eq!(
        found, 0,
        "{found} schedules differ; the lines above name them"
    );
}
