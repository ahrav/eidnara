OUTSIDE use: "/eidnara-status says why" and it does not, where the summarizer model's name cannot be called

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0, a scripted Bedrock peer. One run of each state, two turns each.

**How a person gets there.** `eidnara setup` without a terminal prints: "To set the summarizer model without one, write history_summarizer.model into …/.config/eidnara/eidnara.jsonc." The sentence gives no form for the value. I wrote the model's name two ways that a person would (the full name `amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0` works).

**State 1: the Bedrock id with no provider in front**, `"history_summarizer": { "model": "us.anthropic.claude-haiku-4-5-20251001-v1:0" }`. Pi opens with no notice. I typed "We indent with tabs." Then:

```
/eidnara-memory-mark list
## Eidnara Memory
…/w/c8/repo has no memory to list yet: 2 messages wait to be read for memory, the oldest since Dec 30, 2026, 1:01 AM. /eidnara-status says why. A rejected memory is not listed, and files that a session named are no part of this list.

/eidnara-status
**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 2 messages wait to be read for memory, the oldest since Dec 30, 2026, 1:01 AM. A long one counts as several. One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour.
```

The status has no other line on memory or on the model (its other lines: Module Cache, Tail Hygiene, Memory Project "Memories: 0"). The reason stands in one place, which neither sentence names: `eidnara doctor --harness pi` prints "WARN The daemon cannot call us.anthropic.claude-haiku-4-5-20251001-v1:0, which history_summarizer.model names, so it does not use it to fold history and sort memories. It calls Anthropic, OpenAI, Google and Amazon Bedrock. Run `eidnara setup` and answer `Choose a summarizer model`." That advice cures (table row 1).

**State 2: a provider and a short name**, `"model": "amazon-bedrock/haiku"`. After the first turn Pi notifies: "Eidnara could not read your last messages for memory: the model's provider gave no answer. What still waits is tried again. `/eidnara-status` says how many." The scripted provider's log for the cell holds 1 request, the conversation's own; no request for memory was sent, so no provider was asked. `/eidnara-status` says how many ("4 messages wait to be read for memory") and no reason; the list again says "/eidnara-status says why."; `eidnara doctor --harness pi` ends "Summary: PASS 9 / WARN 0 / FAIL 0". The plugin's log alone has "WARN memory capture remains pending: Native memory capture: provider_unavailable". The README says of such a name that Eidnara "says in the session and in `/eidnara-status` which name Pi does not have"; at the tip neither names it.

So in both states the person is sent from the list to the status and stands there with a count and no cause: 2 of 2 states, 0 words on the model in the status. In state 2 the notice names a cause that the request log refutes, and the doctor passes.

**Where.** The list's line: `packages/opencode-plugin/src/shared/memory-list.ts` near line 459 ("/eidnara-status says why."). The status's memory line: `packages/opencode-plugin/src/shared/memory-capture.ts` (the builder of "**Memory:**"). The notice: the capture failure path that maps `provider_unavailable` to "the model's provider gave no answer". The no-terminal sentence: `packages/cli/src/commands/setup.ts` line 92.

**What I would change.** The sentences that would have been true. In the status: "Memory waits: Pi has no model named amazon-bedrock/haiku, which history_summarizer.model names. Name it as Pi's model list does, for example amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0, or run `eidnara setup`." In the no-terminal sentence: "write history_summarizer.model into <file>, as provider/model in the form your harness lists it". And the doctor's WARN of state 1 for state 2 as well.

Records: `~/research/outside/out/c8-06-model-us.anthropic.claude-haiku-4-5-20251001-v1_0.txt`, `c8-06-model-amazon-bedrock_haiku.txt`, and the peer's log of the cell under `peer-logs/`.
