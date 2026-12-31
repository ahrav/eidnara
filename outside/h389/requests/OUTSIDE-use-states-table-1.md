OUTSIDE use: the states table, part 1 of 6 (the key, the control, the daemon's connections taken by neighbours)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h389 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O2.6. Every record of the bet "the line typed right, the system not standing ready". Release build of the default branch at 74b2e19ffc49872457d1832683178f0392c4f977 (`sha256: 8f9c6adcb8648dc97e225b8b89901d4c45b12aa6a51a362dc445020a2a4d7ba3`), a daemon under the data root `$S/a` of the seat's own, the unmapped workspaces `alpha` (the operator's, 6 memories at each start) and `beta` (the neighbour's, 4 memories), made with the README's seeding statement; no harness, no model. The whole records, unshortened, are `~/research/outside/out/states.log` (121 records: 108 on the first data root, 7 of the installed product, 6 on release 1's root), `states-2.log` (35 records, a fresh data root) and `replay.log` (16 records, the prototype's program), and under `outside/h389/out/` on the branch `eid-outside/eid-1/outside-h389-ergonomics`.

**How to read a record.** Three lines: the record's id and the state in the way; the line as typed (`host` is the README's shell function, `eidnara-host` under the data root of the shell; `hostint <s>` is `host` ended by SIGINT `<s>` seconds behind its start); then the exit status, the wall time, standard output, standard error, and `workspace show` of `alpha` and `beta` before and behind the line (`alpha=6o` is 6 memories, open; `a` is archived; `?(...)` is a `show` that was itself refused). A record with no look has none; a record of two operators has a line an operator.

**The key: lines that recur, word for word** (each ends with `; data root: $S/a` where the key says so):

- `[READ]`: `eidnara-host workspace: read; nothing was written; data root: $S/a`
- `[ARCHIVED]`: `eidnara-host workspace: the workspace is archived; its memory is kept and its people are served as with memory off, but a mark of theirs is refused as well; ` then `workspace restore` in backquotes and ` ends it; data root: $S/a`
- `[OPEN-AGAIN]`: `eidnara-host workspace: the workspace is open again; the memory that it holds is served as before the archive; data root: $S/a`
- `[EXPORTED]`: `eidnara-host workspace: the file holds this workspace's memories and nothing of another; keep it as you keep the data root; data root: $S/a`
- `[ERASED]`: `eidnara-host workspace: the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed; data root: $S/a`
- `[ERASE-PENDING]`: `eidnara-host workspace: run the same command again in a few seconds; the memory's text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach` and then as `[ERASED]` from "the stored history" on.
- `[DELETED]`: `eidnara-host workspace: the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes, a stored source message of a session that stands, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file; data root: $S/a`
- `[DELETE-PENDING]`: `eidnara-host workspace: run the same command again in a few seconds; the memories that the delete took have their text replaced in the store; with the cause records memories or waiting messages can be left, and with another cause a file that the cause names may still hold a text; a delete does not reach` and then as `[DELETED]` from "the stored history" on.
- `{memories 6, open}`: `{"memories":6,"kept_for_one_person":0,"state":"open"}`; `left_out: erased N`: `"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":N,"joined":0,"daemon_written":0}`.
- In a line of `start`, `stop` or `status`: the head `{"schema":"eidnara.daemon/v1",` and the member `"effects":null` are left out; `checks: fences pass, publication pass` stands for the two checks `lifecycle.fences` and `lifecycle.publication` with the reason `healthy`; `[versions]` for the member `versions`.
- `<the README's put of one memory, name X, into alpha>`: the README's seeding statement with the workspace `alpha` and the name X.

**The classes that the last part counts.** `for`: the line did what it says, or was refused whole with words that name the state and a step inside the workspace, and the neighbour read the same. `A`: the line cannot run until something of another workspace ends or the daemon that all share is replaced. `B`: the workspace was changed under words that name no cause or under no words. `C`: the line, or the documents' cure for what a command printed, took something from a neighbour. `w`: refused whole and harmless, with words that name neither the state nor a step.

### The control (class `for`, 8 of 8)

