OUTSIDE use: with OpenCode's compaction in effect from a file above the session's directory, both editors act on one session in one turn, and no record says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h462 (use, ergonomics; O5.3). Build `origin/main` at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, x86_64, OpenCode 1.19.6. This is the measurement behind the request `OUTSIDE-use-layer-above`: what happens in a session in one of the states that every command passes.

**The run.** One real OpenCode session over the repository's own runner (mock provider, fixture daemon, `fixture/deterministic` summarizer, `execute_threshold_percentage` 65, a model of 30,000 tokens with 8,192 kept for the answer). The user's own `opencode.json` holds `compaction.auto` and `compaction.prune` at `false`, as `eidnara setup` leaves them. Eleven typed turns: four of about 2,000 tokens, a rule, one large message, five short ones. The scripted provider counts a request at a quarter of the bytes of its messages plus 2,000. Three arms that differ in one file of OpenCode's and in the directory the session starts in:

```
cd packages/e2e-tests && H462_OUT=<out> TMPDIR=<scratch> bun outside-h462/two-editors.ts control above-auto root-auto
```

- `control`: no project file, the session starts in `<project>/packages/app`.
- `above-auto`: `<project>/opencode.json` holds `{"compaction": {"auto": true}}`, the session starts in `<project>/packages/app`. This is state a06 of the matrix: `eidnara doctor` says "PASS No conflicts detected".
- `root-auto`: the same file, the session starts in `<project>`. This is state a04: the check finds it.

**What the provider received** (large message of about 19,500 tokens; two runs of every arm, the same counts in both: `r/large-19500/`, `r/large-19500-b/`):

| | control | above-auto | root-auto |
|---|---|---|---|
| the plugin's log at the session's start | no conflicts detected, plugin enabled | no conflicts detected, plugin enabled | disabled due to conflicts: OpenCode auto-compaction is enabled (compaction.auto=true) |
| requests of the large turn | 1 | 3 | 3 |
| calls of OpenCode's own compaction | 0 | 1 | 1 |
| main requests with Eidnara's block | 11 | 12 | 0 |
| of them with a fold (`## n-m ·`) | 6 | 1 | 0 |
| requests behind the large turn that hold Eidnara's fold | 5 of 5 | 0 of 5 | none |
| requests behind it that hold OpenCode's own summary (second run, where the summary carries a mark) | 0 of 5 | 5 of 5 | 5 of 5 |
| pass lines with `applied=true` (first run, second run) | 11 of 11, 11 of 11 | 12 of 12, 11 of 11 | no pass |

The large turn of `above-auto`, request by request:

1. Eidnara's request, with its fold of messages 1 to 5 applied: 87,073 bytes of messages, counted 23,769. That is over what OpenCode keeps free (30,000 less 8,192).
2. OpenCode's own compaction, started by itself in the same turn: one message, "Here is the conversation so far: ...", 112,435 bytes, counted 30,109. It holds the conversation as OpenCode stores it, without Eidnara's fold, and by the count of this rig it is over the model's 30,000, where the largest request that Eidnara let out in the control was 87,201 bytes.
3. OpenCode's own continuation: "What did we do so far?", its summary as the answer, then "Continue if you have next steps, or stop and ask for clarification if you are unsure how to proceed." The first part of that request is Eidnara's `<session-history></session-history>`, empty, and the summary and the answer carry Eidnara's tags `§12§` and `§13§`. OpenCode alone sends the same three requests in `root-auto`, without Eidnara's parts.

