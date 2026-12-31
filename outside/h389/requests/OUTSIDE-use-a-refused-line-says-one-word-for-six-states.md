OUTSIDE use: a refused line of a workspace says `daemon_unreachable` for six states with four different cures, and drops the cause that it has in hand

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h389 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O2.6. Release build of the default branch at 74b2e19ffc49872457d1832683178f0392c4f977 made by the README's Install block (`sha256: 8f9c6adcb8648dc97e225b8b89901d4c45b12aa6a51a362dc445020a2a4d7ba3`), a daemon under a data root of the seat's own (`$S/a`), a second root `$S/b` under which nothing was ever started, the unmapped workspace `alpha` with 6 memories. The records are `N01` to `N04`, `D01` to `D06`, `E01` to `E08`, `Z01` to `Z05`, `W01` to `W10` and `V01` to `V08` of `~/research/outside/out/states.log`, and `~/research/outside/out/causes.log` (the same under `outside/h389/out/` on the seat's branch).

**What I did.** I put the daemon and its data root into six ordinary states in which no line of a workspace's life can run, typed the lines of `alpha` in each, and in each sent one Bind through a gateway of the same build to read what the gateway's own log says there.

**What I saw.** In all six the operator's line reads the same, whatever the act (22 of 22 lines of `show`, `archive`, `restore`, `export`, `erase-record` and `delete-memory`; here `show`):

```
eidnara-host workspace: show refused with daemon_unreachable; nothing was written; data root: $S/a
```

and the gateway's log of a Bind in the same state has a `cause`, for which the README's section on the pinned build gives a cure of its own:

| The state | The `workspace` line | The gateway's log of a Bind | The README's cure for that cause |
| --- | --- | --- | --- |
| no daemon was ever started under the root | `daemon_unreachable`, 8 ms | `"cause":"discovery_failed"` | "start a daemon and bind again" |
| the daemon was stopped with `host stop` | `daemon_unreachable`, 10 ms | `"cause":"discovery_failed"` | the same |
| the daemon was ended with no stop (SIGKILL) | `daemon_unreachable`, 9 ms | `"cause":"dial_failed"` | "nothing listens behind the publication of a daemon: start a daemon and bind again" |
| the daemon's process is stopped by a signal | `daemon_unreachable`, 2,011 ms | `"cause":"handshake_timeout"` | "a daemon is there and did not answer: start none, bind again, and read `host status`" |
| `connection.json` is open to group and others (644), the daemon runs | `daemon_unreachable`, 9 ms | `"cause":"discovery_insecure"` | "bring the directory under the rule, or close those three to group and others" |
| the operator may not read `connection.json` (000), the daemon runs | `daemon_unreachable`, 9 ms | `"cause":"discovery_failed"` | (`host status` reads `wedged` and names the file on standard error) |

Two of the cures are opposite ("start a daemon", "start none"), and in two of the states a daemon runs and serves its other clients. The line names no step in any of them, and the README's sections of the `workspace` commands say "while the daemon runs" and name neither the word nor `host status` as the place to look. In the two states with a running daemon I took the step that the word suggests, `host start`: it answered `"state":"wedged","reason":"wedged","remediation":"inspect_daemon_process"` with `eidnara-host: wedged: publication failed security checks: $S/a/eidnara/run/connection.json` on standard error (`W08`, `W09`), started nothing and harmed nothing; so the way to the cause is there, two commands away, and the line does not point to it.

Three neighbours of the line say more in the same states:

- the seeding statement, where no `connection.json` stands (`D05`): `seeding rejected (seeding_publication_foreign); nothing was written` and a second line `no daemon runs: this data root holds no $S/a/eidnara/run/connection.json`;
- `host search status` (`E08`): `the daemon is not running or refused authentication`;
- the seeding statement beside a daemon of an earlier build (`V06`): `seeding rejected (the daemon under this data root is of another build: stop it and start this build's); nothing was written`, where the six `workspace` lines print the bare word: `show refused with another_build; nothing was written` (`V01` to `V05`).

For the statement O2.6 these states are no case against it: each line was refused whole, `show` of `alpha` and of the neighbour read the same behind the state as before it, and the way on (a daemon that runs) is the documents' own condition. The one state of this family whose only way on reaches every workspace is the daemon of another build (`V01` to `V08`): no line of `alpha` runs until the daemon that all workspaces share is stopped and this build's is started, and the README says of the way back that "An older build does not read the archive's state, so under the same data root it serves an archived workspace".

**Where it stands in the code.** `crates/portable-gateway/src/delete.rs`, `not_opened`: `match cause { Some(cause @ Cause::AnotherBuild) => word(cause), _ => word(refusal) }`. The open of the route answers `(Refusal, Option<Cause>)` (`NotOpened` in `route.rs`, whose `Cause` has `DiscoveryFailed`, `DiscoveryInsecure`, `DialFailed`, `HandshakeTimeout` and six more), and the operator's line keeps the refusal and drops the cause, which the gateway's serving mode writes into its log. `show.rs`, `erase.rs` and `export.rs` take their line from the same function.

**What I would change.** The line keeps its word and adds the cause that it holds, with the place to look: `show refused with daemon_unreachable (handshake_timeout); nothing was written; read "eidnara-host status"`. The cause's words are the ones the README already explains under `daemon_unreachable`, so no new word enters; the README's sections of the `workspace` commands point once to that list. `another_build` gets the step that the seeding statement prints.

**What a pass leaves unestablished.** One host, one build, each state made once for the lines and once more for the Bind's cause; the file modes were changed by the file's owner, so "another user could have read the key" was not made; a daemon of an earlier build was release 1's pinned build alone, which has no `workspace` command of its own.