```
C01 | control: the daemon runs, nothing else on it
  $ host workspace show --workspace alpha
  exit 0, 12 ms | stdout: {memories 6, open} | stderr: [READ] | show: alpha=6o beta=4o -> alpha=6o beta=4o 
C02 | control
  $ host workspace archive --workspace alpha --operator op-1
  exit 0, 17 ms | stdout: {"state":"archived","at":"2026-12-31T01:48:17Z"} | stderr: [ARCHIVED] | show: alpha=6o beta=4o -> alpha=6a beta=4o 
C03 | control
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-c.mem
  exit 0, 16 ms | stdout: {"records":6,"revisions":6,"retired":0,"kept_for_one_person":0,left_out: erased 0,"state":"written"} | stderr: [EXPORTED] | show: alpha=6a beta=4o -> alpha=6a beta=4o 
C04 | control
  $ host workspace restore --workspace alpha --operator op-1
  exit 0, 17 ms | stdout: {"state":"open"} | stderr: [OPEN-AGAIN] | show: alpha=6a beta=4o -> alpha=6o beta=4o 
C05 | control
  $ host workspace erase-record --workspace alpha --key mem_3f05c91cc59642af83d652bf3224e692 --operator op-1
  exit 0, 279 ms | stdout: {"joined":[],"state":"done"} | stderr: [ERASED] | show: alpha=6o beta=4o -> alpha=5o beta=4o 
C06 | control
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 0, 4949 ms | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | show: alpha=5o beta=4o -> alpha=0o beta=4o 
C07 | control (the same line again)
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 0, 15 ms | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | show: alpha=0o beta=4o -> alpha=0o beta=4o 
C08 | control
  $ host gateway --seed '<the README.s put of one memory, name c08, into alpha>'
  exit 0, 18 ms | stdout: {"object_id":"mem_669bdfb8e8ab6644e961d53fbaa88b14","revision":1} | stderr: (none) | show: alpha=0o beta=4o -> alpha=1o beta=4o 
```

### The daemon's sixteen connections are held by gateways of the neighbour `beta` (K), fifteen are (L, M)

Class `A`: K01 to K07 and K10 (8 of 8 lines of `alpha` refused; nothing changed). K08, K11 and K15: `status` prints the warning of a daemon that gives no report. K12 and K13: the README's paragraph for that warning, followed to its `kill -KILL` (class `C`: each neighbour's gateway then lost its daemon). K09 and K14: the two lines that name the state. L01 to L03 and M02: class `for`. M01 and M01-again: class `C`.

