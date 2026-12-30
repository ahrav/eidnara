OUTSIDE explore: a daemon that ends inside a fold leaves the session unfolded for a minute, also where the end is an orderly shutdown

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h322 (explore, system), host x86_64, the default branch at `f06f3cc99`, the direct-host fixture in release profile, Pi 1.10.0 and OpenCode 1.19.6 over the repository's e2e classes, the rig of my bet on `eid-outside/eid-1/outside-h322-system` (`outside/h322/rig/day-pi.ts`, `day-oc.ts`). It fell out of the bet's question "for how long": it is about when the next fold comes, and a listed result is only what made it visible.

**What I saw.** The rig holds the daemon's next model call of its own open (the fixture's control, `block-next-call`), waits until a summarizer's firing is live, ends the daemon, and starts it again within a second. Then it types one long turn every two seconds, each with the window's whole usage, and reads the request for the eight results that a fold takes out of it. Nine cells in Pi, two to a line but the last, and three in OpenCode (`outside/h322/records/stall-reports.tar.xz`):

| how the daemon ended, a summarizer's firing live | folded again, behind the end |
| --- | --- |
| SIGKILL | 62,653 ms; 62,675 ms (the 28th turn) |
| SIGTERM | 62,318 ms; 62,285 ms (the 28th turn) |
| the fixture's own orderly shutdown (`graceful-shutdown`) | 62,293 ms; 62,295 ms (the 28th turn) |
| SIGKILL in the same act at an instant that the rig chose by the typed line, no firing held | the request at the act's end was folded already, 2,936 ms and 2,599 ms behind the end |
| no end of the daemon (one cell) | folded at the act's end; the first turn behind it, 195 ms |
| OpenCode, SIGKILL (two cells) | 62,048 ms; 61,982 ms (the 28th turn) |
| OpenCode, no end of the daemon (one cell) | folded at the act's end; the first turn behind it, 148 ms |

In the whole day of my bet the same shows as requests: in all 14 cells with such a kill in the first fold, a listed result went to the provider in 37 of the day's 43 requests in Pi (8 cells) where a day without a kill sends it in 18, and in 36 or 37 of 45 in OpenCode (6 cells) against 22 (`OUTSIDE-explore-table-4.md`). Among the 199 cells of the final run whose kills were not aimed at a firing, 11 show the same by chance.

One cell again, from the repository's root with the builds of my bet's first table (the notes of the report name the turn and the milliseconds):

```sh
mkdir -p "$TMPDIR/h322/w1/home"
env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin:$HOME/.local/bin HOME="$TMPDIR/h322/w1/home" \
    RUSTUP_HOME=$HOME/.rustup CARGO_HOME=$HOME/.cargo TMPDIR="$TMPDIR/h322/w1" H322_AWAIT=200 \
    H322_ACTS=plant-1,plant-2,plain,fail-bash,quiet,fold,await-fold \
    bun outside/h322/rig/day-pi.ts wait01 "$TMPDIR/h322/out" L C:fold
jq -r '.notes[]' "$TMPDIR/h322/out/pi-L-wait01.json" | grep 'await-fold'
```

`C:fold` is the orderly shutdown, `G:fold` SIGTERM, `F:fold` SIGKILL. What it printed for the first `C:fold` cell: "await-fold: the request of turn 28 carries no listed result: folded again 59800 ms behind the act's start, 62293 ms behind the kill".

**Where it stands in the code.** At the next start the firing that the ended daemon held is released by `handle_restart_load` (`crates/daemon/src/history_summarizer.rs:1212`: "Restart recovery abandons an uncommitted stale single-flight so a future eligible trigger can refire"), with `AbandonClass::Restarted`. Its caller passes the end of the cooldown that a failed run gets, `now + HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS` (`crates/daemon/src/lib.rs:6548`; the constant is 60,000, `history_summarizer.rs:54`: "a 60-second cooldown after an abandoned history_summarizer firing"), and `abandon` writes it into `failure_backoff_at_ms` whatever the class is (`history_summarizer.rs:441`). The count of runs without a summary leaves such a firing out ("a run that gave way or that a restart cut is none of it", `history_summarizer.rs:102`); the cooldown does not. So the trigger that would fire again at the next pass waits a minute, and the three ways to end the daemon cost the same.

**Why it may matter.** With a model, a firing lasts as long as the summarizer's call, so a restart of the daemon in a working session (an update, a crash, a stop and start) falls into one with some likelihood, and for the minute behind it the window grows by every turn and every request carries what the fold would have taken out. I found no line on it in the README or in `docs/DECISIONS.md` (searched for "cooldown", "60 seconds", "60-second").

**What I would change.** One of two, and I built neither, since a seat holds one bet. (a) Release a firing that a restart cut with no cooldown where the firing before it was not cut by a restart too: the class is recorded already, and a daemon that dies in every firing still waits from the second time on. (b) Have the orderly shutdown leave the firing so that the next start fires at once, and keep the cooldown for an end that was not orderly.

**Limits.** The fixture's model backend runs inside the daemon and is held by the fixture's control; in an install the summarizer's run is a model-execution child, and a state that awaits a producer's run is taken up again at the next start (`RestartAction::ReattachProducer`). Whether such a run outlives the daemon's end and is taken up without the cooldown was not run, so this is measured for the fixture and read for the install. The fixture's orderly shutdown is its control's `graceful-shutdown`, not `eidnara-host stop`. The waits are nine cells in Pi and three in OpenCode; the day's request counts are 14 cells in both harnesses. The doubling of the cooldown behind repeated failures (`history_summarizer.rs:97`) was not run.

**Added 10:08 UTC, behind the lead's answer: measured with a model-execution child too.** The first limit above is taken away for Pi. With the daemon's summarizer run as an install runs it (a model-execution child of the daemon through the pinned Pi closure, against the repository's loopback Bedrock peer; `H322_REAL=1`, `OUTSIDE-explore-table-5.md`), the peer keeps the summarizer's request back so that the child is in flight, and then: the daemon ended with SIGKILL, two cells: folded again 62,625 ms and 62,659 ms behind the kill; the child itself ended with SIGKILL, the daemon left running, two cells: 62,644 ms and 62,633 ms; no kill, one cell: the first turn (191 ms). So the next start does not take the child's run up again, and the minute is the same whether the daemon or its child was ended. In the six cells of the whole day with such a kill in the first fold, 37 of the day's 43 requests carried a listed result against 24 without a kill. Not run: OpenCode's closure, and a daemon ended by SIGTERM or by its orderly shutdown with a child in flight.

**Added 10:24 UTC: what the recorded decisions say.** My sentence above on `docs/DECISIONS.md` searched for three words and is too short. D78 states the wait behind a run that failed ("a minute behind each of the first three failures in a row, then two, four and eight, and fifteen at the most"), and D125 leaves "a run that gave way to an edit of the session or to a restart of the daemon" out of its count of eight failures. Neither says what a firing that a restart cut waits for; the code gives it the failure's minute, and that is what the cells measure.

**Added 10:58 UTC: a correction, behind the lead's ruling.** The paragraph above is wrong on one point. D79 does say what a firing that a restart cut waits for: "Behind a restart the daemon begins it once more, a minute after it has seen that it is gone, and that call is paid again" (`docs/DECISIONS.md`, in D79, at the commit I ran). My searches missed it, the second because the sentence breaks over a line. So the minute is a recorded choice and a limit, as the ruling says, and no defect. What the cells add stands: an orderly shutdown and a SIGTERM cost the same minute as a SIGKILL, a real model-execution child in Pi does too, and a listed result then goes to the provider in 37 of a day's 43 requests where 18 is the day's count without it.
