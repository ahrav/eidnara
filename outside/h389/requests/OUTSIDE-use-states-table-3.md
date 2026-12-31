OUTSIDE use: the states table, part 3 of 6 (no daemon, a daemon ended or halted, a restart under the line, a root handed on from an earlier build)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h389 (use, ergonomics), x86_64, for the source's statement O2.6, build of the default branch at 74b2e19ffc. Part 1 (`OUTSIDE-use-states-table-1.md`) has how to read a record, the key of the lines in square brackets and the classes.

### No daemon: ended with no stop (E), stopped (D), never started (N)

Class `w` for the 14 `workspace` lines: one word, no step, and the cause dropped (finding "a refused line says one word for six states"). E09: behind a start the line runs again.

```
E01 | the daemon was ended with no stop (SIGKILL); its records stand under the data root
  $ host workspace show --workspace alpha
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_unreachable; nothing was written; data root: $S/a
E02 | the daemon was ended with no stop (SIGKILL); its records stand under the data root
  $ host workspace archive --workspace alpha --operator op-1
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: archive refused with daemon_unreachable; nothing was written; data root: $S/a
E03 | the daemon was ended with no stop (SIGKILL); its records stand under the data root
  $ host workspace restore --workspace alpha --operator op-1
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: restore refused with daemon_unreachable; nothing was written; data root: $S/a
E04 | the daemon was ended with no stop (SIGKILL); its records stand under the data root
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-e.mem
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: export refused with daemon_unreachable; nothing was written; data root: $S/a
E05 | the daemon was ended with no stop (SIGKILL); its records stand under the data root
  $ host workspace erase-record --workspace alpha --key mem_669bdfb8e8ab6644e961d53fbaa88b14 --operator op-1
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: erase refused with daemon_unreachable; nothing was written; data root: $S/a
E06 | the daemon was ended with no stop (SIGKILL); its records stand under the data root
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with daemon_unreachable; nothing was written; data root: $S/a
E07 | the daemon was ended with no stop (SIGKILL); its records stand under the data root
  $ host gateway --seed '<the README.s put of one memory, name e07, into alpha>'
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host gateway: seeding refused with daemon_unreachable; nothing was written
E08 | the daemon was ended with no stop (SIGKILL); its records stand under the data root
  $ host search status
  exit 1, 8 ms | stdout: (none) | stderr: eidnara-host: search search.lifecycle.status: the daemon is not running or refused authentication
E09 | right behind the start that followed the kill
  $ host workspace show --workspace alpha
  exit 0, 12 ms | stdout: {memories 6, open} | stderr: [READ] | show: alpha=6o beta=4o -> alpha=6o beta=4o 
D01 | the daemon was stopped with host stop
  $ host workspace show --workspace alpha
  exit 1, 10 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_unreachable; nothing was written; data root: $S/a
D02 | the daemon was stopped with host stop
  $ host workspace archive --workspace alpha --operator op-1
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: archive refused with daemon_unreachable; nothing was written; data root: $S/a
D03 | the daemon was stopped with host stop
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with daemon_unreachable; nothing was written; data root: $S/a
D04 | the daemon was stopped with host stop
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-d.mem
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: export refused with daemon_unreachable; nothing was written; data root: $S/a
D05 | the daemon was stopped with host stop
  $ host gateway --seed '<the README.s put of one memory, name d05, into alpha>'
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host gateway: seeding rejected (seeding_publication_foreign); nothing was written
  eidnara-host gateway: no daemon runs: this data root holds no $S/a/eidnara/run/connection.json
D06 | the daemon was stopped with host stop
  $ host status
  exit 1, 8 ms | stdout: "command":"status","ok":false,"state":"stopped","reason":"not_running","remediation":"run_daemon_start",checks: fences pass, publication skip] [versions],"data_root":"$S/a"} | stderr: (none)
N01 | a data root under which no daemon was ever started (root b, empty)
  $ host workspace show --workspace alpha
  exit 1, 8 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_unreachable; nothing was written; data root: $S/b
N02 | a data root under which no daemon was ever started (root b, empty)
  $ host workspace archive --workspace alpha --operator op-1
  exit 1, 8 ms | stdout: (none) | stderr: eidnara-host workspace: archive refused with daemon_unreachable; nothing was written; data root: $S/b
N03 | a data root under which no daemon was ever started (root b, empty)
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with daemon_unreachable; nothing was written; data root: $S/b
N04 | a data root under which no daemon was ever started (root b, empty)
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-n.mem
  exit 1, 9 ms | stdout: (none) | stderr: eidnara-host workspace: export refused with daemon_unreachable; nothing was written; data root: $S/b
```

### A daemon that is halted (Z), that halts or ends under the line (U, R)

Z01 to Z04: class `w` (the same word after 2 s). Z05: the `status` line that K08 printed for a full daemon. U01, U02 and R01 to R04: class `for`: where the daemon cut the line short, the line says that the delete may have begun and to run it again.

