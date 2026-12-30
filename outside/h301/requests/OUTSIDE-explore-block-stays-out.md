OUTSIDE explore: at 32,000 tokens the memory block leaves whole and stays out for up to 11 answered turns after room is back, on a byte estimate twice the model's count

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301 (explore, system), "the small window", default branch at `a611e993f`, host x86_64, OpenCode 1.19.6 and Pi 1.10.0 behind a scripted model; the rig and the day are in `OUTSIDE-explore-table-1`. The arm is `C`: the `<project-memory>` block on (29 rules, 1,392 tokens), no tool of Eidnara's listed, the fold off (`compaction.enabled: false`), so the harness's own compaction holds the window, as the README says.

### What I saw

Of everything Eidnara adds, the block with the person's standing rules is the one part that leaves a request, and it leaves whole: from 29 rules to 0. In OpenCode at a window of 32,000 tokens the model answered 24 of 100 turns without one rule of the person's (13 of 100 in the second run of the same build), while the 1,586 tokens of Eidnara's guidance stood in all 100. The person is told once, at the first leaving; the later leavings and the returns are not announced. And the block does not come back when room is back: after OpenCode's compaction at turn 66 had taken the request from 28,672 to 16,227 tokens of the 27,904 the model can use, the block stayed out for the nine answered turns 66 to 74 and came back only behind the next compaction at turn 75.

```
$ bun outside/h301/rig/blockless.ts outside/h301/runs/r1/opencode-C-w32000
opencode-C-w32000: 24 of 100 answered turns without a rule in the block (turns 15, 35, 64-74, 84-94); notices at turns 15
$ bun outside/h301/rig/blockless.ts outside/h301/runs/r2/opencode-C-w32000
opencode-C-w32000: 13 of 100 answered turns without a rule in the block (turns 15, 55, 84-94); notices at turns 15
$ bun outside/h301/rig/blockless.ts outside/h301/runs/r1/pi-C-w32000
pi-C-w32000: 2 of 100 answered turns without a rule in the block (turns 73, 90); notices at turns 41
```

The requests of turns 66 to 68 in `r1/opencode-C-w32000/requests.jsonl` (turn, tokens by the model's count, bytes of the request's body, rules in the block):

```
[66,27694,112924,0] [66,28672,116524,0] [66,16227,67589,0] [67,16444,68649,0] [67,18315,75574,0] [68,18531,76634,0] [68,18954,78156,0]
```

The plugin's log of the same cell says why (`r1/opencode-C-w32000/plugin.log`, 63 passes declined in the day):

```
pass declined: invocation_budget (68494 charged tokens, 29004 counted, over 27904, growing from 187128 to 191781 bytes, under opencode-heuristic utf8-bytes-div-3.5-v1)
pass declined: invocation_budget (35078 charged tokens over 27904, growing from 93563 to 98216 bytes, under opencode-heuristic utf8-bytes-div-3.5-v1)
pass declined: invocation_budget (35962 charged tokens over 27904, growing from 96037 to 100690 bytes, under opencode-heuristic utf8-bytes-div-3.5-v1)
```

The first line is the leaving that the notice names: the count itself was over (29,004 against 27,904). The second is the first pass behind the compaction: 98,216 bytes of OpenCode's message array, divided by 3.5 and raised by a quarter, give 35,078 "charged tokens", and the request that then went out was 16,227 tokens by the model's count. The estimate is 2.2 times the count, so the block is refused at 58 percent of the usable window, and it stays refused until a compaction brings the bytes under the line.

The notice (`overLimitNotice`) says: "They come back with a later message that leaves room, or once a summary or a compaction has made room." In this run a compaction had made room and they did not come back for nine turns.

### Where it stands

- `packages/opencode-plugin/src/hooks/context/invocation-budget.ts`: `BYTE_BUDGET_BYTES_PER_TOKEN = 3.5`, `chargeInvocation`, and `validateInvocation`, whose own comment says the estimate "reads a tool's metadata, an image's base64, and the JSON around each message as text, so a long session passes it well before its tokens do". The limit is judged by `countedTokens` "where the caller has them".
- Why the caller has none behind a compaction, as read from the code and not proved by a changed build: `countSince` in `packages/opencode-plugin/src/hooks/context/transform-session-client.ts` L1974 answers no count where the session is compacted (`source.isCompacted()`) and the plugin holds no record of what the counted request carried, and a declined pass, which goes out as the harness's own array, leaves no such record. So one decline in a compacted session hands the next pass to the byte estimate, which declines again. Of the 63 declines of the cell, 7 state a count (the request was over by the model's own count) and 56 state the charge alone.
- `MIN_GROWTH_LIMIT = 48_000` in the same file: under a limit of 48,000 tokens a candidate over the line gets no share at all, so this is a small-window matter by construction.
- `packages/opencode-plugin/src/hooks/context/transform-session-client.ts` L1128 to L1137, `overLimitNotice`, "Shown once in a session".
- In Pi the same arm lost the block in 2 answered turns at 32,000 and in none at 16,000, with one notice each.

### What I would change

1. Behind a compaction of the harness, judge the next pass by a count and not by the bytes: the usage of the compaction's own answer, or the count of the first request behind it, is at hand one request later; until then an estimate that is calibrated on the session's own ratio (bytes of the last answered request against its counted tokens, 4.2 to 5.8 here) in place of the fixed 3.5.
2. Where the block must give way, shorten it from its end in place of taking it whole, so that the first rules still reach the model; the block is the person's own text, and the guidance and tool definitions beside it are not.
3. Say the leaving each time in the footer or once more per leaving, since the person otherwise has no way to know that turns 64 to 74 ran without the rules.

### Limits

One day, one size of block, a scripted model; two runs of the build (24 and 13 turns). At 24,000 tokens, between the matrix's windows, the same arm lost the block in 93 of 100 answered turns, from turn 8 to the day's end, with one notice (runs `edge` and `edge-b`, both alike; `OUTSIDE-explore-twenty-thousand`). The ratio of bytes to tokens depends on the content: this day's file results are English lines with line numbers. With the fold on and the block on (`all`) no answered turn lost the block in the nine cells that answered turns from 16,000 (Pi) and 32,000 (OpenCode) up, since the fold keeps the request under its line; the matter is the block beside the harness's own compaction.
