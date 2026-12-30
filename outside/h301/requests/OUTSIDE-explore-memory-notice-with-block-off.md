OUTSIDE explore: with the memory block off the person is still told that "Eidnara's memory and project documents do not fit", and to lower a budget that holds nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301 (explore, system), "the small window", default branch at `a611e993f`, host x86_64, Pi 1.10.0 and OpenCode 1.19.6 behind a scripted model; the rig and the day are in `OUTSIDE-explore-table-1`. The arms are those without the block: `none` (the product with none of the four capabilities), `T` (`eidnara_search` alone) and `W` (`eidnara_memory` and `eidnara_note` alone), each with `memory.auto_inject.enabled: false` and `compaction.enabled: false`, and no file under `project_docs.files`.

### What I saw

In 6 of the 36 cells with the block off (Pi: `none` at 32,000, `W` at 16,000 and 32,000; OpenCode: `none`, `T` and `W` at 32,000; the same six in the second run), once in the session, at the turn at which the conversation itself reached what the model can use:

```
Eidnara's memory and project documents do not fit this model's context window beside this session: with them the request is about 28,057 tokens, and the model can use 27,904, so its requests go out without them. They come back with a later message that leaves room, or once a summary or a compaction has made room. A smaller memory.injection_budget_tokens, or fewer or shorter files in project_docs.files, makes them take less of it.
```

(`r1/opencode-none-w32000/ui.jsonl`, turn 16, a toast titled "Eidnara memory", variant `warning`, 20 s; in Pi a notification with the same words, `r1/pi-none-w32000/ui.jsonl`, turn 26: "about 27,908 tokens, and the model can use 27,904".)

The requests of that turn in `r1/opencode-none-w32000/requests.jsonl`, by the meter (tokens; `block` is `<project-memory>`):

```
{"tokens":27669,"systemPlain":3962,"block":0,"history":9,"untyped":9,"typed":1168,"results":14498,"answers":2130}
{"tokens":28064,"systemPlain":3962,"block":0,"history":0,"untyped":0,"typed":1168,"results":14863,"answers":2130}
{"tokens":14796,"systemPlain":3962,"block":0,"history":9,"untyped":38,"typed":365,"results":4039,"answers":970}
```

There is no memory and no project document in any request of these cells. What "goes out without them" is 18 tokens: the empty `<session-history></session-history>` tag and the placeholder message `(no new content since last materialization)`. The 1,584 tokens of Eidnara's guidance in the system text stay, in OpenCode. The conversation was over the line by itself (28,064 tokens in the request that went out bare; the harness compacted in the same turn). So the notice names a cause that is not there, and its cure changes nothing: `memory.injection_budget_tokens` bounds a block that is off, and no `project_docs.files` is set. A person who follows it lowers the budget, sees the same notice in the next session, and has no sentence that says the conversation itself filled the window and the harness will compact.

Counts: 6 of 36 cells with the block off, 0 further notices of any kind in those cells; `bun outside/h301/rig/table.ts outside/h301/runs/r1` prints the line "cells with the block off in which the person was told that memory does not fit: 3" for each harness.

### Where it stands

- `packages/opencode-plugin/src/hooks/context/transform-session-client.ts` L1128 to L1137, `overLimitNotice`, one text for every pass that is declined with `overLimit`.
- `packages/opencode-plugin/src/hooks/context/hook.ts` L1731, `tell("overLimit", overLimitNoticed, overLimitNotice(outcome.overLimit))`, and `packages/pi-plugin/src/index.ts` L1346 and L1368: neither asks whether the declined pass would have added a block or a document.

### What I would change

Tell the person about memory only where the pass that was declined carried a memory block or project documents. Where it carried neither, either say nothing (the harness's own compaction is about to run and shows its own mark) or say what is true: the conversation has reached this model's window. The smallest form is one condition on the bytes the pass would have added beside its frame.

### Limits

A scripted model and one shape of day; the notice was read from Pi's RPC events and OpenCode's event stream, with no terminal. The cells with the block on (`C`) show the same notice where it is true (`OUTSIDE-explore-block-stays-out`).
