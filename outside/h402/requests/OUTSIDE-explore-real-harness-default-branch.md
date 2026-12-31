OUTSIDE explore: on the default branch's own build, in Pi and in OpenCode 1.19.6: the answering step's write is applied in all three ways that the earlier requests showed with the member left out

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h402 (explore, system), for the source's statement O3.3, its third part. Two requests of mine (`OUTSIDE-explore-real-opencode-write`, `OUTSIDE-explore-real-pi-long-session`) said that I had run their cases on the prototype's daemon with the member left out and not on the default branch's own build. This is that run. Host x86_64 (`uname -m`).

**What I did.** The checkout moved to the default branch at `97144c3e11`; the OpenCode plugin built there (`bun run --cwd packages/opencode-plugin build`); the fixture daemon built there by the test's own `buildDirectHostFixture`. Two probes, which are the branch's two end-to-end files without the lines that read the prototype's record (`~/research/outside/probes/h402-tip-probe-pi.test.ts`; OpenCode's file as it is), copied into `packages/e2e-tests/tests/` for the run and taken out again:

```
bun test tests/h402-tip-probe-pi.test.ts tests/h402-tip-probe-opencode.test.ts     (in packages/e2e-tests)
```

**What I saw**, word for word but for the tail of each answer:

```
(pass) a memory write of Pi's model beside a listed tool's result > is refused in the step that answers the result and taken in the turn behind it ...
Received: "{\"action\":\"create\",\"outcome\":\"applied\",\"commitSeq\":1,\"knownAsOf\":1,\"objectId\":\"mem_8a1b9a6440dff7df98564c182018327c\",\"served\":\"search_only\", ...
(fail) ... is refused in the step that answers the result also where the pass of its request found no daemon [2294.42ms]
Received: "{\"action\":\"create\",\"outcome\":\"applied\",\"commitSeq\":1,\"knownAsOf\":1,\"objectId\":\"mem_e21c072d41693b858551c9a28a24129a\",\"served\":\"search_only\", ...
(fail) ... is refused in the step that answers a result which stands behind the window of a long session [834.46ms]
(pass) a memory write of OpenCode's model beside a listed tool's result > is refused in the step that answers the result and taken in the turn behind it ...
Received: "§3§ {\"action\":\"create\",\"outcome\":\"applied\",\"commitSeq\":3,\"knownAsOf\":3,\"objectId\":\"mem_9a1874b7e6a19f7c9350c964f999edcc\",\"served\":\"search_only\", ...
(fail) a memory write of OpenCode's model beside a listed tool's result > ... also where the pass of its request found no daemon [17250.36ms]
 2 pass
 3 fail
Ran 5 tests across 2 files. [87.04s]
```

| Harness, case | The default branch's own build `97144c3e11` |
|---|---|
| Pi, the daemon up throughout | refused; the next turn's plain write applied (the second run there) |
| Pi, the pass of the request found no daemon | applied, `mem_8a1b9a64...` (the second run there; the first gave `mem_de752c53...`) |
| Pi, a long session, the listing behind the window | applied, `mem_e21c072d...` (one run) |
| OpenCode 1.19.6, the daemon up throughout | refused; the next turn's plain write applied (one run) |
| OpenCode 1.19.6, the pass found no daemon | applied, `mem_9a1874b7...` (one run) |

So each of the three ways is a case on the default branch itself, in the harness that I named for it, and what the earlier requests showed with the member left out is what the default branch does. The prototype refuses all three (`OUTSIDE-explore-result-table-2`, table 2). Record: `~/research/outside/runs/e2e-pi-and-opencode-default-branch-97144c3e11.buntest.log`.

**Limits.** One run of each cell but the two of Pi that ran twice. A scripted model and provider, the fixture's summarizer, a debug build of the daemon, Pi's SDK session and `opencode serve`, no terminal. The checkout is back on the seat's branch and the plugin is built from it again.
