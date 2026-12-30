OUTSIDE explore: the table of request by what left it, part 1 of 3 (Pi)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h293 (explore, system), the bet "the edit without the summary". Part 2 holds OpenCode and the three sessions, part 3 each request at which something left; `OUTSIDE-explore-table-ways-wrong` holds the second table.

**The builds.** T: origin/main at 619d64fd7887b3d73877a3e33c18314499c895f2. A: T with the prototype's first commit `e620f5029` (the user's key `compaction.edits`: the tool is offered and the fold engine serves the session where Eidnara makes no summary; 9 files, +68 −17, by `git diff --numstat`: 8 source files +61 −16 and the generated schema +7 −1, no test and no document; I found no script of the repository that counts production lines, so this is the count of changed lines of tracked files outside tests and documents). B: A with the second commit `85370488d` (a queued drop rides a soft pass in a session that no fold has covered; 1 file, +6 −1). Branch `eid-outside/eid-1/outside-h293-system`. Each build packed and installed by the README's Install block into a directory of its own (three payload manifests, three SHA-256), Pi 1.12.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14, x86_64.

**The day.** One session: "Hello.", then 25 typed turns. 23 are "STEP n": the scripted agent calls `bash ./gen.sh n a` and `bash ./gen.sh n b` in one message (two outputs of about 26 KB; the daemon counts 6,560 tokens each), and in the same message `eidnara_reduce` with the tags of every earlier output that still stands tagged and that it has not named before, where the tool is offered; it answers "DONE step n: …" from the outputs. Turns 12 and 20 ask for one row of the output of step 3 and of step 11: read from the request where the output stands, run again where it does not. Day N has no pause (the whole day runs in about 45 s). Day P has `cache_ttl` "10s" in the user's file and the person away 14 s ahead of turns 6, 11, 16 and 21, which stands for four breaks longer than the default five minutes.

**The columns.** `offc`: `compaction.enabled` false with a summarizer named; `on`: the fold on, as setup leaves it; a trailing `e`: `compaction.edits` true; `pt5`: `protected_tags` 5 in place of 20. So `T-offc` is the day without the prototype, `A-offce` and `B-offce` the day with it, `T-on` the control, `B-on` the control on the second commit.

**A cell** is the turn's last request as tokens (bytes/4, which the scripted provider also reports as the usage) and in brackets the heavy outputs that stand in it. C: the harness's own compaction ran in the turn. S: Eidnara's summarizer was called. X: the provider refused a request as too long. 2: the agent ran a tool again for a row it had read before. !: the turn came back with no answer (in Pi behind a refusal the answer comes with Pi's second run of the turn, which the rig's client did not wait for; in OpenCode there is none). Tokens dropped by a turn are the fall of the bracket times 6,560: from [14] to [10] with two new outputs, six outputs and 39,400 tokens left.

**The foot.** Cached and uncached are an ideal prefix cache: the prefix that a request shares with the conversation's request before it, cache points left out of the comparison, the cache cold behind a pause. Priced is 1.25 × uncached + 0.1 × cached (a cache write and a cache read at Anthropic's ratios), input alone. The other calls stand beside it and are not in the priced sum.

**Spread.** The script is deterministic, so two runs of one build differ by what the harness adds. Every cell of the matrix was run twice (the second run as `<cell>-r2`, or under the same name for the cells whose record the second run replaced): 33 of the 34 cells differ by 0 to 80 tokens sent of 3 to 5 million and by at most 2 uncached tokens; the 34th, OpenCode with the fold on, both commits and no pause (`oc-B-on-N`), differs by 1.0 percent in tokens sent (3,844,142 and 3,882,768) and 2.2 percent in uncached tokens, since the summarizer's answers land at other turns. Every difference read below is far outside that, and no reading rests on that cell alone.

### Pi, the day with no pause

