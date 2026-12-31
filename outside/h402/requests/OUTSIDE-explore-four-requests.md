OUTSIDE explore: the daemon over every history of four requests: the same picture at twelve times the size, 0 of 1,230 writes of an answer taken with the prototype against 744, and all 11,310 verdicts equal to the reference

## What I need

Nothing. This is an outside seat's finding for the lead: the table that part 1 of the result table promised when the run ended.

## What I have

Seat h402 (explore, system), for the source's statement O3.3, its second and third parts. Host x86_64 (`uname -m`). The enumeration of `OUTSIDE-explore-write-names-what-was-shown` with one more request in each history: 13,824 histories, 3,770 beginnings, each asked by three hosts, 11,310 verdicts, 34,560 passes, in the daemon's in-process harness on the prototype's build (`90e8043ec1`, debug, Pi's rows), with the test's count changed from 3 to 4 for the run and put back.

**The command and what I saw**, the nine structs on one line each:

```
cargo nextest run --profile ci -p daemon --lib --locked outside_h402::no_short --no-capture
h402 verdicts: {
    (Nothing, Whole): Verdicts { answer_refused: 410, answer_taken: 0, other_refused: 0, other_taken: 847 },
    (Nothing, Not): Verdicts { answer_refused: 76, answer_taken: 334, other_refused: 84, other_taken: 763 },
    (Nothing, Cut): Verdicts { answer_refused: 0, answer_taken: 410, other_refused: 0, other_taken: 846 },
    (EachResult, Whole): Verdicts { answer_refused: 410, answer_taken: 0, other_refused: 0, other_taken: 847 },
    (EachResult, Not): Verdicts { answer_refused: 410, answer_taken: 0, other_refused: 246, other_taken: 601 },
    (EachResult, Cut): Verdicts { answer_refused: 410, answer_taken: 0, other_refused: 96, other_taken: 750 },
    (AsAPlugin, Whole): Verdicts { answer_refused: 410, answer_taken: 0, other_refused: 0, other_taken: 847 },
    (AsAPlugin, Not): Verdicts { answer_refused: 410, answer_taken: 0, other_refused: 847, other_taken: 0 },
    (AsAPlugin, Cut): Verdicts { answer_refused: 410, answer_taken: 0, other_refused: 96, other_taken: 750 },
}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4997 filtered out; finished in 3816.04s
```

| What the write names | Writes of a transient answer taken, of 1,230 | Writes of another step refused, of 2,540 |
|---|---|---|
| nothing (the default branch's rule) | 744 (334 behind a failed pass, 410 behind a cut window) | 84 |
| the shown end and each result behind it | 0 | 342 (246 behind a failed pass, 96 behind a cut window) |
| the same, and one untold result behind a failed pass (the plugins) | 0 | 943 (847, 96) |

The test passed, so each of the 11,310 verdicts is what the reference of the documents says for its host; and the nine rows are, number for number, what the second copy of the reference gave without a daemon an hour earlier (`~/research/outside/runs/reference-4.txt`; part 1 of the result table, table 5). Shares, against three requests: a write that names nothing lets 60.5 of 100 answers write (62.5 at three requests); a host that names each result has 13 of 100 other writes refused (8 of 100), the plugins 37 of 100 (36 of 100). The share that names cannot tell grows with the length, because more of the longer histories hold a listed result somewhere behind an end that the daemon was shown.

**Limits.** One run. It took 3,816 s for 34,560 passes in one test on one store, against 99 s for 2,112 passes at three requests: a pass got slower as the store took on its 13,824 sessions (about 28 a second at the start, 2 to 6 at the end, with other builds of mine beside it), which says something of this harness under thousands of sessions and nothing of the gate. Histories of five requests were not run on the daemon; the reference alone gives 8,944 of 15,000 answers taken for a write that names nothing and 0 with either host (part 1, table 5). Record: `~/research/outside/runs/prototype-gate-4-requests-three-hosts.nextest.txt`, the log without the daemon's own lines, also on the branch under `outside/h402/runs/`.
