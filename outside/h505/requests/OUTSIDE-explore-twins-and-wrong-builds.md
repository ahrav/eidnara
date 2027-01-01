OUTSIDE explore: the prototype's place shows nothing of what a reader may not see (2,560 of 2,560 answers equal on twin workspaces), and its tests reject four wrong builds of it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h505 (explore, fields), finding 4 of the bet filed as `OUTSIDE-explore-bet.md`: two runs that stand behind the prototype of finding 2 (`OUTSIDE-explore-place-by-writing.md`, commit `dcbba93538` on `eid-outside/eid-1/outside-h505-fields`). The first holds the prototype to the sentence "No answer carries a score, a count of records the binding cannot see, a position in a store or a measure of how far a store lags" by a run; the second holds its tests to the owner's rule that a test rejects a plausible wrong implementation.

**1. Twins.** On a build of `dcbba93538`, one data root, two workspaces that one reader sees alike:

- `twin-a` holds the evaluator's world of finding 1 (384 records by `put`, principal `p-1`) beside what `p-1` may not see: after each of its turns the same text was written into another workspace on the same store (384 records, principal `p-9`), and after every third turn a second principal, `p-2`, kept the same text in `twin-a` itself as a note of its own, of scope `principal`, by the seeding mode (128 notes).
- `twin-b` holds the world alone, written afterwards.

The control that the hidden records are there to be seen: `p-2`'s Find of "billing service port" at a limit of 32 in `twin-a` holds 32 results, 8 of them of scope `principal`; `p-1`'s holds 32 and none of that scope.

Then the 2,560 Finds of finding 1 were asked of both workspaces as `p-1` on version 2, and each pair of answers compared record for record: which turn of the world each result is, its revision, its label, its provenance, its `recency`, and the source's report.

```
finds compared: 2560; equal in every result (turn, revision, label, provenance, recency) and every report: 2560; different: 0
results in twin-a's answers: 27520; with a recency: 27520
```

The creating commits of the same three turns in the two workspaces, read from a copy of the kernel store:

```
twin-a turn 0: 3415      twin-b turn 0: 4325
twin-a turn 202: 3887    twin-b turn 202: 4527
twin-a turn 383: 4323    twin-b turn 383: 4708
```

In `twin-a` the first statement and its restatement lie 472 commits apart, in `twin-b` 202: a commit number, or the distance of two, would have told `p-1` that 270 writes it may not see stand between two of its own records. The place among the answer's own results tells it nothing: all 27,520 of them are equal in the two workspaces. What the run does not establish: records hidden by a mark, a class or an erase were not among the hidden ones here (they were another workspace's records and another principal's own notes), and a Find that a hidden record's write races was not run.

**2. Four wrong builds.** Each changes `place_by_writing` in `crates/portable-gateway/src/find.rs` and was run against the three tests of the branch that hold the member on the gateway (the unit test in `find.rs`, `own::a_version_2_result_carries_its_place_by_the_order_of_writing` on the fixture daemon, `reach::the_places_by_writing_run_across_the_sources_of_one_find` on the doubles); the source was put back behind each.

| Wrong build | Unit test | `own` test | `reach` test |
| --- | --- | --- | --- |
| The oldest commit gets the place 1 | fails | fails | fails |
| A place that the answer leaves empty is counted | fails | passes | passes |
| The commit's own number is answered | fails | fails | fails |
| Each source's results are placed apart | passes | passes | fails |

Each of the four is rejected by at least one test, and the second and the fourth by exactly the one test whose doc comment names it. No wrong build of the decoding in the contract crate was run; its test states twelve values that read as absent, the absent member, and three that decode.

**Files.** `outside/h505/twins.ts`, `outside/h505/runs/proto-twins.txt`, `outside/h505/runs/proto-twins-commits.txt`, `outside/h505/runs/proto-twins-keys.json`; `outside/h505/mutants/run.sh`, `result.txt`, the four logs and the diff of the fourth mutant; the same under `~/research/outside/h505/`.