| turn | typed | pi-T-offc-N | pi-T-on-N | pi-A-offce-N | pi-B-offce-N | pi-B-on-N | pi-B-offce-N-pt5 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | Hello. | 4.1k [0] | 4.5k [0] | 4.5k [0] | 4.5k [0] | 4.5k [0] | 4.5k [0] |
| 1 | STEP 1 | 17.4k [2] | 17.8k [2] | 17.9k [2] | 17.9k [2] | 17.8k [2] | 17.9k [2] |
| 2 | STEP 2 | 30.8k [4] | 31.2k [4] | 31.2k [4] | 31.2k [4] | 31.2k [4] | 31.2k [4] |
| 3 | STEP 3 | 44.1k [6] | 44.6k [6] | 44.6k [6] | 44.6k [6] | 44.6k [6] | 44.6k [6] |
| 4 | STEP 4 | 57.4k [8] | 58.0k [8] | 58.0k [8] | 58.0k [8] | 58.0k [8] | 58.0k [8] |
| 5 | STEP 5 | 70.8k [10] | 71.4k [10] | 71.4k [10] | 71.4k [10] | 71.4k [10] | 71.4k [10] |
| 6 | STEP 6 | 84.1k [12] | 84.9k [12] | 84.9k [12] | 84.9k [12] | 84.9k [12] | 84.9k [12] |
| 7 | STEP 7 | 97.5k [14] | 98.3k [14] | 98.3k [14] | 98.3k [14] | 98.3k [14] | 98.3k [14] |
| 8 | STEP 8 | 110.8k [16] | 111.7k [16] | 111.7k [16] | 71.8k [10] | 71.8k [10] S | 31.9k [4] |
| 9 | STEP 9 | 124.1k [18] | 125.1k [18] | 125.1k [18] | 85.3k [12] | 71.9k [10] | 45.3k [6] |
| 10 | STEP 10 | 137.7k [20] | 138.7k [20] | 138.7k [20] | 98.9k [14] | 85.4k [12] | 58.9k [8] |
| 11 | STEP 11 | 151.2k [22] | 152.2k [22] | 152.2k [22] | 72.6k [10] | 99.0k [14] | 72.5k [10] |
| 12 | LOOK 3 a 123 | 151.2k [22] | 152.3k [22] | 152.3k [22] | 79.3k [11] 2 | 65.8k [9] S2 | 79.2k [11] 2 |
| 13 | STEP 12 | 164.7k [24] | 165.9k [24] | 165.9k [24] | 93.0k [13] | 79.5k [11] | 92.8k [13] |
| 14 | STEP 13 | 178.3k [26] | 179.5k [26] | 179.5k [26] | 106.6k [15] | 93.1k [13] | 106.4k [15] |
| 15 | STEP 14 | 17.7k [2] C | 193.1k [28] | 18.2k [2] C | 66.9k [9] | 106.8k [15] | 33.0k [4] |
| 16 | STEP 15 | 31.2k [4] | 18.2k [2] CX! | 31.8k [4] | 80.5k [11] | 66.7k [9] S | 46.6k [6] |
| 17 | STEP 16 | 44.8k [6] | 31.8k [4] | 45.4k [6] | 94.1k [13] | 80.3k [11] | 60.2k [8] |
| 18 | STEP 17 | 58.3k [8] | 45.4k [6] | 59.0k [8] | 107.8k [15] | 93.9k [13] | 73.8k [10] |
| 19 | STEP 18 | 71.8k [10] | 59.0k [8] | 72.6k [10] | 74.2k [10] | 107.5k [15] | 87.3k [12] |
| 20 | LOOK 11 b 200 | 78.6k [11] 2 | 65.8k [9] 2 | 79.3k [11] 2 | 81.0k [11] 2 | 67.1k [9] S2 | 94.1k [13] 2 |
| 21 | STEP 19 | 92.1k [13] | 79.4k [11] | 93.0k [13] | 94.7k [13] | 80.7k [11] | 107.7k [15] |
| 22 | STEP 20 | 105.7k [15] | 93.0k [13] | 106.6k [15] | 108.3k [15] | 94.3k [13] | 33.7k [4] |
| 23 | STEP 21 | 119.2k [17] | 106.6k [15] | 120.2k [17] | 68.0k [9] | 107.9k [15] | 47.3k [6] |
| 24 | STEP 22 | 132.7k [19] | 120.2k [17] | 133.7k [19] | 81.6k [11] | 67.5k [9] S | 60.9k [8] |
| 25 | STEP 23 | 146.3k [21] | 133.8k [19] | 147.3k [21] | 95.3k [13] | 81.1k [11] | 74.5k [10] |
| | conversation requests | 50 | 50 | 50 | 51 | 51 | 51 |
| | tokens sent in them | 4348.7k | 4478.8k | 4387.3k | 3612.8k | 3534.8k | 2905.8k |
| | largest request | 178.3k | 193.1k | 179.5k | 108.3k | 107.9k | 107.7k |
| | cached (shared prefix) | 4024.5k | 4152.8k | 4061.3k | 3020.2k | 2886.2k | 2530.7k |
| | uncached | 320.4k | 322.3k | 322.3k | 588.8k | 644.8k | 371.3k |
| | priced: 1.25 x uncached + 0.1 x cached | 803.0k | 818.2k | 809.0k | 1038.0k | 1094.6k | 717.2k |
| | requests that offered eidnara_reduce | 0 of 50 | 50 of 50 | 50 of 50 | 51 of 51 | 51 of 51 | 51 of 51 |
| | turns with a call of eidnara_reduce | 0 | 22 | 22 | 22 | 22 | 22 |
| | tool runs repeated for a row read before | 1 | 1 | 1 | 2 | 2 | 2 |
| | turns with no answer | 0 | 1 | 0 | 0 | 0 | 0 |
| | other calls: n (tokens) | pi_compaction 2 (14.8k) | refused-too-long 1 (206.6k); pi_compaction 2 (16.3k) | pi_compaction 2 (15.1k) | none | history_summarizer 5 (104.1k) | none |
| | memory_capture calls (tokens) | 27 (77.2k) | 28 (80.0k) | 27 (77.2k) | 27 (77.2k) | 26 (74.3k) | 26 (74.3k) |

