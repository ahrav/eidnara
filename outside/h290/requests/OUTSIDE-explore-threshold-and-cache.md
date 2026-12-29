OUTSIDE explore: the fold threshold of 65 has a measured figure in no document, and the comparison under the scripted model ranks it the wrong way round, since it counts no cache

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h290 (explore, system), build of the default branch's tip `64398ec5b` on x86_64 (`uname -m`), the release `direct_host_fixture`, OpenCode 1.19.6, Pi 1.10.0. Branch `eid-outside/eid-1/outside-h290-system`.

**What I saw in the documents.** `execute_threshold_percentage` (default 65) decides when Eidnara folds a session's history. The key stands in none of README.md, docs/evaluator.md, docs/DECISIONS.md and docs/ROADMAP.md (`grep -c execute_threshold_percentage` prints 0 for each). The README gives its arithmetic alone ("15 percent of what a session may fill before Eidnara folds it, some 19,500 tokens of a window of 200,000"), says of its own live figure "None of these sessions was long enough for a summary, so the figure says nothing about folded history", and the ROADMAP says of the five live chains "no chain reached a summary". So the default that sets when history is edited, and `compaction.enabled` with it, is on with no measured figure. In the tree's own suites the key is written 37 times: 25 in 13 places, 40 in 11, 65 in 8, and 20, 80, 95 in the other 5 (`rg -o 'execute_threshold_percentage: *[0-9.]+' packages/e2e-tests -g '*.ts' | sort | uniq -c` at the tip).

