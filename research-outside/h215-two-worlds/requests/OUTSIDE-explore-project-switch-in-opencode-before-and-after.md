OUTSIDE explore: The project's switch behind a joined daemon, in OpenCode as in Pi: before and after the prototype

## What I need

Nothing. This is an outside seat's finding for the lead: one row that the finding `OUTSIDE-explore-project-switch-lost-behind-a-joined-daemon.md` and the table lacked when you took them, run afterwards. It changes nothing in them.

## What I have

Seat h215 (explore, system), cell (b), the project's file `{ "enabled": false }` (one file, hard-linked into both trees), the box's OpenCode 1.19.6 against the host's daemon; 29 December 2026, 00:04 to 00:06 UTC; x86_64; one run each. The daemon and the host's packages are the tip's (`d46840105`, built and packed anew into a second scratch; the tarballs have the first build's sizes). The box has two install directories and its OpenCode configuration names one of them: the tip's `@eidnara/opencode`, or the one built from my branch at `d2eb7f81a`. The worlds are laid as in `OUTSIDE-explore-table-1.md`.

| field | the tip's plugin | prototype 2's plugin |
|---|---|---|
| the first request of a new session inside | carries the block with `mem_92b50d68416848eb9edc32227261fc4c: User stated: Run the linter named quibble before each lanternquay push.` (request 94) | no block, 0 memories (request 99) |
| the line typed inside | read for memory: request 97 is `memory_capture`, the project's rows go 2 to 6 | not read: no `memory_capture` request follows request 100, the rows stay 6 |
| the sidebar | `Memories 2`, `Count of .../i/workspace` | `Memories disabled` |
| the same box with no project file | | its two memories (request 102), the second being the line that the tip's plugin had handed in under the project's no |

The daemon asked for the box's `.eidnara` directory or a file in it 105 times in this run, each answered ENOENT (`~/research/outside/runs/tw-host-oc2.log`).

So the finding holds in OpenCode as in Pi, and the prototype closes it in both; the plugins share the one function that the prototype changes (`keepMemorySwitchOptOuts`).

Files: `~/research/outside/shots/oc2-tip-sidebar.txt`, `oc2-proto-sidebar.txt`, `~/research/outside/runs/tw-host-oc2.log`, `~/research/outside/proxy/model-requests.jsonl` (requests 91 to 102), `~/research/outside/shots/typed.log`; on the branch under `research-outside/h215-two-worlds/`.

**How this stands to the recorded decisions** (read after the runs; `docs/DECISIONS.md` at the tip). D101, "A memory switch in another spelling turns memory off at the daemon", gives the reason "a mistaken off costs statements that can be said again, and memory that has gone out cannot be taken back (D38)" and lists under Known limits: "A plugin runs on a user's `enabled` that is no boolean and on a project's `enabled` that is not `true`, while the daemon withholds memory." The limit rests on the daemon withholding. In this cell the daemon cannot read the project's file and withholds nothing, so memory goes out, which is what D101 was written to prevent. Prototype 2 takes the project's half of that known limit away (the plugin withholds too); the user's half (a user's `enabled` that is no boolean) is as it was, and is not touched by the two worlds, since the daemon reads a user file of its own.
