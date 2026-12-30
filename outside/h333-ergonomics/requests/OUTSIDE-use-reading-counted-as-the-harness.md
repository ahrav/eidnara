OUTSIDE use: with `memory.statement_reading.enabled` on, the comparison counts the product's reading request among the harness's own calls: `calls` reads 10 against 5 and `tokens` 15 percent more in Pi, and `product_calls` stays 5

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h333 (use, ergonomics; bet "the defaults on trial"). Build of the default branch's tip `e35d9790bf180de42d7945097c2d78759d98acc8` on x86_64 (`uname -m`), release `direct_host_fixture`, OpenCode 1.19.6, Pi 1.10.0, the repository's scripted model. Kit on `eid-outside/eid-1/outside-h333-ergonomics`.

**What I saw.** The README says of the statement reading, which is off by default: "It normally adds one model request for each whole message it reads." The report's reading aid says: "`calls` and `tokens` are the harness's own, for the tasks alone ... The product's own stand under `product_calls` and `upkeep_tokens`". With the reading turned on in the arm `eidnara` (my hook lays `{"memory":{"statement_reading":{"enabled":true}}}` over the arm's file and the daemon's), the page books the reading's request as the harness's:

| run (`harbor-day`, arm `eidnara`, fresh project) | `calls` | `tokens` | `index_upkeep` product_calls | `upkeep_tokens` |
|---|---|---|---|---|
| OpenCode, control | model_calls 5, tool_calls 0 | tokens_in 111,897, tokens_out 419 | 5 | tokens_in 27,078 |
| OpenCode, reading on | model_calls 10, tool_calls 0 | tokens_in 119,444, tokens_out 859 | 5 | tokens_in 27,078 |
| OpenCode, reading and `changes` on | model_calls 15, tool_calls 0 | tokens_in 126,861, tokens_out 1,299 | 5 | tokens_in 27,078 |
| Pi, control | model_calls 5, tool_calls 0 | tokens_in 43,507, tokens_out 419 | 5 | tokens_in 26,116 |
| Pi, reading on | model_calls 10, tool_calls 0 | tokens_in 50,092, tokens_out 859 | 5 | tokens_in 26,116 |
| Pi, reading and `changes` on | model_calls 15, tool_calls 0 | tokens_in 56,545, tokens_out 1,299 | 5 | tokens_in 26,116 |

The record's rows say whose each call is:

    tail -n +2 <scratch>/r/reading-on_______-p/records/pi-fresh-eidnara.jsonl | head -2 | jq -c '{task, calls: [.model_calls[] | [.owner, .tokens_in, .tokens_out]], up: .upkeep.index.product_calls}'
    {"task":"task-001","calls":[["harness",8496,86],["harness",1320,88],["product",5228,131]],"up":1}
    {"task":"task-002","calls":[["harness",8593,86],["harness",1308,88],["product",5217,131]],"up":1}

The second `harness` call of 1,320 tokens is the reading; the control's row holds the first and the third alone.

**Why it matters.** The statement reading is the one default of the README that stands off with a measured reason beside it (66 against 74 percent, D11). A person who turns it on to measure it again with the comparison reads a harness that makes twice the calls and, by a bound on `calls` or `tokens` against `none`, a cost of the harness; the score that is there for the product's own calls shows nothing. The same holds for any call of the product that `callerOf` does not know by its text.

**Where it stands.** `packages/e2e-tests/src/bedrock-peer/answers.ts` (`callerOf` knows `memory_capture`, `memory_classifier`, `context_researcher` and `history_summarizer` by words of their prompts, and calls the rest `conversation`), `packages/e2e-tests/src/ab-eval/gateway.ts` (`classify`), `packages/e2e-tests/src/ab-eval/compare.ts` (`modelCall`: `owner` is `product` for a call at the daemon's gateway or of a caller in `PRODUCT_CALLERS`, else `harness`).

**What I would change.** Tell the owner by the road and not by the prompt's words: a call that the harness's process makes for the plugin (capture's extraction, the reading) carries a mark that the plugin sets, as a session or agent name of its own, and the gateway books by that mark; or add the reading's prompts to `callerOf` and a test that fails where a request of the plugin's own session falls to `conversation`.

**What this leaves unestablished.** The scripted model has no answer for the reading's request, so whether the reading then changed what capture stored is not shown (stored memories 5 and 7 as in the control). The reading alone was run in both passes with the same figures but for the run name's length; `changes` once.
