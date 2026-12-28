OUTSIDE explore: table, part 2 of 2: cells (c), (d), (e), one path for both worlds, the prototype's rows, what was not found, and the limits

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h215 (explore, system). Part 1 (`OUTSIDE-explore-table-1.md`) says how the two worlds were laid on a worker that allows no namespace, and holds cells (a) and (b). The build, the rig and the names are the same here.

### Cell (c): the host's data root mounted in, a daemon started on each side (22:39 to 22:41 UTC; Pi)

| field | host side | box side |
|---|---|---|
| does a daemon start | the host's (pid 15019) is up first | `eidnara daemon start`: `Daemon start: running (already_running)`, exit 0: no second one. `eidnara daemon restart`: `Daemon restart: running (started)`, `Effects: stop_committed=true start_committed=true`: the host's daemon is ended and one starts **in the box** (pid 18018, `HOME=<box>`) |
| which daemon a session reaches | behind the restart inside: the box's daemon, with no word; the open Pi session goes on at its next line | the same one |
| lock and liveness across the boundary | `Daemon status: running (healthy)`, every check `pass (healthy)` | `running (healthy)`; neither side asks for a process id |
| one project or two | two, as in cell (b) | two |
| which rules reach a session | its own, as before; its status `memories 3`, `Capture is on` | its own |
| what is stored twice | nothing new | nothing new |
| status and doctor | nothing names the world the daemon runs in, the user file it reads (the daemon's log: `the user's configuration file <box>/.config/eidnara/eidnara.jsonc was read whole and leaves memory on`), or that it cannot see `<host>/repo` (87 calls, each ENOENT, in the 74 s it ran) | the box's own file is the daemon's now |

Never two daemons on one root, by the lock. But the one daemon goes where the last start was made: my finding `OUTSIDE-explore-a-restart-in-the-second-world-moves-the-daemon-there.md`. The host's OpenCode under a daemon of the box (23:43 UTC): served, `Memories 5`, `Count of .../o/home/mara/repo`, no word.

A start on each side at one moment, where the launcher has to be staged anew (23:40 UTC; the host's start held by SIGSTOP inside its staging): the box's start reads `/proc/535134/stat` of the host's stager, is answered ENOENT, unlinks the host's staging file, stages its own and answers `Daemon start: running (started)`; the host's start then ends `Daemon start: wedged (native_payload_invalid)`, exit 1, naming a file that stands there whole. My finding `OUTSIDE-explore-a-start-deletes-the-other-worlds-staging-file.md`.

### Cell (d): the inside ended without a stop (22:42 to 22:44 UTC; Pi; two runs)

The daemon ran in the box with the host's session joined; the box was ended by SIGKILL of its daemon and its tmux server, 1.2 s and 0.35 s behind a line typed on the host.

| field | host side |
|---|---|
| what the ended side left | `run/host-lifecycle.json` with `"phase":"running","pid":18018`, `run/connection.json`, `run/setup.sock`, `context/98cd9ba2453a56b5.lease`, `context/kernel/leases/668a306215d86862.lease`; the typed line's capture rows committed already (12 of 12, 20 of 20) |
| lock and liveness | `eidnara daemon status`: `Daemon status: stopped (not_running)`, `Remediation: run_daemon_start`, exit 1: right, against the record that says `running` |
| does a daemon start | yes, on the host, by the host session's next typed line (pids 18459, 19024); the log names the host's user file again |
| how long the ended side held the other | that line took 3.44 s and 3.44 s by the rig's clock against 2.94 s and 2.94 s for a line with the daemon up; the clock steps by half a second, so the request left one step later than usual, under a second. OpenCode (23:44 UTC): 3.45 s against 2.94 s and 2.94 s |
| which rules reach the session | the project's block is in that same request |

No lease of the ended side held the other. The session's side as well (23:45 UTC): with the daemon on the host, a Pi session of the box was ended by SIGKILL half a second behind a typed line; its capture rows were committed already (14 of 14), and the host's `eidnara daemon status` read `Capture queue: waiting 0, leased 0, retrying 0, paused 0, prepared 0` then and 25 s later. I could not make a kill land inside a capture, since the scripted model answers in the same second; a lease held by a session that ends inside a model call is what seats h142 and h145 looked at.

### Cell (e): the inside's user id other than the owner of the data root's files

Not laid: one user id is all this worker has. Nothing in this row is a run. From the code alone: the walks to the data root and the files under it ask for the running user as owner (`is_secure_regular`, `is_safe_ancestor` in `crates/host-runtime/src/instance.rs`; the README's `discovery_insecure`), and README's container paragraph asks for "a volume that the container's user owns"; the rings are memfds passed over the socket and checked for their owner (`crates/shm-transport/src/backend/ring.rs`, "The memfd failed an owner, size, type, mode, or seal check"); git refuses a repository of another owner, which the plugin's resolver has as `dubious_ownership` with a `dir:` identity in its place. Whether a session of another user id is refused at the root, at the key or at the ring, and what it is told, wants a host with two ids.

### Both worlds name the project by one path (22:56 to 23:00 UTC; Pi and OpenCode)

A third checkout at `<scratch>/w/quay`, seen by both worlds under that path, on the host's data root: README's "two projects that are each mounted at `/work` have one memory in one volume", with one repository.

| field | host side | box side |
|---|---|---|
| which daemon | the host's | the host's |
| one project or two | one: `92ac3fda...` | the same |
| which rules reach a session | the rule typed in the box's Pi is in the host's next Pi session (request 51: `... quibble ...` and `... UTC.`) | the rule typed in the host's OpenCode is in the box's first Pi request (request 47: `mem_23306f4a...: User stated: Print every lanternquay timestamp in UTC.`) |
| what the daemon reads of the project | the project's files (0 refusals for this path on either side) | the same |
| liveness by process id | its OpenCode (pid 21594) runs on | at its start the box's OpenCode asks `kill(21594, 0)`, is answered ESRCH, and **unlinks the host's live record** `rpc/92ac3fdaa16d8d70/port-21594-53fd94cd4cfb6a1a.json` |

The last row is my finding `OUTSIDE-explore-opencode-start-unlinks-the-other-worlds-live-port-record.md`: the one place in the runs where a process id read across the boundary did something.

### The reverse: neither world sees the other's processes (23:50 to 23:52 UTC)

Both worlds under `-P`, as two containers on one volume, the data root and the third checkout at one path each.

| field | host side | box side |
|---|---|---|
| liveness by the lock and the socket | with the daemon in the box (pid 537951, behind `eidnara daemon restart` there), which the host cannot see: `eidnara daemon status` and `doctor` read `running (healthy)`, and `eidnara daemon stop` on the host answers `Daemon stop: stopped (stopped)`. No process id is asked for. | the daemon is its own |
| liveness by process id | its OpenCode start asks `kill(537312, 0)`, is answered ESRCH and unlinks the box's live record `port-537312-6f1808b8df52b0cd.json` | its OpenCode (537312) runs on with no record |

So the control directory reads right in both directions, a process alive outside and absent inside and the reverse; the two readers that go by a process id fail in both.

### The prototype, for the worst cell: cell (b) with `{ "enabled": false }` in the project's file

Same commit (`d46840105`), same host, same rig; the box's Pi session against the host's daemon; one run each.

| field | tip | prototype 1 (daemon; taken out) | prototype 2 (plugins; on the branch) |
|---|---|---|---|
| block in the box's request | 6 lines, one memory | none | none |
| the box's typed line read for memory | yes (2 rows) | no | no |
| the box's status | `memories 2`, `Capture is on` | `memories 0`, `Automatic capture is off: it takes nothing from what you say in this session now.` | `memories disabled`, `Memory is off (memory.enabled = false), and nothing you say in this session is stored as a memory while it is off.` |
| the daemon's log | no line | `config warning: config file .eidnara/eidnara.jsonc of the bound project cannot be looked up: the project's directory is not there for this daemon ...` | no line (the daemon is the tip's) |
| the box with no project file | its memories | **none** (0 memories in the request; nothing captured) | its three memories, as on the tip |
| the host's session | as before | as before | as before, and its status now says `Memory is off (memory.enabled = false) ...` too |
| tests | | `cargo nextest run --profile ci -p daemon --all-features --locked`: 7,143 run, **30 failed** (14 of `config`, 10 of `eval_surface_ledger`, 3 of `portable_gateway`, 2 of `direct_host`, 1 of `derived_state_crash_cut`), each over a root that is no directory | `bun run test` of `packages/opencode-plugin` (6,553 pass, 2 skipped, 0 fail), `packages/pi-plugin` (1,418 pass, 0 fail), `packages/cli` (953 pass, 3 skipped, 0 fail); typecheck of the three, lint of the first, `scripts/forbid-comment-markers.sh`: all pass |

