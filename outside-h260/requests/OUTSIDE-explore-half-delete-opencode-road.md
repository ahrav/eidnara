OUTSIDE explore: the half-deleted session, second part: on OpenCode's own road the plugin's note closed it in 20 of 20 kills

## What I need

Nothing. This is an outside seat's finding for the lead. It narrows the reach of `OUTSIDE-explore-half-delete-comes-back`, which I filed an hour earlier; read the two together.

## What I have

Seat h260 (explore, fields), build of the default branch at `6b2eedd55`, host x86_64. Branch `eid-outside/eid-1/outside-h260-fields`.

**Why a second part.** The first part cut `session.delete` with a kill where the delete came over the wire from my own client, which did not send it again. The one caller of that request that the product ships is the OpenCode plugin (`packages/opencode-plugin/src/shared/session-deletions.ts`; the Pi plugin sends none), and that caller notes each deletion in `context/deletions` ahead of its request and sends it again "at the end of later turns, and ahead of a checkpoint that memory capture makes again" until the daemon has answered. So I ran the same cut on that road.

**The run** (`outside-h260/drivers/week/`, the change of seat h203's week driver that this run used is described below; log lines in the driver's own log, the root at `/data/tsw/tmp/h260.FVfAD5/x/week-hd-final`). Two scripted days, 20 sessions a day in Pi and OpenCode over three projects, 10 turns each, the scripted model offering one memory for each user message. Every OpenCode session (20) was deleted at its end through OpenCode's own `session.delete`, and this root's daemon got SIGKILL 0, 3, 6, 10, 15, 20, 30, 45, 70 and 100 ms behind each delete (measured: 0 to 101 ms), twice over. The other sessions went on and their harnesses started the daemon again each time; no session failed.

Read from the stopped root at the end, for each of the 20 deleted sessions:

```
sessions with every use record deleted: 20; with a session record left: 0; with job rows left: 0;
live memories born behind a delete's mark: 0 in 0 sessions
```

`context/deletions` held no note, and the checker read the root with 0 rules broken and 0 residue. Each of the 20 sessions has 9 or 10 live memories that capture stored before its delete; those stay by the product's design.

**What that leaves of the first part.**
- The daemon's own gap stands as described: a delete cut between its two steps is finished by no start (38 of 445 killed roots, unchanged behind the next start), and the capture worker then stores the deleted session's waiting messages (30 memories in the one run with a model).
- The OpenCode plugin's noted deletion covers it on the road people use: 20 of 20 here. I did not snapshot the root between a kill and the resend, so I do not know in how many of the 20 the kill fell between the two steps; the first part's rate at the wire was 22 of 217 kills with a delete in flight.
- It is uncovered where the note does not come back: a caller of the wire that keeps no note (mine; any future host that is given `session.delete`); a note that the plugin gives up (`session_unresolved` at once, `source_retirement_failed` behind thirty days, a damaged note file: `session-deletions.ts:136-153`, `:90-91`); a person who deletes in OpenCode, loses the daemon in that moment, and then works on in Pi alone, whose plugin sends no deletion. For the last see the run added below: Pi's capture left the OpenCode session's jobs alone.

**Added at 14:03 UTC: a day of Pi alone behind a half-deleted OpenCode session** (`outside-h260/drivers/roads2/half-delete-only.ts`, then the week driver with no OpenCode session at all, `drivers/week/week-pi.diff`; root `/data/tsw/tmp/h260.FVfAD5/x/hp-after-pi-day`). The OpenCode session `ses_d3e044e64ffe2r815Y0gruLeBN` of the killed week root was deleted over the wire and the daemon killed 3 ms behind the send; the checker read U01 for it, with 3 waiting jobs (two user messages of 13 and 34 bytes, one assistant message). Then one scripted day of ten Pi sessions in the same three projects, the model offering a memory for each user message, and a stop. Read from the stores: the Pi harness's jobs 940 stored and 4 waiting; the OpenCode harness's 9 waiting jobs untouched (the same attempt counts as before the day, last error `cancelled`), the half-deleted session's 3 among them; memories whose provenance names that session: 0. So the queue is served by harness, and Pi's capture does not store a half-deleted OpenCode session's words. They wait, as text in `store.db`, until OpenCode runs again, where the plugin's note comes first. With that, no road that the product ships showed the stored memories of the first part; the first part's run 3 needed a Pi session deleted over the wire, which no shipped caller does.

**What I would change stays the same**, and is small because the kernel's mark is durable: let the capture worker leave out and delete a waiting job whose session's use records all read deleted (or let the start finish step 2 for such a session). The plugin's resend then is a second line, not the only one. The checker's U01 and Q03 name the state while it stands.

**The change to the week driver for this run** (`week-hd.ts`, made from the copy that offers a memory for each user message): `remove` of an OpenCode session sends OpenCode's delete, sleeps the scheduled milliseconds and sends SIGKILL to the daemon processes of this data root (found as that driver always finds them: a process whose executable stands under the root); every OpenCode session is removed at its end, not two a day.

**Limits.** One run of two days on one root; the scripted model answers at once, so the plugin's resend and capture meet within the same second, and a slow provider could order them differently. No model call of the daemon's own was slowed or failed in this run.
