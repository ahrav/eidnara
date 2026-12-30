OUTSIDE explore: on a small window a capability turned on ends a session that the harness alone carries (Pi at 8,000 tokens, OpenCode at 16,000), and no surface says why

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301 (explore, system), "the small window", default branch at `a611e993f`, host x86_64, Pi 1.10.0 and OpenCode 1.19.6 behind a scripted model; the rig and the day are in `OUTSIDE-explore-table-1`, the whole tables in `OUTSIDE-explore-table-2` and `-3`. Both runs of the build give the same counts.

### What I saw

Turns answered of the day's 100 (a turn is answered when the model's whole answer was given on a request that held the turn's typed message; a cell ends at five unanswered turns in a row):

| window, harness | harness alone | product, none of the four | tool access | memory writes | capture's block | history editing | the four |
|---|---|---|---|---|---|---|---|
| 8,000, Pi | 31 | 9 | 1 | 0 | 0 | 1 | 0 |
| 16,000, Pi | 100 | 100 | 100 | 100 | 100 | 100 | 98 |
| 8,000, OpenCode | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 16,000, OpenCode | 100 | 100 | 100 | 90 | 100 | 9 | 2 |
| 32,000 and above, both | 100 | 100 | 100 | 100 | 100 | 100 | 100 |

**Pi at 8,000.** Pi alone limps (31 answered of 82 tried). Each single capability takes that to 0 or 1, and the product with none of the four to 9. The mechanism is Pi's and the room is Eidnara's: pi-ai 1.10.0 keeps 4,096 tokens of every window free (`CONTEXT_SAFETY_TOKENS`, `clampMaxTokensToContext` in `dist/api/simple-options.js`) and sends `max_tokens = window - input - 4,096`, at least 1, so a request of more than 3,904 tokens gets an answer of one token; before the first answer it counts the input at 3.5 characters a token. Pi's own system text and tools are 1,468 tokens, and Eidnara's fixed part is 449 with none of the four, 842 to 1,968 with one, 4,205 with all. With the four on, 13 of 13 requests of the session carried `max_tokens: 1` (`jq -r 'select(.phase=="session" and .kind=="main") | .maxTokens' r1/pi-all-w8000/requests.jsonl | sort | uniq -c` prints `13 1`). At 16,000 the same squeeze still shows with the four on: 13 turns had an answer cut at the limit and 2 were lost, against 4 and 0 with Pi alone.

What the person is shown in Pi at 8,000 with the four on: the footer `eidnara: 5.8K (--) · on` (no percent, since the plugin reads a window under 16,000 tokens as none), Pi's compaction marks, and `Truncated response recovery failed after one compact-and-retry attempt.` `/eidnara-status` has no line on the window. Nothing names the window, Pi's margin or Eidnara's 4,205 tokens.

**OpenCode at 16,000.** OpenCode alone and the arms without the fold answer 90 to 100 turns, since OpenCode compacts by itself (49 to 567 times). With history editing on the session ends: 9 turns answered and none after turn 16 with `H` (12 requests refused by the provider: `prompt is too long: 16009 tokens > 16000 maximum`), 2 turns and none after turn 2 with `all` (5 refused; `prompt is too long: 17481 tokens > 16000 maximum`). With the fold on OpenCode's own compaction is off, and the plugin reads a window under 20,000 tokens as none, so no fold begins before the provider refuses: in `H` no summary stood in a request before the first refusal at turn 6, the day's 8 summaries came behind it, and the requests stood between 14,414 and 17,573 tokens from there on. This is seat h201's finding (a floor of 16,000 in both plugins, its commit `6c28df46d`), and it stands on the default branch; the capability table adds which switch decides it: at 16,000 history editing is the one capability that ends the session, and the person who turns it off keeps the session. What the person is shown: the provider's refusal in the turn, and no word of Eidnara's.

**OpenCode at 8,000.** Nothing answers, with or without the product: OpenCode's own 7,551 tokens leave no room for one turn, and it compacts and asks again without end (the rig stops a turn at its sixty-first request; 305 model requests in five turns).

### Where it stands

- `packages/pi-plugin/src/pi-context-limit.ts` L12, `MIN_SANE_LIMIT = 16_000`; `packages/opencode-plugin/src/shared/window-geometry.ts` L19, `MIN_SANE_LIMIT = 20_000`: under the floor a declared window is taken for a torn read.
- Eidnara's fixed part by capability: `OUTSIDE-explore-fixed-part-by-capability`.
- Pi's margin is Pi's own code (`node_modules/.bun/@earendil-works+pi-ai@1.10.0*/node_modules/@earendil-works/pi-ai/dist/api/simple-options.js`).

### What I would change

1. At a session's start, compare what is fixed with what the model declares, and say it once where the conversation is left less than a stated room: the window, the harness's own part where the plugin can count it, Eidnara's part by capability, and what is left. For Pi the room is the window less 4,096. A person on a model of 8,000 or 16,000 tokens then knows which capability to turn off, which the table shows is enough to keep the session at 16,000 in OpenCode.
2. Seat h201's floor in OpenCode, so that a declared window of 16,000 is read; the table's `H` and `all` rows at 16,000 are the cells that it would change.
3. A declared window under the floor is shown as unread in the footer and the status with the floor's number, in place of `(--)`.

### Limits

A scripted model whose answer is 145 tokens and whose day reads files of 1 to 6 KB; a day of smaller tool results would let Pi alone answer more than 31 turns at 8,000, and the order of the arms would stay. Two runs alike. Pi's reserve and recent-tokens settings at windows up to 32,000 are the seat's (the output limit and a quarter of the window), since Pi's defaults do not fit such a window.
