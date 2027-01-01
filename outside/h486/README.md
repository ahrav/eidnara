# Outside seat h486 (explore, fields), campaign eid-1: the lines of a fold that speak for the user

For the source's statement O5.3: an applied edit is confirmed before history advances, and a user instruction stays
distinct from untrusted tool output. 31 December 2026, 23:37 UTC, to 1 January 2027; x86_64 Linux, 96 cores, Rust
1.98.1. System read at `origin/main` `103c6626f2`.

No part of a tree that lands. The branch holds the seat's cases (`e65090c81c`, where they fail) and a prototype in
three steps (`4eb3e61061`, `65f87af649`, `45beac2d1e`, where they pass; the head behind them adds the seventh case
and these records). No model ran: every summarizer answer is
scripted through the production chunk builder, validator, renderer and handler, as the cases of
`crates/daemon/src/history_open_items_tests.rs` script theirs.

## The bet

A fold writes three lines that speak for the user: `Constraint (key): …` (a limit the user set), `Decided (key): …`
(the user's answer to the agent's question) and `Lifted (key): …` (a limit the user lifted). The tip guards one
effect of one of them: a `Lifted` line retires a constraint only on a stored claim that cites words the user wrote
(`FrozenAlias::user_text`). The seat read the rest of them as a kernel reads integrity and as a compiler reads an
optimizer's output: what evidence does each line stand on, and what is the agent told where the evidence fails.

## What stands where

- `crates/daemon/src/outside_h486_constraint_set_tests.rs`: the seven cases. Three lay one sentence into sixteen
  places a fold can read it from (a typed sentence as the control, a tool's result, the assistant's own text, and
  thirteen texts under the user's role that the daemon holds to be typed by nobody) and count the tiers that serve
  the line in its form. Two run folds through the production handler and read the request behind them. One states
  the limit of the evidence. One closes the door over a small grammar: 1,134 answers that hold one line of a form
  that speaks for the user, in each indentation, bullet, line ending and placement in the tiers, beside each kind
  of claim, with an oracle of its own (216 keep their form, 918 are lowered; the tip's product code fails 1,836
  tier readings of it, and a planted validator that lowers no `Decided` line fails 612). Each table prints before
  its case asserts, and is written to the file that a variable
  names (`H486_TABLE`, `H486_SERVED`, `H486_DECIDED`, `H486_LIFTED`, `H486_LIFT_REQUEST`).
- `crates/daemon/src/history_open_items.rs`, `history_summarizer_citations.rs`, `history_summarizer_validate.rs`,
  `crates/daemon/testdata/history_summarizer-system-prompt.txt`: the prototype. The validator keeps the form of a
  line that speaks for the user where a claim proves it, and stores every other one as `Unconfirmed constraint`,
  `Unconfirmed decision` or `Unconfirmed lift (key): …`; the claim of a refused lift is dropped.
- `crates/daemon/tests/outside_h486_process.rs`: the first finding through a daemon process. It starts the
  direct-host fixture's daemon on a data root of its own with a model child of its own (a shell script behind
  `EIDNARA_FIXTURE_SUMMARIZER_COMMAND`, which writes the constraint line and a claim that cites the sentence where
  the transcript shows it), drives a Pi session through `transform` passes over the wire until it is folded, and
  reads the lines of the last answer that name the key (`records/process-tip.txt`, `records/process-proto.txt`).
- `outside/h486/records/`: the tables of the tip and of the prototype (`matrix-*`, `served-*`, `decided-*`,
  `lifted-*`, `lift-request-*`), the times of one validation (`timing-*`), and the names of the cases that failed
  in each whole run of the crate (`failed-*`).
- `outside/h486/timing_harness.rs`: the timing harness. It is appended to the cases' file for a run and stands in
  no commit of the product's tree.
- `outside/h486/lift-alone.patch`: the lift's part of the prototype alone, against the tip (`git apply` onto
  `origin/main` at `479679e536` or `103c6626f2`): a refused lift's line is stored as `Unconfirmed lift (key): …`
  and its claim is dropped; a constraint and a decision are as at the tip. +54 -1 production lines in three files,
  and the expectations of `history_open_items_tests.rs` that read a refused lift (+29 -16). With it the 52 cases
  of that file pass, and of the seat's cases the two on the lift and the limit case; the four on the two other
  lines fail, as at the tip (`records/lift-alone-*.txt`, `records/process-lift-alone.txt`).
- `outside/h486/requests/`: the requests as the seat left them.

## To run

```
export PATH=/opt/node/line-24/bin:$PATH
# the prototype
git checkout origin/eid-outside/eid-1/outside-h486-fields
H486_TABLE=matrix.txt H486_SERVED=served.txt H486_DECIDED=decided.txt H486_LIFTED=lifted.txt \
  H486_LIFT_REQUEST=lift-request.txt cargo test -p daemon --lib --locked outside_h486      # 7 passed
# the tip's product code under the same cases
git checkout e65090c81c -- crates/daemon/src/history_open_items.rs crates/daemon/src/history_summarizer_citations.rs \
  crates/daemon/src/history_summarizer_validate.rs crates/daemon/src/history_open_items_tests.rs \
  crates/daemon/testdata/history_summarizer-system-prompt.txt
cargo test -p daemon --lib --locked outside_h486                                          # 1 passed; 6 failed
git checkout HEAD -- crates/daemon
# through a daemon process (13 seconds behind the build; 1 passed at the head, 0 passed; 1 failed on the tip's code)
H486_PROCESS=process.txt cargo test -p daemon --test outside_h486_process --features direct-host-fixture --locked -- --nocapture
# the time of one validation
cat outside/h486/timing_harness.rs >> crates/daemon/src/outside_h486_constraint_set_tests.rs
cargo test -p daemon --lib --locked h486_timing -- --ignored --nocapture --test-threads=1
git checkout -- crates/daemon/src/outside_h486_constraint_set_tests.rs
```

A first build of the crate's cases takes about five minutes on this host, a rebuild one to three; the six cases run
in under a second, the crate's 5,228 lib cases in about 135 seconds.

## What the tables say, in counts

| Line | tip: cells of 31 that serve it as the user's | prototype |
| --- | --- | --- |
| `Constraint` | 31 (29 of them for a sentence nobody typed) | 1, the typed sentence with its claim |
| `Decided`, and the agent's question settled by it | 31 (29) | 1 |
| `Lifted` in its form | 31 (the constraint stands in 30 of them: the daemon refused the lift and tells it) | 1 |

The request behind a lift that a tool's output made holds, at the tip, the three lines of the request behind the
user's own lift, one byte apart (`records/lift-request-tip.txt`).
