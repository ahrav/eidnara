# Outside seat h379 (explore, fields): what a cut leaves of an extraction answer

Records of an outside seat of the campaign eid-1, kept on the seat's own branch. Nothing here is for landing.

The bet, for the source's statement that optional model work runs through the host's accounting, deadlines and
cancellation: what the host's deadline, the host's cancel and the output limit leave of an extraction call that the
host's account paid for. An extraction answer is a list of decisions, one a source message. A call that is cut
behind some of them is charged whole, and the default branch uses none of it. The prototypes read such an answer as
a log with a torn tail: the decisions that closed ahead of the cut are kept, and the sources behind it are asked
again.

## What stands where

- `crates/daemon/src/memory_capture.rs`: `whole_decisions_of_cut`, the reader, and `holds_a_whole_decision`.
- `crates/daemon/src/memory_capture/native.rs`: the two switches (`KEEPS_WHOLE_DECISIONS_OF_A_CUT`, which a daemon
  started with `EIDNARA_CAPTURE_KEEP_CUT=1` in its environment has on as well,
  `SIZES_BEHIND_A_CUT`, both off), the member `cut` of `memory.capture.submit`, and the count of a call whose cut is
  named beside its text.
- `crates/daemon/src/outside_h379_cut_answer_tests.rs`: the tables A to F and the row of the environment's switch (ignored, run by hand), and four tests.
- `packages/opencode-plugin/src/shared/memory-capture.ts` and `packages/pi-plugin/src/memory-capture-native.ts`: the
  host's side, under `EIDNARA_CAPTURE_KEEP_CUT=1`.
- `packages/pi-plugin/src/outside-h379-cut-answer.test.ts`: the host's side at the tip and under the switch.

## The runs

```text
cargo test --locked -p daemon --lib h379_table -- --ignored --nocapture --test-threads=1
cargo test --locked -p daemon --lib h379_
PATH=/opt/node/line-24/bin:$PATH bun test src/outside-h379-cut-answer.test.ts    # in packages/pi-plugin
```

A row of a table is a line that begins `H379|`. The files `table-a.txt` to `table-f.txt` hold the rows of the runs
on the commits that `runs.txt` names, on an x86_64 host of 96 cores, with no model: the scripted answer holds one
decision for each source of the work, in the work's order. `usage-probe.txt` holds what Pi's executor reports of a
call's tokens at each cut. `tree-lib-tests-prototype-on.failed.txt` and `tree-lib-tests-prototype-off.failed.txt`
hold the tests of the daemon's library that failed in one whole run each, with the first prototype on by default
and off; all of them passed when run by themselves.

## The columns

Tables A and E: the arm, the place of the cut, the bytes ahead of it, the decisions that closed ahead of it, what
the submits of the cut answers were told (the first three), the sources that the store had taken behind the first
cut answer, the calls of the host's model in all, the sources those calls held, their input bytes (`system` and
`prompt`), the bytes of the answers as far as the model wrote them, those of them that stood in a decision the
daemon took, the rules stored, the sources stored, given up and still waiting, the failures recorded, the
dispatches, the waits that the store held when the host asked again (a lower bound, in milliseconds), whether the
store ended with the memories of the uncut run, and in table E the last answer to the host and the project's
`extraction` row of the daemon's model usage as calls, calls with no report, calls it could not use, input tokens
and output tokens (the scripted host reports bytes over four where Pi has a report, and nothing where Pi has none).

Tables B and D: the sources, the rules stated (B) or the harness and the rules stored before (D), the bytes of the
whole answer, the limit and its bytes, the arm, and then as above with the calls that were cut and the most sources
of one call.

The arms: `tip:<word>`, the host names the cut by that word and hands back no text; `tip:text`, it hands back the
text as far as it came; `keep`, the same with the first prototype on; `keep+size`, with both; `tip:text+<word>`, it
hands back the text and names the cut beside it, the daemon not keeping; `keep+<word>`, the same with the daemon
keeping.

Table F: the bytes of a reply, the rules of a typed message, the sources of the first call, the bytes of its answer,
the limit at which every answer is cut (half of that), the arm, the calls, the calls that were cut, the sources those
calls held, their input bytes, the calls and the input bytes of the uncut run, the rules stored and stated, the
failures recorded, and the last answer to the host.

The header of a table whose first line is its header (B, D, F) is printed on the line of the test's name; the
records hold it as their first line.

`draft-sentences.md` holds what a ticket would add to the two documents and the README for the member `cut`; none of
it stands in them. OpenCode's executor carries an answer with its word at the output limit alone
(`packages/opencode-plugin/src/hooks/context/memory-capture-native.ts`, one test in its own test file).

Table G: table A's columns on a route that reads each typed message for its standing statements ahead of its
extraction (`memory.statement_reading.enabled`), with the readings and the extractions that the host's model answered
in place of the calls, and a last row for the first answer of a small piece cut at every seventh place.

Table H: the arm, the place, the calls of the host's model, their input bytes, those bytes over four, the rules
stored, the failures, the last answer, and the project's `extraction` row where a host that names a cut beside its
text sends the counts of the call's opening with it (the input whole, one token of output), as Pi's executor does
under its switch.
