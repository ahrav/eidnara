OUTSIDE use: the states table, part 5 of 6 (the second pass on a fresh data root)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h389 (use, ergonomics), x86_64, for the source's statement O2.6, build of the default branch at 74b2e19ffc. Part 1 (`OUTSIDE-use-states-table-1.md`) has how to read a record, the key of the lines in square brackets and the classes.

The lines of the findings once more, in the order of `rig/second.sh`, on a fresh data root under the same path (the first root stood beside it), with a daemon started anew and `alpha` and `beta` seeded anew: 35 records, `out/states-2.log`. Against the first pass: the seven lines of `alpha` under sixteen bound gateways, `status`, `search status` and `stop` read word for word as before (K01 to K09, K14), and all sixteen gateways still found behind them; the four deletes and the erase that Ctrl-C ended left both streams empty and the memory gone (I-del-1 to I-del-0.01, I-erase-0.3); the daemon ended under the line and the lines behind a killed daemon read as before (R03, E01, E06, E07, R04). One record differs in its outcome: in M01 the delete held the sixteenth connection for 685 ms only, and the neighbour's Bind, sent 0.5 s behind the line's start, was bound after 219 ms (the look behind it, a seventeenth client, was then refused with `daemon_busy`); in M01-2 to M01-5 the delete held it for 2,460 to 3,813 ms and the Bind was refused, as in both runs of the first pass. So 6 of 7 over both passes.

