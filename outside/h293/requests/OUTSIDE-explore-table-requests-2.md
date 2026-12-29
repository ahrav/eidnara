OUTSIDE explore: the table of request by what left it, part 2 of 3 (OpenCode, and the three sessions without a summary)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h293 (explore, system). Part 1 (`OUTSIDE-explore-table-requests-1`) says what the builds T, A and B are, what the day is, and how a cell and the foot are read; the same holds here. In OpenCode the cells with the fold off have `compaction.auto` true in `opencode.jsonc`, as `eidnara setup` leaves it where Eidnara does not fold, and the cells with the fold on have `compaction.auto=false, compaction.prune=false`, as setup writes it.

### OpenCode, the day with no pause

| turn | typed | oc-T-offc-N | oc-T-on-N | oc-A-offce-N | oc-B-offce-N | oc-B-on-N | oc-B-offce-N-pt5 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | Hello. | 10.1k [0] | 10.5k [0] | 10.5k [0] | 10.5k [0] | 10.5k [0] | 10.5k [0] |
| 1 | STEP 1 | 25.1k [2] | 26.2k [2] | 26.2k [2] | 26.2k [2] | 26.2k [2] | 26.2k [2] |
| 2 | STEP 2 | 38.4k [4] | 39.5k [4] | 39.5k [4] | 39.5k [4] | 39.5k [4] | 39.5k [4] |
| 3 | STEP 3 | 51.8k [6] | 52.9k [6] | 52.9k [6] | 52.9k [6] | 52.9k [6] | 52.9k [6] |
| 4 | STEP 4 | 65.1k [8] | 66.3k [8] | 66.3k [8] | 66.3k [8] | 66.3k [8] | 66.3k [8] |
| 5 | STEP 5 | 78.4k [10] | 79.7k [10] | 79.7k [10] | 79.7k [10] | 79.7k [10] | 79.7k [10] |
| 6 | STEP 6 | 91.7k [12] | 93.1k [12] | 93.1k [12] | 93.1k [12] | 93.1k [12] | 93.1k [12] |
| 7 | STEP 7 | 105.1k [14] | 106.5k [14] | 106.5k [14] | 106.5k [14] | 106.5k [14] | 106.5k [14] |
| 8 | STEP 8 | 118.4k [16] | 119.9k [16] | 119.9k [16] | 80.0k [10] | 80.0k [10] | 40.2k [4] |
| 9 | STEP 9 | 131.7k [18] | 133.3k [18] | 133.3k [18] | 93.5k [12] | 93.5k [12] | 53.6k [6] |
| 10 | STEP 10 | 145.2k [20] | 146.8k [20] | 146.8k [20] | 107.1k [14] | 67.2k [8] S | 67.1k [8] |
| 11 | STEP 11 | 158.7k [22] | 160.4k [22] | 160.4k [22] | 80.8k [10] | 80.7k [10] | 80.7k [10] |
| 12 | LOOK 3 a 123 | 158.8k [22] | 160.4k [22] | 160.4k [22] | 87.5k [11] 2 | 87.4k [11] 2 | 87.4k [11] 2 |
| 13 | STEP 12 | 25.4k [2] C | 174.0k [24] | 26.6k [2] C | 101.2k [13] | 101.0k [13] | 101.0k [13] |
| 14 | STEP 13 | 38.9k [4] | 187.6k [26] | 40.1k [4] | 74.8k [9] | 74.7k [9] | 41.1k [4] |
| 15 | STEP 14 | 52.5k [6] | 187.6k [26] X! | 53.7k [6] | 88.4k [11] | 88.2k [11] | 54.7k [6] |
| 16 | STEP 15 | 66.0k [8] | none X! | 67.3k [8] | 102.0k [13] | 101.9k [13] S | 68.3k [8] |
| 17 | STEP 16 | 79.5k [10] | none X! | 80.9k [10] | 81.9k [10] | 81.8k [10] | 81.8k [10] |
| 18 | STEP 17 | 93.0k [12] | none X! | 94.4k [12] | 95.5k [12] | 95.4k [12] S | 95.4k [12] |
| 19 | STEP 18 | 106.5k [14] | none X! | 108.0k [14] | 109.2k [14] | 109.0k [14] | 109.0k [14] |
| 20 | LOOK 11 b 200 | 113.3k [15] 2 | none X! | 114.8k [15] 2 | 75.5k [9] 2 | 75.2k [9] 2 | 34.9k [3] 2 |
| 21 | STEP 19 | 126.8k [17] | none X! | 128.4k [17] | 89.1k [11] | 88.8k [11] | 48.5k [5] |
| 22 | STEP 20 | 140.3k [19] | none X! | 142.0k [19] | 102.7k [13] | 102.4k [13] S | 62.1k [7] |
| 23 | STEP 21 | 153.9k [21] | none X! | 155.6k [21] | 75.8k [9] | 75.5k [9] | 75.7k [9] |
| 24 | STEP 22 | 167.4k [23] | none X! | 26.5k [2] C | 89.4k [11] | 89.1k [11] | 89.3k [11] |
| 25 | STEP 23 | 25.4k [2] C | none X! | 40.1k [4] | 103.1k [13] | 102.6k [13] S | 102.9k [13] |
| | conversation requests | 52 | 29 | 52 | 51 | 51 | 51 |
| | tokens sent in them | 4906.2k | 2956.8k | 4693.7k | 3890.8k | 3844.1k | 3203.2k |
| | largest request | 180.9k | 187.6k | 174.0k | 109.2k | 109.0k | 109.0k |
| | cached (shared prefix) | 4548.2k | 2767.4k | 4333.1k | 3237.5k | 3202.1k | 2821.2k |
| | uncached | 355.0k | 187.6k | 357.6k | 650.3k | 639.1k | 379.0k |
| | priced: 1.25 x uncached + 0.1 x cached | 898.5k | 511.3k | 880.3k | 1136.7k | 1119.1k | 755.9k |
| | requests that offered eidnara_reduce | 0 of 52 | 29 of 29 | 52 of 52 | 51 of 51 | 51 of 51 | 51 of 51 |
| | turns with a call of eidnara_reduce | 0 | 13 | 22 | 22 | 22 | 22 |
| | tool runs repeated for a row read before | 1 | 0 | 1 | 2 | 2 | 2 |
| | turns with no answer | 0 | 11 | 0 | 0 | 0 | 0 |
| | other calls: n (tokens) | oc_compaction 2 (29.0k) | refused-too-long 11 (2212.2k) | oc_compaction 2 (29.9k) | none | history_summarizer 5 (102.5k) | none |
| | memory_capture calls (tokens) | 28 (84.1k) | 26 (77.9k) | 28 (84.1k) | 26 (78.2k) | 26 (78.2k) | 25 (75.2k) |

