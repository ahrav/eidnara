OUTSIDE explore: a memory kept for one principal is served by no build before `eidnara-2026.12.29`, and its key cannot be erased there; the README's list of what an earlier release does not know leaves it out

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h302 (explore, system), host x86_64, 30 December 2026. Joint S of the grid: a data root that build A writes through its own seeding mode (`gateway --seed`), that build B then starts on, reads and writes, and that A starts on again; read at each step by one gateway of the step's own build, bound as principal `p-1` and as `p-2`, once with `versions` `[1]` and once with `[1,2]`, by a Find for each stored text and a Read behind each result. Nine builds (the eight tags and the default branch at `a611e993f0d3`), 81 ordered pairs, two runs each that agree in every cell, debug builds (`s-pair.sh`, `probe.ts` on my branch).

**The grid at this joint.** All 243 starts of the 81 walks answer `"ok":true,"state":"running"`: no build refuses another's store, in either order (the three store baselines are byte-equal across the nine builds). In 53 pairs every Find and Read of the second build equals the first build's, and the first build's equal the second's on the way back, for a memory, a correction, a retirement and a memory that the other build wrote or corrected meanwhile. The 28 other pairs are the 14 with A before `.29` and B `.29` or the tip, and their 14 mirrors, and they differ in one row: a memory that a statement with `"author":"p-1","own":true` wrote, which only `.29` and the tip take ("the statement holds a member its form does not list" on the seven earlier builds).

**The smallest pair, `eidnara-2026.12.29` (`64398ec5bae7`) and `eidnara-2026.12.28.4` (`a932e6fb7f44`)**, as a walk of its own (`out/own/r8-r7-own-delete.txt`):

```
.29   gateway --seed '{"workspace":"ws-s","existing_project":false,"author":"p-1","own":true,"write":{"put":{"name":"m4", ...
      {"object_id":"mem_dbecdf8ab89e183fa401622fbee95a67","revision":1}
.29   Find "tide table" as p-1, version 2:  a private tide table hangs in the cabin of p-1   (author p-1, applies_to p-1)
.29   Find "tide table" as p-2, version 2:  no result
.29   Find "tide table" as p-1, version 1:  no result
.29   stop;  .28.4 start: [true,"running","started"]
.28.4 Find "tide table" as p-1, version 2:  no result        ("outcome":"complete")
.28.4 workspace erase-record --workspace ws-s --key mem_dbecdf8ab89e183fa401622fbee95a67 --operator h302
      eidnara-host workspace: no memory of that workspace or project has that key; nothing was written
```

So behind the way back the owner is served nothing of the memory, with `complete` coverage and no word, and the command that erases one memory tells them that no memory has the key, while the text stands in the store (the same root under `.29` serves it again, in all 14 pairs). The erase gives the same sentence at `.28`, `.28.2` and `.28.3`, each with no result for the owner and the memory served again once `.29` is back (`out/own/r8-own-erase-at-r4-to-r7.txt`); the three builds before those have no `erase-record` at all. The reverse holds in the other 14 pairs: an own memory that `.29` or the tip wrote into an older build's root is gone from every answer once the older build is back. What does still reach the row there: `workspace delete-memory --workspace ws-s` of `.28.4` took the own memory with the rest (afterwards `.29` serves `p-1` nothing, and no file under the data root holds the text), so a person who goes back can delete all, and cannot erase one.

**Against the README's list.** The tip's README, "To go back to an earlier release ... It does not know all that the newer one keeps", lists what waits (messages said while `memory.auto_capture` was off, a dropped message over 16 KiB, the reviewer, `history_summarizer.disable`, a project's `memory.auto_capture`, a masked secret, a session deleted in OpenCode). It does not say that an earlier release serves no memory kept for one principal, nor that its `erase-record` answers for such a memory as for an id never written. The section on erasing says that sentence for the tip without `--principal`; `.28.4` and earlier have no `--principal` to give.

**What I would change.** Two sentences in the README's way back: a release before `eidnara-2026.12.29` serves no memory kept for one principal and does not erase one by its key; use the newer release for that erase before you go back, or delete the workspace's memory. No code: the older builds are tagged, and hiding the row is the safe side.

**Limits.** Kernel memories written by the seeding mode and read through the gateway alone; what the plugins store (sessions, summaries, notes, the capture queue) crossed builds in joint U only as far as a tool-written rule (81 of 81 pairs kept it both ways). The walk of the smallest pair with the erase ran once. A Read by the key on `.28.4` was not sent; the Find's answer and the erase's are what I have.

Records: `~/research/outside/h302/out/S-summary.txt`, `out/S/S-pairs.tar.gz` (81 walks with their 16 probes each), `out/own/`; the same on the branch `eid-outside/eid-1/outside-h302-system` under `outside/h302/`.
