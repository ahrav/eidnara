OUTSIDE use: behind the README's way back the example's first start is not served on the pinned build (5 of 5), since it sends a Read once where the contract's row for `unavailable` says to send again

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h375 (use, usability; for the source's statement O3.2). Build: the default branch's tip `225fe36e0c`, host x86_64; the example `resumed_task` from the checkout (debug). The gateway and the daemon: the pinned build of release 1 under a data root of the seat's own, and beside it a release build of the tip under another. Runs at 22:13 to 22:15 UTC on 30 December; the case `w1` of `~/research/outside/cases-pinned.sh` and of `cases-tip.sh`, logs `~/research/outside/logs/pinned-run5.log` and `tip-run5.log`.

**What I did.** A task stood half way (its state file held a pair of a record at revision 1). Then, five times each: (a) `host stop`, `host start`, and at once the task's second start; (b) `host stop`, the directory `eidnara/context` replaced by the copy that the README has a person make for the way back (`cp -a`, daemon stopped), `host start`, and at once the task's second start, and once more behind it.

| Build | Arrangement | Second start at once behind `start` | The same start once more |
| --- | --- | --- | --- |
| pinned build of release 1 | plain restart | served 5 of 5 (`told: content`) | not run |
| pinned build of release 1 | the copy put back | **not served 5 of 5**, status 1 | served 5 of 5 |
| tip `225fe36e0c` | plain restart | served 5 of 5 | not run |
| tip `225fe36e0c` | the copy put back | served 5 of 5 | served 5 of 5 |

Word for word, the first of the five on the pinned build:

    {"event":"answered","request_id":"c1","outcome":"bound","duration_us":2122,"wait_us":428}
    {"event":"answered","request_id":"c2","outcome":"unavailable","duration_us":203,"wait_us":18}
    {"event":"input_ended"}
    resumed_task: the Read was not served; see the gateway's log

and the same command again, less than a second later:

    {"event":"answered","request_id":"c2","outcome":"content","duration_us":19333,"wait_us":12}
    {"content":{"category":"FACT","rationale":"","summary":"the dock b2sierra is leased to the yard"},"key":"mem_651644d9065ff0340ed26c66287f425c","label":"inferred","revision":1,"source":"memory","told":"content"}

**The sentences.**

- The README, at the end of the paragraph on the way back: "Right behind the start a Find can answer `unavailable` until the store is read: send it again." The run shows it of a Read too, and only behind a store that was put back (0 of 5 plain restarts).
- The contract's caller's action for `unavailable` (Find, Read): "Resend a bounded number of times, each once the earlier line has its answer or on a new gateway". The published example sends the Read once: its header gives "`the Read was not served; see the gateway's log`, where it answered neither `content`, `changed` nor `missing`", and for a Find "`the Find was not served; see the gateway's log`".
- The line sends a person to the gateway's log, whose line holds the word `unavailable` and no cause; the README's list of causes for a word in the log is for a Bind's `daemon_unreachable`.

**What it means for the statement.** The example is the published pattern of "fetches the current revision when needed". In the one place where the README itself tells a person to send again, the pattern stops with status 1 and keeps its state; a host that copies the pattern as it stands reports a task as failed that the next second would have served. Nothing is lost: the state file stays, and the second try reads the current revision.

**What I would change.** In `Gateway::read` and `Gateway::find` of the example, an `unavailable` is sent again a small fixed number of times with a short wait (three, as the client rules bound the follows of `changed`), which is the contract's own row; about 10 lines, and the header's two phrases gain "after three tries". Or, with no code: the two lines end "; start the task again", and the README's sentence reads "a Find or a Read".

**Limits.** A store of about a dozen seeded records; five trials an arrangement; the window was not measured in milliseconds, only that the same command a moment later was served. The pinned build is release 1's; the tip's daemon did not show the window in 10 starts.

**Added at 22:44 UTC: how long the window is.** Three more times, with starts of the task one after the other behind `host start` over the put-back copy until one was served (the case `w2` of `cases-pinned.sh`, `logs/pinned-run6.log`): served at the first start (45 ms behind the end of `start`) once, and at the third start (47 ms, two `unavailable` before it) twice. So the window is some tens of milliseconds behind the return of `start`: a person at a keyboard does not meet it, and a host's program that starts the daemon and its task in one script does, 7 of 8 times here (5 of 5, then 2 of 3). This narrows the finding to hosts that script the start; the change I would make is the same.
