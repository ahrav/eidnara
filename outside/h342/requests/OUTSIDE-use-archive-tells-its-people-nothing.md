OUTSIDE use: the people of an archived workspace are told nothing unasked: Pi's status line reads "on" where the file's switch makes it read "Memory is off", across 7 new and 4 open Pi sessions

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h342 (use, usability), x86_64, build of the default branch at f5f554ed3 installed by the README's Install block, Pi 1.12.0 over its RPC mode (every `setStatus`, `notify` and dialog of the extension is recorded), OpenCode 1.19.6 over `opencode serve` (toasts recorded; what its terminal alone shows is not seen by this rig), scripted model.

**What the documents say.** README line 1350: the archive's "people are then served as with memory off". Of capture that comes on again behind the file's switch the README says: "OpenCode's terminal or Pi tells you once that Eidnara reads again, also where that was not your doing".

**What a person sees with the file's switch (the control, a data root of its own).** `"enabled": false` in `memory` of the user file, then a new Pi session in the project: its status line reads, word for word, "Memory is off (memory.enabled = false in your own file <path>), and nothing you say in this session is stored as a memory while it is off." (set three times in one turn). When the line is taken out again an open Pi session is told: "Eidnara takes what you say into memory again. It was off, and your configuration file (most likely <path>) turns it off no longer. Capture passes over what you said while it was off."

**What a person sees with an archive.** Thirteen archives and their restores of two projects (twelve of `alpha`, one of `gamma` on the control's root), the ten rounds of the walk's loop aside:

- 7 Pi sessions opened while the project was archived (one of them on the root to which the archived workspace had been moved), one typed line each: the status line read `eidnara: 0 (0%) · on` and then `eidnara: 20 (0%) · on`, as in a project with memory; 0 notices. Their requests held no `<project-memory>` block.
- 4 Pi sessions that were open when an archive came and stayed open through the restore: 0 notices at the archive, 0 at the restore, status line unchanged. Typed rules were answered as always; the block left the next request without a word.
- 3 OpenCode sessions open across the archives and 4 opened during them: 0 toasts.
- Over all Pi sessions of the walk the only unasked notices were "This request went out without the project's memory: Eidnara's daemon is not up yet." (2), "Eidnara's daemon is up: this request carries the project's memory again." (1) and the file switch's line above (2). None names an archive.

**What a person is told when they ask.** `/eidnara-status` in Pi: "- Memories: 0 [...] Automatic capture is off: it takes nothing from what you say in this session now." (the project holds 2; the status counts what is served). `/eidnara-memory-mark list`: "<path> has no memory to list. [...] The daemon may read memory as off for this project. Its operator may have archived it." The memory tool, when the agent calls it: "Admission policy rejected the request and this delivery wrote nothing: either the policy refuses this content, or the daemon reads memory as off for this session (memory.enabled is false, or it could not read a configuration file whole; its log names the file, or the operator archived it), and then no retry can succeed, or none before the operator's restore." The search tool: "the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here [...] No results found". Each of these knows that memory is off and offers the archive as one of two or three causes; the daemon's answer to `kernel.project.show` carries `archive.state` with the operator's id and the time (`docs/host-wire-protocol.md`, sections 7.19 and 7.20), so the cause could be read and named.

So a person whose project was archived by somebody else goes on stating rules to an agent that no longer has the project's rules, under a status line that says "on", and learns of it only by asking; who archived it and when is printed to the operator alone (`workspace show`: `"operator":"ops-h342","at":"2026-12-30T14:40:42Z"`).

**Where it stands.** The Pi plugin's status line and its memory-off notice (`packages/pi-plugin/src`), the OpenCode plugin's the same (`packages/opencode-plugin/src`); both follow the file's switches and not the route's archive state.

**What I would change.** Where the daemon answers a route that its project is archived, the status line and one notice say so with what `show` prints: "This project's memory was archived by <operator> on <date>: the agent is given none of it and nothing you say is stored until it is restored." And once at the restore: that memory is served again, and whether what was said meanwhile is read (see `OUTSIDE-use-typed-while-archived-becomes-memory.md`).

**Limits.** One host, one run. OpenCode's terminal was not part of the rig, so "0 toasts" is what a client of its server sees, not what its terminal prints; in the sources of both plugins (`packages/opencode-plugin/src`, `packages/pi-plugin/src`, tests aside) the only texts for a person that name an archive are the list's line (`shared/memory-list.ts`) and the memory tool's refusal (`shared/kernel-client/state.ts`), both quoted above. Records: `~/research/outside/walk.log` (acts 2.1 to 2.10, 3.1 to 3.5, CONTROL and CONTROL 2) and the sessions' records in `outside/h342/out/session-records.tar.xz` on the branch `eid-outside/eid-1/outside-h342-usability`.

**Replay.** On a fresh data root (`replay.log` beside `walk.log`, part R3) the open Pi session was told nothing at the archive and nothing at the restore; its status line read `eidnara: 20 (0%) · on` throughout.

**At the head of ticket #2270's branch** (`eid/eid-1/2270-intake-under-archive`, 96044ef09; `replay-2270.log`, part R3), where what is typed under an archive is no longer read behind the restore, the open Pi session was told as little at the archive: status line `eidnara: 20 (0%) · on`, 0 notices. What it was told at the restore I did not keep from that run; the branch changes no file of either plugin, and the time of a restore does not enter `untold_since`, which starts the notice "Eidnara takes what you say into memory again". There the missing word also covers the two sentences that the person typed and that were passed over.
