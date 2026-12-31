OUTSIDE explore: the curve that the wait hides: a statement is given to the next session where the harness stayed open behind it for the provider's time and about 60 to 500 ms more, and in OpenCode the time between sessions adds nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat outside-h437-fields (explore, fields; O6.2), host x86_64, default branch at `9946d526c0`, release build of `direct_host_fixture` (sha256 `0b709a68...3b59af`) and `eval_runner`, OpenCode 1.19.6, Pi 1.10.0, the repository's scripted model, no provider, no run of record. Driver and runner of `eid-outside/eid-1/outside-h437-fields`. The runs are the 33 paced runs of my workflow of ten tasks that `OUTSIDE-explore-table-1` and `-2` list; this request reads them task by task.

**What the database field reports, and what I measured.** Probabilistically bounded staleness gives the share of reads that see a write as a function of the time since the write. In my workflow each session types three statements in its last three turns and the next session asks for them in its first three turns, so each of 594 tasks (33 runs, two projects, nine tasks with a value) has a time since its statement and a grade. `packages/e2e-tests/outside-h437/curve.sh <run>` prints, for each task, the wall time since the turn that stated its evidence ended, the part of that time in which a harness process was alive, and the grade; the lines of these 33 runs and of 15 later paced runs stand as `packages/e2e-tests/outside-h437/results/curve.tsv` on the branch (`curve-runs.txt` there names the 48).

**By the place of the statement.** Correct tasks of all asked, by where the statement stood before its session's close (`last` is the correction, typed as the session's last turn and asked first in the next session), summed over the runs of a setting:

| harness | product's calls held back | pace | gap | typed last | typed second to last | typed third to last |
| --- | --- | --- | --- | --- | --- | --- |
| OpenCode | 0 ms | 0 ms | 0 | 0 of 24, 24 stale | 19 of 24 | 24 of 24 |
| OpenCode | 0 ms | 0 ms | 5,000 ms | 0 of 6, 6 stale | 5 of 6 | 6 of 6 |
| OpenCode | 0 ms | 50 ms | 0 | 10 of 18, 8 stale | 18 of 18 | 18 of 18 |
| OpenCode | 0 ms | 75, 100, 250, 500 ms | 0 | 36 of 36 | 36 of 36 | 36 of 36 |
| OpenCode | 500 ms | 250 ms | 0 | 0 of 12, 12 stale | 0 of 12 | 2 of 12 |
| OpenCode | 500 ms | 1,000 ms | 0 | 6 of 6 | 6 of 6 | 6 of 6 |
| OpenCode | 2,000 ms | 0 ms | 0 | 0 of 6 | 0 of 6 | 0 of 6 |
| OpenCode | 2,000 ms | 1,000 ms | 0 | 0 of 12, 12 stale | 0 of 12 | 3 of 12 |
| OpenCode | 2,000 ms | 2,000 ms | 0 | 0 of 6, 6 stale | 6 of 6 | 6 of 6 |
| OpenCode | 2,000 ms | 2,250 ms | 0 | 3 of 6, 3 stale | 6 of 6 | 6 of 6 |
| OpenCode | 2,000 ms | 2,500 ms | 0 | 6 of 6 | 6 of 6 | 6 of 6 |
| Pi | 0 ms | 0 ms | 0 | 18 of 24, 6 stale | 24 of 24 | 24 of 24 |
| Pi | 0 ms | 0 ms | 5,000 ms | 6 of 6 | 6 of 6 | 6 of 6 |
| Pi | 0 ms | 50, 100 ms | 0 | 12 of 12 | 12 of 12 | 12 of 12 |
| Pi | 500 ms | 250 ms | 0 | 0 of 12, 12 stale | 0 of 12 | 8 of 12 |
| Pi | 500 ms | 1,000 ms | 0 | 6 of 6 | 6 of 6 | 6 of 6 |

In no row does the statement typed last fare better than the two typed before it, and where it is not served the answer is the value that it replaced: 24 of 24 in OpenCode at a pace of 0 ms with nothing held back, in four runs.

