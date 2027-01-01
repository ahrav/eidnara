OUTSIDE explore: result table, part 3 (the answers behind the verdicts, three Bind answers, a second repository)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h523 (explore, fields), host x86_64, for the source's statement O4.4. Parts 1 and 2 are `OUTSIDE-explore-result-table.md` and `OUTSIDE-explore-result-table-2.md`. Part 2 listed as unestablished whether two scripted providers differ in answers that no expectation pins; this part measures it for release 1's own files. Records: `~/research/outside/probe-answers/`, `tables/answers.tsv`, `bind-answers/`; on the branch under `outside/h523/`.

### 14. The answers of the scripted provider, not only the verdicts (`probe-answers.sh`)

A recorder of six lines of shell stood in a client's place (`ThroughProgram`), handed every line on and kept it. For each of the 46 states from the tag `contract-release-1` to the tip (and for the tag and the tip by name), the state's suite ran release 1's 37 files on its own `ScriptedProvider::new()` through the recorder, twice. A run's record is its answer lines, sorted, with the values that a provider draws (handles, keys) and the request ids replaced.

| What | Figure |
| --- | --- |
| runs | 96; every one passed 37 of 37 with the recorder between |
| lines a run | 349 requests, 349 answers |
| the two runs of one state | equal in 48 of 48 |
| distinct sets of request lines over the states | 1: every suite since the release sends the same 349 lines for these files |
| distinct sets of answer lines over the states | 2: `9ee1b3f414b8` in the 5 states from the tag to 27 December 05:02 UTC, `1deec0c5ee2a` in the 41 states from #1832 on |
| what changed | 58 of the 349 lines, each a bound Bind answer: the capabilities gained `{"source":"host_records","operations":["find"],"candidates":true}`; the other 291 lines are equal |

So on the release's frozen files the 26 different `scripted.rs` under the one name gave two sets of answers, and the one change is a capability that the contract's rule on open answers lets a build add and a client ignore. For version 1's published set the scripted provider has held still in what it answers; the name's gap shows on the draft's directory, as the first finding has it.

### 15. What three builds answer to the Bind of the contract's own example

The line of `docs/portable-contract.md` (`{"bind":{"request_id":"b-1","versions":[1],"workspace":"ws-7","principal":"p-1","host_session":"s-3","sources":["memory"],"operations":["find","read"]}}`) sent to `eidnara-host gateway` of each build, each daemon under a data root and a configuration directory of its own, each `stopped` behind it:

```
the pinned build of release 1:
{"request_id":"b-1","version":1,"handle":"a677...","capabilities":[{"source":"memory","operations":["find","read"]}],"scope":{"workspace":"ws-7","principal":"p-1"}}
the host package of eidnara-2026.12.29:
{"request_id":"b-1","version":1,"handle":"12fe...","capabilities":[{"source":"memory","operations":["find","read"]},{"source":"host_records","operations":["find"],"candidates":true}],"scope":{"workspace":"ws-7","principal":"p-1"}}
the tip's build:
{"request_id":"b-1","version":1,"handle":"179d...","capabilities":[{"source":"memory","operations":["find","read","capture","write"]},{"source":"host_records","operations":["find"],"candidates":true}],"scope":{"workspace":"ws-7","principal":"p-1"}}
```

The tip's line is, but for the handle, the one that the contract's page gives for a later build under version 1, and the page says of it "A build that serves `write` of `memory` lists it among the operations of `memory` for every binding, even one of version 1". The words `capture` and `write` are what the crate of the tag `contract-release-1` "does not keep": they are the 36 failures of the second finding. By the page's sentence and the landing of #2496 (31 December 18:22 UTC) every build of the default branch since then reads so; I did not build the commits between to see it. The run agrees with the page; it contradicts no sentence.

### 16. A second repository's run names the suite

A crate outside the workspace took `portable-contract` and `portable-conformance` by path from the branch's head, as a second repository takes them by git, and ran `run_dir(&mut ScriptedProvider::new(), &fixtures_dir(), "second-repository")`. Its report, word for word:

```
{"bound_versions":[1],"build":"scripted-provider-0.1.0","case_set":{"count":51,"digest":"22d2ce6d076b05e64c7101e4dc6a26857c359efef2804e6763a0b6ad9a8d0bc6"},"contract_version":1,"host_revision":"second-repository","passed":true,"program":null,"suite":"fce55624ebc6de1a330002f343b231c14242d0042f8b8d58c32d765aebcc0f1b"}
```

The shell line of the prototype, run in `crates` of the checkout, prints the same `fce55624...`.

### 17. One proposal beside the member, with its figure

The tree's lane that holds the scripted provider and a real build to each other answer by answer compares 7 files in 5.7 s (`shared_cases::`, at the branch's head). The same runner carries 53 of the 138 case files, and the record's test compared all 53 in 16.8 s with no difference. A lane over every file that the runner carries would hold the working standard to the real build on 38 percent of the fixtures in place of 5 percent, for about 11 more seconds of a run.
