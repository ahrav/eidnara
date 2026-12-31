OUTSIDE use: the states table, part 2 of 6 (memory switched off, the operator's Ctrl-C, two operators at once)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h389 (use, ergonomics), x86_64, for the source's statement O2.6, build of the default branch at 74b2e19ffc. Part 1 (`OUTSIDE-use-states-table-1.md`) has how to read a record, the key of the lines in square brackets and the classes.

### Memory is switched off in the daemon's user file (O; class `for`, 6 of 6)

The README: "The operator's `workspace` commands still reach it." The contract: a delete "works even where memory is turned off". Both held. A gateway of `beta` bound under the switch found `{"results":0,"source":"complete"}`.

```
O01 | memory is switched off in the daemon's user file ({ "memory": { "enabled": false } })
  $ host workspace show --workspace alpha
  exit 0, 12 ms | stdout: {memories 7, open} | stderr: [READ] | show: alpha=7o beta=4o -> alpha=7o beta=4o 
O02 | memory is switched off in the daemon's user file ({ "memory": { "enabled": false } })
  $ host workspace archive --workspace alpha --operator op-1
  exit 0, 15 ms | stdout: {"state":"archived","at":"2026-12-31T01:59:59Z"} | stderr: [ARCHIVED] | show: alpha=7o beta=4o -> alpha=7a beta=4o 
O03 | memory is switched off in the daemon's user file ({ "memory": { "enabled": false } })
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-o.mem
  exit 0, 16 ms | stdout: {"records":7,"revisions":7,"retired":0,"kept_for_one_person":0,left_out: erased 84,"state":"written"} | stderr: [EXPORTED] | show: alpha=7a beta=4o -> alpha=7a beta=4o 
O04 | memory is switched off in the daemon's user file ({ "memory": { "enabled": false } })
  $ host workspace restore --workspace alpha --operator op-1
  exit 0, 15 ms | stdout: {"state":"open"} | stderr: [OPEN-AGAIN] | show: alpha=7a beta=4o -> alpha=7o beta=4o 
O05 | memory is switched off in the daemon's user file ({ "memory": { "enabled": false } })
  $ host workspace erase-record --workspace alpha --key mem_6df4b9201766dcef2a26b3c955575e65 --operator op-1
  exit 1, 1762 ms | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [ERASE-PENDING] | show: alpha=7o beta=4o -> alpha=6o beta=4o 
O06 | memory is switched off in the daemon's user file ({ "memory": { "enabled": false } })
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 0, 2967 ms | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | show: alpha=6o beta=4o -> alpha=0o beta=4o 
```

### The operator's Ctrl-C (I; class `B` for the five deletes and the erase)

In I-del-1 to I-del-0.01 the exit status 124 is that of `timeout`, which sent the signal; I-del-status hands on the line's own: 130. I-arch-0.005 came ahead of the request (nothing written), I-arch-0.012 behind the answer (class `for`).

```
I-del-1 | the operator's Ctrl-C 1 s behind the line's start; alpha's memories were written a moment before, so the line waits
  $ hostint 1 workspace delete-memory --workspace alpha --operator op-1
  exit 124, 1008 ms | stdout: (none) | stderr: (none) | show: alpha=12o beta=4o -> alpha=0o beta=4o 
I-del-0.3 | the operator's Ctrl-C 0.3 s behind the line's start; alpha's memories were written a moment before, so the line waits
  $ hostint 0.3 workspace delete-memory --workspace alpha --operator op-1
  exit 124, 307 ms | stdout: (none) | stderr: (none) | show: alpha=6o beta=4o -> alpha=0o beta=4o 
I-del-0.05 | the operator's Ctrl-C 0.05 s behind the line's start; alpha's memories were written a moment before, so the line waits
  $ hostint 0.05 workspace delete-memory --workspace alpha --operator op-1
  exit 124, 58 ms | stdout: (none) | stderr: (none) | show: alpha=6o beta=4o -> alpha=0o beta=4o 
I-del-0.01 | the operator's Ctrl-C 0.01 s behind the line's start; alpha's memories were written a moment before, so the line waits
  $ hostint 0.01 workspace delete-memory --workspace alpha --operator op-1
  exit 124, 17 ms | stdout: (none) | stderr: (none) | show: alpha=6o beta=4o -> alpha=0o beta=4o 
I-again | the same line again, behind the four that were ended
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 2061 ms | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [DELETE-PENDING] | show: alpha=0o beta=4o -> alpha=0o beta=4o 
I-erase-0.3 | the operator's Ctrl-C 0.3 s behind the line's start; the memory was written a moment before
  $ hostint 0.3 workspace erase-record --workspace alpha --key mem_5f2d07009873cab1ff945cfc2c4e1d28 --operator op-1
  exit 124, 307 ms | stdout: (none) | stderr: (none) | show: alpha=7o beta=4o -> alpha=6o beta=4o 
I-erase-again | the same line again
  $ host workspace erase-record --workspace alpha --key mem_5f2d07009873cab1ff945cfc2c4e1d28 --operator op-1
  exit 1, 3944 ms | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [ERASE-PENDING] | show: alpha=6o beta=4o -> alpha=6o beta=4o 
I-arch-0.005 | the operator's Ctrl-C 0.005 s behind the line's start
  $ hostint 0.005 workspace archive --workspace alpha --operator op-1
  exit 124, 11 ms | stdout: (none) | stderr: (none) | show: alpha=6o beta=4o -> alpha=6o beta=4o 
I-arch-0.012 | the operator's Ctrl-C 0.012 s behind the line's start
  $ hostint 0.012 workspace archive --workspace alpha --operator op-1
  exit 0, 18 ms | stdout: {"state":"archived","at":"2026-12-31T02:01:21Z"} | stderr: [ARCHIVED] | show: alpha=6o beta=4o -> alpha=6a beta=4o 
I-del-status | the operator's Ctrl-C (SIGINT to the line's process) 0.3 s behind its start
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 130 (128+2 is an end by SIGINT) | stdout: (none) | stderr: (none) | show: alpha=9o beta=4o -> alpha=0o beta=4o 
```

### Two operators at once (P: one workspace; Q: two workspaces; class `for`, 7 of 7)

P1 and P3: each line was true when it was printed, and the order that came last stands; `show` names its operator. Q1: beside the neighbour's delete of 1,980 memories (12.3 s), 45 looks at `alpha` took 12 to 13 ms each and the Finds of a bound gateway of `beta` answered `complete` in 4 ms (`probe-bigdelete.log`), and the delete of `alpha` answered `done` in 3.3 s. With a neighbour that wrote 1,980 memories without pause (about 70 a second), a delete of `alpha` answered `done` at its first run in 1.7 s and in 7 of 7 runs behind it (`deletes.log`, X1).

```
P1 | two operators at once on one workspace (alpha, open)
  operator 1 $ host workspace archive --workspace alpha --operator op-1 | stdout: {"state":"archived","at":"2026-12-31T02:01:47Z"} | stderr: [ARCHIVED] | exit 0, 15 ms
  operator 2 $ host workspace restore --workspace alpha --operator op-2 | stdout: {"state":"open"} | stderr: [OPEN-AGAIN] | exit 0, 20 ms
  show: alpha=6o beta=4o -> alpha=6o beta=4o 
P2 | two operators at once on one workspace (alpha)
  operator 1 $ host workspace archive --workspace alpha --operator op-1 | stdout: {"state":"archived","at":"2026-12-31T02:01:47Z"} | stderr: [ARCHIVED] | exit 0, 15 ms
  operator 2 $ host workspace archive --workspace alpha --operator op-2 | stdout: {"state":"archived","at":"2026-12-31T02:01:47Z"} | stderr: [ARCHIVED] | exit 0, 17 ms
  show: alpha=6o beta=4o -> alpha=6a beta=4o 
P3 | two operators at once on one workspace (alpha, archived by P2)
  operator 1 $ host workspace restore --workspace alpha --operator op-1 | stdout: {"state":"open"} | stderr: [OPEN-AGAIN] | exit 0, 15 ms
  operator 2 $ host workspace archive --workspace alpha --operator op-2 | stdout: {"state":"archived","at":"2026-12-31T02:01:47Z"} | stderr: [ARCHIVED] | exit 0, 15 ms
  show: alpha=6a beta=4o -> alpha=6a beta=4o 
P4 | two operators delete one workspace (alpha, 6 memories, the last write 10 s ago)
  operator 1 $ host workspace delete-memory --workspace alpha --operator op-1 | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | exit 0, 4689 ms
  operator 2 $ host workspace delete-memory --workspace alpha --operator op-2 | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | exit 0, 4685 ms
  show: alpha=6o beta=4o -> alpha=0o beta=4o 
P5 | one operator's delete twice at once (alpha, 6 memories)
  operator 1 $ host workspace delete-memory --workspace alpha --operator op-1 | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | exit 0, 4789 ms
  operator 2 $ host workspace delete-memory --workspace alpha --operator op-1 | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | exit 0, 4784 ms
  show: alpha=6o beta=4o -> alpha=0o beta=4o 
P6 | alpha archived; one operator exports while another deletes
  operator 1 $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-p6.mem | stdout: {"records":6,"revisions":6,"retired":0,"kept_for_one_person":0,left_out: erased 134,"state":"written"} | stderr: [EXPORTED] | exit 0, 16 ms
  operator 2 $ host workspace delete-memory --workspace alpha --operator op-2 | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | exit 0, 4766 ms
  show: alpha=6a beta=4o -> alpha=0a beta=4o 
Q1 | two operators, two workspaces: the neighbour gamma (1,980 memories) is deleted; half a second later alpha (6 memories, last write over 10 s ago)
  operator 1 $ host workspace delete-memory --workspace gamma --operator op-2 | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | exit 0, 12286 ms
  operator 2 $ host workspace delete-memory --workspace alpha --operator op-1 | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | exit 0, 3312 ms
  show: alpha=6o beta=4o gamma=1980o -> alpha=0o beta=4o gamma=0o 
```
