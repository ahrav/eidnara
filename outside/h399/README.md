# Outside seat h399 (explore, fields): a host's resumed task against a clean run of itself

The seat's bet of 31 December 2026, for the source's statement O5.5. A build system holds an incremental rebuild to
one rule: what it makes is what a clean build makes, and it keeps the rule by recording each question a step asked
with its answer (a directory's listing beside the files that the step read). The tree's example of a host's task,
`crates/portable-conformance/examples/resumed_task.rs`, saves the pair that it read and its query, and at its second
start it reads the pair again. This directory holds what the seat ran to see where that parts from a clean run, and
what a prototype that also keeps the listing buys and costs.

## What stands on the branch

- `crates/portable-conformance/examples/resumed_task.rs`: the prototype, option `--listing`. Without the option the
  task is as the default branch has it.
- `crates/daemon/tests/portable_build/clean_run.rs`: the instruments, each run by name, and one test of the
  prototype on a real build. `crates/daemon/tests/portable_build/resumed.rs` holds two more tests of it behind a
  scripted gateway.
- `packages/e2e-tests/scripts/typed-walk.ts`: `TYPED_WALK_CELLS=listing` runs twelve cells of the seat's in the place of
  the walk's ten.

## How to run it

From the repository's root, with the builds that the header of `packages/e2e-tests/scripts/typed-walk.ts` names:

    cargo test -p daemon --test portable_build --locked <name> -- --ignored --nocapture

with `<name>` one of `a_resumed_task_beside_a_clean_run_of_itself` (Table A),
`generated_histories_of_a_resumed_task_beside_a_clean_run` (Table B),
`the_listing_on_the_repository_s_paraphrase_set` (Tables D and, with `H399_KEYWORDS=1`, D2),
`the_listing_s_cost_in_a_project_of_many_records` (Table E, with `H399_FILL` and `H399_TURNS`) and
`a_correction_kept_under_a_name_beside_the_project_s_decision` (table 4). Each prints one JSON
line a history behind `H399 ` and, with `H399_RECORDS` set, writes the lines to that file. And:

    cd packages/e2e-tests
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<a directory of 41 bytes at most> TYPED_WALK_CELLS=listing bun scripts/typed-walk.ts

## What stands here

- `requests/`: the seat's requests as filed, with the lead's answers: the bet, the findings, the tables in five parts
  and the result.
- `records/*-records.jsonl` and `records/*-run.log`: the lines and the whole output of each run. `tip` is the first
  run, on the default branch's own example; `proto1` to `proto3`, `final-kinds` and `head-kinds` are Table A again
  at later commits; `generated1` to `generated3` and `final-generated` are Table B; `paraphrase1`, `paraphrase2`,
  `final-paraphrase` and `keywords1` are Tables D and D2; `cost1000`, `cost10000`, `final-cost1000` and
  `final-cost1000-again` are Table E; `name1` is table 4, a correction kept under a name;
  `release-cost1000-run.log` is the release profile's refusal of the lane, and `local-checks-at-8273296e18.log` the
  local checks at that commit.
- `records/typed-walk-control.log`: the tree's own walk at the default branch's tip. `records/typed-walk-listing-1.log`
  to `-7.log` and `-final.log`: the seat's cells, at the commits that the requests name.
- `records/*.jq`: what makes the tables of the records. `summary3.jq` and `table1.jq` make Table A,
  `summary-generated.jq` Table B, `rules.jq` Table C (`--arg group kind` for Table A's histories, `--arg group class`
  for Table B's), and `switch.jq` the fourth rule of the result, by arithmetic over the same records, which table 5
  corrects. `records/scripts/` holds the shell scripts that started the runs, with the seat's scratch directory in them.

Every figure is from this host (x86_64, 96 cores), on the debug profile.
