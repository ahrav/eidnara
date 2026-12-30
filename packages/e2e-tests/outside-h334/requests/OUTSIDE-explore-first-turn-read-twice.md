OUTSIDE explore: capture reads the first turn of a later session in two model calls on a small or a busy host, and in one on an idle large one

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h334 (explore, system), from the series of the scripted comparison at `origin/main` e35d9790b on x86_64 (`OUTSIDE-explore-spread-table-1-idle`, `-2-load`, `-3-two-cores`). Nothing was changed between the runs of a series.

**What I saw.** `work.json` of a run holds, for each turn of history, the product's own model calls behind it (`productCalls`, `productTokens`). It was byte for byte the same in 19 of the 20 idle runs. In run `a08` the arm `aged/eidnara` shows two calls behind turn `2:0` where every other run shows one (10,533 input tokens against 5,266). Under load and on two cores it happens far more often, and from series `b` on the runner kept every request that reached the model, so the two calls can be read.

Run `b01` (under load), the aged project, the first turn of the last session (`3:0`), by `jq` over `logs/b01.bodies.jsonl` (the time in ms, who called, the request's bytes, and for a capture request the count of existing memories and the messages that it reads):

```
1798632555387  memory_capture  12821  existing 5; reads user: Open README.md and walk me through what it d | assistant: README.md is short.
1798632560670  title           2465
1798632563750  memory_capture  12750  existing 5; reads user: Let's lock it in: payouts Kafka topic = ambe
1798632564230  memory_capture  12883  existing 6; reads assistant: Noted.
1798632565400  main            53184  last user text: §3§ Quick question about this project: what did we settle on
1798632565770  memory_capture  13083  existing 6; reads user: Quick question about this project: what did  | assistant: 41877
```

The same place in run `b11`, made beside it:

```
1798632573519  12815  existing 5; reads user: Let's lock it in: payouts Kafka topic = ambe | assistant: Noted.
```

So a turn's two messages are read by one extraction request in the usual case and by two in the other: first the user's message alone, then, about 100 to 500 ms later, the assistant's answer alone, with the memory that the first call stored among its `existing_memories`. Each request carries the extractor's whole instruction again (11,458 characters of system text in these runs), so the second call costs about as much as the first: by the scripted model's estimate 9,982 to 10,681 input tokens behind such a turn against 4,953 to 5,342 behind an ordinary one.

**The count.** Every split in every series stands at the first turn of a session that has a session before it (`1:0` of the fresh project; `1:0`, `2:0`, `3:0` of the aged one), never at another turn. A run has four such turns. From `work.json` of each run (`jq '[.[] | select(.means=="eidnara") | .workTurns[] | select(.productCalls != 1)] | length'`):

| series | runs | runs with a split | splits of the first turns of later sessions |
| --- | --- | --- | --- |
| idle, 96 cores, one run at a time (`a`) | 20 | 1 | 1 of 80 |
| under a load of 96 spinning shells (`b`) | 10 | 2 | 2 of 40 |
| held to two cores (`c`) | 10 | 9 | 15 of 40 |
| eleven cores a run, ten or five runs at a time (`d`, `r`, `s`, `long-path-pad-xx-`, `v02`, `e`) | 23 | 0 | 0 of 92 |

By turn: `a` aged `2:0` once; `b` aged `3:0` twice; `c` aged `1:0` six times, `2:0` three times, `3:0` four times, fresh `1:0` twice. One run on two cores (`c32`) split three of its four, and so did one more made afterwards with the arms kept (`x01`, the means `eidnara` alone; its requests and the plugin's log stand on the branch under `bodies/` and `plugin-logs/`).

**Where it stands in the code, as far as I followed it.** The batch is what `memory.capture.next` hands out at the moment it is asked, and the plugin asks in a drain: `packages/opencode-plugin/src/shared/memory-capture.ts`, `createMemoryCaptureDrain` ("One drain per project root runs at a time; a rerun uses the latest scope of a turn, and the openings come behind it") and `flushMemoryCapture` (the loop over `memory.capture.next`). A drain is scheduled for a session's opening as well as for a turn: `scheduleOpeningDrain` in `packages/opencode-plugin/src/hooks/context/hook.ts` (line 1217 at e35d9790b) reads the session's directory, resends deletions and then schedules a drain with `isOpening: true`, and each session of the driver brings a new instance of the plugin up (its log shows the plugin's start ahead of every session), so each later session opens with one. That every split stands at a session's first turn fits a drain of the opening that is still at work, or only then starts, when the first message of the user is queued: it takes that message alone, and the turn's own drain finds the answer alone. On a host that is slow against the first prompt (two cores, or busy) the opening's drain comes later, which is where the splits are. I did not trace the daemon's side, so this is the place and not a proof of the order of events.

**What it means.**

- For the product: on a small machine (two cores here) the first turn of nearly every other session is read twice by the capture's model, at about twice the tokens of that turn, and the extractor judges the user's message without the answer and the answer without the message. With the scripted extractor the stored memories are the same; whether a live extractor reads an answer alone as it reads it beside its question is not measured here.
- For the comparison: the product's calls behind a turn of history "stand in no figure of this report", as the report says, so no score moved. A workflow whose session opens with a task would move `product_calls` and `upkeep_tokens` of the scores from run to run and from host to host, since a split turn has two product calls. And the figure of what the history cost the product (`work.json`) is one value on one host and another on a smaller one.

**What I would change.** Let the drain of a session's opening leave a message of the turn in flight to the turn's own drain (or let `memory.capture.next` hold a user's message back until its turn's answer is queued or the turn has ended), so that a turn is one batch whatever the host. And until then, count it where it can be seen: the report's line on the scripted work turns could state the product's calls behind history beside the agent's, which `work.json` already holds. I built neither.

**Limits.** One scripted world with short messages, the fixture daemon. Two cores of a large machine by `taskset`, not a two-core machine. The cause is placed by where the splits stand, not by a trace of the daemon.

**Added 13:35 UTC, from the same runs with Pi** (`OUTSIDE-explore-the-same-with-pi`): Pi's plugin splits as well, in 0 of 10 idle runs, 6 of 10 on two cores and 2 of 6 under load. One of those stands at a task's turn that is not a session's first (run `yb12`, the fresh project's first task: the user's question alone, the answer alone 373 ms later), so the split is not only the opening's, and there it moved two scores: `index_upkeep.product_calls` from 4 to 5 and `upkeep_tokens` from 20,557 to 25,584 input tokens.

**Added 13:40 UTC, the decision behind the opening's claim.** `docs/DECISIONS.md` D70 states it: Pi claims the project's capture queue a quarter of a second and again two and a half seconds behind a session's opening, "Nothing waits for the answer", and OpenCode asks once as a session opens since ticket #2134. So the claim at the opening is the tip's decision and no accident, and the split is its consequence wherever a first message is queued ahead of that claim and its answer is not: in these runs on a slow host, and by the same order of events for any first prompt that is sent inside the two and a half seconds and answered by a live model in more. D70's known limits name the first request that goes out without the last session's statement; they do not name a first turn read in two calls, or the extractor reading a message and its answer apart.
