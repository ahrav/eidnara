OUTSIDE use: with the daemon's sixteen connections held by neighbours, no line of a workspace's life runs, and `status` sends the operator to `kill -KILL`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h389 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O2.6. Release build of the default branch at 74b2e19ffc49872457d1832683178f0392c4f977 made by the README's Install block (`eidnara-host --version`: `sha256: 8f9c6adcb8648dc97e225b8b89901d4c45b12aa6a51a362dc445020a2a4d7ba3`), one daemon under a data root of the seat's own (`$S/a`), two unmapped workspaces made with the README's seeding statement: `alpha` (6 memories, the operator's) and `beta` (4 memories, the neighbour's). No harness and no model. The records are `K01` to `K15`, `L01` to `L03`, `M01` and `M01-again` of `~/research/outside/out/states.log` (the same under `outside/h389/out/` on the seat's branch).

**The state.** Sixteen gateways of the neighbour `beta` are bound (`eidnara-host gateway`, one Bind each, kept open); none of `alpha`. The README says "The daemon serves sixteen terminals at once"; the contract says "Sixteen connections for the daemon's clients". A seventeenth Bind answers `{"request_id":"bind-n17","refusal":"daemon_busy"}` after 1,001 ms. The two bound gateways that I asked still found `{"results":4,"source":"complete"}`; in the second pass all sixteen did.

**What the operator's lines of `alpha` said, each typed right (7 of 7 refused, nothing changed):**

```
$ host workspace show --workspace alpha
stderr: eidnara-host workspace: show refused with daemon_busy; nothing was written; data root: $S/a        exit 1, 1012 ms
$ host workspace archive --workspace alpha --operator op-1
stderr: eidnara-host workspace: archive refused with daemon_busy; nothing was written; data root: $S/a     exit 1, 1012 ms
$ host workspace restore --workspace alpha --operator op-1
stderr: eidnara-host workspace: restore refused with daemon_busy; nothing was written; data root: $S/a     exit 1, 1011 ms
$ host workspace export --workspace alpha --operator op-1 --to $X/alpha-k.mem
stderr: eidnara-host workspace: export refused with daemon_busy; nothing was written; data root: $S/a      exit 1, 1011 ms
$ host workspace erase-record --workspace alpha --key mem_669b... --operator op-1
stderr: eidnara-host workspace: erase refused with daemon_busy; nothing was written; data root: $S/a       exit 1, 1012 ms
$ host workspace delete-memory --workspace alpha --operator op-1
stderr: eidnara-host workspace: delete refused with daemon_busy; nothing was written; data root: $S/a      exit 1, 1012 ms
$ host gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{...}}}'
stderr: eidnara-host gateway: seeding refused with daemon_unreachable; nothing was written                 exit 1, 1012 ms
```

So while the neighbours hold the sixteen connections, the memory of `alpha` can be neither created, read, archived, restored, exported nor deleted: the statement O2.6 is not met in this state, since the one way on is to end something of another workspace. With one gateway ended (fifteen bound) the same lines ran as in the control (`L01` to `L03`: `show` 12 ms, `archive` 15 ms, `restore` 15 ms).

**One state, five wordings in one program, two of which point away from it.** In the same state:

- the six `workspace` lines: `daemon_busy`. The README, which holds the sections of these commands, has the word 0 times (`grep -c daemon_busy README.md`: 0). The contract's table has it for Bind and `reach`: "Start no daemon: end a gateway that is no longer needed, or bind again later". Under a data root that several workspaces share, every gateway there is a neighbour's.
- the seeding statement: `daemon_unreachable`, the word that the same statement prints behind a killed daemon (`E07`, 9 ms). The README's way on for that word is `host status` and `host start`. The comment on `seed` in `crates/portable-gateway/src/seed.rs` holds the word as meant ("a connect that a running daemon answers with no connection is refused with `daemon_unreachable` at once"), and the README calls the seeding mode test support.
- `host search status`: `eidnara-host: search search.lifecycle.status: the daemon serves as many terminals as it can: close one` (exit 1). This is the one line that names the state and a step.
- `host stop`: `"ok":false,"state":"running","reason":"connections_full","remediation":"close_a_terminal"` (exit 1, 1,163 ms; nothing was stopped, the sixteen went on finding).
- `host status`: `"ok":true,"state":"running","reason":"healthy"` with the check `{"id":"readiness.transport","status":"warn","reason":"host_status_unobserved","remediation":"inspect_daemon_process"}`, exit 0, 1,012 ms (`K08`, `K11`, `K15`, three of three).

The line of `host status` is, byte for byte, the line that it prints for a daemon whose process is stopped by a signal (`Z05`: I sent the daemon SIGSTOP; the same check, the same reason, the same remediation, exit 0, 2,012 ms). The README's paragraph "A daemon that makes no progress" is the only place that names `host_status_unobserved`: "`host status` then answers `running` with the warning `host_status_unobserved` ... Find the daemon among your own processes with `ps -u "$(id -un)" -o pid,stat,args` ... A `stat` that begins with `T` is a stopped process ... Where the warning stays, end the process with `kill -KILL`". Here the daemon made progress (it answered sixteen gateways), `ps` read `Ssl  eidnara-host serve`, its process id was the `pid` of `host-lifecycle.json`, and the warning stayed. I followed the paragraph to its last step (`K12`, `K13`): `kill -KILL` of the daemon. `host status` then read `stopped (not_running)`, and each neighbour's gateway answered its next Find `{"results":0,"source":"unavailable"}` and ended with status 1 and the log line `{"event":"daemon_lost"}` (3 of 3 that I asked; the other thirteen stood bound to nothing until their input ended). So the documented cure for what `status` printed ends the daemon that every workspace of the root shares. The daemon's log (`$S/a/.eidnara-coordination/eidnara.log`, 17 lines when I looked, behind the three rounds of this state) holds 0 lines with `busy`, `full`, `refus` or `terminal`: nothing there tells an operator that connects were refused.

