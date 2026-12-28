OUTSIDE explore: A start in one world deletes the staging file of a start that is under way in the other, read as stale by `/proc/<pid>/stat`; the other start ends `wedged (native_payload_invalid)`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h215 (explore, system), cell (c) of the bet: the host's data root mounted into a second world at its own path, a start on each side at one moment. Build: the default branch's tip `d46840105` for the daemon and its launcher (`eidnara-host` SHA-256 `d641e536...`); the plugins and the CLI are the tip's with my prototype 2, which does not touch the start. Host x86_64; 28 December 2026, 23:40 UTC. One run.

**How it was laid.** The worker allows no process namespace, so the box is a tmux server under my supervisor (`~/research/outside/rig/twoworld.c -P`): for a process of the box, `/proc/<pid>` of a process outside it answers ENOENT, as under another process namespace. The launcher's copy under the data root (`eidnara/host-bootstrap/0.1.0/<digest>`) was set aside, so the next start has to stage it anew, as a first start or the first one behind an update does. The staging is one copy of 76.9 MB with its digest, too short to hit by hand, so I held the moment open: a loop watched the directory and sent SIGSTOP to the host's `eidnara daemon start` when its staging file appeared (a process I started). A start in a container that is paused, or two starts within that copy, reach the same lines of code.

**The run.**

1. Host: `eidnara daemon start`. Its staging file appears: `host-bootstrap/0.1.0/.staging-535134-839328-841832362`, 2,621,440 of 76,903,544 bytes written when it is held (23:40:18.938).
2. Box: `eidnara daemon start`. The box's supervisor log holds one line for it: `comm=MainThread nr=257 /proc/535134/stat -> ENOENT (process of another world)`. The directory then holds one file, `d641e536...` (76,903,544 bytes): the host's staging file is gone. The box's command answers `Daemon start: running (started)`, exit 0, and its daemon (pid 535187) runs in the box.
3. Host, let go on (SIGCONT):

```
Daemon start: wedged (native_payload_invalid)
Eidnara cannot put its launcher into '<data root>/eidnara/host-bootstrap/0.1.0/d641e536528e80a03ba859538317c67da54145093b85710d227cc6390cbd58c3': ENOENT: no such file or directory. `namei -l '<the same path>'` shows owners, modes and links. Eidnara's directories are right where they belong to you, you can write them, and nobody else can open or write them.
Versions: release=0.1.0
start exit 1
```

The file that it names stands there, whole, put by the other world an instant before; `namei -l` of it shows nothing wrong. A second `eidnara daemon start` on the host answers `running (already_running)`, so the state heals by one more try; the word `wedged`, the reason `native_payload_invalid` (whose remedy elsewhere is to install Eidnara again) and the sentence on owners and modes send the person the wrong way.

**Where in the code.** `reclaimStaleStagingTemps` in `packages/opencode-plugin/src/shared/host-lifecycle/bootstrap.ts`: a file `.staging-<pid>-<start ticks>-<n>` of this user is unlinked unless `processStartTicks(pid)`, read from `/proc/<pid>/stat`, equals the ticks in its name ("Matching start ticks name a live stager, including this process"). A stager of another process namespace has no `/proc/<pid>` here, so its file reads as left behind. The stager whose file was taken then fails at `renameSync(tmp, ...)` with ENOENT, which `stageBootstrap` turns into `native_payload_invalid` with the destination's path.

**What I would change.** The reclaim is there "so the freed bytes count toward capacity"; it does not need to be right at once. The smallest change: a staging file is reclaimed only where its age is past a bound that no staging reaches (its change time some minutes back), whatever `/proc` says, so that a live stager of another world is never taken for a dead one; the name's process id and ticks then only spare a young file of a process that this world can see. And the stager that loses its file to a rename that finds nothing, while the final name stands with the right digest, takes that file: the other stager did the same work.

This is the second place in my runs where a process id read across the boundary did something (the first: `OUTSIDE-explore-opencode-start-unlinks-the-other-worlds-live-port-record.md`). Both go by "this process does not exist, so its file is stale", which holds inside one process namespace alone. The daemon itself does not go by a process id at all (its lifetime lock decided every other cell).

Files: `~/research/outside/runs/x-01-host-start.txt`, `x-02-box-start.txt`, `x-03-host-again.txt`, the supervisor's log of that hour (`~/research/outside/runs/tw-box-prototype-2.log`), `~/research/outside/shots/typed.log`.