Prototype 1 (`~/research/outside/prototype-1-daemon-root-out-of-sight.patch`, 36 lines in `crates/daemon/src/config.rs`): a project root that is not there for the daemon reads as a file that cannot be looked at. It does what it says in the run, and it is the wrong shape: a root that is no directory is ordinary in the daemon's world (its own fixtures, the evaluation ledger, the gateway's unmapped root), and a joined session with no opt-out loses its memory. Prototype 2 (branch `eid-outside/eid-1/outside-h215-system`, commit `d2eb7f81a`, 12 lines in `packages/opencode-plugin/src/config/project-security.ts`, one row out of `PLUGIN_DIFFERS`, one test case): the plugins take a project's `enabled` that is not `true` as that project's no to memory, where both plugins settle a tier's no already. It trades: the one difference between the plugins' and the daemon's reading of a project's file that could turn memory on is gone, the status names `memory.enabled` and no file for it, and a gateway, which has no plugin, goes by the daemon's read as before. The `test` script of `packages/e2e-tests` (`bun test scripts src`) passes as well; its scenario files under `tests/` were not run.

### What I looked for and did not find

- Two daemons on one data root, each sure by a process id that the other is gone: no. `start` inside answers `already_running`; the daemon's lifetime lock and the socket decide, and in cells (a) to (d) no command asked for a process id of the other world (0 `kill` and 0 `/proc/<pid>` lines in the box's supervisor logs for `status`, `doctor`, `start`, `restart`, `stop` and the Pi sessions). Two readers of a process id did show, each with a finding: OpenCode's port record at one path, and the launcher's staging file at a start that stages anew.
- A store written by two daemons: no. One store under two project ids for one repository: yes (part 1).
- A shared-memory ring that one side cannot open: no; the box's sessions were served through it in cell (b). With another user id: not laid.
- A lease of the ended side that holds the other: no (cell d).
- A surface that names the other path: none. Status and doctor say that memory goes by path, on both sides, in the same words.

