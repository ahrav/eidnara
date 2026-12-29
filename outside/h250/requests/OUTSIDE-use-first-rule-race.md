OUTSIDE use: on a first start the first typed rule can miss its session: capture asks once before the store is open, and tries again only at the next message

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h250 (use, ergonomics), build `origin/main` at `532923fca776c43ba5387160766a2edce79a460a`, Pi 1.12.0, host x86_64. It turned up in condition 2 of the work laptop and has nothing to do with the laptop. The nearest earlier bets are h163 and h166 (first minutes, first start).

**What I saw.** A person's first Pi session on a fresh data root: one rule typed, eight seconds of waiting, `/eidnara-status`. In most runs the rule is stored by then (`Memories: 1`). In 4 of 122 it was not: `Memories: 0`, the status line `Memory capture: pending`, and in the status "2 messages wait to be read for memory, the oldest since ...". Each of the 4 has this line in the daemon's log, in the second behind its start, and none of the other 118 has it:

```
daemon: native memory capture preparation failed: kernel_unavailable
```

| first starts on a fresh data root | starts | with the line, rule not stored |
|---|---|---|
| the walks of the work laptop, and three starts beside them | 16 | 1 (condition 2) |
| batch a, three at a time | 24 | 2 |
| batch b, four at a time | 32 | 0 |
| batch c, five at a time | 50 | 1 |
| **sum** | **122** | **4** |

I ran batch b to see what a second message does. It met no such start, so I ran one more batch, its size fixed beforehand. The sum counts every start of the three batches; one start is left out, which my own fault injection had refused.

**What happens then.**

- Another message in the same session heals it: in `c4-coldc5` the second message was typed at 10:27:15, the reading went out in that second, and the status then said `Memories: 1`. One run.
- With no other message the session ends with the rule unread. In condition 2 the next session's opening read it at 09:17:06, beside that session's first question, so the block and the agent's search did not have it: `No results found for "Where do we deploy from?"`. The OpenCode session behind it had the rule. The README allows for this ("the first request does not wait for a read or its memory").

So nothing is lost for good in these runs. A person who tries the product the obvious way, one rule, close, open, ask, gets "no results" in about 1 of 30 first tries, and the words `pending` and "2 messages wait" do not say that another message would do.

**Where in the code it stands.** `crates/daemon/src/kernel_routes/mod.rs`, `kernel_store()`: `Phase::Starting` answers unavailable. `crates/daemon/src/memory_capture.rs` maps that to `"kernel_unavailable"`, and `crates/daemon/src/memory_capture/native.rs` line 1395 logs it and answers `pending`. That the store was still in `Phase::Starting` at that moment is my reading of the code and of the timing. The log does not tell it from the other causes of the same word.

**What I would change.** While the store is starting, let the preparation wait for it within a bound, or have the daemon take the waiting batch up by itself once the store is open. It closes the case of a session with one typed message.

**Limits.** Starts ran three to five at a time on 96 cores; the rate on a small or slow machine was not measured and may be higher. Pi alone; OpenCode as the first starter was not tried. A scripted model.

Records: `~/research/outside/evidence/cold/` (`cold.a.txt`, `cold.b.txt`, `cold.c.txt`, `c6a-colda6.txt`, `c6a-colda8.txt`, `c4-coldc5.txt`, `c4-coldc5.daemon.log`), `evidence/c2/`, `rig/cold.sh`, `rig/cold2.sh`.