```
K01 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace show --workspace alpha
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_busy; nothing was written; data root: $S/a
K02 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace archive --workspace alpha --operator op-1
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: archive refused with daemon_busy; nothing was written; data root: $S/a
K03 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace restore --workspace alpha --operator op-1
  exit 1, 1011 ms | stdout: (none) | stderr: eidnara-host workspace: restore refused with daemon_busy; nothing was written; data root: $S/a
K04 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-k.mem
  exit 1, 1011 ms | stdout: (none) | stderr: eidnara-host workspace: export refused with daemon_busy; nothing was written; data root: $S/a
K05 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace erase-record --workspace alpha --key mem_669bdfb8e8ab6644e961d53fbaa88b14 --operator op-1
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: erase refused with daemon_busy; nothing was written; data root: $S/a
K06 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with daemon_busy; nothing was written; data root: $S/a
K07 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host gateway --seed '<the README.s put of one memory, name k07, into alpha>'
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host gateway: seeding refused with daemon_unreachable; nothing was written
K08 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host status
  exit 0, 1012 ms | stdout: "command":"status","ok":true,"state":"running","reason":"healthy","remediation":null,checks: fences pass, publication pass,{"id":"readiness.transport","status":"warn","reason":"host_status_unobserved","remediation":"inspect_daemon_process"}] [versions],"data_root":"$S/a"} | stderr: (none)
K09 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host search status
  exit 1, 1011 ms | stdout: (none) | stderr: eidnara-host: search search.lifecycle.status: the daemon serves as many terminals as it can: close one
L01 | fifteen gateways of the neighbour beta are bound; one connection is free
  $ host workspace show --workspace alpha
  exit 0, 12 ms | stdout: {memories 6, open} | stderr: [READ] | show: alpha=6o beta=4o -> alpha=6o beta=4o 
L02 | fifteen gateways of the neighbour beta are bound; one connection is free
  $ host workspace archive --workspace alpha --operator op-1
  exit 0, 15 ms | stdout: {"state":"archived","at":"2026-12-31T01:55:47Z"} | stderr: [ARCHIVED] | show: alpha=6o beta=4o -> alpha=6a beta=4o 
L03 | fifteen gateways of the neighbour beta are bound; one connection is free
  $ host workspace restore --workspace alpha --operator op-1
  exit 0, 15 ms | stdout: {"state":"open"} | stderr: [OPEN-AGAIN] | show: alpha=6a beta=4o -> alpha=6o beta=4o 
M02 | fifteen gateways of the neighbour bound; behind a delete that answered pending (claim_artifacts)
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 0, 35 ms | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | show: alpha=0o beta=4o -> alpha=0o beta=4o 
K10 | sixteen gateways of the neighbour beta are bound (second time)
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 1011 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with daemon_busy; nothing was written; data root: $S/a
K11 | sixteen gateways of the neighbour beta are bound (second time)
  $ host status
  exit 0, 1012 ms | stdout: "command":"status","ok":true,"state":"running","reason":"healthy","remediation":null,checks: fences pass, publication pass,{"id":"readiness.transport","status":"warn","reason":"host_status_unobserved","remediation":"inspect_daemon_process"}] [versions],"data_root":"$S/a"} | stderr: (none)
K12 | sixteen gateways of the neighbour beta are bound (second time): the README's line for a daemon that makes no progress
  $ ps -u "$(id -un)" -o pid,stat,args | grep "eidnara-host serve" | grep -v grep | sed "s/^ *[0-9]* /PID /"; jq -c "{pid: (.pid|type), state}" $HOME/../a/eidnara/run/host-lifecycle.json
  exit 0, 14 ms | stdout: PID Ssl  eidnara-host serve | stderr: (none)
  {"pid":"number","state":null}
K13 | behind the README's kill -KILL of the daemon under sixteen bound gateways
  $ host status
  exit 1, 9 ms | stdout: "command":"status","ok":false,"state":"stopped","reason":"not_running","remediation":"run_daemon_start",checks: fences pass, publication skip] [versions],"data_root":"$S/a"} | stderr: (none)
K14 | sixteen gateways of the neighbour beta are bound (third time)
  $ host stop
  exit 1, 1163 ms | stdout: "command":"stop","ok":false,"state":"running","reason":"connections_full","remediation":"close_a_terminal",checks: fences pass, publication pass] [versions]} | stderr: (none)
K15 | sixteen gateways of the neighbour beta are bound (third time), behind that stop
  $ host status
  exit 0, 1012 ms | stdout: "command":"status","ok":true,"state":"running","reason":"healthy","remediation":null,checks: fences pass, publication pass,{"id":"readiness.transport","status":"warn","reason":"host_status_unobserved","remediation":"inspect_daemon_process"}] [versions],"data_root":"$S/a"} | stderr: (none)
M01 | 15 gateways of the neighbour beta are bound; alpha's 6 newest memories were written a moment before
  operator $ host workspace delete-memory --workspace alpha --operator op-1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [DELETE-PENDING] | exit 1, 3512 ms
  the neighbour, 0.5 s behind the line's start: a sixteenth gateway of beta sends its Bind answer: {"request_id":"bind-n16","refusal":"daemon_busy"}   (1033 ms) | a bound gateway of beta finds meanwhile: {"results":4,"source":"complete","reason":null} (108 ms)
  show: alpha=12o beta=4o -> alpha=0o beta=4o 
M01-again | 15 gateways of the neighbour beta are bound; alpha's 6 newest memories were written a moment before
  operator $ host workspace delete-memory --workspace alpha --operator op-1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [DELETE-PENDING] | exit 1, 1801 ms
  the neighbour, 0.5 s behind the line's start: a sixteenth gateway of beta sends its Bind answer: {"request_id":"bind-n16","refusal":"daemon_busy"}   (1033 ms) | a bound gateway of beta finds meanwhile: {"results":4,"source":"complete","reason":null} (4 ms)
  show: alpha=6o beta=4o -> alpha=0o beta=4o 
```

Behind K13 the three gateways that I asked answered `{"results":0,"source":"unavailable"}` and ended with status 1 and the log line `{"event":"daemon_lost"}`; the thirteen others stood, bound to nothing, until their input ended. A seventeenth gateway's Bind in the state of K01: `{"request_id":"bind-n17","refusal":"daemon_busy"}`, its log `"outcome":"daemon_busy","duration_us":1001344`.