### OpenCode, the day with four pauses longer than the cache's lifetime

| turn | typed | oc-T-offc-P | oc-T-on-P | oc-A-offce-P | oc-B-offce-P | oc-B-on-P |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | Hello. | 10.1k [0] | 10.5k [0] | 10.5k [0] | 10.5k [0] | 10.5k [0] |
| 1 | STEP 1 | 25.1k [2] | 26.2k [2] | 26.2k [2] | 26.2k [2] | 26.2k [2] |
| 2 | STEP 2 | 38.4k [4] | 39.5k [4] | 39.5k [4] | 39.5k [4] | 39.5k [4] |
| 3 | STEP 3 | 51.8k [6] | 52.9k [6] | 52.9k [6] | 52.9k [6] | 52.9k [6] |
| 4 | STEP 4 | 65.1k [8] | 66.3k [8] | 66.3k [8] | 66.3k [8] | 66.3k [8] |
| 5 | STEP 5 | 78.4k [10] | 79.7k [10] | 79.7k [10] | 79.7k [10] | 79.7k [10] |
| 6 | STEP 6 | 91.7k [12] (pause) | 79.8k [10] (pause) | 79.8k [10] (pause) | 79.8k [10] (pause) | 79.8k [10] (pause) |
| 7 | STEP 7 | 105.1k [14] | 93.3k [12] | 93.3k [12] | 93.3k [12] | 93.3k [12] |
| 8 | STEP 8 | 118.4k [16] | 106.7k [14] | 106.7k [14] | 106.7k [14] | 106.7k [14] |
| 9 | STEP 9 | 131.7k [18] | 120.1k [16] | 120.1k [16] | 80.3k [10] | 80.3k [10] |
| 10 | STEP 10 | 145.2k [20] | 133.7k [18] | 133.7k [18] | 93.9k [12] | 93.9k [12] |
| 11 | STEP 11 | 158.7k [22] (pause) | 81.0k [10] (pause) | 81.0k [10] (pause) | 80.9k [10] (pause) | 80.9k [10] (pause) |
| 12 | LOOK 3 a 123 | 158.8k [22] | 87.7k [11] 2 | 87.7k [11] 2 | 87.6k [11] 2 | 87.6k [11] 2 |
| 13 | STEP 12 | 25.4k [2] C | 68.0k [8] S | 101.3k [13] | 101.2k [13] | 101.2k [13] |
| 14 | STEP 13 | 38.9k [4] | 81.6k [10] | 114.9k [15] | 74.8k [9] | 74.7k [9] |
| 15 | STEP 14 | 52.5k [6] | 95.2k [12] | 128.5k [17] | 88.4k [11] | 88.3k [11] |
| 16 | STEP 15 | 66.0k [8] (pause) | 75.2k [9] (pause) | 75.6k [9] (pause) | 75.0k [9] (pause) | 74.8k [9] (pause) |
| 17 | STEP 16 | 79.5k [10] | 88.7k [11] | 89.2k [11] | 88.6k [11] | 88.4k [11] |
| 18 | STEP 17 | 93.0k [12] | 102.4k [13] S | 102.9k [13] | 102.2k [13] | 102.0k [13] |
| 19 | STEP 18 | 106.5k [14] | 82.4k [10] | 116.5k [15] | 82.1k [10] | 81.9k [10] |
| 20 | LOOK 11 b 200 | 113.3k [15] 2 | 89.2k [11] 2 | 123.3k [16] 2 | 88.9k [11] 2 | 88.7k [11] 2 |
| 21 | STEP 19 | 126.8k [17] (pause) | 75.8k [9] (pause) | 76.5k [9] (pause) | 75.6k [9] (pause) | 75.3k [9] (pause) |
| 22 | STEP 20 | 140.3k [19] | 89.4k [11] | 90.1k [11] | 89.1k [11] | 88.9k [11] |
| 23 | STEP 21 | 153.9k [21] | 103.0k [13] | 103.7k [13] | 102.8k [13] | 102.5k [13] |
| 24 | STEP 22 | 167.4k [23] | 76.1k [9] | 117.4k [15] | 75.9k [9] | 75.6k [9] |
| 25 | STEP 23 | 25.4k [2] C | 89.7k [11] | 131.0k [17] | 89.5k [11] | 89.2k [11] S |
| | conversation requests | 52 | 51 | 51 | 51 | 51 |
| | tokens sent in them | 4906.2k | 3887.1k | 4362.4k | 3729.2k | 3724.2k |
| | largest request | 180.9k | 133.7k | 133.7k | 106.7k | 106.7k |
| | cached (shared prefix) | 4159.1k | 3144.3k | 3763.5k | 2927.9k | 2923.7k |
| | uncached | 744.1k | 739.9k | 595.9k | 798.4k | 797.5k |
| | priced: 1.25 x uncached + 0.1 x cached | 1346.0k | 1239.3k | 1121.3k | 1290.7k | 1289.3k |
| | requests that offered eidnara_reduce | 0 of 52 | 51 of 51 | 51 of 51 | 51 of 51 | 51 of 51 |
| | turns with a call of eidnara_reduce | 0 | 22 | 22 | 22 | 22 |
| | tool runs repeated for a row read before | 1 | 2 | 2 | 2 | 2 |
| | turns with no answer | 0 | 0 | 0 | 0 | 0 |
| | other calls: n (tokens) | oc_compaction 2 (29.0k) | history_summarizer 2 (42.1k) | none | none | history_summarizer 1 (21.0k) |
| | memory_capture calls (tokens) | 28 (84.1k) | 26 (78.2k) | 26 (78.2k) | 25 (75.2k) | 26 (78.2k) |