**The run.** One invented day through the repository's comparison driver (`packages/e2e-tests/src/ab-eval/compare.ts`) under its scripted model (`scripted-model.ts`); the day's long session reads 32 files and, where nothing folds, its largest request is 188,433 bytes in OpenCode (82 percent of the window of 96,000 by the gateway's count) and 146,845 bytes in Pi (76 percent of 80,000), so the day never needs a fold. Variants `base` (65), `threshold-half` (32.5), `compaction-off`; rig `packages/e2e-tests/outside-h290/day.ts`, tables `outside/h290/tables/day3-table-*.tsv` and `day3-cache.txt` on my branch:

    cd packages/e2e-tests
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<dir> bun outside-h290/day.ts <run dir> --variant threshold-half
    bun outside-h290/table.ts <runs root> opencode aged

All three answer 4 of 4 tasks in both harnesses. What the day sent (base: 8 runs in OpenCode, 6 in Pi, the figures of the agent's requests equal in every run; the others 3 and 2 runs):

| the day's project | OpenCode 65 | OpenCode 32.5 | OpenCode no fold | Pi 65 | Pi 32.5 | Pi no fold |
|---|---|---|---|---|---|---|
| summarizer calls | 6 | 13 | 0 | 4 | 11 | 0 |
| bytes sent to any model, counted as the comparison counts them | 9,567,523 | 8,157,362 (-14.7%) | 9,767,455 (+2.1%) | 6,813,050 | 5,536,059 (-18.7%) | 6,847,340 (+0.5%) |
| daemon's processor time, ms | 5,238 | 8,310 | 2,510 | 4,193 | 6,715 | 2,595 |
| characters of the agent's requests | 8,390,089 | 6,338,367 | 9,149,981 | 5,849,532 | 3,913,318 | 6,252,284 |
| of them repeated from the request before, from its first character on | 8,016,114 | 5,918,365 | 8,957,199 | 5,539,211 | 3,508,790 | 6,096,731 |
| new characters | 373,975 | 420,002 | 192,782 | 310,321 | 404,528 | 155,553 |
| priced: 0.1 a repeated character, 1.25 a new one, 1 a byte of a summarizer call | 1,822,632 | 2,302,641 (+26%) | 1,136,698 (-38%) | 1,302,494 | 1,880,950 (+44%) | 804,114 (-38%) |

By the comparison's own count the order is 32.5, then 65, then no fold. Once a request's repeated beginning costs a tenth, as a provider's cache prices it, the order turns round: no fold, then 65, then 32.5. Every record of the comparison holds `"cache_read":0,"cache_write":0` for every call (`jq '.model_calls[] | {cache_read, cache_write}' records/*.jsonl`), because the scripted model reports `inputTokens`, `outputTokens` and `totalTokens` alone (`scripted-model.ts`, `streamed`); `docs/evaluator.md` gives the record's form both members ("`tokens_in` leaves out the cached tokens"). So the `tokens` score of a scripted comparison would reward a lower threshold, and a threshold change that is worse under a cache would pass it as a gain. Nor would the score weigh a cache figure that a live model reports: `tokens_of` in `crates/eval-core/src/compare.rs` adds each call's `tokens_in`, `cache_read` and `cache_write` into the one `tokens_in` of the score.

**The curve, and a day that needs its fold.** The same two counts at five thresholds, on the day above and on a longer one; each cell was run at least twice, the table holds one run, and the other lies within 1 percent of it in both counts but for one cell (Pi at 50 on the day: 6 summarizer calls against 7, counted 3 percent and priced 10 percent lower). The longer day (`--reads 48`) has a long session that passes the window where nothing folds: there OpenCode with `compaction.enabled` false ends in "prompt is too long: 96963 tokens > 96000 maximum" at the 46th turn of that session, and Pi falls back on its own compaction (4 calls, and 3 of 4 tasks, since the scripted model has no answer for that call either). All other cells answer 4 of 4.

| threshold | 32.5 | 50 | 65 | 80 | 90 |
|---|---|---|---|---|---|
| the day, OpenCode: summarizer calls | 13 | 11 | 6 | 4 | 0 |
| bytes as the comparison counts them | 8,149,111 | 9,008,995 | 9,571,945 | 10,333,812 | 10,144,131 |
| priced as a cache prices them | 2,302,641 | 2,217,940 | 1,823,942 | 1,645,057 | 1,178,617 |
| the day, Pi: summarizer calls | 11 | 7 | 4 | 2 | 0 |
| bytes as the comparison counts them | 5,537,319 | 6,319,597 | 6,810,339 | 7,146,710 | 7,005,560 |
| priced as a cache prices them | 1,880,950 | 1,543,404 | 1,300,137 | 1,118,781 | 821,634 |
| the longer day, OpenCode: summarizer calls | 19 | 18 | 10 | 6 | 5 |
| bytes as the comparison counts them | 11,691,465 | 13,227,300 | 14,278,774 | 15,563,366 | 16,071,770 |
| priced as a cache prices them | 3,352,253 | 3,443,541 | 2,749,457 | 2,561,312 | 2,466,501 |
| the longer day, Pi: summarizer calls | 18 | 9 | 8 | 6 | 4 |
| bytes as the comparison counts them | 8,255,429 | 9,099,202 | 10,699,425 | 11,798,838 | 12,330,171 |
| priced as a cache prices them | 2,990,147 | 2,089,314 | 2,229,635 | 2,175,681 | 1,961,096 |

In all four rows of bytes the count rises with the threshold (but for the last step of the day, where 90 folds nothing); in all four priced rows it falls from 32.5 to 90, by 26 to 56 percent, with one step out of line in each of the two longer rows. On the longer day, which cannot do without a fold, 90 is priced 10 percent under 65 in OpenCode and 12 in Pi, and counted 13 and 15 percent over it.

**The prototype.** 16 lines in `packages/e2e-tests/src/ab-eval/gateway.ts` on my branch, behind the variable `H290_CACHE`: for each request of the agent the gateway lays tools, system and messages in the order a cache reads them and counts the characters that repeat the request before from the start. That is the most a cache could read, not what one reads: it knows no breakpoints and no lifetime. The summarizer's calls are priced whole here; were the 74,226 bytes of system prompt that each of them carries read from a cache as well, the three OpenCode figures would be about 1,488,600, 1,501,000 and 1,136,700, which leaves 32.5 level with 65 and no fold still 24 percent under both.

**What the run does not show.** Whether a summary loses what a later task needs: the scripted summarizer copies the messages' words, so no variant lost a task. A live provider's cache, its breakpoints and its five minutes.

**What I would change.** (1) Have the scripted model, or the gateway under it, report a cache figure by this prefix count, so that `cache_read` and `cache_write` of a scripted record are no longer 0 and a default whose trade is the cache can be read at all; the record's `run.work_turns`, which holds the requests of the history, has `requests`, `request_bytes` and `input_tokens` and no member for a cache, so the form needs one there as well. (2) Have `compare-score` state the three figures apart, so that a reader can price them. (3) Then run the threshold as a comparison of record: 65 against a higher value on a day that fits its window and on one that does not; the tree's own `cache-stability.test.ts` already runs at 80. (4) Until then, my table carries `execute_threshold_percentage` and `compaction.enabled` as on with no figure in any document.
