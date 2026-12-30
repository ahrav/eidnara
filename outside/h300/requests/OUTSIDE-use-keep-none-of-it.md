OUTSIDE use: "To keep none of it, set memory.auto_capture to false" keeps the messages that already wait

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0, a scripted Bedrock peer. One run in RPC mode.

**The sentence.** With `"history_summarizer": { "model": "…", "disable": true }` in the user's file, Pi opens with this notice, and `/eidnara-status` ends with the same last sentences:

```
To have the summarizer back, take `history_summarizer.disable` out of your eidnara.jsonc and restart Pi. Earlier releases ignored it. Now Eidnara summarizes no session and takes no memory from new messages. What you say still waits and is read once you take the key out; it can be dropped after seven days, or 30 where nobody works. To keep none of it, set memory.auto_capture to false. Eidnara's log has the rest.
```

**What I did.** I typed "Our tests run on vitest." in that session; the status said "2 messages wait to be read for memory". Then I did what the last advice says and nothing more: `"memory": { "auto_capture": false }` in the same file, a new Pi.

```
/eidnara-status
**Memory:** Automatic capture is off: it takes nothing from what you say in this session now. 2 earlier messages are still stored for it, the oldest since Dec 30, 2026, 12:41 AM. A long one counts as several. This session gives them to no model for it while it is off. To drop them, run: /eidnara-memory-mark drop-waiting
```

So the setting kept none of what I said from then on, and the 2 messages that the sentence had just spoken of ("What you say still waits … To keep none of it") were kept: 2 of 2. They would be read on the day capture is turned on again and the key is out. The second sentence, on another surface, names the step that the first left out, and that step cures: the dialog "Drop 2 messages" confirmed, "## Eidnara Memory: Dropped 2 messages of this project in Pi (…) dropped.", and the status then reads "Automatic capture is off: it takes nothing from what you say in this session now."

The first advice of the same notice cures as written: with the key taken out and Pi started again, the message that had waited was read and the list shows "block: User stated: Our tests run on vitest."

**Where.** `packages/opencode-plugin/src/shared/summarizer-off-notice.ts` (the notice) and the status's memory line in `packages/opencode-plugin/src/shared/memory-capture.ts` ("To keep none of it, set memory.auto_capture to false.").

**What I would change.** The sentence that would have been true: "To keep none of it, set memory.auto_capture to false and run /eidnara-memory-mark drop-waiting: the setting holds for what you say from then on, and the messages that wait now stay until you drop them."

Records: `~/research/outside/out/c6-06-disable.txt`, `c6-07-capoff.txt`.
