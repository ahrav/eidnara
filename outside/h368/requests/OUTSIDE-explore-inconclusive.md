OUTSIDE explore: a run that could not be made reads as a build that failed: 299 case failures under seven conditions, 292 of them no word on the build, and a prototype that says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h368 (explore, fields; O4.4), host x86_64 (`uname -m`), default branch at `e39478d2b`, branch `eid-outside/eid-1/outside-h368-fields`. The idea is the third verdict that other fields keep beside pass and fail: protocol conformance testing's `inconclusive` (ISO 9646: the preamble that brings the implementation into the test's starting state did not get there), POSIX 1003.3's and DejaGnu's `UNRESOLVED`, JUnit's `error` beside its `failure`, KernelCI's `ERROR` and `MISS` beside `FAIL`. Each keeps "the thing under test answered wrongly" apart from "the test could not be made". The suite's report has `pass`, `fail` and `not_served`.

**What I saw.** The bet's runs 2 and 3: the release's 49 case files on the pinned build of release 1 (`from_release`) and on a real build of the tip (the lane of `crates/daemon/tests/portable_build.rs`), with one condition of the run changed and the build, the case files and the host revision as they were. In every row the report's `contract_version`, `build` and `host_revision` equal those of the passing run (pinned: 37 pass, 12 not served; tip: 40 pass, 9 not served; each 10 of 10 runs alike).

| condition of the run | build | `passed` | pass | fail | the failures' words (count) | prototype: of the failures, listed `inconclusive` |
|---|---|---|---|---|---|---|
| working directory deleted | pinned | false | 0 | 49 | the provider failed: `start` ended with exit status: 1, "stopped", "native_payload_invalid" (49) | 49 |
| the same | tip | false | 0 | 49 | the same (49) | 49 |
| temporary directory of 89 bytes, so a data root over the product's bound | pinned | false | 0 | 49 | the provider failed: `start` ended with exit status: 1, "unavailable", "data_dir_too_long" (49) | 49 |
| the same | tip | false | 0 | 49 | the same (49) | 49 |
| descriptor limit 64 (`ulimit -n 64`) | pinned | false | 4 | 45 | the provider failed: the seeding mode failed: eidnara-host gateway: seeding refused with daemon_unreachable; nothing was written (41); expected Bound { … }, it is DaemonBusy (3); the provider failed: `stop` ended with exit status: 1, "running", "authentication_failed" (1) | 42 |
| the same | tip | false | 14 | 35 | seeding refused with daemon_unreachable (33); expected Bound { … }, it is DaemonUnreachable (2) | 33 |
| descriptor limit 96 | pinned | false | 28 | 11 | the provider failed: `start` ended with exit status: 1, "running", "startup_timeout" (10); the provider failed: the store did not leave store_starting (1) | 11 |
| the same | tip | false | 37 | 3 | seeding refused with daemon_unreachable (2); `stop` … "authentication_failed" (1) | 3 |
| descriptor limit 128 | pinned | false | 31 | 6 | seeding refused with daemon_unreachable (6) | 6 |
| temporary directory inside a checkout (`git init`), version 2's 72 files | tip | false | 40 | 1 | the provider failed: "<dir>" holds a .git entry, so "<dir>/…/cases/52/shop" is no directory without a repository: choose a root outside every checkout (1) | 1 |
| the whole run on one sixteenth of one CPU | tip | false | 38 | 2 | the Read answers unavailable, not Content (1); the Read answers unavailable, not Changed (1) | 0 |

299 failed cases in 11 reports. In 292 the provider could not open the store, apply a setup statement or restart the store; no answer of the build to a contract call was judged. In 7 the build did answer (a Bind refused as `daemon_busy` or `daemon_unreachable` under the descriptor limit; two Reads past their deadline). A reader of the 11 reports, a table of joint results by build, or `assert!(report.passed)` sees `passed: false` and failed cases under the build's name in all of them. The limits, with nothing else changed: the tip passes at 128 descriptors and the pinned build at 160; both pass at 192, 256 and 1,024 (run 2, `OUTSIDE-explore-result-table`).

Two conditions of the same kind end otherwise: a directory above the data root that is group-writable or owned by another uid (here `/tmp`, owned by uid 65534 inside the sandbox, so with `TMPDIR` unset), and a missing `xz`, `base32` or `sha256sum`, make the provider's constructor fail with clear words and give no report at all. So "the run could not be made" has two forms today: no report, or a report of up to 49 failures.

**Prototype** (`crates/portable-conformance/src/suite.rs` +60 −3, `lib.rs` +2 −2, one line in the one test that constructs a `Report`; commits `a6908e307` and `6192cbe66` on the branch). The report gains one member, `inconclusive`: each case whose failure came from the provider at the opening of its store (`step: null`) or at a setup step (a statement or a store state; a `ProviderError`, which alone opens a reason with its party), with the step and the words. `passed`, `cases` and every other member stand as they are, so nothing that reads a report today changes. Measured, tip against prototype, on the rows above: the last column. 292 of 299 failures are listed; the 7 that are answers of the build are not. Controls: on the unchanged run the prototype's verdicts and answers have the tip's digests on all three providers (`6c805bda…`/`ddc8c9d8…` pinned, `6b30068a…`/`8632591d…` tip, `d16bf12a…`/`cee77305…` scripted) and `inconclusive` is empty. The conformance crate's and the contract crate's tests: 590 pass with it; none turns for this member (the one that fails, in `release.rs`, turns for the seat's other prototype, `OUTSIDE-explore-build-names-the-launcher`).

A reader then has a rule: a failed report whose failures all stand under `inconclusive` says nothing of the build, and is run again where the run can be made; one failure outside the list is the build's.

**What the prototype leaves.** A Bind refused because the daemon is starved (the 3 and the 2 above) is an answer, and stays a failure. A deadline missed on a slow host stays a failure too (`OUTSIDE-explore-deadline-slack` has the measurement and what a report could say there). The suite still starts every case behind a first start that failed (49 starts; 442 s at the limit of 64 against 9 s), where TAP's `Bail out!` would stop at the first. A constructor that fails still gives no report; one form for both would be a report with no case and one reason.

**Beside it, seen and not followed.** Under the limits of 64, 96 and 128 the run's last `stop` failed in 4 of the 6 runs (`"running", "authentication_failed"` or `"shutdown_timeout"`), and the daemon stayed up behind the ended test. With the limit lifted in the caller, `eidnara-host stop` on those data roots still answered `{"ok":false,"state":"running","reason":"authentication_failed"}` (or `shutdown_timeout`) while `status` answered `"state":"running","reason":"healthy"`: the daemon keeps the limit it was started under. I ended the four daemons by SIGTERM. The seat h211 (a small box, 256 and 64 descriptors) is the nearest earlier bet; I did not read its findings.

**Commands.** `outside/h368/r2-vary.sh`, `r2b-more.sh`, `r3-starve.sh` (tip's suite) and `p2-prototype-conditions.sh` (prototype) on the branch; records under `outside/h368/records/` (`r2/`, `r2b/`, `r3/`, `p1/`, `p2/`).