**The curve.** For the statement typed last, the time that counts is how long its session stayed open behind its turn, less the time for which the product's call was held back. Pooled over the runs (`x` in ms; served means the task was correct):

| harness | x | tasks | served | stale | missed |
| --- | --- | --- | --- | --- | --- |
| OpenCode | -1,996 to -1,994 | 6 | 0 | 0 | 6 |
| OpenCode | -995 to -243 | 24 | 0 | 24 | 0 |
| OpenCode | 4 to 57 | 54 | 10 | 44 | 0 |
| OpenCode | 80 to 107 | 24 | 24 | 0 | 0 |
| OpenCode | 255 to 257 | 12 | 9 | 3 | 0 |
| OpenCode | 505 to 507 | 18 | 18 | 0 | 0 |
| Pi | -245 to -243 | 12 | 0 | 12 | 0 |
| Pi | 4 to 57 | 36 | 30 | 6 | 0 |
| Pi | 105 to 107 | 6 | 6 | 0 | 0 |
| Pi | 505 to 506 | 6 | 6 | 0 | 0 |

The 3 stale of 12 at 255 to 257 ms are all of the setting with 2,000 ms held back and a pace of 2,250 ms; the six tasks at that `x` with nothing held back were served. So the step lies between about 57 and 80 ms with nothing held back in OpenCode, between about 5 and 55 ms in Pi, and between about 260 and 500 ms beyond the time held back where a call takes seconds.

**The time between sessions adds nothing in OpenCode.** With a gap of 5,000 ms between a session's close and the next one's open (`lg5000`), the statement typed last was served in 0 of 6 tasks, as with no gap. In the wall time the tasks of the row "0 ms, 0 ms" began 3,333 to 3,499 ms behind the turn that typed their correction (`pertask.sh lq0`), and those of `lg5000` 5 s later still. What the product does with that time is in the timeline of a paced run of the repository's invented workflow (`jq -r -f outside-h437/timeline.jq $S/p0b/lag.json`, fresh project, ms from the arm's start; turn 0:3 types the correction, 1:1 and 1:2 are the first two tasks):

```
fresh	6392	6748	turn	0:3 filler
fresh	6753	6835	step	closeSession
fresh	6835	10163	step	openSession
fresh	10165	11733	turn	1:0 filler
fresh	10891	10892	call	title
fresh	11740	12125	turn	1:1 probe
fresh	12137	12232	turn	1:2 probe
fresh	12170	12170	call	memory_capture
```

No call of the extractor stands between the close and the second task of the next session. The extraction is the plugin's work inside the harness's process (`createMemoryCaptureDrain` in `packages/opencode-plugin/src/shared/memory-capture.ts`: the plugin takes a batch with `memory.capture.next`, calls the model, and hands the result in with `memory.capture.submit`), so it ends with that process, and the next session's opening takes it up, of which `hook.ts` says "Nobody waits for it". The daemon's log of the same arm reads `project memory block of session "ses_d33f4aa12ffeQ66t60fvbxlEB7": entries served: 0` at the session's first pass and `entries served: 1` and `entries served: 3` within the next second. The README says as much in general words ("once background capture has saved it"), so no sentence of it is contradicted; the comparison's driver is what never meets the case, since it waits.

**On the repository's own generated workflow the step shows only with a provider's time.** `buildPair(7, "xs", 16, {sessions: 2, turns: 5, replaced: 1, others: 1})` (`--workflow gen:7:xs`; 16 tasks, the statements spread over sessions of 24 turns, one last session that asks) reads for `eidnara`: settled 10 of 16 with 0 stale on both projects, and `keyed` 7 and `none` 5 of 16; paced at 0 ms with 0 and with 500 ms held back 10 of 16; paced at 0 ms with 2,000 ms held back 7 of 16 with the one correction of the fresh project answered by its replaced value (`30333` for `44422`), 1 of 4 stale on the aged one; paced at 1,000 ms with 2,000 ms held back 10 of 16; and settled with 2,000 ms held back 10 of 16 again, behind a median wait of 2,778 ms a turn. The six tasks that every setting misses are those whose value stands in a tool's output or a file alone, which the scripted model does not read again. A workflow that asks far behind its statements hides the step until a call takes about as long as the session's rest.

