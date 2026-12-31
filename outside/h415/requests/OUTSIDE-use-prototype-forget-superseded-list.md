OUTSIDE use: a prototype for the older to-do list behind a fold: the daemon forgets the list that a withheld call superseded

## What I need

Nothing. This is an outside seat's finding for the lead: the prototype that belongs to `OUTSIDE-use-older-todo-list-behind-a-fold.md`.

## What I have

Seat h415 (use, usability; host x86_64; for the source's statement O3.3). Branch `eid-outside/eid-1/outside-h415-usability`, cut from origin/main `3081c94d76`, no pull request. Two commits of code:

- `c48de27caa` "Hold the pass behind a fold to no pair of a list that a withheld call superseded": the test `no_pass_behind_a_fold_shows_a_list_that_a_withheld_call_superseded` in `crates/daemon/src/transient_answer_tests.rs`, 45 lines, and nothing else. It fails on `3081c94d76` in the listed arm: the served window is `<session-history>\n## 1-5 · C1\na segment\n</session-history>` and then `"callID":"synthetic_todo_37ffa908ec7b1102"` with `"content":"the older list"` ("test result: FAILED. 0 passed; 1 failed", `~/research/outside/h415/run/proto-test-tip.keep.log`). Its unlisted arm passes there, which is its control.
- `3588087e84` "Prototype: forget the list that a withheld to-do call superseded": 11 lines in `apply_once` of `crates/daemon/src/transform.rs`, ahead of the branch that places or keeps the synthetic pair. A pass whose newest to-do call behind the last fold is withheld sets `last_todo_state`, `last_todo_state_hash`, `last_todo_state_owner_message_id` and `last_todo_state_place` to none. The test of #2073 held the list to stay (`meta.last_todo_state.is_some()`); its two lines now hold it to be gone, and one sentence of its comment says so. Nothing of the wire, of a document or of a plugin changes.

**What was run on the prototype** (this host, each once):

| Check | Result |
|---|---|
| the new test and its neighbours: `cargo test -p daemon --lib --locked -- transient todo injection synthetic` | "test result: ok. 131 passed; 0 failed" (`run/proto-test-fix2.log`); with the fix and the older test's lines unchanged: 130 passed, 1 failed, the older test at its `(true, true, None)` against `(true, false, None)` (`run/proto-test-fix1.log`) |
| the daemon's whole library suite as CI runs it: `cargo nextest run --profile ci -p daemon --lib --locked` | "5042 tests run: 5042 passed (3 slow), 19 skipped" in 106 s (`run/proto-nextest-daemon-lib.log`) |
| `cargo fmt --check`; `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings`; `scripts/forbid-comment-markers.sh` | clean, clean ("Finished `dev` profile … in 2m 43s"), clean |
| a real Pi 1.10.0 on the prototype's build, installed by the README's update steps (payload manifest `3c054dda…` against the tip's `508a6170…`): the case of the finding with `["bash"]` listed (`ypd`) | behind `/eidnara-wrapup` and behind the new start the request holds 0 synthetic pairs and the first plan's word 2 times (the summary's own lines), where the tip had the pair and 6; `/todos` shows the person the second plan as before |
| the same build with no list (`ypu`), the control | the pair `synthetic_todo_ec2be3273ff25785` with the second plan, as on the tip |
| a real OpenCode 1.19.6 on the prototype's build with `["bash"]` listed (`xpd`) | as on the tip: no pair, the counts 2, 1 and 0 |

One thing ran red and is not the prototype's: `cargo test -p daemon --lib` in one process failed 17 tests of other modules (`blocking_unit_tests::host_tests::…`, `request_budget_host_tests::…`, `kernel_routes::chain::…`; `run/proto-cargo-test-failed.txt`), each of which passes under nextest, which gives a test a process of its own, as the workflow's comment says such tests need.

**What it leaves open.** (1) Behind the fold the agent has no list where the person's screen shows one; the prototype takes the wrong list away and gives no right one. That needs the ruling named in the finding. (2) A turn with the withheld call that the person takes back: where a fold has already covered the older list's call, the agent no longer gets the older list back (before, the stored list would have served). Where that call still stands behind the last fold, the next pass that renders anew reads it again. No test of mine holds either case. (3) Not run: the workspace's other crates' tests, the TypeScript suites, the e2e suite, the evaluators. I ran no panel and opened no pull request.

**The records.** `~/research/outside/h415/run/proto-*.log`, `ypd.*`, `ypu.*`, `xpd.*`, `payload-manifest.tip.sha256`, `payload-manifest.proto.sha256`; on the branch under `outside/h415/`.
