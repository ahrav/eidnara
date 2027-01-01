//! The owner's isolation test set against the build as it stands: two users, two overlapping teams, two
//! organizations, a shared project, a revoked membership, and two organizations with identical resource names,
//! project paths and session identifiers. One test a case, `case1_two_users` to `case6_identical_names`.
//!
//! Each test builds its case as far as a host can express it today: through the members of Bind (`workspace`,
//! `principal`, `host_session`, `directory` with and without `existing_project`), through a data root of its own for a
//! daemon and, in 1.8 to 1.25, 1.28, 6.11 to 6.21, 6.26 to 6.32, 6.40 to 6.42 and 6.48, through the sessions of a plugin's
//! route. A reader is an `eidnara-host gateway` process that is sent request lines, as a host sends them. Probes 1.8 to 1.18,
//! 1.23 to 1.25, 1.28, 5.6, 6.4, 6.8, 6.11 to 6.21, 6.26 to 6.37, 6.39, 6.40, 6.42 and 6.57 read through a route of the test's own
//! daemon client, as a plugin reads, and 5.17 through one of a client in a process of its own. Probes 1.19 to 1.22 read no
//! message through
//! their routes, but the answers to their own calls. Probes 5.10, 5.11 and 5.13 to 5.15 read through the contract crate's
//! client over the gateway library, which serves in the test's process on the site's daemon, a real build's with
//! `PORTABLE_ISOLATION_DAEMON=build`. Probes 1.4, 1.7, 1.9, 1.12, 1.14, 1.19 to 1.25, 1.28,
//! 5.3, 5.6, 5.7, 5.8, 5.9, 5.12, 5.14, 5.17, 6.2, 6.3, 6.4, 6.8, 6.11 to 6.21, 6.26 to 6.29, 6.33 to 6.36, 6.39 to
//! 6.42, 6.48, 6.54 and 6.57 also look into a store or the files under the data root, which no host is given. A writer is the gateway
//! library's `seed_as`, bound as the writing principal, named as the note's author and the commit's actor, for a note to
//! the workspace or for one of its own, a route with the harness
//! `opencode` at a project's root, in 2.5, 3.5, 4.8, 5.8 and 6.5 at an unmapped workspace's and in 6.4 and 6.57 at absent
//! paths, as a plugin's memory tool writes, a route that captures what its user typed, as a plugin does, with the
//! harness `pi` in 1.8, 1.10, 1.11, 1.13 and 1.15 to 1.18, and with `opencode` in 1.22, or, in 1.26, a gateway process
//! whose binding of version 2 hands in what its user typed. No probe sends a `write` of the contract, so these are the
//! ways a host writes a memory here. The plugin's routes of 1.12, 1.14, 1.19 to 1.22,
//! 1.24, 1.25, 1.28, 6.11 to 6.21, 6.26 to 6.32 and 6.42 also write, import and delete the state of sessions, and those of
//! 1.23 and 6.26 to 6.29 hand in typed messages, which wait in capture's queue and become no memory here. Those of 6.40, 6.41
//! and 6.48 write notes through the note tool and send authority methods. Those of 6.33 and 6.35 to 6.39 ingest bytes as
//! evidence, and that of 6.34 retires and erases a memory of 6.33.
//!
//! A probe is one named row of its case's test. It asserts the answer the build gives today, so a changed answer
//! fails there, and it reports itself as `same` or as registered. It is `same` where isolation requires that answer,
//! or where issue #1622 rules that a sentence of the contract settles it: the sentence leaves the matter to the host,
//! or says that a deployment gets that answer or what every build answers. An answer that a unit of #1622 changes stays
//! registered, also where the contract describes it. A probe that is `same` by such a ruling cites its sentence from
//! `portable_isolation/cited.rs`: its report fails without that sentence, and the module's tests fail once the
//! document no longer holds it. Its verdict reads `ruled` in the table and in the case's record. A registered probe has
//! a row in `portable_isolation/findings.tsv` with its verdict, its class, the unit, ticket or issue that removes the
//! row and today's answer, and names the class that its own assertions show: a row of another class fails it. On a
//! real build's daemon alone, probes 1.8, 1.9, 1.10, 1.11, 1.13 and 1.19 to 1.22 report instead that they did not run
//! there, with the reason.
//!
//! The last step of each test holds the names that reported against the case's pinned list, its rows and its entries in
//! the table of rulings, and a test that drops its table without that step fails. A pull request that fixes an answer
//! changes the probe's assertion, reports the probe `same` and removes its row, and one that lands a ruling keeps the
//! assertion, cites the sentence, enters the two in `cited::RULINGS` with the word for whom the answer reaches, reports
//! the probe `same` and removes its row; a new probe takes its case's next free number, and no probe changes its name.
//! Either way, where a real build's daemon does not run the probe, its flag in `NOT_RUN_ON_A_BUILD` and the test of that
//! list turn with the row.
//!
//! Run, with one table a case and the counts line in the output, beside the tables that the harness's own tests print
//! for a case 0 that the registry does not have and a case 4 built by hand, and the failure reports that they provoke:
//!
//! `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation
//! --success-output final`
//!
//! With `PORTABLE_ISOLATION_RECORD` in the environment, a directory that stands, each case test writes one file there
//! behind the check of its names: what each probe reported, by case and daemon, for the evaluator's report of a run. A
//! file of the same case and daemon that stands there fails the test.
//!
//! Each directory on the real path of the temporary directory (`TMPDIR`) has to belong to this user or to root, and
//! to be closed to other writers or sticky: the daemon refuses a data root under any other. The data roots made below
//! it have to stay short on Linux, at most 82 bytes for the fixture daemon and 84 for a real build's.
//!
//! `the_registry_counts_its_rows_by_class` prints the registry's rows by class, one for each row whatever its
//! verdict, and behind them the number of ruled probes, which have no row, as one line. A second line names the ruled
//! probes in which a party outside the case is served a text (`served`) or can tell that a record exists (`told`), and,
//! where the table of rulings holds one, those of a text that stays where the contract says so (`stays`):
//!
//! `isolation-counts unauthorized_disclosure=<n> prohibited_retention=<n> duplicate_effect=<n> none=<n> ruled=<n>`
//! `isolation-ruled served=<names> told=<names>`
//!
//! The lines count rows and rulings and no run: they read the same on either daemon, also with the row of a probe that
//! did not run.
//!
//! Eleven probes are siblings of a ruled probe, by the table of `portable_isolation/deployed.rs`. Each asks its probe's
//! request again in the deployment that the contract asks of the host: a data root and a daemon for each organization,
//! a host that asks its own list of members or of revocations ahead of each Bind, the contract crate's client, or a
//! second system user. It reports what the party outside the case got, word for word. Nothing is `same`; anything else
//! stands in its row and fails the case. 5.15 holds its host to the sentence of `d07b9e6eba`, that a host takes nothing
//! from an answer once it begins to end its gateway, and its row counts what the gateway answered beside what reached
//! the party outside. 2.6 and 6.55 to 6.57 ask what 2.5, 6.5, 6.6 and 6.8 asked in the set's first form
//! (`25d2e7d73a`), ahead of `652d5e42cb`: the statement in the Binds of 2.5, 6.5, 6.6 and 6.8, and 6.8's route of a
//! plugin at a root that the daemon does not see. 5.17 needs `PORTABLE_ISOLATION_OTHER_USER`, the name of a second
//! system user that this one reaches by `sudo -n -u` and that can run this test program. Without the variable it looks
//! at the mode of the directory that the daemon makes itself and no further: its row, the case's line and the case's
//! record say that it did not run, and the case passes. With it, a reader that does not run as that user, or does not
//! come as far as that directory, fails the case. Behind its table a case prints how many of its siblings ran in this
//! run and how many of those gave the party outside nothing, with the names:
//!
//! `isolation-deployed case=<n> ran=<n> nothing=<n> names=<names> served=<names> not_run=<names>`
//!
//! Each data root gets the fixture daemon, or, with `PORTABLE_ISOLATION_DAEMON=build` in the environment, a
//! daemon that this crate's debug-profile `eidnara-host start` starts with a development payload, as the
//! conformance suite's real-build provider starts one. The switch serves Linux x64 gnu alone: on another Linux
//! `start` answers `unsupported_platform`, and off Linux a case fails before it starts a daemon. Both daemons print
//! the same rows but for 1.8, 1.9, 1.10, 1.11, 1.13 and 1.19 to 1.22, which do not run on a real build's daemon: it
//! gets no user configuration here, capture issues a plugin's route no lease until one names a model, and no message is captured as a
//! source until one turns source capture on; but for 1.15 to 1.18, which leave out a plugin's sessions there for want of
//! that lease; and but for 6.20, whose cell `answered
//! today` says there that the wrap-up and the drop do not act. Outside case 1, ten probes
//! differ. With no model a real
//! build's daemon folds no session: behind the switch the first's session of 6.13 holds no history segment and the
//! second's pass leaves out the last message, as in its control 6.14, and in the control 6.20 the
//! daemon fails the wrap-up, answers `bad_request` to the drop of a message with no number, and changes no row for
//! either; and in 6.32 it serves the imported segment and no to-do list. For the want of a model 1.23, 6.26 and 6.27
//! look there at the queue's rows and ask for no capture work. A real build's daemon also publishes source
//! descriptors of the memories it serves, with copies of their text,
//! which the fixture daemon does
//! not, and serves a plugin's route the descriptors. So behind the switch alone 5.6 waits for them and expects its own
//! note's and no other team's, and 5.8 and 5.12 see the notes' copies ahead of the erase and repeat the erase until it is
//! `done`, and 6.39 lets the page keep the descriptor of the memory that is hidden; a run on the
//! fixture daemon shows nothing of the descriptors and copies of memories.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

#[path = "portable_isolation/captured.rs"]
mod captured;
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
#[path = "portable_isolation/cited.rs"]
mod cited;
#[path = "portable_isolation/deployed.rs"]
mod deployed;
#[path = "portable_isolation/harness.rs"]
mod harness;
#[path = "portable_isolation/scan.rs"]
mod scan;
