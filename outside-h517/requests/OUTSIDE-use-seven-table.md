OUTSIDE use: the seven conditions by what a run of the comparison can hold of its own, with the run that showed each (part 2 of the result table)

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h517 (use, usability; O6.4), host x86_64. Every run is a TRIAL of `eval:compare` with the scripted model and the seat's own workflow and labels; the runs `t1` to `t11` at the default branch's `04aa09b269c69e9422a0215b43b8c2c1ea6d8fc6`, checkout clean. Part 1 (`OUTSIDE-use-road-table`) holds the road and each run's command and end.

**Does the page of a run let its reader answer "did this run exercise each of the seven"? No, for none of the seven, at this commit.** The page's one place that names the seven, "### Fault cases", is the checkout's registry printed whole: 50 lines, 12,978 bytes, sha256 `7c91b6e23eab5e8116e595495923c804c83c46d148378e2279cbd5d3bd198d26` in the page of each of these seven runs: `t1` (no record), `t2` (whole, OpenCode), `t4` (a harness that died), `t6` (the isolation target failed six times), `t8` (a task stopped in each arm), `t9` (the daemon killed under an arm), `t11` (whole, OpenCode and Pi, 16 of 16 arms). What a run did for a condition stands in other sections, and for two conditions in none.

| condition | can a run hold its own exercise? | the run that showed it | what the directory holds | what the page says, and where | rows of the table whose tests the run starts |
|---|---|---|---|---|---|
| crossed identities | yes, each run that reaches the isolation target | `t2`, `t11` | `isolation/case-1-build.json` (1.12 `same`), `case-6-build.json` (6.11 `same`), cases 2 to 4 | "### Isolation cases": six rows `stands yes`; the three counts 0, 0, 0 | 5 of 7 |
| access revoked during retrieval | yes, the same | `t2`, `t11` | `isolation/case-5-build.json`: 5.1 `same`, 5.13 `same`, 5.2 `ruled: served` | the same section; 5.2 is named in the sentence on texts served to a party outside the case | 3 of 3 |
| stale updates | yes, where the workflow holds a corrected value (the seat's does) | `t2`, `t11` | each record's row of task-002; the scores' `stale_answers` (0/1 fresh, 0/2 aged, each means) | the row `stale_answers` of each cell | 0 of 6 |
| crashes | in one way alone: a daemon that ends under an arm ends the run | `t9` | `broken-arm.txt`: "the arm opencode-fresh-eidnara: Error: the host is not running after turn 1:1"; no record of that arm | "asked for and left no record: `eidnara`"; the cause stands in `broken-arm.txt`, which the page does not print | 0 of 6 |
| cancellation | yes, where a task meets its deadline (the seat held the model for it) | `t8` | 8 rows with `censored: hard_deadline_ms`; the 24 tasks behind them answered | each arm: "1 of 4 tasks was stopped at `hard_deadline_ms`"; `latency`: "p95 at least 5000 ms (4 tasks, 1 stopped)" | 0 of 7 |
| replay | yes, each run that reaches the isolation target | `t2`, `t11` | `isolation/case-1-build.json` 1.7 `same`; `case-6-build.json` 6.3 `ruled: nobody` | "### Isolation cases", by case and not by probe | 2 of 6 |
| a disabled Eidnara | yes, each run with the means `eidnara_off` | `t2`, `t11` (OpenCode and Pi) | the off arms' records; each head `stored_memories: {"count":0}`; `product_calls 0` | the arm's section (no line on what it stored) and the column `eidnara_off` | 0 of 4 |

Of the 45 rows, a run starts the tests of 10. A whole trial held its own exercise of five of the seven (`t2`, `t11`); with a held model, of six (`t8`); a crash the run holds only as its own end (`t9`).

**The bet's two expectations.** (1) "At least three places ahead of a first report where the road stops, misleads or wastes a step": found, five (part 1, rows 1, 4, 5, 8, 10). (2) "A finished trial's directory lets its reader show for at most four of the seven that this run exercised them, and for none of crashes and cancellation": found as five, not four (I had not counted the corrected value of a workflow as the run's own stale update); crashes and cancellation as expected in a plain trial. "The page's section reads the same whether the run's own exercises ran, failed or were left out": found, byte for byte, in seven pages.

**The findings, each a request of its own, with the lead's word as it stood at 08:20 UTC.**

| request | what | the lead |
|---|---|---|
| `OUTSIDE-use-page-names-seven-run-holds-nothing` | a trial with no record and no isolation case prints all seven | taken, worked at once in #2515's page; O6.4 stays at 1 |
| `OUTSIDE-use-whole-trial-seven-by-its-own-records` | the table above for `t2`; three conditions exercised outside the table's rows; the off arm's stored count on no line | taken; the sentence ahead of the table will say it; row 1113 |
| `OUTSIDE-use-off-arm-stored-count-by-hand` | a record "off, six stored" gives `t2`'s page byte for byte | received |
| `OUTSIDE-use-off-arm-stored-prototype` | the prototype for row 1113, commit `db03922b49` on the seat's branch, its test failing at the tip | filed 08:18 UTC |
| `OUTSIDE-use-isolation-failed-page-says-not-stated` | six of six cases failed; the page reads "not stated" and the 45 rows | received |
| `OUTSIDE-use-road-has-no-start` | no document names the seven; the README names `eval:compare` nowhere | received |
| `OUTSIDE-use-road-table` | part 1 of this table | received |

**Limits.** One run of each kind, one host, two commits at most, a scripted model throughout, made-up labels, no run of record (this login is refused `sudo`), no earlier release given (the older-store test never started), no payload built. A pass of a run says that the command ended so here; no figure of a run is a quality figure and none is set beside another harness's.