### README sentences against the runs

- "a second one can join the daemon of the first": only where both name the data root by one path; under another path the session is off with `authentication_failed` (cell b, second form).
- "which reads the project files in its own container": so it does, and for the joined session that is nothing (107 calls, each ENOENT); what follows from it is not said.
- "They ignore a project's `enabled` with a warning and go on, while the daemon keeps that project's memory off unless the value is `true`": not for a session whose project the daemon cannot see (cell b).
- "One daemon can serve your OpenCode and Pi sessions": holds across the two worlds at one path.

### Limits

One run a cell, on one host, with a scripted model: the rows show what reached a request, what was stored and what each surface said. The second world is a supervisor's, not a kernel's: paths and processes answer as absent, but both worlds share one loopback, one user id and one numbering of processes, and the repository inside is a hard-link copy. OpenCode was run in cells (a) and (b), at one path, and for the host's session of cells (c) and (d) (23:43 UTC: opened while the daemon ran in the box, it was served by it with its five memories and no word; behind the kill its next line started a daemon on the host); not in the second form of (b). The OpenCode run of cell (a) and the one-path control of 23:15 were made with prototype 1's daemon installed, which changes nothing where the daemon sees the project's directory. Cell (e) was not laid.

### Three avenues outside the bet, one line each

- Pi, `packages/pi-plugin`, capture: a line typed at 22:35:54 while the project's file held `enabled: false` was handed in for memory at 22:41:07, in the same session, once the file was gone (request 23 of `~/research/outside/proxy/model-requests.jsonl` carries it beside the new line; it is stored as `mem_5fe9037a...`).
- Status and doctor, both plugins: the plugin computes one `git:` identity for both paths (`resolveProjectIdentity`), so a line "this repository has N memories under another path in this store" is within reach of one read.
- `eidnara daemon status` and `doctor`: one line for the user file the daemon reads would have told the host of cell (c).
