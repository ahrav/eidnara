OUTSIDE use: the joint result of the README's program road is the same bytes with a client, with no client and at the interface; the README names no run that holds the client

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h414 (use, usability; O4.4), host x86_64, default branch at `48b3349841`, branch `eid-outside/eid-1/outside-h414-usability`.

**What I did.** From a second repository (`outside/h414/second`, the two crates of `48b3349841`) I ran both case directories through a client's program as the README's block at lines 1327 to 1343 has it (`ThroughProgram::new(provider, program, Vec::new(), …)`, then `run_dir`), with two programs in turn:

- a client, `filter.ts`, 533 lines of TypeScript (469 in its first draft) written from the README, `docs/portable-contract.md` and the page of `ThroughProgram` alone;
- no client at all: `sh -c 'exec "$@"' sh`, which starts the gateway's command in its own place and reads no line.

Each on the scripted provider, on the pinned build of release 1 (`BuildProvider::from_release`, the README's block as written) and on a real build of the tip, beside the run at the interface, and I kept each report with `serde_json::to_string_pretty`, as the README says ("A run's report is the result to keep").

**What I saw.** Every run passes, and within one provider and directory the four reports are one file but for the string I typed as the host's revision. SHA-256 of each report with `host_revision` taken out (`jq -S -c 'del(.host_revision)' <report> | sha256sum`, first 16 digits):

| directory, provider | interface | client | no client | client, every variation | pass, not served |
| --- | --- | --- | --- | --- | --- |
| release (51), scripted | `2fd596f58250817d` | same | same | same | 51, 0 |
| version 2 (83), scripted with `write` | `b413c8f4e9705260` | same | same | same | 83, 0 |
| release, pinned build of release 1 | `12402ed839da94b3` | same | same | same | 39, 12 |
| release, real build of the tip | `cd33e92d42d14971` | same | same | same | 42, 9 |
| version 2, real build of the tip | `41f5cd7594f4335c` | same | same | same | 41, 42 |

Twenty reports, five digests. The words of two of them:

```
release.pinned.program   passed=true cases=51 pass=39 fail=0 not_served=12 … build=560a3d1ae62e… host_revision=h414-filter
release.pinned.relay     passed=true cases=51 pass=39 fail=0 not_served=12 … build=560a3d1ae62e… host_revision=h414-no-client
```

So the joint result that the README has a host team keep says nothing of the host's client: not that a client stood between, not which, and not what it was held to. Its `host_revision` is the one member that differs, and it is a string of the caller's.

**The run that does hold a client is on the page and not in the README.** `ThroughProgram::varied` (and `Variation::ALL`) sends each answer line as a later build may send it, with lines that the contract has a client discard. Under it:

```
release, scripted, no client:    passed=false cases=51 pass=0 fail=51   (47 × "the program failed: the client's program delivered an answer that the contract has it discard, for its handle, held twice")
version 2, scripted, no client:  passed=false cases=83 pass=0 fail=83
release, scripted, filter.ts, first draft:   passed=false cases=51 pass=18 fail=33   (33 × "… for its content.summary, held twice beside `changed`")
version 2, scripted, filter.ts, first draft: passed=false cases=83 pass=19 fail=64
release and version 2, scripted, filter.ts, second draft: passed=true, 51 of 51 and 83 of 83
```

`grep -c -E 'varied|Variation' README.md docs/portable-contract.md` gives 0 and 0. The README's paragraph says what a program must do ("writes one answer line for each on its standard output, as a gateway does, with no member that the contract does not define, and no other line"), and the block under it runs none of that: no line of an unvaried run holds a member that the contract does not define. My first draft passed the block's run on every provider (51 of 51, 83 of 83, 39 and 12, 42 and 9, 41 and 42) and broke a rule of the contract that 97 of 134 cases then showed under the variations. And a varied report is again the same bytes as an unvaried one (the fourth column), so a kept result does not say that it was the varied run.

The tree's own lane for version 2 on this road runs no client either: `version_2s_cases_give_the_same_results_through_a_program_on_a_real_build` (`crates/daemon/tests/portable_build.rs` line 3963) puts `env` in the client's place.

**For the statement O4.4.** "Each joint test result names the host revision": on this road the result names a string, and a result with the host's client in the run is byte for byte the result with none. For it: a client written from the documents alone reaches the whole varied suite in two drafts (the one rule I had left out stands in the contract's section Evolution, "the rules on a member that appears twice and on text still hold for it", and the failure named the member and the cause), so the documents and the suite's words carry a second implementer that far.

**What I would change.** (1) In the README's block for a program, the run that holds the client: `ThroughProgram::new(…).varied(Variation::ALL)`, with one sentence that the unvaried run shows only that the road carries. (2) A member of the report that names the road, so that a kept result tells a run that held a client from one that held none: through a client or a program, and under which variations; left out at the interface, so that today's reports keep their bytes. (3) In the tree's lane for version 2, a client in the client's place.

**Records.** `outside/h414/records/walk/` on the branch: `<directory>.<provider>.{interface,program,relay,program-varied,relay-varied}.json` with their logs, `filter.draft-1.ts`, `filter.draft-2.ts`. The runs of record are under `records/run-1` and `records/run-2` (`table.tsv`: the column "report without host_revision"), made by `outside/h414/second/table.sh`.

**Added at 07:27 UTC.** A release build with the production payload of the README's Install gives the same picture (`records/package-run-1` and `-2`, two runs): 42, 0, 9 and 41, 0, 42 at the interface, through the client, through no client and through the client with every variation. Change (2) stands as a prototype on the branch, `dd71b333a8`: `Report::through` (`OUTSIDE-use-prototype`). On it the run at the interface, the plain run through a program and the varied run are three files, and the reports at the interface keep their bytes.