**What the table says, OpenCode.**
- Day N, tip: with the fold off OpenCode's own compaction runs at turns 13 and 25 (two calls, 29.0k tokens; the request falls from 174.0k to 25.4k). With the fold on nothing leaves, the provider refuses turn 15 and every turn behind it (11 turns with no answer, 2,212,161 tokens sent for nothing), since setup turned OpenCode's compaction off.
- Day N, commit 1: offered in 52 of 52 requests, 22 calls answered `Queued: drop …`, 0 outputs left; OpenCode compacts as before.
- Day N, commits 1 and 2: 3,890,837 tokens sent against 4,906,197 (−20.7 percent), largest request 109,183 against 180,899, no compaction of OpenCode's and no summary; priced 1,136.7k against 898.5k (+26.5 percent). With `protected_tags` 5: 3,203,179 sent (−34.7 percent), priced 755.9k (−15.9 percent).
- Day P, commit 1: 4,362,406 sent (−11.1 percent), priced 1,121.3k against 1,346.0k (−16.7 percent), largest request 133,680, no compaction and no summary: again the cheapest arm of the day. Commits 1 and 2: 3,729,215 sent (−24.0 percent), priced 1,290.7k (−4.1 percent).
- The control on the second commit (`B-on`, day N): the refusals are gone, 3,844,142 tokens sent, 5 summarizer calls of 102.5k tokens together. So the second commit also cures the finding about the fold on.

