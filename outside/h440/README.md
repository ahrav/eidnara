# Seat h440 (outside, explore, fields): a write sent again, held to a model of its section

The rig and the records behind the requests `OUTSIDE-explore-bet`, `OUTSIDE-explore-erase-rule-no-case`,
`OUTSIDE-explore-rules-no-case-holds`, `OUTSIDE-explore-prototype-erase-cases`, `OUTSIDE-explore-text-that-reads-alike`,
`OUTSIDE-explore-spent-id-ahead-of-the-shape`, `OUTSIDE-explore-spent-id-under-another-handle`,
`OUTSIDE-explore-unavailable-then-again`, `OUTSIDE-explore-histories-as-cases`,
`OUTSIDE-explore-result-table` and
`OUTSIDE-explore-result`, for the source's statement O5.1 (explicit authorized memory writes and corrections work across
harnesses, and a retried write takes effect once). This directory is a seat's measurement and belongs to no tree that a
ticket lands.

Run on 31 December 2026 on x86_64 Linux (96 cores), release builds of the conformance crate's tests. The default branch
stood at `a90cd67be2`.

## The question

The contract's section "A write sent again" (`docs/portable-contract.md`) says what tells a `write` of `memory` that is
sent again, for as long as the store stands. The published case files and the suite's scripted provider are what a build,
and a second repository's provider, are measured by. Which sentences of the section does a published case hold a provider
to, and does the scripted provider keep each of them?

The method is other fields' own: a small model of the section's sentences, every history of a small alphabet run through
the provider and held to the model (the bounded search of a model checker), and wrong providers made from the sentences,
one sentence broken in each, run against the published cases (a specification's mutants).

## What stands here

- `crates/portable-conformance/tests/h440_write_again.rs`: the rig, nine tests.
  - `the_scripted_provider_against_the_model`: every history up to `H440_DEPTH` steps over the first `H440_WRITERS`
    of seven writers (bob in `a`, carol in `a`, bob in `b`, bob in `a` on a binding that lists no `write`, bob in `a`
    under another host session, and dora under two workspace names of one existing project), two `write_id`s, fourteen
    forms of a `write`, an operator's erase of either of two records, a delete of workspace `a`, a restart. Each history
    is weighed once, at its last step: the answer against the section, and a look at the store ahead of the step and
    behind it. Of two histories of a class the table keeps the shortest, so two runs write the same bytes.
  - `the_published_cases_by_rule`: the 134 published case files through the same shadow, which names the rule of the
    section that each of their 240 `write`s exercises, beside the rules that the histories reach and the rules that the
    seat's own case files exercise.
  - `the_wrong_providers_against_the_published_cases`: twenty wrong providers, each against the 134 cases and against
    the histories of `H440_MUTANT_DEPTH` steps.
  - `the_new_cases_against_the_wrong_providers`: the seat's case files on the scripted provider and on each wrong one.
  - `the_loader_takes_no_case_of_the_erase_rule`: what the loader says of three cases that send a write again behind
    an erase of its record.
  - `the_new_cases_give_the_same_results_through_a_program`: the seat's case files through `env` in a client's place,
    as the tree's own test runs version 2's.
  - `behind_an_erase_the_loader_takes_written_under_a_new_write_id_alone`: with the prototype, what the loader says of
    three writes behind an erase that expect `written`.
  - `the_histories_as_cases_through_the_loader`: every history of exactly `H440_CASE_DEPTH` steps over
    `H440_CASE_WRITERS` writers (four at most, since the loader takes four gateways bound at once) written as a case
    file with the model's answers as its expectations, loaded and run by the suite on the scripted provider.
  - `the_histories_as_cases_against_the_wrong_providers`: the same generated cases on each wrong provider.
- `cases/`: eight case files that the loader of the default branch takes as they stand.
- `cases-behind-an-erase/`: three that the loader takes with the prototype alone.
- `results/`: the records at the default branch's loader and scripted provider, as the first requests quote them
  (the rig of commit `cadfe13228` of this branch, sixteen wrong providers, four case files). `results/at-the-seats-end/`
  holds the same runs by the rig of this branch's head over that commit's `src/`: twenty wrong providers, the eight case
  files that the default branch's loader takes.
- `results-prototype/`: the records with the prototype, by the rig of this branch's head.

With `H440_LOSE=1` the histories hold one step more, a store that is lost until a restart, and the records of such a
run carry `-with-a-lost-store` in their names; with `H440_MUTANT=<name>` the run of the wrong providers takes those
whose name holds it alone.

Each test prints its table and, with `H440_OUT=<dir>`, writes it there:

```
H440_DEPTH=4 H440_WRITERS=3 H440_OUT=<dir> cargo test --release --locked -p portable-conformance --test h440_write_again the_scripted_provider_against_the_model -- --nocapture
H440_DEPTH=3 H440_OUT=<dir> cargo test --release --locked -p portable-conformance --test h440_write_again the_published_cases_by_rule -- --nocapture
H440_MUTANT_DEPTH=3 H440_OUT=<dir> cargo test --release --locked -p portable-conformance --test h440_write_again the_wrong_providers -- --nocapture
H440_OUT=<dir> cargo test --release --locked -p portable-conformance --test h440_write_again the_new_cases -- --nocapture
```

## The prototype

One commit in `crates/portable-conformance/` (`src/case.rs`, `src/scripted.rs`, and two tests of the tree that held the
loader's old refusals):

- the scripted provider keeps a receipt behind an operator's erase and delete and marks the erased key: a `put` or a
  `correct` that wrote it is refused with `write_id_reused` whatever is sent under its `write_id`, and a `retire` sent
  again is answered as it was;
- the loader lets an `erase` name a memory that a `write` put or moved, keeps the identity of a named `write` behind a
  delete, and holds a `write` under the `write_id` of an erased text to `write_id_reused`, sent `again` or with other
  members.

It does not change the real-build provider, whose `seed` holds the workspace of seeded records alone: to run the three
cases on a build, `BuildProvider` has to keep the workspace of a record that a `write` put.

## What the records leave open

The model is the seat's reading of the section and holds its rules on `memory` alone: no deadline, no
`record_protected`, no memory that is off, no `end`, no alias. The histories have at most four steps on one process, two
`write_id`s, two texts and two records to name; they say nothing of two writes at once. The wrong providers are wrappers
around the scripted provider and say nothing of any build. No build was run: the gateway of the default branch answers
every `write` `denied`, and the branch of #2079 is a ticket in work.
