OUTSIDE use: the states table, part 4 of 6 (a daemon of an earlier build, a key that cannot be read, the workspace's own gateway, the export's file, the installed product's own command)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h389 (use, ergonomics), x86_64, for the source's statement O2.6, build of the default branch at 74b2e19ffc. Part 1 (`OUTSIDE-use-states-table-1.md`) has how to read a record, the key of the lines in square brackets and the classes.

### The daemon of release 1's pinned build under the operator's newer program (V)

Class `A` for V01 to V06: no line runs until the daemon that every workspace of the root shares is stopped and this build's is started. The six `workspace` lines print the bare word; the seeding statement (V06) prints the step.

```
V01 | the daemon of an earlier build (release 1's pinned build) runs under the root; the operator's program is the tip's
  $ host workspace show --workspace alpha
  exit 1, 13 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with another_build; nothing was written; data root: $S/c
V02 | the daemon of an earlier build (release 1's pinned build) runs under the root; the operator's program is the tip's
  $ host workspace archive --workspace alpha --operator op-1
  exit 1, 12 ms | stdout: (none) | stderr: eidnara-host workspace: archive refused with another_build; nothing was written; data root: $S/c
V03 | the daemon of an earlier build (release 1's pinned build) runs under the root; the operator's program is the tip's
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 11 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with another_build; nothing was written; data root: $S/c
V04 | the daemon of an earlier build (release 1's pinned build) runs under the root; the operator's program is the tip's
  $ host workspace erase-record --workspace alpha --key mem_3e50754be4035fdb680d30a14703b936 --operator op-1
  exit 1, 11 ms | stdout: (none) | stderr: eidnara-host workspace: erase refused with another_build; nothing was written; data root: $S/c
V05 | the daemon of an earlier build (release 1's pinned build) runs under the root; the operator's program is the tip's
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-v.mem
  exit 1, 11 ms | stdout: (none) | stderr: eidnara-host workspace: export refused with another_build; nothing was written; data root: $S/c
V06 | the daemon of an earlier build (release 1's pinned build) runs under the root; the operator's program is the tip's
  $ host gateway --seed '<the README.s put of one memory, name v06, into alpha>'
  exit 1, 11 ms | stdout: (none) | stderr: eidnara-host gateway: seeding rejected (the daemon under this data root is of another build: stop it and start this build's); nothing was written
V07 | the daemon of an earlier build (release 1's pinned build) runs under the root; the operator's program is the tip's
  $ host status
  exit 1, 8 ms | stdout: "command":"status","ok":false,"state":"running","reason":"incompatible_daemon","remediation":"align_versions",checks: fences pass, publication pass] [versions],"data_root":"$S/c"} | stderr: (none)
V08 | the daemon of an earlier build (release 1's pinned build) runs under the root; the operator's program is the tip's
  $ host --version
  exit 0, 65 ms | stdout: eidnara-host 0.1.0 (eidnara-host/0.1.0) | stderr: (none)
  sha256: 8f9c6adcb8648dc97e225b8b89901d4c45b12aa6a51a362dc445020a2a4d7ba3
```

### The publication cannot be read by the operator, or is open to others (W)

Class `w` for W01, W02, W04 and W05: the daemon runs, and the line reads as for one that is away. W03, W06, W08 and W09: `status` and `start` read `wedged` and name the file on standard error.

```
W01 | the operator cannot read the daemon's key (connection.json has mode 000; the daemon runs)
  $ host workspace show --workspace alpha
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_unreachable; nothing was written; data root: $S/a
W02 | the operator cannot read the daemon's key (connection.json has mode 000; the daemon runs)
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with daemon_unreachable; nothing was written; data root: $S/a
W03 | the operator cannot read the daemon's key (connection.json has mode 000; the daemon runs)
  $ host status
  exit 1, 8 ms | stdout: "command":"status","ok":false,"state":"wedged","reason":"wedged","remediation":"inspect_daemon_process",checks: fences fail wedged, publication fail wedged [versions],"data_root":"$S/a"} | stderr: eidnara-host: wedged: publication failed security checks: $S/a/eidnara/run/connection.json
W04 | connection.json is open to group and others (mode 644; the daemon runs)
  $ host workspace show --workspace alpha
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_unreachable; nothing was written; data root: $S/a
W05 | connection.json is open to group and others (mode 644; the daemon runs)
  $ host workspace archive --workspace alpha --operator op-1
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: archive refused with daemon_unreachable; nothing was written; data root: $S/a
W06 | connection.json is open to group and others (mode 644; the daemon runs)
  $ host status
  exit 1, 8 ms | stdout: "command":"status","ok":false,"state":"wedged","reason":"wedged","remediation":"inspect_daemon_process",checks: fences fail wedged, publication fail wedged [versions],"data_root":"$S/a"} | stderr: eidnara-host: wedged: publication failed security checks: $S/a/eidnara/run/connection.json
W07 | the mode put back (600)
  $ host workspace show --workspace alpha
  exit 0, 12 ms | stdout: {memories 6, open} | stderr: [READ] | show: alpha=6o beta=4o -> alpha=6o beta=4o 
W08 | connection.json is open to group and others (644; the daemon runs): the step that daemon_unreachable suggests
  $ host start < /dev/null
  exit 1, 86 ms | stdout: "command":"start","ok":false,"state":"wedged","reason":"wedged","remediation":"inspect_daemon_process",checks: fences fail wedged, publication fail wedged [versions]} | stderr: eidnara-host: wedged: publication failed security checks: $S/a/eidnara/run/connection.json
W09 | connection.json unreadable (000; the daemon runs): the step that daemon_unreachable suggests
  $ host start < /dev/null
  exit 1, 86 ms | stdout: "command":"start","ok":false,"state":"wedged","reason":"wedged","remediation":"inspect_daemon_process",checks: fences fail wedged, publication fail wedged [versions]} | stderr: eidnara-host: wedged: publication failed security checks: $S/a/eidnara/run/connection.json
W10 | the mode put back (600)
  $ host workspace show --workspace alpha
  exit 0, 13 ms | stdout: {memories 6, open} | stderr: [READ] | show: alpha=6o beta=4o -> alpha=6o beta=4o 
  alpha's own gateway finds, before: {"results":6,"source":"complete","reason":null} (108 ms)
```

### A gateway of `alpha` itself is bound (G; class `for`, 4 of 4); the place of the export's file (X)

The bound gateway of `alpha` found 6 results before, 0 behind the archive, 6 behind the restore and 0 behind the delete, each `"source":"complete"`. X01 and X02: class `w` (`file_not_written` for a directory that may not be written and for one that is not there). X03: class `for`.

```
G01 | a gateway of alpha itself is bound (version 1, Find and Read)
  $ host workspace archive --workspace alpha --operator op-1
  exit 0, 15 ms | stdout: {"state":"archived","at":"2026-12-31T02:19:32Z"} | stderr: [ARCHIVED] | show: alpha=6o beta=4o -> alpha=6a beta=4o 
  alpha's own gateway finds, behind the archive: {"results":0,"source":"complete","reason":null} (4 ms)
G02 | a gateway of alpha itself is bound (version 1, Find and Read)
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-g.mem
  exit 0, 16 ms | stdout: {"records":6,"revisions":6,"retired":0,"kept_for_one_person":0,left_out: erased 91,"state":"written"} | stderr: [EXPORTED] | show: alpha=6a beta=4o -> alpha=6a beta=4o 
G03 | a gateway of alpha itself is bound (version 1, Find and Read)
  $ host workspace restore --workspace alpha --operator op-1
  exit 0, 15 ms | stdout: {"state":"open"} | stderr: [OPEN-AGAIN] | show: alpha=6a beta=4o -> alpha=6o beta=4o 
  alpha's own gateway finds, behind the restore: {"results":6,"source":"complete","reason":null} (4 ms)
G04 | a gateway of alpha itself is bound (version 1, Find and Read)
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 0, 322 ms | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | show: alpha=6o beta=4o -> alpha=0o beta=4o 
  alpha's own gateway finds, behind the delete: {"results":0,"source":"complete","reason":null} (4 ms)
X01 | alpha archived; the operator may not write the directory of --to (mode 500)
  $ host workspace export --workspace alpha --operator op-1 --to $X/closed/alpha.mem
  exit 1, 13 ms | stdout: (none) | stderr: eidnara-host workspace: export refused with file_not_written; nothing was written; data root: $S/a | show: alpha=6a beta=4o -> alpha=6a beta=4o 
X02 | alpha archived; the directory of --to is not there
  $ host workspace export --workspace alpha --operator op-1 --to $X/none/alpha.mem
  exit 1, 13 ms | stdout: (none) | stderr: eidnara-host workspace: export refused with file_not_written; nothing was written; data root: $S/a | show: alpha=6a beta=4o -> alpha=6a beta=4o 
X03 | alpha archived; the file of --to stands already
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-g.mem
  exit 1, 15 ms | stdout: (none) | stderr: eidnara-host workspace: the file exists; nothing was written; data root: $S/a | show: alpha=6a beta=4o -> alpha=6a beta=4o 
```

### The installed product's own command under a full daemon and under a halted one (T; added behind the first filing)

The product installed by the README's Install block from this build's tarballs (`sha256` of its `eidnara-host` as above), started with `eidnara daemon start` under a data root of its own (`$S/e`). T01 and T06: `eidnara daemon status` prints the same lines for a daemon whose sixteen connections are taken and for one that is stopped by a signal. T04: `eidnara daemon stop` names the state. A multi-line standard output stands in the lines behind its first.

```
T01 | the installed product (the README's Install block, this build's tarballs) under a root of its own; sixteen gateways of beta are bound
  $ eidnara daemon status
  exit 0, 1232 ms | stdout: Daemon status: running (no report) | stderr: (none)
  Data root: $S/e
  Check lifecycle.fences: pass (healthy)
  Check lifecycle.publication: pass (healthy)
  Check readiness.transport: warn (host_status_unobserved) remediation=inspect_daemon_process
  [versions]
T02 | the installed product (the README's Install block, this build's tarballs) under a root of its own; sixteen gateways of beta are bound
  $ host workspace show --workspace alpha
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_busy; nothing was written; data root: $S/e
T03 | the installed product (the README's Install block, this build's tarballs) under a root of its own; sixteen gateways of beta are bound
  $ eidnara doctor
  exit 1, 144 ms | stdout: (none) | stderr: No supported harness was detected on PATH (opencode, pi), and with no terminal nobody can say which one to diagnose. Nothing was done. Name it with --harness opencode or --harness pi. A harness with tool access alone needs neither: `eidnara daemon status` says whether the daemon runs, and the README's section "The gateway's tool mode" gives the launch.
T04 | the installed product (the README's Install block, this build's tarballs) under a root of its own; sixteen gateways of beta are bound
  $ eidnara daemon stop
  exit 1, 1369 ms | stdout: Daemon stop: running (connections_full) | stderr: (none)
  Remediation: close_a_terminal
  Check lifecycle.fences: pass (healthy)
  Check lifecycle.publication: pass (healthy)
  Versions: release=0.1.0 context=0.1.0 local_embeddings=0.1.0 model_execution=0.1.0
  a bound gateway finds, behind these lines: {"results":0,"source":"complete","reason":null} (4 ms)
T05 | the installed product; the sixteen gateways ended
  $ eidnara daemon status 2>&1 | head -4
  exit 0, 237 ms | stdout: Daemon status: running (healthy) | stderr: (none)
  Data root: $S/e
  Readiness transport: ready (healthy)
  Readiness storage: ready (healthy)
T06 | the installed product; the daemon's process is stopped by a signal
  $ eidnara daemon status
  exit 0, 5242 ms | stdout: Daemon status: running (no report) | stderr: (none)
  Data root: $S/e
  Check lifecycle.fences: pass (healthy)
  Check lifecycle.publication: pass (healthy)
  Check readiness.transport: warn (host_status_unobserved) remediation=inspect_daemon_process
  [versions]
T07 | the installed product; behind kill -CONT
  $ eidnara daemon stop 2>&1 | head -2
  exit 0, 448 ms | stdout: Daemon stop: stopped (stopped) | stderr: (none)
  Check lifecycle.fences: pass (healthy)
```
