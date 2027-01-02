OUTSIDE explore: the result table, OpenCode, part 2 of 2 (two hands on one history)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h720 (explore, fields), for O5.3: two hands on one history, OpenCode. Tree `origin/main` at `9ce5dd13d177efcd20cb30f1bd67886ccd610225`; a real `opencode serve` 1.19.6 with the built plugin (`packages/opencode-plugin/dist`), the fixture daemon (debug build), the package's scripted provider; host x86_64. Run from `packages/e2e-tests` on the branch `eid-outside/eid-1/outside-h720-fields`: `bun outside-h720/oc-run.ts <out> '' 10`, then `bun outside-h720/table.ts <research> tip <out>`. 55 cells, run three times while the rig's reading was mended; the verdicts are the third run's.

How to read it. A cell is one session of sixteen quiet turns (prompts 1, 3, …, each message some 300 tokens, window 30,000); the answer of turn 16 says 27,000 tokens; the pass of turn 17 chooses Eidnara's fold of messages 1 to 26 and applies it in the same pass, unless the summarizer's call is held (moment "while the summary is written"), in which case that request and the next go out as OpenCode has them, with no history message, after a wait of three seconds. Her acts: `undo last` takes back her newest turn, `undo deep` everything from prompt 11 on, `undo redo` and `undo deep redo` bring it back before the next prompt; `fork` a new session at her newest prompt; `compact` OpenCode's own summary (`O`, by the scripted model's mark `OWNSUMMARY a-b`); `agent` a prompt with the agent `plan`; `second` a prompt from a second client on the same server; `both` two clients prompt in the same moment; `abort` Escape in the model's answer; `retry` a 529 that OpenCode sends again; `kill restart` SIGKILL of the server in the model's answer and a new start. "Held" and the words as in the Pi table; OpenCode's wire joins messages of one role that follow each other, so `H` can hold a prompt as well, and a stopped prompt stands in one message with the next.

| cell | pair | moment of her act | held or not | the request behind her act | the request after it | the request at the next start |
|---|---|---|---|---|---|---|
| oc-M4-undo-last | fold × undo last | right behind the confirmation | held | 9 messages: H 27-34 101 / summaries 1-26 | 11 messages: H 27-34 101-103 / summaries 1-26 | 13 messages: H 27-34 101-105 / summaries 1-26 |
| oc-M4-undo-redo | fold × undo redo | right behind the confirmation | held | 11 messages: H 27-36 101 / summaries 1-26 | 13 messages: H 27-36 101-103 / summaries 1-26 | 15 messages: H 27-36 101-105 / summaries 1-26 |
| oc-X-compact-then-undo-the-compaction-after-fold | fold × compact then undo the compaction after fold | her own /compact and an undo across each other | held | 9 messages: H 27-35 / summaries 1-26 | 3 messages: H 31-32 101 / summaries 1-26,27-30 | 7 messages: H 31-32 101-105 / summaries 1-26,27-30 |
| oc-X-undo-deep-compact-redo-after-fold | fold × undo deep compact redo after fold | her own /compact and an undo across each other | held | 3 messages: H O 101 / no summary / a summary of OpenCode's own for 1-10 | 5 messages: H O 101-103 / no summary / a summary of OpenCode's own for 1-10 | 7 messages: H O 101-105 / no summary / a summary of OpenCode's own for 1-10 |
| oc-base | fold × oc base | no act of hers | held | 1 messages: H 1 / no summary | 3 messages: H 1-3 / no summary | 13 messages: H 27-39 / summaries 1-26 |
