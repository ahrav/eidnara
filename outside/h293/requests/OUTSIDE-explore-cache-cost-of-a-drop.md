OUTSIDE explore: a drop under pressure rewrites the cache from its first block, so with 20 protected tags the edit sends fewer tokens and costs more

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h293 (explore, system), the bet "the edit without the summary". The runs and the way of counting stand in `OUTSIDE-explore-table-requests-1` and `-2` (builds T at 619d64fd7, A at `e620f5029`, B at `85370488d`; one scripted day of 25 turns with 46 tool outputs of 6,560 tokens; day N without a pause, day P with four pauses longer than the cache's lifetime). This finding is the one reading of those tables that argues against the edit as the pass serves it today, and names the two settings that turn it.

**What I counted.** The scripted provider compares each request of the conversation with the one before it and takes the shared prefix as read from the cache and the rest as written to it (cache points left out, cold behind a pause). Priced = 1.25 × uncached + 0.1 × cached.

| day, harness | arm | tokens sent | uncached | priced | against the day without the edit |
| --- | --- | --- | --- | --- | --- |
| N, Pi | T-offc (no edit; Pi compacts at turn 15) | 4,348,665 | 320.4k | 803.0k | |
| N, Pi | A-offce (drops queued, none served) | 4,387,326 | 322.3k | 809.0k | sent +0.9 %, priced +0.7 % |
| N, Pi | B-offce (drops at 65 % of the usable window) | 3,612,823 | 588.8k | 1,038.0k | sent −16.9 %, priced +29.3 % |
| N, Pi | B-offce, `protected_tags` 5 | 2,905,790 | 371.3k | 717.2k | sent −33.2 %, priced −10.7 % |
| N, Pi | B-offce, `execute_threshold_percentage` 85 | 4,207,434 | 487.6k | 981.2k | sent −3.2 %, priced +22.2 % |
| N, Pi | B-offce, `protected_tags` 5 and threshold 85 | 3,438,894 | 358.5k | 755.8k | sent −20.9 %, priced −5.9 % |
| N, OpenCode | T-offc (OpenCode compacts at turns 13 and 25) | 4,906,197 | 355.0k | 898.5k | |
| N, OpenCode | B-offce | 3,890,837 | 650.3k | 1,136.7k | sent −20.7 %, priced +26.5 % |
| N, OpenCode | B-offce, `protected_tags` 5 | 3,203,179 | 379.0k | 755.9k | sent −34.7 %, priced −15.9 % |
| N, OpenCode | B-offce, `execute_threshold_percentage` 85 | 4,382,225 | 549.2k | 1,069.5k | sent −10.7 %, priced +19.0 % |
| N, OpenCode | B-offce, `protected_tags` 5 and threshold 85 | 3,805,494 | 365.6k | 800.7k | sent −22.4 %, priced −10.9 % |
| P, Pi | T-offc | 4,348,665 | 624.9k | 1,153.1k | |
| P, Pi | A-offce (drops at the pauses alone) | 3,940,185 | 554.4k | 1,031.2k | sent −9.4 %, priced −10.6 % |
| P, Pi | A-offce, `protected_tags` 5 | 2,519,989 | 412.1k | 725.5k | sent −42.1 %, priced −37.1 % |
| P, Pi | B-offce (pauses and pressure) | 3,480,362 | 766.1k | 1,228.6k | sent −20.0 %, priced +6.5 % |
| P, OpenCode | T-offc | 4,906,197 | 744.1k | 1,346.0k | |
| P, OpenCode | A-offce | 4,362,406 | 595.9k | 1,121.3k | sent −11.1 %, priced −16.7 % |
| P, OpenCode | A-offce, `protected_tags` 5 | 2,939,808 | 453.1k | 814.8k | sent −40.1 %, priced −39.5 % |
| P, OpenCode | B-offce | 3,729,215 | 798.4k | 1,290.7k | sent −24.0 %, priced −4.1 % |

**Why.** A drop takes the oldest outputs, which stand right behind the system prompt, so the pass that serves a batch leaves the cache almost nothing. In `pi-B-offce-N` the five passes that served a batch (turns 8, 11, 15, 19, 23) sent a first request of 58,410, 59,061, 53,305, 60,641 and 54,444 tokens of which 4,481, 4,737, 5,064, 5,636 and 6,088 were a shared prefix: 259,478 tokens written anew for 35 outputs dropped, about 229,600 tokens. With 20 protected tags a batch frees about six outputs and the next one is due three or four turns later. The day without the edit writes its whole request anew once, at the harness's compaction (17,724 tokens in Pi).

**What turns it.** (1) The pause: behind a break longer than `cache_ttl` the cache is cold in every arm, the batch is free, and commit 1 alone, which serves drops at a hard pass only, is the cheapest arm of day P in both harnesses and needs no compaction of the harness's (largest request 125,487 in Pi, 133,680 in OpenCode). (2) The size of a batch: with `protected_tags` 5 the same passes leave a request of about 19,000 tokens behind them and the day is cheaper than the day without the edit by both counts. In day P with `protected_tags` 5 the first commit alone sends 42 percent fewer tokens in Pi and 40 percent fewer in OpenCode, at 37 and 40 percent less priced, and the second commit changes nothing there (the same figures to the token): the request never reaches 65 percent, so the pauses do all the work (largest request 94,739 and 102,875). (3) A later threshold alone does not turn it: at 85 percent with 20 protected tags the batches are as small and the day is still 19 to 22 percent dearer.

**The same at 60 turns** (58 steps; cells `<pi|oc>-…-60`). With no pause and commits 1 and 2: Pi 9,544,822 tokens sent against 11,028,171 (−13.5 %) and 2,940.2k priced against 2,015.6k (+45.9 %); OpenCode −15.2 % sent and +51.8 % priced; with `protected_tags` 5, −33.7 % sent and −10.5 % priced in Pi, −33.6 % and −13.7 % in OpenCode. With a pause ahead of every fifth turn and the first commit alone: Pi −2.4 % sent and −13.4 % priced, OpenCode +0.9 % and −12.5 %; with `protected_tags` 5, −41.4 % and −42.3 % in Pi, −36.5 % and −40.0 % in OpenCode. The longer day costs the default its saving in tokens sent, since the day without the edit is then cut to 17,700 tokens four times by Pi's compaction; the order of the arms stays.

**An agent that drops half.** The matrix's agent names every output. One that names the first output of each step and keeps the second (cells `<pi|oc>-B-offce-N-half`) meets the bar of 65 percent with what it kept, and from turn 10 on nearly every turn serves the one drop that came due: 14 to 16 requests of 50 write 48,000 to 75,000 tokens anew, and the day is 1,743.6k priced in Pi against 803.0k without the edit (+117 %) and 1,753.9k against 898.5k in OpenCode (+95 %), for 0.0 and −9.1 percent of tokens sent. The figures, and what else left that day, stand in `OUTSIDE-explore-engine-takes-kept-outputs`.

**What I would do with it.** If the edit is offered alone, serve its batches where they are free or large: at the cache's idle lifetime as today, and under pressure only down to a low mark (drop every queued output, not only those behind 20 tags) or only from the force band (85 percent) on. The second commit of the prototype does the plain thing (every pass at 65 percent) and is the costly one of the rows above. The same sum holds for the fold on: `B-on` in day N is 1,094.6k priced in Pi against 818.2k for the tip's control, which pays with one refused request and Pi's compaction instead.

**Limits.** The cache is a model of mine: an ideal prefix cache with a break point at the end of every request. A real provider caches to the harness's cache points alone (Pi set 2 and OpenCode 2 to 3 in these requests) and for five minutes or an hour, so every arm's uncached figure is a lower bound, and the prices are Anthropic's ratios, not a bill. Two runs of each cell of the matrix, which differ by at most 80 tokens of 3 to 5 million, and one run of the cells with other settings. The scripted agent drops every output one turn after it used it, which is the most that an agent can ask for.