From there on the daemon starts the session over (`HARD/first_render` at row 29, the word of a session's first request), Eidnara's fold of messages 1 to 5, applied one request earlier, stands in no later request, and the session is OpenCode's summary with Eidnara's tags and tools around it. In `root-auto`, where the check sees the file, Eidnara is off and OpenCode alone compacts, which is the product's own rule; in `control` Eidnara alone folds.

**What the operator can read of it.** Nothing. The plugin's log of `above-auto` (second run) holds eleven `fact pass` lines, each with `"applied":true`, among them `{"decision":"HARD","served_from":"transform","applied":true,...}` for the request behind OpenCode's compaction; no line says that another editor compacted the session or that Eidnara's summaries of it were given up. `eidnara doctor` in that directory says "No conflicts detected" before and after. The README has the consequence in half a sentence under "Context management": a summary is not found "once it was removed, as can happen when a second Pi has worked on the same session or the harness has made a summary of its own".

**For the statement.** A case in which the first half of O5.3 is not met and the person is not told: an edit of Eidnara's was applied and sent, and one request later the history had advanced by another editor's hand; the daemon learned it from the next window, as a session that begins anew. Nothing was lost to the model in this run that OpenCode's summary did not carry (my scripted summary carried the rule), so the cost here is the fold thrown away and a compaction call that holds the conversation unfolded, larger than any request Eidnara had let through.

**When the two meet.** Not in every session, and that is part of the finding. With a large message of about 12,000 tokens (`r/large-12000/`) Eidnara's fold keeps every request under OpenCode's limit, OpenCode's compaction never starts, and `above-auto` equals `control` request for request (11 main requests, 6 with a fold, 0 compaction calls). The two meet when one request is counted over OpenCode's limit in spite of Eidnara: one very large message or step, as here, or a session in which Eidnara's summaries do not come (no key for the summarizer, which is how setup leaves a shell without `ANTHROPIC_API_KEY`; eight failed tries). So the state can stand for weeks without a sign and show on the day the session is largest.

**Where it stands, and what I would change.** As in `OUTSIDE-use-layer-above`: the file list of `openCodeConfigLayerPaths` and the start of the plugin. Beside the wider list, the plugin could say what it sees at run time: OpenCode sends `session.compacted` (the plugin handles it in `packages/opencode-plugin/src/hooks/context/event-handler.ts`, lines 207 and 472, to clean up) and calls `experimental.session.compacting`; a compaction that Eidnara did not ask for, in a session that Eidnara folds, is the moment to log a fact of its own and to tell the person once that OpenCode's own compaction is on and where `opencode debug config` shows it.

**Limits.** One shape of session, a scripted provider whose count is a rule of mine, a scripted summarizer, a window of 30,000; two runs of each arm. With the counts that the repository's own folding test scripts (3,000 more each turn whatever the request holds) the same state compacted 420 times in one turn; that loop is my provider's doing, since its count did not fall behind a compaction, and I count it as no finding (`r/scripted-counts/`). `compaction.prune` (state a07) was run later in the seat and stands below; the compaction arms were not run at a window of 200,000.

**The same for `compaction.prune`, run later in the seat (state a07 as a session).** `cd packages/e2e-tests && H462_OUT=<out> TMPDIR=<scratch> bun outside-h462/prune.ts control above-prune`, records `r/prune/` and `r/prune-b/`, two runs of each arm with the same counts, on the tip's plugin. A model of 200,000 tokens so that Eidnara has no cause to fold; eight turns in which the scripted model runs one `bash` command with about 48,000 bytes of output, then two short turns. `above-prune` differs by `<project>/opencode.json` holding `{"compaction": {"prune": true}}` with the session started in `<project>/packages/app`.

| | control | above-prune |
|---|---|---|
| the plugin's log at the session's start | no conflicts detected, plugin enabled | no conflicts detected, plugin enabled |
| main requests, each with Eidnara's four tools | 18 | 18 |
| requests in which a tool's output reads "[Old tool result content cleared]" | 0 | 4 |
| tool outputs cleared in the last request, of 8 | 0 | 4 |
| bytes of the last request's messages | 391,154 | 198,309 |
| pass lines with `applied=true` | 17 of 17 | 17 of 17 |
| lines of the plugin's log that name a pruning, a clearing or a compaction | 0 | 0 |

From the eighth tool call on OpenCode cleared the oldest outputs by itself, two and then four of them, in a session that Eidnara serves and whose outputs carry Eidnara's tags for the agent's own `eidnara_reduce`. The daemon's passes read the same in both arms, line for line (`SOFT+/none/applied=true`), so by Eidnara's records the two sessions are one; at the provider the second is half the size and four outputs short. This is the plainest of the three cases: nothing has to grow past a limit for it, only the tool output of an ordinary working hour.
