OUTSIDE explore: One world's OpenCode start unlinks the live record of the other world's OpenCode server, read as dead by a process id that is not in its namespace

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h215 (explore, system), the same-path cell beside the bet's five: two worlds on one data root that name one project by one path, as README's container paragraph has it ("two projects that are each mounted at `/work` have one memory in one volume") with two containers up at once, or a host and a container that mount the project at its host path. Build: the default branch's tip `d46840105`, release build, installed by the README's Install steps; OpenCode 1.19.6; host x86_64; 28 December 2026, 22:56 to 22:58 UTC. One run.

**How it was laid.** The worker allows no process namespace, so the box is a tmux server under my supervisor (`~/research/outside/rig/twoworld.c -P`: a process outside the box answers ESRCH to `kill(2)`, as one of another process namespace does). The host world runs without `-P`, as a host sees a container's processes. Both name the project `<scratch>/w/quay` and the data root `<host home>/.local/share`.

**The run.**

1. The host's OpenCode opens in `<scratch>/w/quay` (pid 21594) and serves one typed line. Its plugin's record stands: `eidnara/context/rpc/92ac3fdaa16d8d70/port-21594-53fd94cd4cfb6a1a.json` = `{"port":42581,"pid":21594,"started_at":1798498619741,"kind":"OpenCode server","instance_id":"53fd94cd4cfb6a1a"}` (token left out).
2. The box's OpenCode opens in the same directory (pid 21984). The box's supervisor log holds one line for it: `comm=Worker nr=62 pid 21594 signal 0 -> ESRCH (process of another world)`.
3. The directory then holds one file, `port-21984-8bb9b6772c0b5860.json`. The host's record is gone, and the host's OpenCode still runs (`ps -p 21594`: `opencode`).

**Where in the code.** `reconcileSiblingPortFiles` in `packages/opencode-plugin/src/shared/rpc-server.ts`: "A record with a confirmed-dead PID is stale and is unlinked to bound directory growth", by `isPidAlive` (`rpc-utils.ts`): `process.kill(pid, 0)`, with `ESRCH` read as `dead`. The directory is `rpc/<the first 16 hex of the project's digest>` under the shared store, so two worlds meet there exactly when they name the project by one path. ESRCH confirms a death in the caller's own process namespace alone.

**What it does.** In the run the host's terminal went on: `/eidnara-status` opened its dialog about a minute later (the plugin log: `command eidnara-status handled via command.execute.before` at 22:58:35, the box's record `started_at` 22:57:37), since the client keeps the record it found at its start and asks the port file only when that record stops answering (`resolveServer` in `rpc-client.ts`). What the unlink takes is every later discovery in the first world: a client that starts afterwards (`opencode attach`, a plugin instance of a second directory window) or one that lost its record finds no record of its own server. In my rig, where the two worlds share one loopback, such a client would then find the box's record, whose process it can see, and talk to the box's plugin; with a network namespace of its own it finds none. I did not run that second step: this finding stands on the unlink alone.

The reverse holds too, and I ran it (23:50 UTC, both worlds under `-P`, as two containers on one volume): the box's OpenCode opens first (`port-537312-6f1808b8df52b0cd.json`), then the host's; the host's supervisor log holds `comm=Worker nr=62 pid 537312 signal 0 -> ESRCH (process of another world)`, and the directory then holds `port-537743-f27a095a245753e7.json` alone, while the box's OpenCode (537312) runs on. Each start unlinks the other's record.

**What I would change.** A record is unlinked as stale only where the death is one this process can know: the record's `started_at` lies before this boot or the pid is the caller's own namespace's (the record could carry the namespace's inode, `readlink /proc/self/ns/pid`, and a reader of another namespace leaves it alone), or where its `/health` gives no answer on a loopback that the record says is the reader's. The smallest form: write `pid_ns` into the record and skip `reconcileSiblingPortFiles` and `isDiscoveryCandidate`'s death for a record of another `pid_ns`.

Files: `~/research/outside/runs/tw-box-cell-oc-same.log`, `tw-host-reverse.log`, `~/research/outside/shots/same-host-status.txt`, `~/research/outside/shots/typed.log`.