**What it is worth for O6.2.** The comparison scores stale answers at the far right of this curve alone. A run that also stated one point of the left part, by a pace that it names, would score what a person at that pace is given; and the wait that the driver holds anyway is the figure that places a build on the `x` axis. Both are in the prototype (`time.wait`, `waits` in `work.json`).

**Limits.** The scripted model answers in about 1 ms and I held calls back by fixed times; a provider's times vary, and I measured none. The driver ends an OpenCode session by ending `opencode serve` with a signal and a Pi session by closing its input and then a signal: a person who leaves by the harness's own command may give the plugin a moment that the driver does not, which seat h344 looked at from the person's side. One to four runs a setting, up to seven runs at once on 96 cores. The generated workflow was lived once a setting, with one seed when this was written; the last paragraph adds a second seed and Pi.

**Later runs.** Seven more paced runs of the workflow, made behind this request, stand in `OUTSIDE-explore-table-3`, which sums all 40: the statement typed last was served in 1 of 30 tasks in OpenCode at a pace of 0 ms with nothing held back (29 stale), in 18 of 30 at 50 ms, in 29 of 36 in Pi at 0 ms, and in 0 of 18 in Pi at 250 ms with 500 ms held back. `OUTSIDE-explore-table-4` sums all 48 paced runs (1 of 42 in OpenCode at 0 ms), and `OUTSIDE-explore-table-5` places the step more finely where calls are held back.

**The generated workflow again, a second seed and Pi.** `--workflow gen:11:xs` in OpenCode: settled 13 of 16 on both projects with 0 stale; paced at 0 ms 13 of 16; paced at 0 ms with 2,000 ms held back 9 of 16, with the one correction of the fresh project answered by its replaced value and 1 of 5 stale on the aged one. `--workflow gen:7:xs --harness pi`: settled 10 of 16; paced at 0 ms 10 of 16; paced at 0 ms with 2,000 ms held back 5 of 16 with 11 of 13 missed and none stale, which is what `none` reads on that workflow in OpenCode: a Pi session of 24 turns at 0 ms is over in about a second, before one held call returns. One run a setting (`g11w`, `g11p0`, `g11d2p0`, `pigw`, `pigp0`, `pigd2p0`).

**What the repository already records of this, which I read late.** I searched `docs/DECISIONS.md` for the comparison's words at the start and for capture's at 14:28 UTC, behind the runs. D70 ("Pi reads what the last session left when a session opens, and no request waits for it", in force from 25 December) holds the product's side of what this request measures: its reason reads "the model call of a capture runs in Pi, so the end of Pi cancels it" and "In 14 projects with 17 labelled statements in the last message ahead of the end, the first request of the next session held none of the 17 on three builds"; it takes no wait at the first request; and among its known limits are "A message that is sent sooner, and `pi -p`, go out without the statement", a text that is read a second time, and "A session that ends while the model call of its opening runs has spent that call". D40 holds the stored messages of an OpenCode session until OpenCode has named the session, which is where the 0.7 s behind a session's first turn go. So nothing in this request is a fault of the product that nobody knew, and I dispute no word of D70. What the runs add is the other side: the comparison, by which D135 says a default is to be decided, lives every arm so that the case cannot occur, and the curve says what its shares read where it does occur, for both harnesses and by its own scorer. D70's figures also place providers on the curve: "With Haiku one extraction takes 14.5 seconds in the median and 22.9 at the 90th percentile, over 4,186 jobs of a replay ... Opus 5.5 answered in about 4.3 seconds". The 500 and 2,000 ms that I held calls back by lie below both, so the step of a run with a provider lies further right than any row here.

**The other way.** A pause between the next session's open and its first prompt also brings the statement, by the opening's read that D70 decides; this request's runs put none there. `OUTSIDE-explore-the-first-prompt` measures it: 2,000 ms in OpenCode and 250 to 1,000 ms in Pi with nothing held back.
