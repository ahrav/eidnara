OUTSIDE explore: with the fold on and a model that reasons, a day of tool output is summarized a turn at a time and every turn's request is new to the cache

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h293 (explore, system), from the control arm of the bet "the edit without the summary", run with a scripted agent that reasons. It is a measurement of the tip as shipped, and it is the other half of the bet's question: what the summary costs where the edit cannot work.

**The run.** Build of origin/main 619d64fd7 by the README's Install block, Pi 1.12.0, OpenCode 1.19.6, x86_64. The day of `OUTSIDE-explore-table-requests-1` (25 turns, two tool outputs of 6,560 tokens a turn), with the scripted agent answering each "STEP n" by a reasoning block and its tool calls and no text beside them, as a model with thinking on does. By the README (lines 155 to 157) the output of such a step "stays until a summary covers it, whoever asks for the drop". Cells `<pi|oc>-T-on-N-reasons` (the fold on, no pause), `-T-on-P-reasons` (four pauses longer than `cache_ttl`), against `-T-offc-N-reasons` and `-T-offc-P-reasons` (the fold off: the harness compacts); `bash matrix-reasons.sh`; tables `out/pi-reasons.md`, `out/oc-reasons.md` on the branch `eid-outside/eid-1/outside-h293-system`.

**What I saw.**

| Cell | tokens sent | largest request | uncached | priced (1.25 × uncached + 0.1 × cached) | the other calls |
| --- | --- | --- | --- | --- | --- |
| Pi, fold off, no pause | 4,362,208 | 178,871 | 321.4k | 805.5k | Pi's compaction, 2 calls, 14.8k tokens |
| Pi, fold on, no pause | 4,306,754 | 112,605 | 1,736.4k | 2,427.1k (3.0 times) | History Summarizer, 17 calls, 360.2k tokens |
| Pi, fold off, four pauses | 4,362,208 | 178,871 | 626.8k | 1,156.7k | Pi's compaction, 2 calls, 14.8k |
| Pi, fold on, four pauses | 4,334,672 | 121,096 | 1,733.4k | 2,426.5k (2.1 times) | History Summarizer, 16 calls, 339.4k |
| OpenCode, fold off, no pause | 4,922,012 | 181,437 | 356.1k | 901.4k | OpenCode's compaction, 2 calls, 29.5k |
| OpenCode, fold on, no pause | 5,476,395 | 156,422 | 1,318.9k | 2,064.1k (2.3 times) | History Summarizer, 7 calls, 148.4k |
| OpenCode, fold off, four pauses | 4,920,344 | 181,437 | 746.3k | 1,350.0k | OpenCode's compaction, 2 calls, 29.5k |
| OpenCode, fold on, four pauses | 5,347,282 | 163,243 | 1,445.0k | 2,196.2k (1.6 times) | History Summarizer, 7 calls, 146.9k |

In Pi the summarizer is first called in turn 8, when the request passes 65 percent of the usable window, and then in 16 of the 17 turns behind it: its requests are 80,359 to 87,651 bytes, of which about 18,400 tokens are its own instructions and are shared from one call to the next, and each answer covers six to ten messages (`history_segment start="1" end="8"`, `start="9" end="14"`, `start="15" end="20"`, … `start="103" end="108"`). From turn 9 on the first request of each turn shares only the system prompt with the request before it: turn 9, 98,735 tokens of which 4,409 shared; turn 10, 98,789 of which 4,457; turn 11, 99,006 of which 4,497; turn 13, 92,516 of which 4,554. Each new summary stands at the head of the request, so the roughly 95,000 tokens behind it are written to the cache again, turn after turn. The request itself stays near 100,000 to 112,000 tokens and nothing is refused.

The same agent without reasoning does not show it. With the fold on and pauses (`pi-T-on-P`) there are 4 summarizer calls and the day is priced 1,190.5k against 1,153.1k; with no pause no summary is made at all (finding `OUTSIDE-explore-fold-on-drops-nothing-without-a-pause`). And an agent that does not reason and asks for no drop shows the same as the one that reasons (`pi-T-on-N-nodrops`: 17 summarizer calls of 355.2k tokens, 1,742.2k uncached, 2,434.5k priced; `oc-T-on-N-nodrops`: 7 calls, 1,044.6k uncached, 1,721.9k priced). So the controls bracket the fold under a full window: where drops are queued, nothing is summarized and nothing is dropped until a pause; where none is queued or none can be served, a summary is made every turn.

**Why, as far as I read it.** The summarizer's trigger looks at the window as it would stand once the queued drops are served (`projected_post_drop_percentage`, `crates/daemon/src/lib.rs:20608`, read at `crates/daemon/src/boundary.rs:864` and `:919`) and at what is left to summarize behind them. With reasoning steps no output can be dropped, so every output counts, about 13,000 tokens a turn against a bar of about 15,000, and a run is due nearly every turn once the window stands at the threshold. Each published segment is rendered at the next pass, because at the threshold every pass is an execute pass (`scheduler::decide`, `crates/daemon/src/scheduler.rs:673`; `classify`, `crates/context-core/src/lib.rs:80`), and a segment enters at m1, ahead of the whole tail. The fold then holds the window just under the threshold, so the next turn stands at it again.

**What I would change.** The same rule that the drop needs (`OUTSIDE-explore-cache-cost-of-a-drop`): under pressure, fold in large steps down to a low mark and then leave the window alone until it is full again, so that one rewrite of the cache buys many turns. In the plain day the drops rewrite 268k tokens more than the day without them at 20 protected tags and 51k more at 5 (`pi-B-offce-N`, `-pt5`). I did not run a low mark for the fold, since it has no setting.

**Limits.** A scripted model whose every step is reasoning and tool calls alone, which is the worst case of a model that reasons; a scripted summarizer that answers at once (a real one takes seconds, so fewer runs fit into a turn and the summaries arrive later); tokens as bytes/4; an ideal prefix cache of mine, cold behind a pause; input tokens alone, the summarizer's calls beside the priced sum. One run a cell; where the matrix of the bet was run twice, two runs of a cell without the summarizer differ by at most 80 tokens of 3 to 5 million, and a cell in which the summarizer runs differed by 1.0 percent.
