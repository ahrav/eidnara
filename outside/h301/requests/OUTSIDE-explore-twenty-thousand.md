OUTSIDE explore: at 20,000 tokens with the four on, OpenCode's session goes on, nothing is refused, and in 98 of 100 turns (27 with a summarizer that shortens) the model answers a request that holds none of the person's typed words

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301 (explore, system), "the small window", default branch at `a611e993f`, host x86_64, Pi 1.10.0 and OpenCode 1.19.6 behind a scripted model; the rig and the day are in `OUTSIDE-explore-table-1`. The matrix's six windows leave a gap between 16,000 and 32,000 tokens, where both plugins' floors lie (16,000 in Pi, 20,000 in OpenCode), so the seven arms ran at 12,000, 20,000 and 24,000 as well (runs `edge` and `edge-b`, 42 cells twice: 40 alike in the turns answered, two apart by one turn, the day's means within 1.3 percent; the cells quoted below also to the hundredth turn whatever was answered, runs `edge-long` and `edge-long-b`).

### What I saw

Turns of 100 in which the model's whole answer was given on a request that held the turn's typed message:

| window, harness | harness alone | none of the four | tool access | memory writes | capture's block | history editing | the four |
|---|---|---|---|---|---|---|---|
| 12,000, Pi | 100 | 100 | 100 | 87 or 88 | 100 | 100 | 2 |
| 20,000, Pi | 100 | 100 | 100 | 100 | 100 | 100 | 100 |
| 24,000, Pi | 100 | 100 | 100 | 100 | 100 | 100 | 100 |
| 12,000, OpenCode | 76 | 0 | 0 | 0 | 0 | 1 | 0 |
| 20,000, OpenCode | 100 | 100 | 100 | 100 | 100 | 100 | 2 |
| 24,000, OpenCode | 100 | 100 | 100 | 100 | 100 | 100 | 94 or 95 |

With the matrix: the four together carry the day from 16,000 tokens on in Pi (98 turns; 100 from 20,000) and from 32,000 on in OpenCode. Under that, one capability at a time still answers 87 to 100 turns in Pi at 12,000 and 90 to 100 in OpenCode at 16,000 without the fold (with the fold alone OpenCode needs 20,000), and the sum does not.

**OpenCode at 20,000, the four on.** The session does not end: 221 model requests in 100 turns, 0 refused, both runs alike. But from turn 3 on (with the fixture's summarizer; the shortening one is below), the request on which the model gives its answer holds no typed word of the person's, not the earlier messages and not the one just sent:

```
$ bun outside/h301/rig/answering.ts outside/h301/runs/edge-long/opencode-all-w20000
edge-long/opencode-all-w20000: 100 turns with an answered request; whole answer on a request with the typed message in 2; the last answered request held no typed word in 98; refused requests 0 of 221; means: request 15873, typed 2, file results 817, summaries 1329, rules in the block 29; summaries begun 108; notices 22; largest request 17088
```

The requests of turns 2 to 4 (`requests.jsonl`, the other fields left out: request, turn, tokens, whether the turn's typed message stands in it, tokens of `<session-history>`, typed tokens):

```
{"i":8,"turn":2,"tokens":15411,"latest":true,"hist":9,"typed":152}
{"i":9,"turn":3,"tokens":15097,"latest":true,"hist":429,"typed":76}
{"i":10,"turn":3,"tokens":16107,"latest":false,"hist":775,"typed":0}
{"i":11,"turn":4,"tokens":16328,"latest":true,"hist":775,"typed":76}
{"i":12,"turn":4,"tokens":15022,"latest":false,"hist":1121,"typed":0}
```

In each turn the first request carries the typed message and gets the model's call of `read`; before the second request, on which the model answers, the fold has taken that message into the summary. Of the mean request of 15,873 tokens, 13,438 are fixed (7,551 OpenCode's own, 5,887 Eidnara's tools, guidance and block), 1,329 are summaries, 817 the file just read, and 2 the person's words. The fold began 106 to 108 summaries in the 100 turns. The reason is arithmetic: the model can use 15,904 tokens (20,000 less the output reserve of 4,096), the fold's line stands at 65 percent of that, 10,338 tokens, and the fixed parts alone are 13,438. No fold can bring the request under its line, so every pass folds all it may.

What the person is shown: 11 times (13 in the second run) "This conversation has reached the model's limit. Eidnara waits for a summary of its beginning before the next request goes out, a minute and a half at most." and as often "There is no summary that makes enough room yet, so the request goes out as it is. If the model refuses it as too long, your message stays in the session: send a short one in a minute, such as \"go on\"." Neither says that the message just typed is answered from a summary, and "its beginning" is not what was folded. With the fixture's summarizer, which repeats its input, the words still stand inside `<session-history>`. With a summarizer that shortens (`outside/h301/rig/short-summary.ts`, 120 characters a record; runs `edge-long-short`, `-b`) the fold has more room and takes the typed message less often, in 27 and 28 of the 100 turns in place of 98, and in those turns the model is handed this in the place of the person's message (turn 4 of the run `edge-long-short-b`, `requests/turn-4-request-12-untyped.json`, the last lines of `<session-history>`):

```
## 8-10 · messages 8 to 10
«s1»TC: read(…/work/notes/part-003.txt); completed; bytes=6541; head="&lt;path&gt;/data/ts; «s3»[turn-0004] Read the next file of the module we are in, say which call you would change first and why, and tell me w
```

The typed message went on: "...what could go wrong if we change the order of the two calls that we talked about before. Keep to what the project's rules say, name the rule that you used, and do not start on the change yet." The request holds none of that. A model that summarizes would hand the agent its own paraphrase of the instruction it is about to act on.

**OpenCode at 24,000, the four on:** 94 or 95 turns answered on the typed message, 5 or 6 not (the turns in which the model also calls `eidnara_search`), 115 or 116 summaries begun in 100 turns, 1.6 typed messages whole in the mean request and 12 percent of it the person's.

**Capture's block alone in OpenCode at 20,000 and 24,000:** the block is in 74 and in 7 of the 100 answered turns, in both runs (`bun outside/h301/rig/blockless.ts outside/h301/runs/edge/opencode-C-w24000`: "93 of 100 answered turns without a rule in the block (turns 8-100); notices at turns 8"). At 24,000, 217 of 233 passes were declined on the byte estimate (20,184 to 45,127 "charged tokens" against 19,904, for requests that counted 14,111 to 21,169 tokens), so the person's rules reached the model in the first seven turns and never again, with one notice that says they come back once a compaction has made room. This is the matter of `OUTSIDE-explore-block-stays-out` at its worst window.

**Pi at 12,000, the four on:** 2 turns answered and the session ends on cut answers (the plugin reads a window under 16,000 as none, and Pi keeps 4,096 tokens free). **OpenCode at 12,000:** OpenCode alone answers 76 turns; with the product, whatever is on, 0 or 1.

### The one rule at these windows

The same bounds as in `OUTSIDE-explore-one-share`, set by the product's own keys, two runs each, OpenCode with the four on (turns answered on the typed message; turns whose answering request held no typed word; summaries begun; rules in the block):

| bounds | at 20,000 | at 24,000 |
|---|---|---|
| tip | 2; 98; 106 to 108; 29 | 94 or 95; 5 or 6; 115 or 116; 29 |
| one share of 20 percent (light surface; block off at 20,000 and 834 tokens at 24,000; summaries 5 and 6.4 percent) | 91; 9; 89; 0 | 98 or 99; 1 or 2; 58; 15 |
| the fold's line over the room (90 and 89 percent) | 44 or 45; 55 or 56; 106 or 107; 29 | 77 or 78; 22 or 23; 95; 29 |
| the share and the line (89 and 85 percent) | 89; 11; 67; 0 | 100; 0; 50; 15 |

So at the smallest window that OpenCode's plugin reads, one share for Eidnara's parts is the difference between 2 and 91 turns answered on the person's words, at the price of the block; the line alone helps at 20,000 and hurts at 24,000.

### Where it stands

- The fold's line: `execute_threshold_percentage` (65) over the window less the output reserve, counted over the whole request.
- The fixed parts: `OUTSIDE-explore-fixed-part-by-capability`.
- The two notices: `packages/opencode-plugin/src/hooks/context/request-ahead.ts` L16 and L19.
- The floors: `packages/opencode-plugin/src/shared/window-geometry.ts` L19 (20,000), `packages/pi-plugin/src/pi-context-limit.ts` L12 (16,000).

### What I would change

1. Before the first request of a session, compare the fixed parts with the fold's line. Where they are over it, the fold cannot do its work at this window with these capabilities, and the person should be told that once, with the numbers and with what to turn off (at 20,000 in OpenCode history editing alone answers 100 turns, and so does each other capability alone).
2. Never fold the message that the open turn began with; where room is short, shorten Eidnara's own parts first (the rule above shows the order that worked: the surface, then the block, then the summaries).
3. The floor in OpenCode at 16,000 (seat h201's) moves the same question to 16,000; it does not answer it.

### Limits

A scripted model, one shape of day; every cell twice, the two runs alike but for one turn in two cells. A turn "answered on the typed message" is the seat's measure; the harness itself reports no failure in these turns. The count of such turns at 20,000 depends on how long the summaries are: 98 with the fixture's summarizer, 27 and 28 with the shortening script; a model's lies where its style puts it. The rule's table was run with the fixture's summarizer.
