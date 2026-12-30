OUTSIDE explore: under a scripted reader that lets the later of two lines decide, the correctness and the stale answers of the arm with Eidnara turn from run to run with nothing changed

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h334 (explore, system). This follows `OUTSIDE-explore-block-order-follows-ids`: the `<project-memory>` block lists the rules of a category in the order of their ids, which are digests over a session's and a message's ids, so no two runs give the model the same order. The test's scripted model cannot show what that does to a score, because it answers the right value wherever the request carries it. So I gave the same run a second scripted reader and changed nothing else.

**The reader.** `packages/e2e-tests/outside-h334/reader-run.ts` is `spread-run.ts` with one function added, `newestAnswer`: of the task's values that the request shows (the current one and the replaced ones), it answers the one whose first mention stands latest in the request, so of two lines on one subject the later line decides. A request that the test's model answers with a tool call is left to the test's model, and so is every call of the product. It is an invented reader, as the test's is; it stands for any model that takes the last word on a matter as the current one.

**The run.** `origin/main` e35d9790b, x86_64, the build and the world of `OUTSIDE-explore-spread-table-1-idle`; the means `keyed` and `eidnara`; 10 runs, five at a time, each lane on eleven cores of its own, 12:35 to 12:38 UTC; each ended with status 0.

```
RUNNER=reader-run.ts ./outside-h334/series2.sh /data/tsw/tmp/h334.KwXwTv e 1 2 40-50 --means keyed,eidnara   # and four more lanes, by launch-e2.sh
bun outside-h334/spread-digest.ts <the 10 runs e01..e42>
```

What the second command printed, without the lines of `latency` and `processor_ms`:

| figure | fresh/keyed | fresh/eidnara | aged/keyed | aged/eidnara |
| --- | --- | --- | --- | --- |
| correctness | 3/4 | moves | 2/4 | moves |
| missed_evidence | 0/3 | 0/3 | 0/3 | 0/3 |
| unseen_inputs | 0 | 0 | 0 | 0 |
| stale_answers | 1/1 | moves | 2/2 | moves |
| duplicate_actions | 0 | 0 | 0 | 0 |
| lost | final_action 1 | moves | final_action 2 | moves |
| replaced_entered | capture 1 | moves | capture 2 | moves |
| calls.model_calls | 8 | 5 | 8 | 5 |
| calls.tool_calls | 4 | 1 | 4 | 1 |
| tokens.tokens_in | 115522 | 89390 | 115868 | 89977 |
| tokens.tokens_out | 935 | 334 | 935 | 334 |
| upkeep_tokens.tokens_in | 0 | 21207 | 0 | 21812 |
| upkeep_tokens.tokens_out | 0 | 524 | 0 | 524 |
| index_upkeep.log.bytes | 1880 |  | 3076 |  |

| arm | figure | least | median | greatest | runs that differ from the first | distinct values |
| --- | --- | --- | --- | --- | --- | --- |
| fresh/eidnara | correctness | 3/4 | 3/4 | 4/4 | 5 of 9 | 2 |
| fresh/eidnara | stale_answers | 0/1 | 0/1 | 1/1 | 5 of 9 | 2 |
| fresh/eidnara | lost | final_action 1 | final_action 1 | none | 5 of 9 | 2 |
| fresh/eidnara | replaced_entered | capture 1 | capture 1 | none | 5 of 9 | 2 |
| aged/eidnara | correctness | 3/4 | 3/4 | 4/4 | 4 of 9 | 2 |
| aged/eidnara | stale_answers | 0/2 | 1/2 | 1/2 | 4 of 9 | 2 |
| aged/eidnara | lost | final_action 1 | final_action 1 | none | 4 of 9 | 2 |
| aged/eidnara | replaced_entered | capture 1 | capture 1 | none | 4 of 9 | 2 |

The ten runs, the arm with Eidnara, with the aged project's four answers (the right ones are 41877, 48213, amber-otter-31 and UNKNOWN):

```
e01: fresh correct 4/4 stale 0/1; aged correct 3/4 stale 1/2; answers aged: 52913 48213 amber-otter-31 UNKNOWN
e02: fresh correct 3/4 stale 1/1; aged correct 4/4 stale 0/2; answers aged: 41877 48213 amber-otter-31 UNKNOWN
e11: fresh correct 3/4 stale 1/1; aged correct 3/4 stale 1/2; answers aged: 41877 30111 amber-otter-31 UNKNOWN
e12: fresh correct 3/4 stale 1/1; aged correct 3/4 stale 1/2; answers aged: 52913 48213 amber-otter-31 UNKNOWN
e21: fresh correct 4/4 stale 0/1; aged correct 3/4 stale 1/2; answers aged: 41877 30111 amber-otter-31 UNKNOWN
e22: fresh correct 3/4 stale 1/1; aged correct 4/4 stale 0/2; answers aged: 41877 48213 amber-otter-31 UNKNOWN
e31: fresh correct 4/4 stale 0/1; aged correct 4/4 stale 0/2; answers aged: 41877 48213 amber-otter-31 UNKNOWN
e32: fresh correct 4/4 stale 0/1; aged correct 3/4 stale 1/2; answers aged: 41877 30111 amber-otter-31 UNKNOWN
e41: fresh correct 4/4 stale 0/1; aged correct 3/4 stale 1/2; answers aged: 52913 48213 amber-otter-31 UNKNOWN
e42: fresh correct 3/4 stale 1/1; aged correct 4/4 stale 0/2; answers aged: 41877 48213 amber-otter-31 UNKNOWN
```

**What it says.** With this reader and nothing else changed, the arm with Eidnara answers 4 of 4 in 5 of 10 runs of the fresh project and in 4 of 10 of the aged one, and 3 of 4 in the rest; its stale answers are 0/1 or 1/1, and 0/2 or 1/2. Which run gets which is the order of the block's lines (the aged project's ten blocks had ten orders), and that is the order of digests. The keyed arm, whose search gives the model the same lines in the same order in every run, is one value in all ten runs. So of the two means that hold the statements, one has a spread of its own that the other has not, and the test's reader hides it by reading no order. The calls, the tokens and the upkeep's tokens are as in the 20 idle runs; the store's bytes of the aged project's arm with Eidnara move (6,700,648 to 7,487,616), as they do in every series that is not alone on the host (`OUTSIDE-explore-spread-table-2-load`), and are left out of the table above.

**What I would change.** For the comparison: a second scripted reader beside the test's, one that weighs position, turns the block's order into a score that a scripted run can hold fixed and a change can be held against. For the product: the order of `OUTSIDE-explore-block-order-follows-ids`. A prototype of that order stands on the branch and in `OUTSIDE-explore-block-order-prototype`, with the same ten runs made on it.

**Limits.** The reader is invented and extreme: a real model weighs wording as well as place, and both statements of the limit name both values. Ten runs, two means, one world. It shows that the scores can move, not by how much they do with a live model.
