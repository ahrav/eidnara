OUTSIDE explore: the result table of seat h435, part 3 of 3: a data root each without the payload's copy (a clone of a template root: 2 MB of the device a workspace in place of 707 MB), and what an idle daemon does by what its root holds

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat, host and build as in parts 1 and 2 (`OUTSIDE-explore-result-table`, `OUTSIDE-explore-result-table-2`): x86_64, data roots on xfs on one NVMe device (`/dev/nvme0n1p1`, 300 GB, reflink on), default branch at `9946d526c0`, payload-manifest digest `b911c35f...`. Records under `outside/h435/runs/` on the branch `eid-outside/eid-1/outside-h435-fields`. MB and GB are 10^6 and 10^9 bytes.

**Table 11: the payload's copy, and a root without it.** The device's used bytes are `df --output=used -B1 /data/tsw` behind a `sync`.

| what was done | the device | time |
| --- | --- | --- |
| a fresh root, `eidnara-host start` (the launcher's own copy of the payload) | 709 MB more | 2.5 s |
| `cp -a` of that root (a clone on this file system) | 0 MB more | under 0.1 s |
| a fresh root with another root's `eidnara/lifecycle/generations/<id>` placed in it as hard links (`cp -al`), then `start` | the launcher made its own copy: the model file's link count was 1 again, the root 706.9 MB | 2.5 s |
| the same with the generation placed as a clone (`cp -a --reflink=always`) and nothing else of `eidnara/lifecycle` | 707 MB more: copied again | 2.5 s |
| a fresh root with another root's whole `eidnara/lifecycle` placed as a clone (the generation, `generation-checks/`, `current-profile.json`), then `start` | the clone 0 kB; the start 2,211 and 2,179 kB more (two roots) | 3,823 and 3,826 ms; a later start 347 ms |

`rig/ws.sh` does the last line: `ws.sh <base> template` makes one root that is started once and stopped, and `ws.sh <base> create` clones its `eidnara/lifecycle` into each new root before the first start. `rig/wscost.sh W` runs W workspaces that way, 150 records each as in Table 5:

| step | 16 workspaces: the device | 64 workspaces: the device |
| --- | --- | --- |
| the template made | 706.8 MB more | 706.8 MB more |
| the roots created and started | 35.0 MB more (2.2 MB a root) | 49.5 MB more (0.8 MB a root) |
| 150 records a workspace, settled | 238.8 MB more | 949.1 MB more |
| all of it | 981 MB, against 11.5 GB with the launcher's copies (Table 5) | 1.71 GB, against 45.9 GB |
| a create (root, clone, first start) | 3.82 to 3.85 s | 3.81 to 3.85 s |
| `ws.sh delete` | 0.27 s | 0.26 to 0.27 s |
| the daemons' resident memory, of it anonymous | 2.29 GB, 1.73 GB | 9.12 GB, 6.84 GB |
| workspace 0's Find, v1 and v2 as `pat`, three askings | 0.75 to 0.80 and 0.78 ms | 0.74 to 0.75 and 0.78 to 0.83 ms |

So on a file system with clones the disk a workspace costs falls from 707 MB to about 2 MB with the build as it is, for 1.3 s more at the first start: the launcher reads the cloned generation whole before it trusts it, since its record of a full check is keyed by the generation directory's device and inode (D109 of `docs/DECISIONS.md`), and a later start takes 0.35 s as elsewhere. The memory of a daemon each stays.

**Table 12: an idle daemon, by what its root holds** (`rig/idle.sh <layout> i1 10000`: behind each step the root's files stand still, then the daemon's clock ticks, user and system at 100 a second, are read for each thread, 30 s pass with no request, and they are read again; one run a layout. Every tick was a thread named `tokio-rt-worker`.)

| the root holds | shared: the one daemon | each: B's daemon | each: A's daemon |
| --- | --- | --- | --- |
| B alone (201 memories) | 0 ticks | 2 | 0 (A's root holds nothing) |
| and A's 10,000 records | 58 | 0 | 57 |
| A archived | 58 | 2 | 26 |
| A deleted (shared: `delete-memory` until `done`; each: the root removed), two looks | 4, 5 | 3, 2 | no daemon |

In the cost runs (Table 5) the shared daemon used 3, 8, 25 and 95 ticks in 30 idle seconds at 1, 4, 16 and 64 workspaces of 150 records (second round: 3, 9, 25, 99), and a daemon of its own root 3. `rig/idlewhat.sh w1 10000` looked once at what the idle daemon over 10,000 records does in 30 s: 75 ticks, 12.0 MB read in 2,940 read calls and 202 kB written in 120 calls by `/proc/<pid>/io`, and 176 system calls in 10 s under `strace -c -f` (futex, epoll_wait, openat, fstat): the time is spent outside system calls. So an idle daemon works by the records that its root holds, about 2 percent of one core at 10,000 records, an archive leaves that work in the shared root, and a delete ends it. I did not look for the loop that does it.
