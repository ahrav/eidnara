# Outside seat h371 (explore, system): the repeat of a listed tool's result

A measurement and a prototype of an outside seat of campaign eid-1, for the source's statement O3.3, on the default
branch at `e39478d2bd` (30 December 2026, host x86_64). No gate and no lane runs anything here, and nothing here
lands with a ticket. The seat opened no pull request.

## What stands where

- `crates/daemon/src/transient_repeat_tests.rs`: the scripted turn in Pi's rows and in OpenCode's, the search, and
  the measurements. `the_roads_of_a_repeat_are_measured` writes the table of the roads to the file that `H371_OUT`
  names, under the label of `H371_LABEL`. `the_reach_and_the_cost_of_the_rule_are_measured`, `the_whole_pass_is_timed` and
  `the_time_of_the_rule_is_measured` read the list of files that `H371_CORPUS` names (and the prose of `H371_PROSE`)
  and do nothing without it. `what_counts_as_a_repeat` and
  `a_later_pass_knows_what_the_model_said_and_not_what_a_tool_printed` hold the rule's reach and its later passes.
- `crates/daemon/src/transient.rs`: `REPEATS` names the form of a pass. `withhold_repeats` is the form by blocks,
  which the head uses in one round; `TransientAnswers::cut_repeats` is the form by lines, which serves the model
  its mark and is no form to ship.
- `records/`: what the runs wrote.
  - `roads.tip.txt`: the default branch's build with the test file alone (commit `4b28335dc0`).
  - `roads.blocks-with-rounds.a5795770c3.txt`: the first form.
  - `roads.lines.txt`: the head's code built with `REPEATS = CutLines`.
  - `roads.blocks.txt`: the head.
  - `reach.txt`, `time.debug.txt`, `repeat.txt`: the head's binary. `time.release.txt`: the same test on a release
    build. `time.debug.auto-kind.txt`: the search built with the library's own choice of machine, which is not on
    the branch. `pass.txt`: a whole pass with the head's rule and with none, in a debug and in a release build.
    `corpus.txt`: the 237 files of the reach, by
    their paths in the repository; the times read the list of all 2,130 files that the same filter gives.
- `requests/`: the seat's requests as they stood at its end.

## A run again

From the repository's root:

    cargo test -p daemon --lib --locked --no-run
    H371_LABEL=blocks H371_OUT=/tmp/roads.txt cargo test -p daemon --lib --locked -- \
      transient_repeat_tests::the_roads_of_a_repeat_are_measured --exact --nocapture

The corpus of the reach: the tracked `.rs`, `.ts`, `.md`, `.json`, `.toml` and `.sh` files of 1,000 to 100,000
bytes outside `docs/evaluator.md`, `docs/properties/`, fixtures, goldens, lock files and the test file itself,
sorted, every ninth of them.
