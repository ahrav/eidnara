OUTSIDE use: the host's task, started again under another directory of the person's, prints the old decision with status 0

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h412 (use, ergonomics), statement O5.5, host x86_64. Build: the default branch at `3e3647d13c315b07269661fe9cf0387a148b221d`, debug profile, built by the five lines of the header of `packages/e2e-tests/scripts/typed-walk.ts`; the instrument is `packages/e2e-tests/scripts/h412-second-start.ts` at `914d1654b8` on `eid-outside/eid-1/outside-h412-ergonomics`.

**What I did.** The typed walk's own story, in its four tellings (Pi first and OpenCode first, at a checkout's root and in a directory with no repository): the decision `Name every temporary file with the prefix zq17.` typed in the first harness, the example `resumed_task` begun behind it, the daemon restarted, the correction (`kw83`) typed in the other harness, the daemon restarted. One thing more, which a person with two checkouts of one repository has: the same decision typed in the first harness in a directory beside the first (`<work>-beside`, a checkout where the first is one), and never corrected there. Then the task is started again with the state of its first start and with the directory beside in the place of the first, which is what a unit file or a crontab line holds that was written for the other checkout:

```
cd packages/e2e-tests
TMPDIR=<a directory of the run> H412_OUT=<records> bun scripts/h412-second-start.ts "" "b8x"
```

The start itself, from the record of one telling (OpenCode first, a directory with no repository):

```
XDG_DATA_HOME=<home>/data target/debug/examples/resumed_task <home>/task.json <home>/work-beside "temporary file prefix" target/debug/eidnara-host gateway < /dev/null
```

**What I saw, word for word.** Status 0. Standard output:

```
{"content":{"category":"PROJECT_RULES","rationale":"Name every temporary file with the prefix zq17.","summary":"User stated: Name every temporary file with the prefix zq17."},"key":"mem_b19630ddcaf715e46793bc07b5e424f9","revision":1,"source":"memory","told":"missing"}
```

Standard error (the gateway's log and the task's one line):

```
{"event":"answered","request_id":"c1","outcome":"bound","duration_us":8484,"wait_us":1039,"data_root":"<home>/data"}
{"event":"answered","request_id":"c2","outcome":"missing","duration_us":1220,"wait_us":44}
resumed_task: the record is gone or marked outdated; finding again
{"event":"answered","request_id":"c3","outcome":"complete","duration_us":6637,"wait_us":23}
{"event":"answered","request_id":"c4","outcome":"content","duration_us":2430,"wait_us":13}
{"event":"input_ended"}
```

The same start with the first directory, in the same second of the same telling, prints the correction, told `changed`, status 0 (start `a0`).

**The count.** 8 of 8: the four tellings, each in two runs (`~/research/outside/h412/out/run1/*.json`, `run2/*.json`, the start named `b8x`; `table.tsv` in each). In all 8 the result is the decision (`zq17`) with status 0 and `"told":"missing"`; in all 8 the start `a0` beside it prints the correction. The two runs are equal in every one of their 128 cells.

**Why this is the statement not met.** The correction is in the store, the task is "started again behind a restart", and its result is the old decision with the status of a success. Nothing was gone and nothing was outdated: the saved pair reads `missing` because this binding is another project's, which the example's header says can happen ("under another binding the saved pair can read `missing` though its record stands") and its one line on standard error denies ("the record is gone or marked outdated"). A supervisor reads the status, and a person reads the line.

**The neighbours of the cell, same runs.** Where the other directory holds no such rule the task ends with 1, and the words are the same wrong ones, `resumed_task: the record is gone or marked outdated; finding again` and `resumed_task: the Find named no result`: an empty second checkout or folder (`b8`, 8 of 8); a folder below a directory with no repository (`b5`, 4 of 4; below a checkout's root the same start prints the correction, 4 of 4, as the contract says of the nearest `.git`); and the right directory under another data root on which a daemon runs (`c7`, 8 of 8; its request is `OUTSIDE-use-refused-bind-names-no-data-root.md`). In none of the 28 does a line of the task or of the gateway's log name a directory or a project: the log's `bound` line names the data root, which is the same one in `b5`, `b8` and `b8x`.

**Where it stands in the code.** `crates/portable-conformance/examples/resumed_task.rs`: `Gateway::resumed` (line 260) takes `missing` as the leave to find again by the saved query and prints the first result with no label; line 265 is the sentence; lines 7 and 8 of the header say that the task does not check its two starts against each other. `docs/portable-contract.md`, the row `missing` of "The caller's action for each word", names three cases ("the record is gone, never was that source's, or is hidden from the binding"), of which the example's line names one; the client rule on a task that starts again says "the host binds anew, so that the source reaches the same memory for the same principal" and gives a host nothing to see that by: Bind's answer returns the workspace and the principal as the host named them.

**What I would change, smallest first.** (1) The sentence: behind `missing` the task says what the contract's row says, that the record is gone or that this start reaches another memory than the first. (2) The task keeps, beside the pair, what it itself knows of its first binding (the directory's real path, the data root's variable as its environment had it, the principal) and, behind a `missing` under a binding that differs in one of them, ends with 1 and names which one differs, in the place of finding again in a memory that may be another project's; a `missing` under the same three finds again as today. That turns this cell from a wrong result with status 0 into a refusal with its cause, and leaves the cell below a checkout's root, where the Read answers `changed`, as it is. I am prototyping (1) and (2) on my branch and will add the table behind them in a request of its own. (3) The gateway's log could name the project root on the `bound` line of a mapped Bind, as it names the data root since #2557, so that two starts can be laid side by side by a person; no answer changes.

**What this leaves unestablished.** The model is the walk's scripted one and the daemon its fixture; the gateway and the task are the tip's own programs. One host, each cell twice. The directory beside holds the same sentence because I typed it there: with another rule in the query's words the task would print that rule, which I did not run. Nearest earlier work: h386's last avenue names "the second start of the task under another directory", not run, and its prototype holds the task to the principal of its first start.