### Pi, the day with four pauses longer than the cache's lifetime

| turn | typed | pi-T-offc-P | pi-T-on-P | pi-A-offce-P | pi-B-offce-P | pi-B-on-P |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | Hello. | 4.1k [0] | 4.5k [0] | 4.5k [0] | 4.5k [0] | 4.5k [0] |
| 1 | STEP 1 | 17.4k [2] | 17.8k [2] | 17.9k [2] | 17.9k [2] | 17.8k [2] |
| 2 | STEP 2 | 30.8k [4] | 31.2k [4] | 31.2k [4] | 31.2k [4] | 31.2k [4] |
| 3 | STEP 3 | 44.1k [6] | 44.6k [6] | 44.6k [6] | 44.6k [6] | 44.6k [6] |
| 4 | STEP 4 | 57.4k [8] | 58.0k [8] | 58.0k [8] | 58.0k [8] | 58.0k [8] |
| 5 | STEP 5 | 70.8k [10] | 71.4k [10] | 71.4k [10] | 71.4k [10] | 71.4k [10] |
| 6 | STEP 6 | 84.1k [12] (pause) | 71.5k [10] (pause) | 71.5k [10] (pause) | 71.5k [10] (pause) | 71.5k [10] (pause) |
| 7 | STEP 7 | 97.5k [14] | 85.0k [12] | 85.0k [12] | 85.0k [12] | 85.0k [12] |
| 8 | STEP 8 | 110.8k [16] | 98.5k [14] | 98.5k [14] | 98.5k [14] | 98.5k [14] |
| 9 | STEP 9 | 124.1k [18] | 111.9k [16] | 111.9k [16] | 72.0k [10] | 72.0k [10] S |
| 10 | STEP 10 | 137.7k [20] | 125.5k [18] | 125.5k [18] | 85.7k [12] | 72.3k [10] |
| 11 | STEP 11 | 151.2k [22] (pause) | 72.6k [10] S (pause) | 72.6k [10] (pause) | 72.7k [10] (pause) | 72.6k [10] (pause) |
| 12 | LOOK 3 a 123 | 151.2k [22] | 66.0k [9] 2 | 79.3k [11] 2 | 79.4k [11] 2 | 79.3k [11] 2 |
| 13 | STEP 12 | 164.7k [24] | 79.6k [11] | 93.0k [13] | 93.0k [13] | 92.9k [13] |
| 14 | STEP 13 | 178.3k [26] | 93.2k [13] | 106.6k [15] | 106.7k [15] | 106.6k [15] |
| 15 | STEP 14 | 17.7k [2] C | 106.8k [15] | 120.2k [17] | 66.9k [9] | 66.8k [9] S |
| 16 | STEP 15 | 31.2k [4] (pause) | 67.0k [9] S (pause) | 67.2k [9] (pause) | 67.0k [9] (pause) | 66.9k [9] (pause) |
| 17 | STEP 16 | 44.8k [6] | 80.6k [11] | 80.8k [11] | 80.6k [11] | 80.4k [11] |
| 18 | STEP 17 | 58.3k [8] | 94.3k [13] | 94.5k [13] | 94.3k [13] | 94.0k [13] |
| 19 | STEP 18 | 71.8k [10] | 107.9k [15] | 108.1k [15] | 107.9k [15] | 107.6k [15] |
| 20 | LOOK 11 b 200 | 78.6k [11] 2 | 67.6k [9] S2 | 114.9k [16] 2 | 67.6k [9] 2 | 67.3k [9] S2 |
| 21 | STEP 19 | 92.1k [13] (pause) | 67.6k [9] (pause) | 68.1k [9] (pause) | 67.7k [9] (pause) | 67.3k [9] (pause) |
| 22 | STEP 20 | 105.7k [15] | 81.2k [11] | 81.7k [11] | 81.3k [11] | 80.9k [11] |
| 23 | STEP 21 | 119.2k [17] | 94.8k [13] | 95.4k [13] | 95.0k [13] | 94.5k [13] |
| 24 | STEP 22 | 132.7k [19] | 108.4k [15] | 109.0k [15] | 108.6k [15] | 108.1k [15] |
| 25 | STEP 23 | 146.3k [21] | 74.8k [10] S | 122.6k [17] | 75.0k [10] | 74.5k [10] S |
| | conversation requests | 50 | 51 | 51 | 51 | 51 |
| | tokens sent in them | 4348.7k | 3636.8k | 3940.2k | 3480.4k | 3445.6k |
| | largest request | 178.3k | 125.5k | 125.5k | 108.6k | 108.1k |
| | cached (shared prefix) | 3720.1k | 2913.7k | 3382.0k | 2710.5k | 2623.0k |
| | uncached | 624.9k | 719.3k | 554.4k | 766.1k | 818.8k |
| | priced: 1.25 x uncached + 0.1 x cached | 1153.1k | 1190.5k | 1031.2k | 1228.6k | 1285.8k |
| | requests that offered eidnara_reduce | 0 of 50 | 51 of 51 | 51 of 51 | 51 of 51 | 51 of 51 |
| | turns with a call of eidnara_reduce | 0 | 22 | 22 | 22 | 22 |
| | tool runs repeated for a row read before | 1 | 2 | 2 | 2 | 2 |
| | turns with no answer | 0 | 0 | 0 | 0 | 0 |
| | other calls: n (tokens) | pi_compaction 2 (14.8k) | history_summarizer 4 (82.8k) | none | none | history_summarizer 4 (82.8k) |
| | memory_capture calls (tokens) | 27 (77.2k) | 27 (77.2k) | 26 (74.3k) | 27 (77.2k) | 26 (74.3k) |


