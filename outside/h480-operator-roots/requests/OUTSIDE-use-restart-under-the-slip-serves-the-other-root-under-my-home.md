OUTSIDE use: a restart with the other organization's root in the variable leaves that root served under my HOME and my configuration, and reads word for word like the right one

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h480 (use, ergonomics; statement O2.3), host x86_64 (`uname -m`), default branch at `ea0815e01d`, built and installed by the README's Install block (the eight locked inputs taken from the release `eidnara-2026.12.29`, 8 of 8 by `sha256sum -c`, not by `inputs:fetch`; payload-manifest digest `dd71dbc588944d92e6ecb7e6e350c4652ee1f9e5b31164778da63fa846ee2f91`, launcher sha256 `d85c4ba8…5316`). No harness and no model: the operator's commands alone.

The arrangement is the one by which the documents keep two organizations apart (README, "What keeps two organizations apart is a data root each"; `docs/portable-contract.md` Deployment). One uid; `acme` has `HOME=$S/acme` and `XDG_DATA_HOME=$S/acme/data`, `globex` has `HOME=$S/globex` and `XDG_DATA_HOME=$S/globex/data`, a daemon each, started with `eidnara daemon start`. Every chosen name is byte for byte equal: workspace `ws-1`, the memory names, the project directory, the operator id `op-1`. The slip is the one the README warns of ("write the variable into every launch line"): acme's operator types a command with acme's `HOME` and globex's root in `XDG_DATA_HOME`.

**What I did and saw** (`~/research/outside/h480/walk6.sh`, record `runs/08-walk6-restart-under-the-other-home.txt`; on the branch under `outside/h480-operator-roots/`):

1. globex restarts its own daemon and seeds a memory of its own; its own tool-mode Find of its made-up word answers one result: `{"results":[{"key":"mem_bcd6c74759bd18835c28928d3a5b00f8",…}]}`. The processes: `pid 19389 serves globex/data with HOME=globex`.
2. acme turns its own memory off, as Configuration gives it: `$S/acme/.config/eidnara/eidnara.jsonc` holds `{ "memory": { "enabled": false } }`.
3. acme's operator runs `eidnara daemon restart` with globex's root in the variable. The answer, whole, 410 bytes on standard output, nothing on standard error, status 0:

```
Daemon restart: running (started)
Effects: stop_committed=true start_committed=true
Check artifact.current_generation: pass (healthy)
Check lifecycle.fences: pass (healthy)
Check lifecycle.publication: pass (healthy)
Versions: release=0.1.0 proof=current daemon=eidnara-host/0.1.0 wire=98cc6fc7… context=0.1.0 local_embeddings=0.1.0 model_execution=0.1.0
```

   It is byte for byte the answer of globex's own restart in step 1 and of acme's restart of its own daemon. It names no data root. Behind it: `pid 19522 serves globex/data with HOME=acme` (`/proc/<pid>/fd/1` and `/proc/<pid>/environ`).
4. globex, by its own launch (its `HOME`, its root), asks for its own memory: the same Find answers `{"results":[]}`, 0 results where it had 1. `eidnara daemon status` run as globex reads `Daemon status: running (healthy)` and `Data root: /data/tsw/tmp/h480.vCUihk/globex/data`; `eidnara-host workspace show --workspace ws-1` reads `{"memories":2,"kept_for_one_person":0,"state":"open"}`. globex has no configuration file at all (`ls $S/globex/.config/eidnara/`: no such directory). The one place that tells is the daemon's log under globex's root: `2026-12-31T20:44:21Z daemon: the user's configuration file /data/tsw/tmp/h480.vCUihk/acme/.config/eidnara/eidnara.jsonc was read whole and turns memory off`.
5. globex restarts its own daemon: `pid 19681 serves globex/data with HOME=globex`, and the Find answers its one result again.

The same happened earlier by `eidnara-host restart` under the slip (665 bytes, equal to acme's own; `runs/06-walk4-life.txt`): the log under globex's root then named acme's configuration file as the one read.

**Against the statement.** Two organizations with identical names and a data root each: one typed variable in one organization's restart puts the other organization's store behind the first one's `HOME`. Shown here with the memory switch: the second organization's Find went from 1 result to 0 with no file of its own changed. By the same road the daemon reads the first organization's `principal`, its model and provider settings, and holds whatever API keys, AWS variables and proxy variables the restart's environment carried (the README asks for exactly these in the restart's environment: "run with the `HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, API keys, AWS variables and proxy and certificate variables that the harness has"); I did not run a model call under it, so that part is read from the documents and the process's environment, not from a call.

**Where it stands.** `crates/daemon/src/bin/eidnara-host.rs`: `cmd_restart` (line 3609) and `cmd_start` (3256) take the data root from the environment of the command and hand the new daemon the command's environment; `emit` (3848) prints a `DaemonResult` whose `data_root` only `Command::Status` fills (`with_data_root`, line 358 and 3971). `packages/cli/src/commands/daemon.ts` line 353 prints `Data root:` for `status` alone. Nothing compares the `HOME` or the configuration file of the daemon that is stopped with those of the daemon that is started.

**What I would change.** (1) `restart`, `start` and `stop` name the data root as `status` does (`eidnara-host` in its JSON or on one line of standard error, the CLI as its `Data root:` line); (2) `restart` says, in one line, where the user's configuration file of the daemon it started differs from the one the daemon it stopped had read (the stopped daemon's log line holds it; the lifecycle record could), since that is the slip's mark; (3) `eidnara daemon status` names the configuration file that the running daemon read, which today stands in the log alone. A sentence for the README's update steps: "the restart starts the daemon under the `HOME` you run it with; with another `HOME` than the daemon had, its configuration file is another one."

Limits: one uid on this host, so two organizations are two homes; with a user each, as the contract's Deployment asks, a root of the other user is closed by its mode (0700), and the slip then needs the other user's name in a `sudo -u`. One run of each step; the restart under the slip twice (CLI and `eidnara-host`), both with the same outcome.
