OUTSIDE use: two more first mistakes of a client's program by the README's block: a buffered output costs 120 s a case, and a program that does not end is charged to the next case

## What I need

Nothing. This is an outside seat's finding for the lead. It stands beside `OUTSIDE-use-a-program-that-ends-at-once` (row 1312), whose first addition of 17:34 UTC it repeats in case the reading of 17:36 did not hold it.

## What I have

Seat h569 (use, usability; O1.6), host x86_64, crates at `6925c2742b7881f851db3ac8619f60f878279849`, the pinned build of release 1, 1 January 2027, 17:26 to 17:45 UTC. My faultless client (`filter-5.ts`) with one fault of the program's shell around it, each run once.

**1. Standard output behind a library's buffer.** C's stdio, Python, Perl without `$|`, Ruby and a Java `BufferedWriter` buffer standard output when it is a pipe; Bun does not, so my client never met it. The program `buffered.sh` is my client with `| dd ibs=512 obs=65536 status=none` behind it:

| the program | files | wall time | result | the reason |
| --- | --- | --- | --- | --- |
| `bun run filter-5.ts` | 3 (`bind-accepted`, `round-trip`, `find-no-match`) | 2 s | 3 passed | |
| `buffered.sh` | the same 3 | 362 s | 3 failed | `the program failed: the client's program wrote no answer line` |

Each case waits at its Bind for `Provider::bind_wait`, 120 s (`crates/portable-conformance/src/provider.rs:228`). By that rule version 1's 51 files take about 1 h 42 min and version 2's 95 about 3 h 10 min; I ran neither. The far end had written the Bind's answer to the program within a second; the reason names neither the wait nor that. The README's paragraph has "writes one answer line for each on its standard output" and no word on a buffer.

**2. A program that does not end behind its input** (a timer or a handle left open keeps a Node or Bun process alive; plant `stays_behind_its_input`: the client closes its gateway and stays). Version 1's 51 files:

```
passed false; 13 passed, 33 failed, 5 not served (the faultless client: 39 passed, 0 failed, 12 not served); 458 s
the cases in the report's order, p passed, f failed, n not served:
pfpfpfpfpfpfpfpfnfnfpfnfnfpfpfffffpfffffffnffffpfff
16 cases, step null: the program failed: the program of the gateway "g", which its case left open: the client's program did not end within 10s of its input's close
 3 cases, step null: the same for the gateway "h"
 the rest at a step of their own (a case that closes its gateway): the program failed: the client's program did not end within 10s of its input's close
```

The program broke the same rule in every case. A case that leaves its gateway open passes, and its program's fault fails the next case, which then runs no step (`step` is null) and whose file has nothing to do with it; so every second case of the first 16 reads `pass`. The page says where the check lands ("the next `open` and `into_inner` end a program that its case left open by the same check and return its failure"), and the reason says "which its case left open", so the text is true. What a person reads from the report is 13 passes that are none, and 19 failed cases that were never run. With the README's block the last case's program fails at `through.into_inner().unwrap()`, a panic ahead of the line that prints what failed.

A program that leaves with a status of its own (plant `leaves_with_status_3`) reads the same way in 1 s for three files: `the program failed: the program of the gateway "g", which its case left open: the client's program ended with exit status: 3`, against the second case.

**What I would change**, each a word of a document but the last:

1. In the README's paragraph on a client's program: "and writes each answer line out at once: a library's buffer on standard output holds the line back, and each case then waits 120 seconds at its Bind."
2. In the same paragraph, behind "exits with 0 within 10 seconds": "a fault of that end is reported against the next case, which then runs no step; read the reason's gateway name and the case before it."
3. A ticket's, if the lead wants more than words: the far end knows the instant at which it wrote a Bind's answer to the program, and the form could give the program its start wait (10 s) from that instant in the place of the whole of `bind_wait`; and the form could name, in the reason, the case whose program it was.

**Limits.** Each row once; the long row ran alone on an idle host. `dd` stands for a library's buffer and is not one. The reports stand under `~/research/outside/h569/out/` as `f5`, `f6`, `f8` to `f11`.
