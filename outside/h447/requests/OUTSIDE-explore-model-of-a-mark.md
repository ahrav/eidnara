OUTSIDE explore: what a mark names, held to a model in forty generated histories, and two wrong implementations that fail there

## What I need

Nothing. This is an outside seat's finding for the lead. It stands behind the finding `OUTSIDE-explore-road-by-time.md`.

## What I have

(seat h447, explore, fields, host x86_64, for the source's statement O5.5; the seat's branch `eid-outside/eid-1/outside-h447-fields` at `15ec2d8f2c`, debug profile; run 17:53 to 17:56 UTC on 31 December.)

**What I did.** The finding's tests held the mark on examples that I chose: a first revision as the mark, one hidden record, one retirement. One path of the prototype they did not walk: a mark at a superseded revision, for which the daemon steps from the key's object along its corrections to the revision that the caller holds. So one more test of the daemon crate's `portable_build` lane, on a real build, holds every answer to a model: `a_mark_names_what_a_model_of_its_history_names`. Forty histories, each in a project of its own in one store, each 6 to 11 acts that a fixed sequence draws (a record of the project; a record kept for another person; a correction of a record that stands; a retirement). Then every pair that the history ever gave is asked as a mark. The model is a dozen lines and takes nothing from the code under test: the pair of a retired record names nothing and its source answers `unavailable`; any other pair names each record that stands whose newest revision an act behind the pair's made, by its key and that revision, the newest first, and its source answers `complete`.

**What I saw.** `cargo test -p daemon --test portable_build --locked a_mark_names_what_a_model -- --nocapture` passes in 10.6 s and prints `H447 {"marks":245,"named":396,"retired_marks":42,"superseded_marks":78}`: 245 marks, of which 78 at a superseded revision of a record that stands and 42 of a retired record; 396 records named; every answer the model's, in its order. No record kept for another person and no record of another of the forty projects was named.

**Two wrong implementations, each run once and taken out again** (`outside/h447/records/mutant-1.log`, `mutant-2.log`).
1. The daemon takes the commit that made the mark's first object, whatever revision the caller holds (`row.source_revision == mark.revision && false` in `mark_commit`). The test of the task with a mark and the test of the twin stores pass it. The model fails it at its first history: "history 0, a mark at revision 2", four records named where the model names two.
2. The gateway asks no Read of the mark (`if false && !matches!(...)` in `since`). The model fails it at "history 0, a mark at revision 1": the pair of a retired record names six records where the model says none and `unavailable`; the test of the task with a mark fails it too, at the retired pair. Its line on a mark that is another person's own record still passes under this mutant: the daemon's own scope test answers that mark as one that the project does not hold. So a hidden mark is refused twice, by the gateway's Read and by the daemon's scope test, and a retired one by the gateway's Read alone.

**What it leaves unestablished.** The histories are of four kinds of act and at most eleven acts; no erase, no merge or fold, no record hidden by a mark of the store and no label. Forty histories of one fixed sequence. The whole lane at this head: 64 passed, the 7 instruments ignored (`outside/h447/records/portable-build-lane-at-the-model-test.log`).
