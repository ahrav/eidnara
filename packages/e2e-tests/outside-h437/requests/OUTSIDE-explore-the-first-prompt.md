OUTSIDE explore: the second way a statement reaches the next session is a pause behind the session's open, where the driver puts none: the opening's read begins 1.45 s behind the open in OpenCode and about 0.35 s in Pi

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat outside-h437-fields (explore, fields; O6.2), host x86_64, default branch at `9946d526c0`, release build of `direct_host_fixture` (sha256 `0b709a68...3b59af`) and `eval_runner`, OpenCode 1.19.6, Pi 1.10.0, the repository's scripted model, no provider, no run of record. Driver of `eid-outside/eid-1/outside-h437-fields` at `32516970cd`, the runner at the branch's head. Eleven runs of my workflow of ten tasks, means `eidnara`, paced at 0 ms between turns, so that each session closes at once behind its last statement and nothing of the lag is made good there; all eleven ran at once.

**Why I ran them.** `OUTSIDE-explore-the-curve` measures one way in which the statement typed last before a close reaches the next session: the old session stays open long enough. `docs/DECISIONS.md` D70 names the other: the next session reads what waits when it opens, and "it helps a user who types longer than one extraction takes". The driver cannot show that way either, in a waited run or in a paced one: it sends a session's first prompt at once behind the open, and its `session_gap_ms` stands ahead of the open (`livedSessions` in `packages/e2e-tests/src/ab-eval/compare.ts`: `closeSession`, the sleep, then the next `openSession` and its first turn), where no harness process lives and nothing is read. So I put a pause behind the open in the runner (`--open-pause-ms`, which waits behind each `openSession`).

**What I saw.** By the place of the statement before its session's close, served of asked (`packages/e2e-tests/outside-h437/curve.sh <run>`, summed over the fresh and the aged project):

| harness | product's calls held back | pause behind the open | typed last | typed second to last | typed third to last | the runs' correct of 10, fresh and aged |
| --- | --- | --- | --- | --- | --- | --- |
| OpenCode | 0 ms | 0 ms (seven earlier runs) | 1 of 42, 41 stale | 36 of 42 | 42 of 42 | 6 to 8 |
| OpenCode | 0 ms | 250 ms | 0 of 6, 6 stale | 5 of 6 | 6 of 6 | 6, 7 |
| OpenCode | 0 ms | 500 ms | 0 of 6, 6 stale | 6 of 6 | 6 of 6 | 7, 7 |
| OpenCode | 0 ms | 1,000 ms | 1 of 6, 5 stale | 5 of 6 | 6 of 6 | 7, 7 |
| OpenCode | 0 ms | 2,000 ms | 6 of 6 | 6 of 6 | 6 of 6 | 10, 10 |
| OpenCode | 500 ms | 1,000 ms | 0 of 6 | 0 of 6 | 0 of 6 | 1, 1 |
| OpenCode | 500 ms | 2,000 ms | 1 of 6, 5 stale | 6 of 6 | 6 of 6 | 8, 7 |
| Pi | 0 ms | 0 ms (six earlier runs) | 29 of 36, 7 stale | 36 of 36 | 36 of 36 | 8 to 10 |
| Pi | 0 ms | 250 ms | 5 of 6, 1 stale | 6 of 6 | 6 of 6 | 10, 9 |
| Pi | 0 ms | 1,000 ms | 6 of 6 | 6 of 6 | 6 of 6 | 10, 10 |
| Pi | 500 ms | 500 ms | 0 of 6 | 0 of 6 | 0 of 6 | 1, 1 |
| Pi | 500 ms | 1,000 ms | 6 of 6 | 6 of 6 | 6 of 6 | 10, 10 |
| Pi | 500 ms | 2,000 ms | 6 of 6 | 6 of 6 | 6 of 6 | 10, 10 |

**When the opening's read begins.** From the gateways' times (`jq -r -f outside-h437/firstcall.jq <run>/lag.json`; seven later sessions a run; ms behind the end of the driver's `openSession`):

```
opencode  pause 250   held 0    first call begins 1943..2062, first prompt at about 252
opencode  pause 500   held 0    first call begins 1949..2034, first prompt at about 502
opencode  pause 1000  held 0    first call begins 1854..1947, first prompt at about 1002
opencode  pause 2000  held 0    first call begins 1435..1514, first prompt at about 2002
opencode  pause 2000  held 500  first call begins 1428..1526, ends 1929..2028, first prompt at about 2002
pi        pause 250   held 0    first call begins 379..387,   first prompt at about 251
pi        pause 1000  held 500  first call begins 339..348,   ends 841..849, first prompt at about 1001
```

In OpenCode the extractor's first call of a session begins 1,428 to 1,526 ms behind the open where no prompt has come by then, and where a prompt comes sooner it begins behind that prompt's turn, 1.85 to 2.06 s behind the open. In Pi it begins 339 to 387 ms behind the open, which is D70's "a quarter of a second behind the opening" counted from the driver's mark. A statement that waited is in the first request where that call has ended before the first prompt: with 500 ms held back, at a pause of 1,000 ms in Pi (6 of 6) and not yet at 2,000 ms in OpenCode for the statement typed last (1 of 6, the call ending 1,929 to 2,028 ms behind the open and the prompt going out at 2,002).

**With D70's figures.** One extraction takes 14.5 s in the median with Haiku and about 4.3 s with Opus 5.5, by D70. Read against these runs, the statement typed last before a close is in the next session's first request where that request comes more than about 0.35 s and one extraction behind the open in Pi, and more than about 1.45 s and one extraction in OpenCode: some 5 to 16 s. I held calls back by 500 ms at most here and measured no provider.

**What it is worth for O6.2.** The comparison's driver lives neither of the two ways: where it waits, the statement is always there, and where the prototype's paced run takes the wait out, the first prompt comes at once and the gap lies where it cannot help. A paced run that is to stand for a person needs its pause behind the open, and one that is to stand for a script needs none; the two read 10 of 10 and 6 to 8 of 10 in OpenCode with nothing held back. I did not put that pause into the driver: it is one more member of `time` and one sleep behind `openSession`, and the runner's flag shows what it would read.

**A miss that the trace places elsewhere.** In the run with 500 ms held back and 2,000 ms of pause in OpenCode the five stale answers are counted under `lost` at `retrieval`, since the statement was stored between the request and the driver's reading; `OUTSIDE-explore-late-is-not-lost` has the lines.

**Limits.** One run a setting, eleven at once. The pause is the runner's, behind every open alike, with the sessions otherwise back to back. The times are from the end of the driver's `openSession`, which for Pi lies about 0.3 s behind the start of the process and for OpenCode behind the session's creation. No provider.