**The installed product's own command reads the same** (`T01` to `T07`, added behind the first filing). I installed the build by the README's Install block from its own tarballs, started it with `eidnara daemon start` under a data root of its own, and bound sixteen gateways of its `eidnara-host` there. `eidnara daemon status` printed `Daemon status: running (no report)` and `Check readiness.transport: warn (host_status_unobserved) remediation=inspect_daemon_process`, exit 0, after 1,232 ms; with the daemon's process stopped by a signal it printed the same six lines, after 5,242 ms. `eidnara daemon stop` in the full state printed `Daemon stop: running (connections_full)` and `Remediation: close_a_terminal`, and `workspace show` there was refused with `daemon_busy`. The README holds "no report", `connections_full` and `close_a_terminal` 0 times each. In the TypeScript command the reading is `withoutReport` in `packages/opencode-plugin/src/shared/host-lifecycle/policy.ts`, which a readiness probe that was refused and one that got no answer reach alike.

**A line of `alpha` takes the neighbour's place** (`M01`, `M01-again`). With fifteen gateways of `beta` bound, a `delete-memory` of `alpha` whose memories were written a moment before held the sixteenth connection while it waited for the daemon's work behind the commit: it answered `pending` with `claim_artifacts` after 3,512 ms and, the second time, after 1,801 ms (such a line took 4.9 s in 4 of 4 runs with no gateway bound, `~/research/outside/out/deletes.log`). A Bind of a sixteenth gateway of `beta` sent 0.5 s behind the line's start answered `{"request_id":"bind-n16","refusal":"daemon_busy"}` after 1,033 ms, 2 of 2. On a fresh data root (`M01` and `M01-2` to `M01-5` of `out/states-2.log`) it was refused in 4 of 5 runs, the delete holding the connection for 2,460 to 3,813 ms; in the fifth the delete answered after 685 ms and the Bind was bound after waiting 219 ms. So 6 of 7 in all: the neighbour's Bind is refused where the operator's line holds the connection for longer than about the second that the daemon waits. The contract's sentence "a host that stops its daemon by command keeps one connection free for that and binds at most fifteen gateways at a time" counts a `stop`; no sentence of either document says that an operator's `workspace` line needs a connection too, for up to its 30 seconds.

**Where it stands in the code.**

- `crates/portable-gateway/src/delete.rs`, `not_opened` and `refused_with`: a route that did not open becomes the bare refusal word; `show.rs`, `erase.rs` and `export.rs` use the same.
- `crates/portable-gateway/src/seed.rs`: the seeding statement's word for the same failure of the route's open.
- `crates/daemon/src/bin/eidnara-host.rs`: `cmd_status` turns every `host.status` query without a usable reply into `HOST_STATUS_UNOBSERVED` (`Runtime::host_status` answers `None` for a refused connect and for a silent daemon alike), while the stop's path keeps `Unconnected::Full` apart (`Ok(Err(error)) if error.is_daemon_full() => Err(Unconnected::Full)`) and prints `CONNECTIONS_FULL` with `close_a_terminal`, and `search_lifecycle` words it by `error.is_daemon_full()`.
- `crates/host-runtime/src/config.rs`, `HostLimits::default`: sixteen connections for all clients and one `own_connections` for clients in the daemon's own process; an operator's command has none of its own.

**The decision record** (read behind the runs). D52 of `docs/DECISIONS.md`, "The daemon serves sixteen connections", holds the refusal as a known cost for one command: "A daemon command takes a connection for its time too, so beside sixteen open terminals `eidnara daemon stop` answers `connections_full` until one of them is closed." It names neither `status` nor the `workspace` lines, so none of the changes below meets a recorded decision; and its sentence on the daemon's own runs, which got a place of their own beside the sixteen because "a rule to keep fifteen open is one that nobody reads in time", is the argument for the third change.

**What I would change, smallest first.**

1. `host status` under a full daemon prints the words that `host stop` already has: the check `readiness.transport` with the reason `connections_full` and the remediation `close_a_terminal`, in place of `host_status_unobserved` and `inspect_daemon_process`. Both words stand in the result's schema today; the README's paragraph on a daemon that makes no progress then no longer covers a daemon that is only full.
2. The six `workspace` lines and the seeding statement say one thing for one state, with the step: for `daemon_busy`, "every connection of the daemon is in use: end a gateway or close a harness session under this data root, then run the same command again"; the seeding statement prints `daemon_busy` there and not `daemon_unreachable`. The README's sections of the commands name the word once.
3. For the lead to weigh, since it is a change of the daemon's admission and of the contract's sentence on connections: one connection kept for an operator's command (as `own_connections` keeps one for the daemon's own process), so that a line of one workspace's life does not wait on the neighbours' gateways and terminals, and so that it cannot take the place of a neighbour's Bind.

The prototype request (`OUTSIDE-use-prototype-...`, filed later if the bet's time allows it) says which of 1 and 2 stand on the seat's branch.

**What a pass leaves unestablished.** One host, one build; the state made three times on the first data root (K01 to K09, K10 to K13, K14 and K15) and once more on a fresh one (`out/states-2.log`: the seven lines, `status`, `search status` and `stop` word for word as before, and all sixteen gateways still finding behind them), with the same words each time; gateways for the sixteen holders, no Pi or OpenCode terminal (the README counts terminals and gateways against the same sixteen; I did not hold sixteen terminals). The kill was of a daemon that this seat started, under a data root of its own.
