OUTSIDE use: a program that ends at once costs every case ten seconds: the README's block with a wrong path for the program takes 8 min 34 s to say so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h569 (use, usability; for the source's statement O1.6), host x86_64, default branch at `6925c2742b7881f851db3ac8619f60f878279849`, 1 January 2027, 17:14 to 17:25 UTC.

**What I did.** The first mistake of a client's author is not in the client: it is the program's line in the README's block, `let program = vec!["bun".into(), "run".into(), "/path/to/filter.ts".into()];`. I ran the block (version 1's 51 files, the pinned build of release 1, `ThroughProgram::new`) with four programs that a first try can hold, each once:

| the program | wall time | cases failed | the reason in the report |
| --- | --- | --- | --- |
| `nonexistent-h569-program` (no such file on the PATH) | 4 s | 51 of 51 | `the program failed: the client's program: No such file or directory (os error 2)` |
| `bun run /nonexistent/filter.ts` (the README's line with a path that is not there) | 514 s | 51 of 51 | `the program failed: the client's program did not start its gateway command within 10s` |
| `cat` (a program that takes no gateway command and ends at once: `cat: invalid option -- 'c'`) | 514 s | 51 of 51 | the same |
| `sleep 3600` (ends at once for the same cause) | 514 s | 51 of 51 | the same |

For comparison, my client passes the same 51 files in 17 s.

**What it means for the person.** A program that is not found fails in 4 s with the system's own words. A program that starts and ends at once, which is what an interpreter does with a wrong script path, a syntax error or a missing module, costs each case the whole wait of `ThroughProgram::START_WAIT`, 10 s, and the reason names the wait and not the end: it does not say that the program had exited, nor with which status. Bun's own line, `error: Module not found "/nonexistent/filter.ts"`, goes to the run's standard error once a case (51 times here), so a person at a terminal sees it and the report does not hold it. The person then either waits 8 min 34 s for a report of 51 equal lines (version 2's 95 files would take about 16 min by the same rule; I did not run that), or ends the run by a signal, and for that the README says: "A run that a signal ends, as a cancelled job is, cleans up nothing: a daemon it had started runs on under the data root", with a paragraph of steps to find and stop it.

The page of `ThroughProgram` states the cost as a limit: "A program that exits before it starts its gateway command costs that step the whole wait too."

**Where it stands.** `crates/portable-conformance/src/through_program.rs`, `Running::started` (lines 141 to 151): one `opening.recv_timeout(bound)` for the relay to open both pipes, with no look at the program, whose `Child` the same struct holds. A test pins the text for a program that has exited: `a_helper_of_a_program_that_exited_ends_with_its_group_at_the_failed_step` (`crates/portable-conformance/tests/through_program.rs`, near line 1211) asks that the reason hold `within 900ms`, its bound. So a change of the form is a ticket's and no prototype of mine; I wrote none.

**What I would change**, smallest first:

1. A sentence in the README's paragraph on a client's program: "Start the program once by hand before the run, with `cat` in the gateway command's place, and type a line: a program that ends before it starts its gateway command costs each case 10 seconds, and the report then names the wait."
2. In the form: while it waits for the relay, look at the program (`Child::try_wait`), and where it has ended and no relay has opened, fail the step at once with a reason that says so and gives the status, as `the client's program ended with exit status: 1 before it started its gateway command`. The helper's test then pins the new text, and its other duties (the group's kill, nothing left in the caller's directory) stand.
3. Or in the run: behind the first case whose program did not start, fail the rest of that gateway's cases with the same reason and no further wait.

**Limits.** One host, each row once; the three long rows ran side by side and took the same 514 s, which is 51 times 10 s and the run's own 4 s. I did not measure version 2's files. The runs' reports and standard error stand under `~/research/outside/h569/out/` as `f1` to `f4`.

**Added 17:34 UTC: the second first mistake, an output that is buffered, costs each case 120 seconds.** Most languages' standard libraries buffer standard output when it is a pipe (C's stdio, Python, Perl without `$|`, Ruby, a Java `BufferedWriter`); Bun's does not, so my client never met it. I put my faultless client behind a buffer of 64 KiB (`bun run filter-4.ts "$@" | dd ibs=512 obs=65536 status=none`, the program `buffered.sh`) and ran three of version 1's files (`bind-accepted.json`, `round-trip.json`, `find-no-match.json`) on the pinned build:

| the program | wall time for 3 files | result | the reason |
| --- | --- | --- | --- |
| `bun run filter-4.ts` | 2 s | 3 passed | |
| `buffered.sh` | 362 s | 3 failed | `the program failed: the client's program wrote no answer line` |

Each case waits at its Bind for `Provider::bind_wait`, 120 s by default (`crates/portable-conformance/src/provider.rs:228`), and then fails. By that rule the 51 files take about 1 h 42 min and version 2's 95 about 3 h 10 min (not run). The reason is true and names neither the wait nor what the far end knows: it had written the Bind's answer to the program within a second, and no line came back. The README's paragraph says "writes one answer line for each on its standard output" and has no word on a buffer.

What I would change for it, a word of a document: in that paragraph, "and writes each answer line out at once: a library's buffer on standard output holds the line back, and each case then waits 120 seconds at its Bind". A step further, a ticket's: the far end knows when it has written a Bind's answer to the program, and the form could give the program a short wait from that instant (the 10 s it already gives a program to start) in the place of the whole of `bind_wait`.
