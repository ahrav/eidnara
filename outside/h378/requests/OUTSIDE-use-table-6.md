OUTSIDE use: result table, part 6 (the other half of D29's known limit: Eidnara's own selection, with and without summaries)

## What I need

Nothing. This is an outside seat's result table for the lead. It belongs to `OUTSIDE-use-the-record-knew` and to part 4.

## What I have

Seat h378 (use, usability; O5.3); x86_64; scripted provider; OpenCode 1.19.6.

D29 of `docs/DECISIONS.md` says of an answer typed into the question tool: "a drop of it still applies, and the selection by age and at an emergency can take it too". The seat's prototype closes the first half, the agent's drop. For the second half I ran the session of walk B twice with no call of `eidnara_reduce` at all, to see whether Eidnara takes the answer by itself (`walk/walk-b.ts` with `H378_MODE=reduce H378_NODROP=1`).

| run | build | turns under pressure | the provider's count as reported | summaries | `wallaby-1013`, the typed answer, in the request | what `/eidnara-status` says at the end |
|---|---|---|---|---|---|---|
| with the campaign's summarizer script (`records/walk-b-nodrop`; part 4) | `7230f25668` | 16 | up to 21,000 of a window of 30,000 | published | 1 in every request: in the `question` tool's result until turn 15, in `<session-history>` at turn 16, where a fold took its turn | `Pending: 0 drops, 55 tags`; `HARD coverage_fold ×2, HARD pressure_refold ×3, SOFT selection ×1` |
| with a summarizer that gives no usable summary, `H378_NOSUMMARY=1 H378_TOP=29000` (`records/tip2-walk-b-nodrop-nosummary`) | `f33db02f65` | 20 | up to 29,000 of 30,000 | none: `Firings 7, published 0`, `validation rejected 7`, then `no fire: backoff` | 1 in every request, in the `question` tool's result; the request of turn 20 holds all 63 messages | `Usage: 29,000 / 22,500 tokens`; `Pending: 0 drops, 63 tags`; `HARD first_render ×1, SOFT+ - ×32` |

In neither run did Eidnara's own selection take the answer, the printed line or the log (the counts of all three stay as they were, turn for turn). So I did not reach the second half of D29's limit: these two runs do not show when the selection by age or an emergency takes a tool's result, only that 16 and 20 turns of this size did not bring it. In the second run the one notice that came was that memory and the project's documents no longer fit ("with them the request is about 24,180 tokens, and the model can use 22,500, so its requests go out without them").

One run each; the pressure is the count that the scripted provider reports, over real turns of some 15 KB early and 600 bytes later, so a session with large real outputs can behave otherwise.
