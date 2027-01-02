OUTSIDE explore: the result table, OpenCode, part 3: eight more cells, her act while the model answers

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h720 (explore, fields), for O5.3. Eight cells added behind the two parts of the OpenCode table, same tree, same rig (`bun outside-h720/oc-run.ts <out> '^oc-A-' 8`, run twice; the two fork cells a third time). Her act falls while the model answers (the scripted provider holds its answer for three seconds): in the turn whose pass chooses and applies Eidnara's fold, and in the turn behind it. What OpenCode itself answered to her act, by the record (`oc/oc-A-*.events.jsonl`): to `undo` and to `undo deep`, "SessionBusyError … Session is busy", so nothing was taken back and the turn went on; to `compact`, "true", and OpenCode's own compaction ran behind the turn over messages 1 to 18 (of 34) or 1 to 20 (of 36), while the requests of the session went on with Eidnara's fold and showed no summary of OpenCode's; to `fork`, a new session. Every request held.

One thing the fork cells show beside the verdict, here and in `oc-M4-fork` of part 1: a fork of OpenCode does not take the fold with it. Where its last copied answer still says that the window is full, the fork's first pass makes a fold of its own ("7 messages: H 27-32 201 / summaries 1-26"); where that answer is the one behind the fold, the fork's requests hold the whole history ("35 messages: H 1-34 201 / no summary", the session it was made from had 11 messages in its request), at the next start as well. No message is lost by it. It is the same cost as in request `OUTSIDE-explore-lines`: a branch begins without the summaries that stand ahead of its branch point.

| cell | pair | moment of her act | held or not | the request behind her act | the request after it | the request at the next start |
|---|---|---|---|---|---|---|
| oc-A-compact-in-the-applying-turn | fold × compact in the applying turn | while the model answers | held | 9 messages: H 26-33 / summaries 1-25 | 11 messages: H 26-35 / summaries 1-25 | 15 messages: H 26-39 / summaries 1-25 |
| oc-A-compact-in-the-turn-behind-the-fold | fold × compact in the turn behind the fold | while the model answers | held | 11 messages: H 26-35 / summaries 1-25 | 13 messages: H 26-37 / summaries 1-25 | 17 messages: H 26-41 / summaries 1-25 |
| oc-A-fork-in-the-applying-turn | fold × fork in the applying turn | while the model answers | held | 7 messages: H 27-33 / summaries 1-26 | 7 messages: H 27-32 201 / summaries 1-26 | 11 messages: H 27-32 201-205 / summaries 1-26 |
| oc-A-fork-in-the-turn-behind-the-fold | fold × fork in the turn behind the fold | while the model answers | held | 11 messages: H 25-35 / summaries 1-24 | 35 messages: H 1-34 201 / no summary | 39 messages: H 1-34 201-205 / no summary |
| oc-A-undo-deep-in-the-applying-turn | fold × undo deep in the applying turn | while the model answers | held | 7 messages: H 27-33 / summaries 1-26 | 9 messages: H 27-34 101 / summaries 1-26 | 13 messages: H 27-34 101-105 / summaries 1-26 |
| oc-A-undo-deep-in-the-turn-behind-the-fold | fold × undo deep in the turn behind the fold | while the model answers | held | 9 messages: H 27-35 / summaries 1-26 | 11 messages: H 27-36 101 / summaries 1-26 | 15 messages: H 27-36 101-105 / summaries 1-26 |
| oc-A-undo-in-the-applying-turn | fold × undo in the applying turn | while the model answers | held | 9 messages: H 26-33 / summaries 1-25 | 11 messages: H 26-34 101 / summaries 1-25 | 15 messages: H 26-34 101-105 / summaries 1-25 |
| oc-A-undo-in-the-turn-behind-the-fold | fold × undo in the turn behind the fold | while the model answers | held | 11 messages: H 26-35 / summaries 1-25 | 13 messages: H 26-36 101 / summaries 1-25 | 17 messages: H 26-36 101-105 / summaries 1-25 |
