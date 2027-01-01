OUTSIDE use: row 1312's second way, built: a program that has ended fails its step at its end; it met a race with an existing test, and the prototype holds it with a wait of one second

## What I need

Nothing. This is an outside seat's note for the lead, behind the ruling of 17:36 UTC on `OUTSIDE-use-a-program-that-ends-at-once` ("I take your second way, since the form holds the program's process and can see that it ended").

## What I have

Seat h569 (use, usability; O1.6), host x86_64, 1 January 2027, 17:58 to 18:18 UTC. Branch `eid-outside/eid-1/outside-h569-usability`, commit `6af032028b44cf4451fb95e85053c2427d44a1e0`, on the tip `6925c2742b` with the seat's earlier commits below it. It touches `crates/portable-conformance/src/through_program.rs` (`Running::started`, two constants, one sentence of the page's limits) and `crates/portable-conformance/tests/through_program.rs` (one test changed, one added): 89 lines in, 17 out. No pull request; a prototype for whoever takes the row.

**What it does.** While the form waits for the relay to open, it looks at the program every 10 ms (`Child::try_wait`). Where the program has ended on its own, the step fails with its status:

```
the program failed: the client's program ended on its own with exit status: 1 before it started its gateway command
```

The wording follows the form's own text at a close ("the client's program ended on its own with …"). A program that lives and starts no command fails at the start wait with the text it had.

**What it buys.** The README's block with `bun run /nonexistent/filter.ts`, version 1's 51 files, the pinned build, once each: 514 s before (51 cases, `… did not start its gateway command within 10s`), 55 s with the prototype (51 cases, the text above), by the example `run_cases` built against the changed crate.

**The race that the second way meets.** My first form of it failed the step as soon as the program had ended and one more look found no word from the far end. An existing test then changed its text in some runs: `a_program_that_ends_with_no_answer_fails_its_step_at_its_end`, whose program starts its relay, reads the line and ends (`sh "$@" < /dev/null > /dev/null & IFS= read -r line; wait; exit 0`), and which holds the step to `the client's program wrote no answer line`. The relay had opened, since both ends of each pipe open together; but the far end's word of it reaches the form a thread's turn later, and the program can have ended by then. Counted here:

| the form | runs of the whole test file (55 tests, 23 s each) | that test alone, 40 times, and 24 at a time 5 times |
| --- | --- | --- |
| no wait behind the program's end | 2 of 7 fail that test, with the new text | 160 of 160 pass |
| a wait of at most 1 s for the far end's word behind the program's end (the commit) | 16 of 16 pass | 160 of 160 pass |

So the prototype gives the far end one second behind a program's end (`START_SETTLE`), and a program that has ended costs a case one second and not ten. The second is a guess that held in 16 runs of the file on an idle host of 96 cores; it is the number to weigh. A form with no guess would have the far end's word go out ahead of the point at which the relay can end, which changes the relay and is larger than this.

**The tests.**

- `a_helper_of_a_program_that_exited_ends_with_its_group_at_the_failed_step` held the old reason by `failed_at_the_bound` (`within 900ms`). It now holds the step to `Fail { step: Some(1), reason: "…ended on its own with exit status: 0 before it started its gateway command" }`, and keeps its other duties as they were: under 2.5 s, nothing left in the caller's directory, the helper gone with its group.
- New: `a_program_that_ends_before_its_gateway_command_fails_its_step_at_its_end`: a program that reads its line and leaves with status 3, under a start wait of 8 s, fails step 1 with that reason and status within 4 s. The form as it stands on `6925c2742b` fails it (it waits the 8 s and names the bound).

**Checks run on the commit, in the clone:** `cargo fmt --check -p portable-conformance` 0; `cargo clippy --locked -p portable-conformance --all-targets --all-features -- -D warnings` 0; `cargo test --locked -p portable-conformance`: every target passes (`through_program` 55, `suite` 56, `through_client` 40, `version_2` 40, `scripted` 37, `run_cases` 3, `release` 5 and the rest); `cargo test --locked -p daemon --test portable_build` for the two tests that put a program between (`one_build_has_one_program_at_the_interface_and_behind_a_program_on_either_side`, `version_2s_cases_give_the_same_results_through_a_program_on_a_real_build`): 2 passed, 110.9 s; `scripts/forbid-comment-markers.sh` 0; `bun scripts/check-doc-anchors.ts HEAD^1` "no citation fails". GitHub runs no check on the branch.

**Limits.** One host, idle but for these runs. The race's rate (2 of 7) is from seven runs and says only that it happens. I did not run the daemon crate's other 75 tests of `portable_build`, nor any other crate's, against the change; no other crate names `ThroughProgram` (`rg`: the conformance crate and `crates/daemon/tests/portable_build.rs` alone). The buffered output's cost (120 s a case, request `OUTSIDE-use-a-buffered-output-and-a-late-end`) is not touched by this: a program that lives and writes nothing still waits `bind_wait`.