```
Z01 | the daemon's process is stopped by a signal (SIGSTOP) and answers nothing
  $ host workspace show --workspace alpha
  exit 1, 2011 ms | stdout: (none) | stderr: eidnara-host workspace: show refused with daemon_unreachable; nothing was written; data root: $S/a
Z02 | the daemon's process is stopped by a signal (SIGSTOP) and answers nothing
  $ host workspace archive --workspace alpha --operator op-1
  exit 1, 2011 ms | stdout: (none) | stderr: eidnara-host workspace: archive refused with daemon_unreachable; nothing was written; data root: $S/a
Z03 | the daemon's process is stopped by a signal (SIGSTOP) and answers nothing
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 2012 ms | stdout: (none) | stderr: eidnara-host workspace: delete refused with daemon_unreachable; nothing was written; data root: $S/a
Z04 | the daemon's process is stopped by a signal (SIGSTOP) and answers nothing
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-z.mem
  exit 1, 2011 ms | stdout: (none) | stderr: eidnara-host workspace: export refused with daemon_unreachable; nothing was written; data root: $S/a
Z05 | the daemon's process is stopped by a signal (SIGSTOP) and answers nothing
  $ host status
  exit 0, 2012 ms | stdout: "command":"status","ok":true,"state":"running","reason":"healthy","remediation":null,checks: fences pass, publication pass,{"id":"readiness.transport","status":"warn","reason":"host_status_unobserved","remediation":"inspect_daemon_process"}] [versions],"data_root":"$S/a"} | stderr: (none)
Z06 | behind kill -CONT
  $ host workspace show --workspace alpha
  exit 0, 12 ms | stdout: {memories 6, open} | stderr: [READ] | show: alpha=6o beta=4o -> alpha=6o beta=4o 
U01 | the daemon's process is stopped by a signal 0.3 s behind the line's start (the line waits for the daemon's work behind the commit)
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 30014 ms | stdout: (none) | stderr: eidnara-host workspace: delete outcome unknown (deadline_expired: reason_withheld); the delete may have begun, so run the same command again; data root: $S/a
U02 | behind kill -CONT: the same line again
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 90 ms | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [DELETE-PENDING] | show: alpha=0o beta=4o -> alpha=0o beta=4o 
R01 | another operator restarts the daemon (host restart) 0.3 s behind the line's start
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 781 ms | stdout: {"cause":"claim_artifacts","joined":[],"state":"pending"} | stderr: [DELETE-PENDING]
R02 | behind that restart: the same line again
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 0, 43 ms | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | show: alpha=0o beta=4o -> alpha=0o beta=4o 
R03 | the daemon ends (SIGKILL) 0.3 s behind the line's start
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 1, 303 ms | stdout: (none) | stderr: eidnara-host workspace: delete outcome unknown (eof: reason_withheld); the delete may have begun, so run the same command again; data root: $S/a
R04 | behind the start that followed: the same line again
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 0, 77 ms | stdout: {"joined":[],"state":"done"} | stderr: [DELETED] | show: alpha=0o beta=4o -> alpha=0o beta=4o 
```

### A data root that release 1's pinned build wrote, handed to the default branch's daemon as the README says (B; class `for`, 6 of 6; added behind the first filing)

The other side of the records V01 to V08 (part 4): behind `host stop` of the earlier build and a `start` of this build with its `--payload-dir` under the same root, the lines of `alpha` read and took what the earlier build had stored.

```
B01 | a data root that release 1's pinned build wrote (alpha: 3 memories), now under the default branch's daemon
  $ host workspace show --workspace alpha
  exit 0, 14 ms | stdout: {memories 3, open} | stderr: [READ] (root $S/c)
B02 | a data root that release 1's pinned build wrote (alpha: 3 memories), now under the default branch's daemon
  $ host status
  exit 0, 12 ms | stdout: "command":"status","ok":true,"state":"running","reason":"healthy","remediation":null,checks: fences pass, publication pass] [versions],"data_root":"$S/c"} | stderr: (none)
B03 | a data root that release 1's pinned build wrote (alpha: 3 memories), now under the default branch's daemon
  $ host workspace archive --workspace alpha --operator op-1
  exit 0, 19 ms | stdout: {"state":"archived","at":"2026-12-31T02:58:54Z"} | stderr: [ARCHIVED] (root $S/c)
B04 | a data root that release 1's pinned build wrote (alpha: 3 memories), now under the default branch's daemon
  $ host workspace export --workspace alpha --operator op-1 --to $X/alpha-b.mem
  exit 0, 17 ms | stdout: {"records":3,"revisions":3,"retired":0,"kept_for_one_person":0,left_out: erased 0,"state":"written"} | stderr: [EXPORTED] (root $S/c)
B05 | a data root that release 1's pinned build wrote (alpha: 3 memories), now under the default branch's daemon
  $ host workspace delete-memory --workspace alpha --operator op-1
  exit 0, 4041 ms | stdout: {"joined":[],"state":"done"} | stderr: [DELETED]
B06 | a data root that release 1's pinned build wrote (alpha: 3 memories), now under the default branch's daemon
  $ host workspace show --workspace alpha
  exit 0, 13 ms | stdout: {"memories":0,"kept_for_one_person":0,"state":"archived","operator":"op-1","at":"2026-12-31T02:58:54Z"} | stderr: [READ] (root $S/c)
```
