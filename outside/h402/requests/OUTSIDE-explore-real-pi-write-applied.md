OUTSIDE explore: in a real Pi session on the default branch the content of a listed tool's result reaches a memory: the answering step's write is applied where the pass of its request found no daemon; with the prototype it is refused

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h402 (explore, system), for the source's statement O3.3, its third part ("incompatible retention is rejected before capture"). It carries the first finding (`OUTSIDE-explore-write-gate-at-tip`) from the daemon's in-process harness into a real harness. Host x86_64 (`uname -m`).

**What I did.** A Pi session of the SDK (`createTestAgentSession` of `packages/pi-plugin/src/__tests__/agent-session.ts`, Pi's own agent loop and tools, a scripted model in the provider's place), with Eidnara's extension from the tree, over the fixture daemon (`direct_host_fixture`, debug build) and its own transport, started by the repository's `HermeticHostStack`. The user's file, the daemon's and the plugin's, lists Pi's `ls`: `{"retention":{"transient_tools":["ls"]}}`. The project's directory holds one file, `zq402-amber-lantern.txt`. The person types one message. The model's first step calls `ls`; while it does, the test ends the daemon (`crashHost`, SIGKILL of the process that the stack started). Pi runs `ls` and makes its next request, whose pass finds no daemon, so the plugin fails open and the model is sent the request as Pi made it, with the listing in it. The test starts the daemon again on the same data root (`restartHost`, then the wait that `daemon-restart-pi.test.ts` uses behind a restart), and the model's second step, the first answer to the listing, calls `eidnara_memory` with `{"action":"create","content":"The directory holds zq402-amber-lantern.","category":"CONSTRAINTS"}`.

**On the default branch at `97144c3e11`** (the checkout moved there, the fixture rebuilt, the probe `~/research/outside/probes/h402-tip-probe.test.ts`, which is the branch's test without the lines that read the prototype's record):

```
bun test tests/h402-tip-probe.test.ts        (in packages/e2e-tests)
(pass) ... is refused in the step that answers the result and taken in the turn behind it ...
error: expect(received).toContain(expected)
Expected to contain: "Nothing was written, because this request holds the result of a tool"
Received: "{\"action\":\"create\",\"outcome\":\"applied\",\"commitSeq\":1,\"knownAsOf\":1,\"objectId\":\"mem_de752c531b362251b98d59873a588d74\",\"served\":\"search_only\",\"note\":\"Stored for search. ...\",\"objects\":[\"mem_de752c531b362251b98d59873a588d74\"]}"
(fail) ... is refused in the step that answers the result also where the pass of its request found no daemon [2285.83ms]
 1 pass
 1 fail
```

So the write is applied: commit 1 of the project's Kernel store is a memory whose text is the marked name out of the listed tool's result. The first case of the same file, with the daemon up throughout, passes on the default branch: there the write is refused, as Section 7.21 says. Record: `~/research/outside/runs/e2e-pi-default-branch-97144c3e11.buntest.log`.

**On the prototype** (`3b59f19b64` of `eid-outside/eid-1/outside-h402-system`, the test `packages/e2e-tests/tests/transient-write-pi.test.ts`):

```
bun test tests/transient-write-pi.test.ts    (in packages/e2e-tests)
(pass) ... is refused in the step that answers the result and taken in the turn behind it, by what the plugin names of each request [1312.36ms]
(pass) ... is refused in the step that answers the result also where the pass of its request found no daemon [2291.44ms]
 2 pass
 0 fail
 9 expect() calls
```

In the second case the write carried `request_shown` with the end that the first pass was served (`<entry id>#0`) and `results_behind: [""]`, which the test reads at the moment of the step, and the daemon refused it. In the first case the next turn's plain write is applied, so the end that Pi's plugin names of a request is the end that the daemon holds of it: the member costs an ordinary write nothing there. With the member left out of the kernel client's commit on the same build (one line of `shared/kernel-client/client.ts` taken out for the run and put back), the second case answers `"outcome":"applied"` again (`mem_52cf1aec0b7e5a606793cc51921a2ba3`; record `runs/e2e-pi-member-left-out.buntest.log`), so it is the member that refuses.

**Where it stands.** As in the first finding: `transient_result_waits` reads the end of the newest committed window (`crates/daemon/src/lib.rs:8409` on the default branch), and the newest window that this daemon committed is the first request's, a typed message alone. The plugin's side is the fail-open road of the session client (`packages/opencode-plugin/src/hooks/context/transform-session-client.ts`), which both plugins share.

**For the statement O3.3.** One case, by a run, in which the statement was not met on the default branch: text of a result that the person's configuration keeps out of Eidnara stands in a stored memory, and nothing was refused. No sentence of the documents is contradicted: the README says that Eidnara "can take one where it has not seen the result yet". With the prototype the case is met: the write is refused before anything is stored, in the words of the refusal that stands.

**Limits.** One run on the default branch and one with the member left out, both applied; three runs of the prototype's second case, each refused. A scripted model, the fixture's summarizer, Pi's SDK session and not its terminal. The daemon is ended by SIGKILL at a chosen instant; how often a pass finds no daemon, or comes back too late, in a person's day is not measured. I did not search the data root of these runs for the marker: the answer of the memory tool is the evidence here, and the in-process test of the first finding counts the places. OpenCode's run is in the request that follows.
