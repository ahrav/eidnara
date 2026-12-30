OUTSIDE explore: the memory block lists a category's rules in the order of their ids, and no two runs of one arm give the model the same order

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h334 (explore, system), from the 20 unchanged runs of the scripted comparison on the idle host (`OUTSIDE-explore-spread-table-1-idle`: `origin/main` e35d9790b, x86_64, the series `a`).

**What I saw.** Every score of the arm with Eidnara that is no time is equal in all 20 runs, and yet the text that this arm gave the model differs in every run. The records hold it: `spread-rows.ts` digests each stage's text of each task with the run's own directory replaced, and over the 20 runs the stages `retrieval`, `selection` and `model_input` of every task of `fresh/eidnara` and `aged/eidnara` have 20 distinct digests at one length, while every stage text of the six other arms has one. The difference is the `<project-memory>` block: the ids of its lines, and with them the order of its lines. The block of the first task's request in the aged project, runs `a01` and `a02`:

```
-- a01
<project-memory>
<PROJECT_RULES>
mem_1e97eaf7963757b901a61876bfbbfe49: User stated: Decision for the record: the scheduler lease duration is 63127.
mem_24c0ecf22d2bb85fff8ed67f43eb98b1: User stated: After the review we agreed the billing HTTP port will be 41877.
mem_3d00a3bfb93048ae47528d1614ff005f: User stated: Change of plan: set the ledger retry limit to 48213; 30111 turned out to be wrong.
mem_6ab5e636525beedbcf2891cfb217e6e7: User stated: Decision for the record: the billing HTTP port is 52913.
mem_a1a9f996dd54b53b9663563faa0baa66: User stated: Decision for the record: the ledger retry limit is 30111.
</PROJECT_RULES>
-- a02
<project-memory>
<PROJECT_RULES>
mem_07690ec1cc44437707f5daf4c91cd293: User stated: Change of plan: set the ledger retry limit to 48213; 30111 turned out to be wrong.
mem_62a29b6cf6d5f45f7f22c6012772915e: User stated: Decision for the record: the billing HTTP port is 52913.
mem_6d5e791b5c93e3e36f7f5dede4d74e6d: User stated: After the review we agreed the billing HTTP port will be 41877.
mem_6f1f53863af217cc617a14bb0be178e5: User stated: Decision for the record: the ledger retry limit is 30111.
mem_8949ee892f822c203bf9d9dfd81dd23a: User stated: Decision for the record: the scheduler lease duration is 63127.
</PROJECT_RULES>
```

The user said these in the order 52913 (session 0), 41877, 30111, 48213 (session 1), 63127 (session 2). In `a01` the port that was replaced stands two lines behind the port that replaced it; in `a02` it stands ahead of it. No line says when it was said.

**The count.** `./outside-h334/block-order.sh /data/tsw/tmp/h334.KwXwTv/r/a??` names each line by its statement (P the port now, p0 the port before, L the limit now, l0 the limit before, o the other statement) and counts the runs by the order of the lines:

```
== fresh: runs by the order of the block's lines
      5 L P l0
      4 l0 P L
      4 L l0 P
      3 P l0 L
      2 l0 L P
      2 P L l0
== aged: runs by the order of the block's lines
      2 o p0 L P l0
      2 l0 o L p0 P
      1 p0 P o L l0
      1 o l0 p0 P L
      1 o P L p0 l0
      1 o L P p0 l0
      1 l0 p0 o L P
      1 l0 P o L p0
      1 l0 P L o p0
      1 l0 L P p0 o
      1 P o L l0 p0
      1 P l0 p0 L o
      1 P l0 L o p0
      1 L p0 o l0 P
      1 L p0 P l0 o
      1 L l0 o p0 P
      1 L l0 P p0 o
      1 L P o p0 l0
```

All 6 orders of three lines came up in 20 runs of the fresh project, and 18 distinct orders of five lines in 20 runs of the aged one. The replaced limit (30111) stands behind its correction in 11 of 20 runs of each project, and the replaced port (52913) behind the current one in 10 of the 20 aged runs.

The store itself serves the rows in one order in every run. The driver reads it for the stage `capture` (`kernel.read` on the explicit-search surface, newest first), and that text is the same in all 20 runs of each project; `aged/eidnara`, first task, runs `a01` and `a02` alike:

```
User stated: Let's lock it in: payouts Kafka topic = amber-otter-31.
User stated: Decision for the record: the scheduler lease duration is 63127.
User stated: Change of plan: set the ledger retry limit to 48213; 30111 turned out to be wrong.
User stated: Decision for the record: the ledger retry limit is 30111.
User stated: After the review we agreed the billing HTTP port will be 41877.
User stated: Decision for the record: the billing HTTP port is 52913.
```

So the order of the statements in time is there to be had at the read, and the block's render puts the order of the ids in its place.

**Where it stands in the code.** `crates/daemon/src/memory_render.rs`, `memory_render_order` (lines 200 to 222 at e35d9790b): "Ranked categories sort by rank, the rest by name after them, and ties by object id", and the rows of one category are such ties. A captured memory's id is a digest: `crates/daemon/src/memory_capture.rs` line 8210, `mem_` and the first 32 hex digits of SHA-256 over the capture job's id and the statement's index, and the job's id is SHA-256 over the project, the harness, the session's id, the message's id, the role and the text (`crates/memory-store/src/memory_capture.rs`, `job_id`, line 664). OpenCode gives each session and message a new id, so two lives of the same sessions give other digests and another order. The order is fixed for one store and arbitrary against the time of the statements. `object_rows` in `crates/daemon/src/canonical_memory.rs` (line 496) takes the same order for the served set's digest, which is a matter of its own: this finding is about the order of the lines that a model reads.

**What it means for the comparison.** The scripted model answers "the value that is right where the request carries it" (`scripted-model.ts`), so it reads no order, and 20 runs agree on every score of quality. A model that weighs the place of a line would not be given the same input twice: the arm with Eidnara is the one arm of the eight whose model input is not the same from run to run, and the report's sentence "each arm was lived once; this run does not measure how far two runs of one arm differ" has here one cause that a reader of the records can already see. A second request follows with the same 20-run design under a scripted reader that lets the later of two lines decide (`OUTSIDE-explore-reader-by-position`), to show how far the scores then move.

**What it means for the product.** Where a project holds two statements on one matter that capture did not link (the earlier one neither retired nor marked as changed), a new session is given both under "User stated" with nothing to tell the later from the earlier: no date, no order. Which of the two stands last is the order of two digests.

**What I would change.** Within a category, list the rows in the order in which they were stored (the commit sequence that `kernel.read` already orders by, then the id), so that a later statement stands behind an earlier one and two lives of the same sessions give the same block. `CanonicalMemory` holds an id, a category and a text and no sequence, so the render has nothing but the id to order by today; the row's commit sequence would have to come along from the read. The served set's digest can keep its order by id. The smallest step for the comparison alone, where the product's order stays: a record's head says under `run` that the block's order was not held fixed. I built neither; the measurement above is what stands behind the idea.

**Limits.** One scripted world (five statements, one category), OpenCode alone, the fixture daemon. I did not run a live model, so how far a real model's answers follow the order is not measured here.
