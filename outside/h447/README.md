# The records of the outside seat h447 (explore, fields; the source's statement O5.5)

The seat's branch is `eid-outside/eid-1/outside-h447-fields`. It opens no pull request, and nothing under this
directory is for a tree that a ticket lands. The requests as filed stand in `requests/`, the scripts that started the
runs in `scripts/`, and what the runs wrote in `records/`. Every run was made on one host (x86_64, 96 cores) on
31 December 2026, on a debug build of the branch.

## records/

- `kinds-<world>-<run>.jsonl` and `.log`: the sixteen kinds of history of seat h399's instrument with the fourth task,
  the one with the mark (`a_resumed_task_beside_a_clean_run_of_itself`); `plain` is the world in which the decision is
  the newest record when the task stops, `ahead` the one with `H447_AHEAD=1`. Run 1 was made before the first half
  saved a mark. Runs 2 and 3 are of the page that read the surface, run 4 of the page that walked the decisions to the
  mark, run 5 of the final page. `alike.jq` gives what a line says apart from its times and keys, `table1.jq` and
  `table1md.jq` make Table 1a, and `table1-rows-5.md` is its rows from run 5.
- `generated-<world>-<run>.jsonl` and `.log`: the 108 generated histories
  (`generated_histories_of_a_resumed_task_beside_a_clean_run`); run 3 is of the final page. `gen.jq` makes Table 1b,
  and `gen-plain-3.md` is its rows for the first world.
- `walk-<run>.log`: the typed walk's listing cells with the line of the task with the mark behind each cell's; run 3
  is of the final page. In run 1 each of the mark's lines is printed with its index and the list, a fault of the
  walk's printing that was taken out ahead of its commit.
- `name-<run>.jsonl` and `.log`: the correction that a name keeps for one person
  (`a_correction_kept_under_a_name_beside_the_project_s_decision`); run 2 is of the final page.
- `cost-<fill>-<run>.jsonl` and `.log`: the cost instrument
  (`the_mark_s_cost_by_project_size_and_by_records_since`). Run 1 is of the page that read the surface; run 2 is of
  the final page and makes Table 2 by `cost3.jq` and `cost4.jq`. The run of the page between them wrote the same file
  names; its rows stand in `cost-of-the-page-that-walked-to-the-mark.md`. `cost.jq` and `cost2.jq` are earlier forms
  of the table, and `cost-trial` a first run of five turns.
- `parts-<fill>.jsonl` and `.log`, `parts-4000-wait`: where the time of a Find of a mark goes
  (`the_parts_of_a_find_of_a_mark_by_project_size`), the last with a wait of 20 s and on the final page.
- `probe-4000.jsonl` and `.log`: the same instrument on the page that read the surface, with a temporary line in the
  gateway that printed the kinds of the rows of the mark's page (`H447-PROBE`); `probe-4000b` the same on the page that
  walks the decisions. The line is no part of the branch.

## scripts/

`run-kinds.sh`, `run-one.sh`, `run-walk.sh`, `run-cost.sh` and `run-chain.sh` started the runs; `run-checks.sh` ran
the local checks; `e2e-build.sh` made the builds that the walk's header names, and `e2e-build.log` is what it said.
Each names the seat's scratch directory and the checkout by their paths on that host.

## Added behind the result's first filing

- `records/walk-reworded-<run>.log`: the typed walk's four cells in which the person types the correction in none of
  the words of the task's query (`TYPED_WALK_CELLS=reworded`, started by `scripts/run-walk-reworded.sh`); two runs,
  alike in every line.
- `records/model-1.jsonl` and `.log`: the test that holds what a mark names to a model of its history
  (`a_mark_names_what_a_model_of_its_history_names`); `records/mutant-1.log` and `mutant-2.log` are that test and the
  two tests of the examples on two wrong implementations, each of which was taken out again;
  `records/portable-build-lane-at-the-model-test.log` is the whole lane at that head.
- `records/local-checks-at-12fe0296a5.log` and `doc-anchors-at-12fe0296a5.log`: the local checks at the head of the
  code ahead of those two additions.
- `records/kinds-<world>-6` and `generated-<world>-4`: one more run of each at the last head of the daemon's and the
  gateway's code, `37766446bb`, alike the runs before them line for line; `records/portable-build-lane-at-37766446bb.log`,
  `portable-gateway-lane-at-37766446bb.log` and `kernel-routes-read-tests-at-37766446bb.log` are the checks there.
- `records/neighbour-1.jsonl` and `.log`: a Find of a mark in a quiet project beside a loud one
  (`the_mark_s_cost_beside_a_loud_neighbour`).
