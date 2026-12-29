OUTSIDE use: a typed correction that met another window's correction is held back with no word, and lands later over a newer correction

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h277 (use, ergonomics), bet "two hands on one memory". Build: `origin/main` at `ad82686441a682788aedb43cf2cfabff772b0bde`, built and installed by the README's Install block alone; Pi 1.12.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14, host x86_64. One project, one data root, one daemon; a Pi window and an OpenCode window open in it; the model is the seat's script, which answers the capture request as its prompt asks (a user's sentence that gives another value for a stored rule of the same topic names that rule under `replaces`).

**What I saw.** A rule stands: "For klate02 we use amber." The OpenCode window types "For klate02 we use cedar." and 20 ms later the Pi window types "For klate02 we use birch." Both are answered `Noted.` Pi's capture commits first; OpenCode's capture had read the same stored rule and named it under `replaces`, its commit meets the replaced rule, and its message goes back into the capture queue. From then on:

```
17:21:18.802  OpenCode types cedar; 20 ms later Pi types birch            (both answered: Noted.)
17:21:18.890  capture request of Pi:       replaces m1 (amber)  -> stored
17:21:18.923  capture request of OpenCode: replaces m1 (amber)  -> not stored, queued again
+5 s .. +21 s idle   list: mem_2ae5bbf1... block: User stated: For klate02 we use birch.
17:21:48.381  the Pi window typed a newer correction, "For klate02 we use dusk."
              list: mem_5930cd6e... block: User stated: For klate02 we use dusk.
17:21:53.452  eidnara daemon restart                 list: ... For klate02 we use dusk.
17:21:56.430  the Pi window typed an unrelated line   list: ... For klate02 we use dusk.
17:22:01.230  a NEW OpenCode window typed an unrelated line ("SAY hello")
              list: mem_458ad916... block: User stated: For klate02 we use cedar.
```

The sentence typed at 17:21:18 replaced the sentence typed at 17:21:46, forty seconds after the person had settled on dusk, at the moment some other OpenCode window said hello. The capture request that did it (the scripted model's log, `peer-b/logs/probe-late-k.jsonl`, 17:21:59.307) holds the old sentence beside the new window's line, with nothing that says it is older than the stored rule it is offered to replace:

```
messages: [{"id":"source_1","role":"user","text":"For klate02 we use cedar."},{"id":"source_2","role":"user","text":"SAY hello"},{"id":"source_3","role":"assistant","text":"hello"}]
existing about klate02: [{"id":"m1","category":"PROJECT_RULES","content":"User stated: For klate02 we use dusk.","can_replace":true,"user_statement":true}]
```

No time, no session and no order stands in it, so a model that follows the capture prompt ("replaces: ... when can_replace is true and the user explicitly changes or resolves that same fact") names the newer rule, as the script did.

**How long it waits.** In a second run (`probe-late.ts l 150`, topic `llate02`, same 20 ms) both windows stayed idle: the list held birch at every read for 153 seconds, and through an unrelated line of the Pi window; cedar took its place 4 seconds after a new OpenCode window typed `SAY hello` (17:20:11.892). So the held-back correction does not come by a timer while its harness is silent: it comes with the next message of any session of that harness in that project. The status text itself names the far end: "One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour."

**What each person was told.** Both: `Noted.` (the agent's answer) and nothing else, in every run: no notice in either window while the correction waited, none when it landed, none at the next turn, none in a new session (`toldPi: []`, `toldOc: []` in all three runs). While it waited (third run, `probe-late.ts j 15 status`, topic `jlate04`):

- the list in both windows: `- mem_7a8821e2... block: User stated: For jlate04 we use birch.` and no word of a second statement;
- `/eidnara-status` in the Pi window: `**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.`;
- `/eidnara-status` in the OpenCode window, the one place that hints: `**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 1 message waits to be read for memory, the oldest since Dec 29, 2026, 5:24 PM. It can be a part of a longer one. One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour.` It does not say which message, that it had been read once, that it lost to another statement, or that it will replace the rule that stands;
- `eidnara daemon status`: `Capture queue: waiting 0, leased 0, retrying 1, paused 0, prepared 0; oldest 16 s`;
- `eidnara doctor --harness opencode`: `Summary: PASS 11 / WARN 0 / FAIL 0 ... Everything looks good!`.

The one cure a person has today is in that same window (fifth run, `probe-late.ts d 10 drop`, topic `dlate02`): `/eidnara-memory-mark drop-waiting` answers `Drop 1 message of this project in OpenCode ("/data/tsw/tmp/h277.Cm7obu/w/repo2") that waits to be read for memory? It can be a part of a longer one. ... Nothing was dropped. To drop it, run: /eidnara-memory-mark drop-waiting up-to-1052-cd3fbdd1acd06cf3 --yes`, and that line answers `Eidnara Memory: Dropped`; birch then stood through a new OpenCode window's line and the first window's next line. The question shows no word of the message, so the person cannot tell that what waits is their correction, and the drop loses that correction for good.

Afterwards `/eidnara-memory-mark show <id>` of the rule that stands gives `who spoke: the user`, the OpenCode session and message of the cedar sentence, and "This answer says no time", so the person who typed dusk cannot see from the product that cedar is the older sentence.

**How often.** With the scripted model, which answers in a millisecond, the two captures cross only when they start within about 40 ms: in three probe runs the first crossing came at the 2nd, 2nd and 4th pair typed 10 to 25 ms apart (captures 30, 33 and 38 ms apart crossed; 55 to 65 ms apart did not and the second simply replaced the first). The window is the time the extraction call takes, since both read the stored rule before either commits. With an extraction that takes 3 seconds, as a real model's does (`H277_DELAY_MS=3000 bun probe-late.ts h 20 idle`: the scripted model answers each capture request 3,000 ms late), the first pair tried crossed, typed 700 ms apart: Pi typed birch at 17:27:05.553 (capture request 17:27:05.626), OpenCode typed cedar 700 ms later (capture request 17:27:06.393, still offered amber as `m1`); the list held birch through 21 s of idleness and an unrelated Pi line, and cedar came at 17:27:53 behind a new OpenCode window's `SAY hello`. So with a real model two people need not type in the same instant: within the seconds of one extraction is enough.

A sweep of the gap with that 3-second extraction (`H277_DELAY_MS=3000 bun probe-window.ts w`, `out/probes/probe-window-w.json`; each gap once with Pi typing first and once with OpenCode first; "offered" is the stored rule that the second capture request was given):

| Gap between the two typed corrections | Second capture was offered | Stood once both captures had answered | Stood after the later typist typed one more, unrelated line |
| --- | --- | --- | --- |
| 0.3 s, 1.0 s, 2.0 s, 2.7 s (8 pairs) | amber, the rule from before both | the earlier-typed correction, 8 of 8 | the later-typed correction, 8 of 8 |
| 3.4 s, 4.5 s (4 pairs) | the first correction | the later-typed correction, 4 of 4 | the same |

So whenever the second person types within the first one's extraction, the earlier sentence stands and the later one waits for its window to speak again; a person who corrects a rule and closes the window leaves the earlier value standing.

**Where it stands.** `crates/daemon/src/memory_capture.rs`: a capture commit that answers `KernelError::Conflict` is recovered as `Unpublished::Replan` ("The plan is released and the source is extracted again", about lines 3390 to 3396, code `reconciliation_conflict`, `retry_memory_capture_reconciliation(job.row(), freeze, retry_at, now)`), and the second extraction is given the message with the stored rules as they stand then, without the time the message was typed or the commit at which it was first read (`CAPTURE_SYSTEM_PROMPT`, the `replaces` rule; the request's `messages` hold `id`, `role`, `text`). The queue is drained when a session of the harness sends its next message.

**What I would change.** Smallest first: (1) a replanned message is judged against what stood when it was typed: where the rule it named under `replaces` has since been replaced by a statement typed later than the message, the message is stored as an earlier version (or dropped as overtaken) and does not replace the later statement; the queue row keeps when the message was taken in (`created_at_ms` of `memory_capture_jobs`, `crates/memory-store/src/memory_capture.rs`), and the block already prints when a rule was stated ("stated 2026-12-29"), so both times exist; I did not check at which resolution the kernel store keeps the second. (2) The retry runs on the daemon's clock (`retry_at`) and does not wait for the harness's next message, so that a crossing settles in seconds, in typed order, and not at the next morning's hello. (3) When a statement is replaced by a statement of another session, the window that typed the replaced one is told at its next turn, in the words the product already uses for a refused correction (#2125): which rule, by which session, and the command that shows both.

**Limits.** One build, one host, a scripted model whose extraction answers in a millisecond; three runs of the crossing at 20 to 25 ms and the delay run below. Two Pi windows did not show it (`H277_SECOND=pi bun probe-late.ts r 30 idle`): of 16 pairs of corrections typed 0 to 50 ms apart, 7 came to the model in one capture request and 9 in two requests one behind the other, and one rule stood at once in all 16 (the later-typed in 15, at 0 ms the second window's). So the hold-back is between two harnesses, each with its own capture queue; OpenCode beside OpenCode was not tried. What a real model answers for the second extraction is not shown; the request gives it no ground to answer otherwise.

Records: branch `eid-outside/eid-1/outside-h277-ergonomics`, `outside/h277/rig/probe-late.ts`, `out/probes/probe-late-k.json` (newer), `probe-late-l.json` (150 s idle), `probe-late-j.json` (status), and the cells `rule-correct-correct.json` and `corr-correct-correct.json`; the same under `~/research/outside/h277/`.

Completed by `OUTSIDE-use-crossing-is-between-harnesses` (filed 18:31 UTC): two windows of one harness did not cross in 36 pairs (Pi beside Pi and OpenCode beside OpenCode, with and without a standing rule, also with a 3 s extraction), since one harness sends its captures one behind the other; the crossing is between two harnesses.