**The three sessions without a summary** (day N; `offc`: `compaction.enabled` false; `offd`: `history_summarizer.disable` true; `offn`: no summarizer model; each with `compaction.edits` true on A and B). Tokens sent, largest request and the count of outputs are the same to the token in the three sessions of one build, in both harnesses:

| harness, build | offered `eidnara_reduce` | calls answered `Queued` | outputs that left by a drop | the harness's compaction | tokens sent | largest request |
| --- | --- | --- | --- | --- | --- | --- |
| Pi, T (offc, offd, offn) | 0 of 50 requests | 0 | 0 | at turn 15 | 4,348,665 | 178,293 |
| Pi, A (offce, offde, offne) | 50 of 50 | 22 | 0 | at turn 15 | 4,387,326 | 179,504 |
| Pi, B (offce, offde, offne) | 51 of 51 | 22 | 35 of 48 | none | 3,612,823 | 108,331 |
| OpenCode, T | 0 of 52 | 0 | 0 | at turns 13 and 25 | 4,906,197 | 180,899 |
| OpenCode, A | 52 of 52 | 22 | 0 | at turns 13 and 24 | 4,693,746 | 174,037 |
| OpenCode, B | 51 of 51 | 22 | 35 of 48 | none | 3,890,837 | 109,183 |

In the sessions `offd` and `offn` no memory is captured in any build (0 `memory_capture` calls against 26 to 28), as the tip has it. `/eidnara-status` at the end of a B day says `Boundary: absent`, `HistorySegments: 0`, and names two authorities for one session: `On disk: OpenCode's native compaction folds (compaction.enabled is false)`, `Plugin startup: OpenCode's native compaction folds (compaction.enabled is false)`, `Daemon applied (session.status): Eidnara folds`; Pi says `**Compaction:** disabled (compaction.enabled is false). Pi's own compaction, if it is on, owns the context window.` A ticket has to give the state a word of its own.

**What the harness's own compaction did behind the edit.** In day N of build B it never ran in 25 turns: the request stays under 110,000 tokens, below Pi's and OpenCode's own thresholds (about 178,000 and 174,000 here). In day N of build A and of the tip it summarized at its own threshold, and its request is built from the harness's own record of the session and not from the request that Eidnara edited: an OpenCode compaction request (15,043 tokens, cell oc-p-offce of build A) begins `Here is the conversation so far: <conversation> [User]: Hello. [Assistant]: Noted. [User]: STEP 1 [Assistant tool call]: bash({"command":"./gen.sh 1 a"}) [Tool result]: row 00000 of step 1 part a: …` with no tag in it. So the harness never summarizes a history with holes; it summarizes the history without the edit, cut to its own length. The second table has the case in which a person asks for the compaction behind applied drops.

**Limits.** As in part 1: two runs a cell for the matrix, a scripted model, bytes/4, an ideal cache of mine, input tokens alone.