```
C01 | control: the daemon runs, nothing else on it
  $ host workspace show --workspace alpha
  exit 0, 12 ms | stdout: {memories 6, open} | stderr: [READ] | show: alpha=6o beta=4o -> alpha=6o beta=4o 
C02 | control
  $ host workspace archive --workspace alpha --operator op-1
  exit 0, 17 ms | stdout: {"state":"archived","at":"2026-12-31T02:14:46Z"} | stderr: [ARCHIVED] | show: alpha=6o beta=4o -> alpha=6a beta=4o 
C03 | control
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-c2.mem
  exit 0, 16 ms | stdout: {"records":6,"revisions":6,"retired":0,"kept_for_one_person":0,left_out: erased 0,"state":"written"} | stderr: [EXPORTED] | show: alpha=6a beta=4o -> alpha=6a beta=4o 
C04 | control
  $ host workspace restore --workspace alpha --operator op-1
  exit 0, 17 ms | stdout: {"state":"open"} | stderr: [OPEN-AGAIN] | show: alpha=6a beta=4o -> alpha=6o beta=4o 
C06 | control (the last write 12 s ago)
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 0, 2372 ms | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | show: alpha=6o beta=4o -> alpha=0o beta=4o 
  a seventeenth gateway's Bind: {"request_id":"bind-n17","refusal":"daemon_busy"}
K01 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace show --workspace alpha
  exit 1, 1011 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_busy; nothing was written; data root: $S/a
K02 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace archive --workspace alpha --operator op-1
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: archive refused with daemon_busy; nothing was written; data root: $S/a
K03 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace restore --workspace alpha --operator op-1
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: restore refused with daemon_busy; nothing was written; data root: $S/a
K04 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-k2.mem
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: export refused with daemon_busy; nothing was written; data root: $S/a
K05 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace erase-record --workspace alpha --key mem_0123456789abcdef0123456789abcdef --operator op-1
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: erase refused with daemon_busy; nothing was written; data root: $S/a
K06 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with daemon_busy; nothing was written; data root: $S/a
K07 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host gateway --seed '<the README.s put of one memory, name k07, into alpha>'
  exit 1, 1012 ms | stdout: (none) | stderr: eidnara-host gateway: seeding refused with daemon_unreachable; nothing was written
K08 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host status
  exit 0, 1011 ms | stdout: "command":"status","ok":true,"state":"running","reason":"healthy","remediation":null,checks: fences pass, publication pass,{"id":"readiness.transport","status":"warn","reason":"host_status_unobserved","remediation":"inspect_daemon_process"}] [versions],"data_root":"$S/a"} | stderr: (none)
K09 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host search status
  exit 1, 1011 ms | stdout: (none) | stderr: eidnara-host: search search.lifecycle.status: the daemon serves as many terminals as it can: close one
K14 | sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha
  $ host stop
  exit 1, 1162 ms | stdout: "command":"stop","ok":false,"state":"running","reason":"connections_full","remediation":"close_a_terminal",checks: fences pass, publication pass] [versions]} | stderr: (none)
  the sixteen bound gateways find, behind these lines:      16 {"results":4,"source":"complete" 
L01 | fifteen gateways of the neighbour beta are bound; one connection is free
  $ host workspace show --workspace alpha
  exit 0, 11 ms | stdout: {memories 6, open} | stderr: [READ] | show: alpha=6o beta=4o -> alpha=6o beta=4o 
L02 | fifteen gateways of the neighbour beta are bound; one connection is free
  $ host workspace archive --workspace alpha --operator op-1
  exit 0, 15 ms | stdout: {"state":"archived","at":"2026-12-31T02:15:15Z"} | stderr: [ARCHIVED] | show: alpha=6o beta=4o -> alpha=6a beta=4o 
L03 | fifteen gateways of the neighbour beta are bound; one connection is free
  $ host workspace restore --workspace alpha --operator op-1
  exit 0, 16 ms | stdout: {"state":"open"} | stderr: [OPEN-AGAIN] | show: alpha=6a beta=4o -> alpha=6o beta=4o 
M01 | 15 gateways of the neighbour beta are bound; alpha's 6 newest memories were written a moment before
  operator $ host workspace delete-memory --workspace alpha --operator op-1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [DELETE-PENDING] | exit 1, 685 ms
  the neighbour, 0.5 s behind the line's start: a sixteenth gateway of beta sends its Bind answer: {"request_id":"bind-n16","version":1,"handle":"b40dc9e8750ba...}rd   (219 ms) | a bound gateway of beta finds meanwhile: {"results":4,"source":"complete","reason":null} (5 ms)
  show: alpha=12o beta=4o -> alpha=?(eidnara-host workspace: show refused with daemon_busy; nothing was written; data root: /da) beta=?(eidnara-host workspace: show refused with daemon_busy; nothing was written; data root: /da) 
I-del-1 | the operator's Ctrl-C 1 s behind the line's start; alpha's memories were written a moment before, so the line waits
  $ hostint 1 workspace delete-memory --workspace alpha --operator op-1
  exit 124, 1007 ms | stdout: (none) | stderr: (none) | show: alpha=12o beta=4o -> alpha=0o beta=4o 
I-del-0.3 | the operator's Ctrl-C 0.3 s behind the line's start; alpha's memories were written a moment before, so the line waits
  $ hostint 0.3 workspace delete-memory --workspace alpha --operator op-1
  exit 124, 307 ms | stdout: (none) | stderr: (none) | show: alpha=6o beta=4o -> alpha=0o beta=4o 
I-del-0.05 | the operator's Ctrl-C 0.05 s behind the line's start; alpha's memories were written a moment before, so the line waits
  $ hostint 0.05 workspace delete-memory --workspace alpha --operator op-1
  exit 124, 57 ms | stdout: (none) | stderr: (none) | show: alpha=6o beta=4o -> alpha=0o beta=4o 
I-del-0.01 | the operator's Ctrl-C 0.01 s behind the line's start; alpha's memories were written a moment before, so the line waits
  $ hostint 0.01 workspace delete-memory --workspace alpha --operator op-1
  exit 124, 17 ms | stdout: (none) | stderr: (none) | show: alpha=6o beta=4o -> alpha=0o beta=4o 
I-again | the same line again, behind the four that were ended
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 880 ms | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [DELETE-PENDING] | show: alpha=0o beta=4o -> alpha=0o beta=4o 
I-erase-0.3 | the operator's Ctrl-C 0.3 s behind the line's start; the memory was written a moment before
  $ hostint 0.3 workspace erase-record --workspace alpha --key mem_41ef47d69c2a0245e741ab9f2343a5f4 --operator op-1
  exit 124, 308 ms | stdout: (none) | stderr: (none) | show: alpha=7o beta=4o -> alpha=6o beta=4o 
I-erase-again | the same line again
  $ host workspace erase-record --workspace alpha --key mem_41ef47d69c2a0245e741ab9f2343a5f4 --operator op-1
  exit 1, 1359 ms | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [ERASE-PENDING] | show: alpha=6o beta=4o -> alpha=6o beta=4o 
R03 | the daemon ends (SIGKILL) 0.3 s behind the line's start
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 303 ms | stdout: (none) | stderr: eidnara-host workspace: delete outcome unknown (eof: reason_withheld); the delete may have begun, so run the same command again; data root: $S/a
E01 | the daemon was ended with no stop (SIGKILL); its records stand under the data root
  $ host workspace show --workspace alpha
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_unreachable; nothing was written; data root: $S/a
E06 | the daemon was ended with no stop (SIGKILL); its records stand under the data root
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with daemon_unreachable; nothing was written; data root: $S/a
E07 | the daemon was ended with no stop (SIGKILL); its records stand under the data root
  $ host gateway --seed '<the README.s put of one memory, name e07, into alpha>'
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host gateway: seeding refused with daemon_unreachable; nothing was written
R04 | behind the start that followed: the same line again
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 0, 46 ms | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | show: alpha=0o beta=4o -> alpha=0o beta=4o 
M01-2 | 15 gateways of the neighbour beta are bound; alpha's 6 newest memories were written a moment before
  operator $ host workspace delete-memory --workspace alpha --operator op-1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [DELETE-PENDING] | exit 1, 2460 ms
  the neighbour, 0.5 s behind the line's start: a sixteenth gateway of beta sends its Bind answer: {"request_id":"bind-n16","refusal":"daemon_busy"}   (1032 ms) | a bound gateway of beta finds meanwhile: {"results":4,"source":"complete","reason":null} (108 ms)
  show: alpha=6o beta=4o -> alpha=0o beta=4o 
M01-3 | 15 gateways of the neighbour beta are bound; alpha's 6 newest memories were written a moment before
  operator $ host workspace delete-memory --workspace alpha --operator op-1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [DELETE-PENDING] | exit 1, 3804 ms
  the neighbour, 0.5 s behind the line's start: a sixteenth gateway of beta sends its Bind answer: {"request_id":"bind-n16","refusal":"daemon_busy"}   (1033 ms) | a bound gateway of beta finds meanwhile: {"results":4,"source":"complete","reason":null} (5 ms)
  show: alpha=6o beta=4o -> alpha=0o beta=4o 
M01-4 | 15 gateways of the neighbour beta are bound; alpha's 6 newest memories were written a moment before
  operator $ host workspace delete-memory --workspace alpha --operator op-1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [DELETE-PENDING] | exit 1, 3813 ms
  the neighbour, 0.5 s behind the line's start: a sixteenth gateway of beta sends its Bind answer: {"request_id":"bind-n16","refusal":"daemon_busy"}   (1032 ms) | a bound gateway of beta finds meanwhile: {"results":4,"source":"complete","reason":null} (5 ms)
  show: alpha=6o beta=4o -> alpha=0o beta=4o 
M01-5 | 15 gateways of the neighbour beta are bound; alpha's 6 newest memories were written a moment before
  operator $ host workspace delete-memory --workspace alpha --operator op-1 | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [DELETE-PENDING] | exit 1, 3699 ms
  the neighbour, 0.5 s behind the line's start: a sixteenth gateway of beta sends its Bind answer: {"request_id":"bind-n16","refusal":"daemon_busy"}   (1033 ms) | a bound gateway of beta finds meanwhile: {"results":4,"source":"complete","reason":null} (4 ms)
  show: alpha=6o beta=4o -> alpha=0o beta=4o 
```
