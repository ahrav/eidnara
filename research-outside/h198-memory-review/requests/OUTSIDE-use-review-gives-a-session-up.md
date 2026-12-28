OUTSIDE use: three unusable answers inside three minutes and a session is never reviewed; the daemon's log alone says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h198 (use, usability), build of the tip `3bf3cb084d`, Pi 1.10.0, scripted model behind my proxy; user file with `"memory_reviewer": { "enabled": true }` alone (`~/research/outside/runs/27-review-gives-up.txt`).

**The run.** From 15:15:54 to 15:20:38 UTC my scripted model answered every session review with one sentence of prose, "I am sorry, I cannot help with that.", as a provider's refusal or a degraded model does; every other call was answered as before. Two ended Pi sessions of project `pier` were due:

    15:16:27  session=536122ae2d7b9db0 messages=2 ... requests=1 ... covered=false      "answer is not the closed form"
    15:17:27  session=536122ae2d7b9db0 ... covered=false
    15:19:28  session=536122ae2d7b9db0 ... covered=true after its last attempt
    15:19:29  session=47cbbbe1033ad735 messages=1 ... covered=false
    15:20:29  session=47cbbbe1033ad735 ... covered=false
    15:22:30  session=47cbbbe1033ad735 ... findings=1 ... retired=1 ... covered=true          (the model answered again from 15:20:38)

The first session was given up three minutes and one second behind its first try, with three requests spent; no later pass asked for it again (review requests that held its messages behind 15:19:28: 0). The second, which held "Releases are no longer tagged.", had used two of its three tries and would have gone the same way had the model stayed as it was for two minutes more; at its third try the rule "Tag every release with its build number." was taken out. The session that was given up held no sentence my script acts on, so no change was lost in this run; a session that holds one is lost the same way.

**What the product says of it.** `eidnara review status` behind it: the 37 counters count jobs and attempts of the per-memory review alone and moved by none of these six requests; no line names a session given up. `eidnara review list`: no row. `eidnara doctor --harness pi`: 0 lines. Pi's terminal: no notice. The daemon's log has the words "after its last attempt" on one line with no session a person could find (a 16-digit hash).

**Sentences.** The operations document states the bound: "after the third counted failure at the same receipt block the messages that pass considered are recorded covered and no further attempt is made at them" and "The session is asked again after one minute from the failure, the wait doubling at each failure." So the document is true; what it leaves out is what this means against a provider that is away: every session that ends while the model cannot answer for some three minutes is passed over for good, where capture, by the README, keeps a message waiting for days and says so in the status ("how many messages wait and since when").

**Where it stands.** `crates/daemon/src/memory_reviewer/change_detection.rs` (`MAX_ATTEMPTS`, `RETRY_AFTER`).

**What I would change.** Count a provider's fault (no answer, a refusal, an answer outside the form) on a longer clock than three tries in three minutes, as capture's queue does; and say in `eidnara review status` and `/eidnara-status` how many sessions the review gave up and when the last one was.