**What the table says, Pi.**
- Day N, tip: with the fold off nothing leaves until Pi's own compaction at turn 15 (178,293 tokens, then 17,724). With the fold on nothing leaves either, the provider refuses turn 16, and Pi's compaction recovers (finding `OUTSIDE-explore-fold-on-drops-nothing-without-a-pause`).
- Day N, commit 1 (`A-offce`): the tool is offered in 50 of 50 requests, 22 calls are answered `Queued: drop …`, and no output leaves in the whole day: 0 tokens dropped, the same compaction of Pi's at the same turn, 809.0k priced against 803.0k. An edit that is answered as done and stays in every later request.
- Day N, commits 1 and 2 (`B-offce`): the drops are served at each pass that finds the usage at 65 percent of the usable window. 3,612,823 tokens sent against 4,348,665 (−16.9 percent), the largest request 108,331 against 178,293, no compaction of Pi's, no summary, no refusal. Uncached 588.8k against 320.4k: each batch rewrites the cache from its first dropped block, and the batches are the oldest blocks. Priced 1,038.0k against 803.0k, +29 percent. One more tool run repeated (turn 12).
- Day N, `protected_tags` 5: 2,905,790 sent (−33.2 percent), priced 717.2k (−11 percent): a smaller protected tail makes each batch larger and rarer.
- Day P, commit 1 (`A-offce`): the drops ride the pauses, where the cache is cold in every arm. 3,940,185 sent (−9.4 percent), priced 1,031.2k against 1,153.1k (−10.6 percent), largest request 125,487, no compaction of Pi's and no summary. The cheapest arm of the day, ahead of the control (1,190.5k and four summarizer calls of 82.8k tokens).
- Day P, commits 1 and 2: 3,480,362 sent (−20.0 percent), priced 1,228.6k (+6.5 percent): the pressure batches between the pauses cost more than they save.

- The day's length matters. At 60 turns (cells `pi-…-60`, table `out/pi-long.md` on the branch) the first commit in the day with pauses sends 10,759,533 tokens against 11,028,171 (−2.4 percent) and is 13.4 percent cheaper priced, and with `protected_tags` 5 it sends 6,461,946 (−41.4 percent); commits 1 and 2 with no pause send 13.5 percent fewer and are 45.9 percent dearer. In 25 turns the day without the edit spends 14 turns on its way to its first compaction, which flatters the edit at its default.

**Limits.** Two runs a cell for the matrix, one for the cells with other settings. "A drop" in these tables is every output that a pass of Eidnara's took: the matrix's agent names every output, so the tables cannot tell its asks from the pass's own selection; the half-drop day of `OUTSIDE-explore-engine-takes-kept-outputs` does. A scripted model: its outputs are short, it never reasons, and it drops every output one turn after it used it. Tokens are bytes/4. The cache is a model of mine, not a provider's bill: a real cache holds only to its cache points and for its lifetime, so the uncached figures are a lower bound for every arm. Output tokens and the price of the compaction's and the summarizer's own calls are left out of the priced sum.
