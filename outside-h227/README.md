# Outside seat h227 (explore, system): a session deleted under faults

An evidence directory of an outside seat of the campaign eid-1, on the branch
`eid-outside/eid-1/outside-h227-system`. Nothing under this directory is for landing. The seat's
findings, its table and its result are requests to the campaign's lead; their texts are copied into
`requests/`. Every text in the runs is made up; the paths inside the files are those of the seat's host
(x86_64, 96 cores).

The bet, as the lead offered it: `session.delete` as pull request #2121 left it on the default
branch's tip `0ecf6da83`, run against the faults of ordinary use, with one table of what stands
afterwards.

## The commits beside this directory

- `1252b06eb`: two tests that fail at the tip and their control
  (`crates/daemon/tests/workspace_lifecycle/evidence.rs`): a session deleted and then its memory
  erased leaves the erased rule's message readable; the selected search family keeps a deleted
  capture's text in `payloads`.
- `208260566`: a unit test that fails at the tip (`crates/daemon/src/source_capture_tests.rs`): a
  delete stopped behind its commit, and the retry that leaves the objects.
- `9a27d8cc1`: the first prototype, the maintenance pass asks the collector for what a session's
  delete ended (88 lines).
- `fbcb42020`: the second prototype, an erase ends the harness capture that the erased record cited
  (43 lines).
- `930a2f514`: the third prototype, the lifecycle owner gives the message-index cleanup its caller
  (36 lines).

## The files

- `requests/`: the bet, the findings (`delete-then-erase`, `family-keeps-payload`, `object-stays`,
  `killed-delete-leaves-object`), the three prototypes' comparisons, the table in two parts, the
  result, and the lead's answers as they stood when the seat ended.
- `lab/`: the lab. `lab.ts` and `lab-any.ts` are a long-lived process that starts the e2e package's
  scripted Bedrock peers and runs each step module that appears in its `in/` directory against one
  shared context (after seat h187's lab). `lib.ts` to `lib4.ts` are the helpers: the release
  fixture's start, OpenCode and Pi with the built plugins, the plants (`texts`, `plant`), the copies
  (`copyRoot`, `copyRoot4`, the stop, copy and start around them), the wire's delete. `steps/` holds
  the steps; `report.ts` reads a copy (the tree's `KernelStore::read_artifact` through `evprobe`, the
  words as plain bytes, the Memory Store's rows of a session); `tablescan.ts` and `q.ts` read one
  database; `killsum.ts`, `killsum4.ts` and `real-killsum.sh` fold the kill trials;
  `patches/` are the edits that the seat made to its own tools and the three prototypes as scripts.
- `lab3/`: the runs on the product's own daemon (`eidnara-host start` of the built payload):
  `real.ts` and `real2.ts` (the delete's distance behind the last turn), `real3.ts` (21 clean
  deletes; its kill found no process), `real4.ts` (21 kills), `real2p.ts` and `real4p.ts` (the same
  on the first prototype's build), each with its log.
- `evprobe/`: the probe, a crate of its own that links the tree's `kernel` crate by path and reads
  every evidence row of a copied root; `--collect DAYS` runs the copy's expiry sweep and collector
  with a clock ahead first.
- `evidence/`: `plan.jsonl` (every planted text with its word, its digest, its session and what was
  expected of it), `lab-out/` (each step's answer, by data root), `reports/` (the report of every
  copy that the requests name, a file a copy), the kill summaries (`killsum.txt` for r1,
  `killsum4.txt` for r5, `real-killsum-r7-tip.txt`, `real-killsum-r9-prototype.txt`, the delays),
  the test logs of the prototypes, and the outputs of the pin and cleanup protocols.

## The data roots

| Root | Daemon | Used for |
| --- | --- | --- |
| r1 | release `direct_host_fixture`, no search route | the clean delete, 21 kills, delete then erase, erase then delete, release 1's pinned build on a copy |
| r2 | the fixture with the production search route | the clean delete beside a projection, OpenCode's own delete, the race with a turn, the rebuild race, the session gone on with, the fork, the restore, Pi, the long reading of `payloads` |
| r5 | as r2 | 10 kills beside a projection, the hold's protocol at the tip |
| r3, r4, r6, r7 | the product's daemon, payload of the tip | the delete's distance behind the last turn, 21 clean deletes, 21 kills |
| r8, r9 | the product's daemon, payload of the first prototype | the same two protocols |
| r10 | the fixture of the prototypes with the search route | the hold's protocol, delete then erase, the cleanup's caller |

## How a run is made again

From a checkout of the branch's first parent on `main` (`0ecf6da83`), with Bun 1.3.14 and Node 24
first on the PATH: `cargo build --release -p daemon --example direct_host_fixture --features
direct-host-fixture --locked`, `cargo build --release -p daemon --bin eidnara-host --locked`,
`bun install --frozen-lockfile`, the builds of `packages/shm-native`, `fs-observer`,
`opencode-plugin`, `pi-plugin` and `cli`, `bun run inputs:fetch`, `bun run payload:release`; then
`lab/start-lab.sh` and `lab/run-step.sh NAME STEP` from the e2e package's directory, with the
scratch path in the lab's files set to a directory of one's own.
