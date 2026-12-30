OUTSIDE explore: the clock of an arm is nowhere in a run's files, and an arm a day ahead of its cell passes as equal

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5` with the seat's recorder (`eid-outside/eid-1/outside-h318-system`). OpenCode 1.19.6 under an invented name, scripted model, made-up workflow of six tasks. `docs/evaluator.md` says of the fixed input `time`: "the commit date, the pace between turns, the gap between sessions, and the history and task deadlines". Those five are what the driver was asked for. What an arm lived by is not written down, and three things differ.

**1. Each request carries the arm's own date, and the arms live one after another.** Every request of the agent holds `Today's date: Wed Dec 30 2026` in its system text (the harness's line; an arm with Eidnara holds it twice, once in Eidnara's guidance). The eight arms of run `r1` started between 05:10:18 and 05:12:57 UTC and the run ended at 05:13:27. A run that passes midnight in the zone of the operator's shell gives the arms on either side of it other request bytes; the first arm of a cell is always `none` and the last `eidnara_off`. The manifest's `started_at` is in the form and the driver does not write it (`report.md`: "start: not stated"), and a head has no member for a clock.

**2. The pace as lived differs by means.** The inputs state `pace_ms 0` and `session_gap_ms 0` for every arm, and the heads of a cell state one `time` digest (`a18887c8ac…`). From the recorder's time of each request at the arm's gateway, run `r1`, fresh cell (the aged cell: medians 57, 97, 875 and 355 ms; last sessions 698, 956, 6928 and 2811 ms):

| | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| arm lasted (s) | 10.9 | 11.0 | 33.9 | 19.9 |
| from one turn's first request to the next turn's, median (ms) | 72 | 101 | 869 | 357 |
| from a session's last turn to the next session's first (ms) | 4318 | 4368 | 5265 | 4795 |
| last session, first turn to last task (ms) | 688 | 946 | 6951 | 2835 |

The driver waits behind each turn of an arm with Eidnara until the daemon's work has ended (`settled`, two quiet looks in a row), which the document states and leaves out of `elapsed_ms`. The effect on the row is that the same six tasks are spread over 0.7 s for the harness alone and 7.0 s with memory on, ten times the wall time. Nothing in a record says how long. Under a real provider that is the difference between a warm and a cold prompt cache (the tokens score counts `cache_read` in full), and between two sides of a rate window. The same build against itself: runs `r3` and `r4`, fresh cell, gave medians of 66 (none), 867 (eidnara) and 355 ms (eidnara_off) and last sessions of 699, 6947 and 2849 ms, so the spread between two runs is under 10 percent of a figure and the means differ by factors of five to twelve (the trace of run `r2` slowed every arm three to four times and is not comparable).

**3. A plant: one arm a day ahead, one arm an hour ahead.** A shim preloaded into the processes of one arm alone (`outside/h318-what-else-changed/clock-shim.c`: `clock_gettime`, `gettimeofday` and `time` plus a number of seconds; the monotonic clocks stay) moved the wall clock of that arm's harness and, where it has one, its daemon:

```
H318_SHIM=.../libh318clock.so H318_MEANS=none,eidnara H318_PLANT_ARM=h318-invented-opencode-fresh-none \
  H318_PLANT=clock:86400 PATH=/opt/node/line-24/bin:$PATH bun outside/h318-what-else-changed/run.ts .../p1d
H318_SHIM=... H318_PLANT_ARM=h318-invented-opencode-fresh-eidnara H318_PLANT=clock:3600 ... .../p1c
```

| run | planted arm | what the arm lived | the other arm of the cell | head `time` digest, both | refused | report | figures against the same arms unplanted |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `p1d` | fresh, none | every request: `Today's date: Thu Dec 31 2026`; shell: `date_utc=2026-12-31T05:25:59Z` | `Wed Dec 30 2026`; `2026-12-30T05:26:14Z` | `a18887c8ac` | no | "start: not stated", no other word | all nine scores equal (tokens 85964 in both) |
| `p1c` | fresh, eidnara (harness and daemon) | shell: `date_utc=2026-12-30T06:26:14Z`; the plugin's log opens `[2026-12-30T06:26:12.848Z]` | `2026-12-30T05:25:59Z` | `a18887c8ac` | no | the same | equal |

So a clock that is a day off in one arm changes the bytes of each of its requests, and an hour off changes the stamps of everything the product stores, and the run does not refuse, the scoring agrees the cell, and the report says nothing. No figure moved here because the scripted model does not read the date and the made-up workflow has no rule that depends on it; a workflow with a dated fact, or a product rule that expires by the wall clock, would move one.

A note for whoever plants a zone: Bun 1.3.14 hands a `TZ` that is set on `process.env` while it runs to no child (`Object.keys(process.env)` does not hold it; the driver's own `Date` moves). A `TZ` of the operator's shell does reach every arm, the daemon included, and stands in no file of the run.

**What I would change.** The smallest record: the driver writes the manifest's `started_at` (the form has it), and a head's `run` gets the arm's first and last instant by the driver's clock and the date line that its first request carried, so that a reader can see two arms of a cell on two dates. The smallest hold: the driver ends a run whose arms of one cell saw two dates. I did not prototype the head's member, since it changes the closed form of `compare.rs`, its reader and the document together.

Limits: one host, OpenCode alone, the scripted model; each plant once; the shim moves the wall clock of processes that call libc (the harness, Node, the daemon), which I checked by the three outputs above and for nothing else.

Beside the open ticket: the command on the branch `eid/eid-1/2258-eval-compare` (read at `ee58ddc55`) writes the manifest's `started_at` at its start. That is the run's one instant; the arms' instants, their pace and their date are in no file there either.
