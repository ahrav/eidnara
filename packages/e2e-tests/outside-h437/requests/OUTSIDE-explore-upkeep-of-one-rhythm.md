OUTSIDE explore: the product's calls and upkeep tokens that a run states are those of one extraction a turn; lived at a pace the product makes 44 to 131 percent of them, and where prompts follow one another within 100 ms a fifth of its calls read the agent's reply alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat outside-h437-fields (explore, fields; for the source's statement O6.2: "calls, tokens and index upkeep"), host x86_64, default branch at `9946d526c0`, release build of `direct_host_fixture` (sha256 `0b709a68...3b59af`) and `eval_runner`, OpenCode 1.19.6, Pi 1.10.0, the repository's scripted model, no provider, no run of record. Driver and runner of `eid-outside/eid-1/outside-h437-fields`; the workflow is my own of ten tasks (23 turns on the fresh project, 25 on the aged one), described in `OUTSIDE-explore-scores-at-rest`.

**What I saw.** The runner keeps every call that an arm's gateways forward, with its times and its request's bytes, and for a call of the extractor the roles of the messages that the request holds (`heard` in a run's `lag.json`). In a run as the driver lives it, with its wait behind every turn, the extractor is called once for each turn, and each call reads one message of the user and the agent's reply to it. In a run of the same workflow at a pace with the wait taken out, the number of calls and what they read are other:

```
$ for r in piz3 lz3 piz0 lz50; do jq -r '[.heard[] | select(.caller=="memory_capture") | (.roles | split(" ") | map(.[0:1]) | join(""))] | group_by(.) | map("\(length) x \(.[0])") | join(", ")' $S/$r/lag.json; done
48 x ua
48 x ua
12 x a, 3 x aau, 6 x au, 15 x u, 17 x ua, 1 x uaa, 3 x uau
13 x a, 11 x au, 13 x u, 7 x ua, 2 x uau, 7 x uaua
```

The lines are of `piz3` (Pi, settled), `lz3` (OpenCode, settled), `piz0` (Pi, paced at 0 ms) and `lz50` (OpenCode, paced at 50 ms), both projects of a run together, 48 turns; `u` is a message of the user and `a` one of the agent. Counted:

| run | harness | wait and pace | calls of the extractor | their request bytes | calls that read no message of the user | bytes of those |
| --- | --- | --- | --- | --- | --- | --- |
| `piz3` | Pi | settled | 48 | 617,547 | 0 | 0 |
| `piz0` | Pi | paced, 0 ms | 57 | 738,992 | 12 | 158,732 |
| `lz3` | OpenCode | settled | 48 | 636,267 | 0 | 0 |
| `lz50` | OpenCode | paced, 50 ms | 53 | 706,954 | 13 | 174,523 |

Each of the 25 calls of the two paced runs that read no message of the user sent 12,506 to 14,211 bytes to read one reply of the agent; the twelve of `piz0` read replies of 5, 6, 14 and 15 characters: answers to tasks, and for the two of 6 characters the reply `Noted.` to a statement. The scripted extractor quotes the user alone, so it stores nothing from such a call; what a model would make of one I did not measure.

By arm, over more runs (`jq -r -f outside-h437/reads.jq` and `calls.jq`; a message is told by a digest of its text; `cut` counts the calls that were still open when their session closed):

| run | harness | held back | wait and pace | project | turns | calls | request bytes | of the settled run's | messages read twice | cut |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `ly3` | OpenCode | 0 ms | settled | fresh, aged | 23, 25 | 23, 25 | 304,097, 332,170 | 100 | 0, 0 | 0, 0 |
| `lr05`, `lr2` | OpenCode | 500, 2,000 ms | settled | fresh, aged | 23, 25 | 23, 25 | 304,097, 332,170 | 100 | not read | 0, 0 |
| `ly0` | OpenCode | 0 ms | paced, 0 ms | fresh, aged | 23, 25 | 11, 12 | 146,984, 160,793 | 48, 48 | 2, 0 | 0, 0 |
| `lp0b` | OpenCode | 0 ms | paced, 0 ms | fresh, aged | 23, 25 | 10, 15 | 134,347, 201,233 | 44, 61 | not read | 0, 0 |
| `ly50` | OpenCode | 0 ms | paced, 50 ms | fresh, aged | 23, 25 | 26, 29 | 344,974, 389,073 | 113, 117 | 2, 1 | 0, 0 |
| `lp50` | OpenCode | 0 ms | paced, 50 ms | fresh, aged | 23, 25 | 27, 30 | 357,960, 402,563 | 118, 121 | not read | 0, 0 |
| `lp250` | OpenCode | 0 ms | paced, 250 ms | fresh, aged | 23, 25 | 19, 22 | 252,018, 293,297 | 83, 88 | not read | 0, 0 |
| `lyd2` | OpenCode | 2,000 ms | paced, 2,000 ms | fresh, aged | 23, 25 | 23, 25 | 304,087, 332,157 | 100 | 3, 4 | 4, 4 |
| `ld2p0` | OpenCode | 2,000 ms | paced, 0 ms | fresh, aged | 23, 25 | 4, 4 | 54,586, 55,329 | 18, 17 | not read | 4, 3 |
| `piy3` | Pi | 0 ms | settled | fresh, aged | 23, 25 | 23, 25 | 295,127, 322,420 | 100 | 0, 0 | 0, 0 |
| `piy0` | Pi | 0 ms | paced, 0 ms | fresh, aged | 23, 25 | 30, 31 | 387,619, 400,326 | 131, 124 | 0, 0 | 0, 0 |
| `piyd05` | Pi | 500 ms | paced, 250 ms | fresh, aged | 23, 25 | 15, 17 | 192,633, 218,255 | 65, 68 | 6, 7 | 4, 4 |

So where a run states `product_calls` of one a row and `upkeep_tokens` to match, a life at a pace costs between 44 and 131 percent of it in these runs: less where messages wait and are read together, more where a turn is read in two calls, one for the user's message and one for the reply, and where a call that a session's close cut is made again in the next session (3, 4, 6 and 7 messages read twice). The 4 calls of each arm of `ld2p0` stored nothing at all (`OUTSIDE-explore-late-is-not-lost`): 54,586 and 55,329 bytes sent for no memory.

**Where it stands.** The scores: `upkeep_cost` and `upkeep_tokens_cost` in `crates/eval-core/src/compare.rs`, over the rows of a record, whose product calls the driver gathers behind its wait (`live`, `productBehind` in `packages/e2e-tests/src/ab-eval/compare.ts`). The product: the plugin hands a typed message to the daemon when it is typed and the turn's remainder at the turn's end, and one drain a project takes what waits (`createMemoryCaptureDrain` in `packages/opencode-plugin/src/shared/memory-capture.ts`; up to `MAX_CAPTURE_BATCH_JOBS` of 32 in `crates/memory-store/src/memory_capture.rs`). Where the driver waits, both halves of a turn wait together when the drain comes; at a pace the drain can come between them.

**For O6.2.** The calls, the tokens and the index upkeep of the product's own work are scored for one rhythm of typing, the slowest, in which no message ever waits and no call is ever cut. Against the statement: a figure of cost that the pace of the prompts moves to between 44 and 131 percent of itself is no figure of the product alone. For it: the two harnesses and the keyed log are untouched by the pace in every count that I read.

**What I would change.** In the comparison, nothing more than the paced run of the prototype and the product's calls of the whole arm beside the rows' (a call that ends behind its turn stands in no row); the prototype's `work.json` states them for each arm since `32516970cd` (`product`, last paragraph). In the product, a question for a ticket of its own, which I did not try: whether a batch that holds no message of the user is worth a call, since it can state nothing that the user said; 25 of the 110 calls of the two paced runs above were such.

**Limits.** Bytes of requests, not tokens of a provider: the scripted model estimates tokens from bytes, and the driver's `upkeep_tokens` are that estimate. One or two runs a setting. With the scripted extractor a call that reads the agent alone returns no memory; a model's answer to it could differ, and so could its cost in output. The counts of the paced runs are of the whole arm, by the gateways; the record of a paced run holds fewer (`OUTSIDE-explore-table-2`, `pcalls`).

**One thing that I tried and that did not show it.** I expected that a turn which takes a model's time would by itself split the extraction in two, the user's message read while the agent still answers and the reply read behind it. It does not: with every answer to a task's agent held back 300 ms and 1,500 ms in settled runs (`--main-delay-ms`; `lm03`, `lm15` in OpenCode, `pim03`, `pim15` in Pi), each of the 48 calls of each run read one message of the user and its reply (`48 x ua` four times). So the split is of the pause between a turn's end and the next prompt. By that pause, in OpenCode, one run each (`lz100`, `lz250`, `lz1000`): at 100 ms 51 calls, `12 x a, 12 x u, 18 x ua, 9 x uaua`, 677,032 bytes; at 250 ms 39 calls, `30 x ua, 9 x uaua`, 520,933 bytes; at 1,000 ms 48 calls, `48 x ua`, 637,611 bytes. In Pi at 250 ms (`piz250`) `48 x ua`. A call that reads the agent alone showed at pauses up to 100 ms in OpenCode and at 0 ms in Pi, and at none of a second: it is a cost of prompts that follow one another at once, as a script's or a queue's do, and not of a person who reads an answer first.

**A second cost of lateness, in the daemon's own words.** Where a statement is stored while the next session is already open, the block at the head of that session's request changes inside the session, and the daemon logs it (host log of the paced run `p0b`, fresh project):

```
2026-12-31T12:20:26Z daemon: first_divergence session=ses_d33f4aa12ffeQ66t60fvbxlEB7 {"index":0,"block_id_old":"eidnara_m0#0","block_id_new":"eidnara_m0#0","kind":"content_changed","approx_token_depth":0}
```

A request whose first block changed has nothing of its earlier requests for a provider's cache to read. The count of such lines in an arm's host log, fresh and aged project: 0 and 0 in each settled run that I counted (`lq3`, `lr0`, `ly3`, `piz3`); 3 and 4, and 3 and 3, in OpenCode paced at 0 ms (`lq0`, `ly0`), which is once in each session that follows one with statements; 1 and 3 at 50 ms (`lp50`); 0 and 1 at 100 and at 250 ms (`lp100`, `lz250`); 0 and 0 at 1,000 ms (`lz1000`); 3 and 4 with the product's calls held back (`lq1`, `lq2` in OpenCode, `piq1` in Pi); 0 and 1 in Pi paced at 0 ms (`piz0`). The scripted model reports no cache figures, so the tokens of a record do not show it; with a provider each such line is one whole request written to the cache anew.

**The same count from the driver's own file.** The prototype's driver at the branch's head states in `work.json`, for each arm, the product's calls of the arm's whole life and their tokens by the arm's gateways (`product`), which until then only my runner's log held. Four last runs of my workflow in that driver, fresh and aged project of the `eidnara` arm (tokens as the scripted model estimates them from the requests' bytes):

```
run   harness   wait and pace   calls    tokens in          tokens out
lt3   opencode  settled         23, 25   126,977, 138,697   4,094, 4,444
lt0   opencode  paced, 0 ms     12, 15   67,306, 84,026     3,446, 3,868
lt50  opencode  paced, 50 ms    27, 29   149,499, 162,499   4,573, 4,945
pit0  pi        paced, 0 ms     34, 30   182,301, 161,936   5,096, 4,909
```

The arms of `none` and `keyed` read 0 calls there in both `lt3` and `lt0`. `lt0` lived all three means at 0 ms: `eidnara` 6 and 6 of 10 with 3 of 3 stale, `keyed` 10 and 10, `none` 1 and 1, where the settled `lt3` reads 10, 10 and 1.

**What the repository already records of the repeats.** `docs/DECISIONS.md` D70 lists among its known limits "the claim of another Pi has the same text read a second time" and "A session that ends while the model call of its opening runs has spent that call"; I read it behind the runs. The messages read twice and the calls that a close cut are those limits, counted; the calls that read the agent's reply alone I did not find recorded. The point for O6.2 stands beside D70: a run whose driver waits counts none of them.
