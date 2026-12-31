OUTSIDE explore: result table, part 2 of 3: what a daemon's 132 MB are, the census of shared places, the build's copy, the sentences checked, the limits

## What I need

Nothing. This is the second part of three of the result table of an outside seat's bet, filed ahead of its result note.

## What I have

Seat outside-h385-system (explore, system; O2.7); host, builds and scripts as part 1 (`OUTSIDE-explore-result-table`) gives them.

### Table 3. What the memory of one organization's daemon is made of (tip, 30 s behind the reads, mean of 32 daemons: 132.0 MB of PSS)

| part | MB | how I know | does an organization more pay it again |
| --- | --- | --- | --- |
| huge pages that the allocator's advice faults in the daemon's arena, over what the same heap takes in small pages | 57.8 (101.2 anonymous on the tip against 43.4 with the kernel's flag set) | `orgs.sh tip 32` against `orgs.sh proto 32`; `AnonHugePages` 45.8 against 0.0 | yes; gone with one predicate (`OUTSIDE-explore-daemon-huge-pages`) |
| the program's own pages, read from the root's copy of the launcher | 30.8 file-backed, of it about 30 `Private_Clean` | `smaps_rollup`; the daemon runs `<root>/eidnara/lifecycle/generations/<digest>/payload/bin/eidnara-host` (`/proc/<pid>/exe`) | yes: each root's copy is a file of its own, so two daemons share none of these pages; N gateways started from one installed file share theirs (a gateway's PSS falls from 13.2 MB at N = 1 to 2.8 MB at N = 64) |
| the secret scanner's embedded rules once built | 22.9 | a counting allocator around `secret_scanner::Scanner::new` (`outside/h385/h385_scanner_heap.rs`): `live_bytes=22911476 peak_bytes=25954020`, `built in 118 ms`, five runs, 118 to 123 ms; the rules' patterns stand in a dump of an idle daemon's arena | yes |
| the rest of the heap | about 20 | an idle prototype daemon's arena held 9,447 pages of 4 KiB that are not zero (36.9 MB) of 44.5 MB resident | yes |

### Table 4. The system-call census: what two organizations' processes name outside their own directories

`outside/h385/census.sh tip <dir>`, then `census-report.sh <dir>`: for each of two organizations with equal names, `strace -f -e trace=%file,%network,%ipc,memfd_create,mq_open,inotify_add_watch,fanotify_mark,io_uring_setup,flock` around the host command's `start` (followed into the daemon until its end), one seeding statement, a gateway with a Bind, a Find and a Read, a gateway with a mapped Bind, `status` and `stop`; 3,141 traced lines for the first organization. Both organizations' runs printed `start running`, the same `object_id`, `answers 3`, a handle for the mapped Bind and `stop stopped`.

| use | places named by both organizations | which |
| --- | --- | --- |
| written, created, removed, renamed | 0 | |
| bound or connected (sockets) | 0 | the daemon's one socket is `<root>/eidnara/run/setup.sock`, inside its root |
| shared memory by name | 0 | 24 calls of `memfd_create("shm-transport")`, which names no file; nothing under `/dev/shm`, `/tmp`, `/var/tmp` or `/run` |
| executed | 3 | `/usr/bin/env` (the seat's own `env -i`), the payload's `payload/bin/eidnara-host`, `/proc/self/fd/3` (the launcher's run of the staged build) |
| read or looked up | 77 | the payload's two files; the shared project's root, its `.git` and its `.eidnara/eidnara.jsonc` and `eidnara.json` (absent); `/proc/eidnara-workspace` and below it the unmapped workspace's root `./c15383eb…` with `.git`, `.eidnara/eidnara.json` and `eidnara.jsonc` under it (absent); the directories on the way to the root (`/`, `/data`, `/data/tsw`, …); `/proc/self/{cmdline,environ,exe,fd,maps,status,cgroup}`, `/proc/sys/kernel/osrelease`, `/proc/sys/kernel/random/boot_id`, `/proc/sys/vm/overcommit_memory`; `/sys/fs/cgroup/…/cpu.max`, `/sys/devices/system/node/node1`, `/sys/kernel/mm/transparent_hugepage/enabled`; `/dev/urandom`; the C library, `libm`, `libgcc_s`, the loader's cache and the locale files |

Inside an organization's own directory and outside its data root the processes named two things: the user's file `<XDG_CONFIG_HOME>/eidnara/eidnara.jsonc` and `eidnara.json` (looked up 39 and 32 times, absent here) and the home directory (two lookups, by the mapped Bind). So with a data root, an `XDG_CONFIG_HOME` and a `HOME` each, the one thing that two organizations' daemons both read and that either organization's user can change is a project's own file, where both map one project path; the contract says so ("a project's own file turns that project's memory off there too"). My bet expected a place that both open for writing; there is none.

### Table 5. The build's copy under every root, and a clone in its place

| payload | arrangement | a root's bytes right behind its first start (`du -sb`) | the file system's used bytes for N roots (`df`, behind a `sync`) | first start, ms | second start, ms |
| --- | --- | --- | --- | --- | --- |
| the launcher alone (59,651,216 bytes) | tip: `start` copies the build | 61,428,329 | +494,702,592 for 8 (61.8 MB a root) | 432 to 435 | 314 to 317 |
| the launcher alone | prototype: `start` clones it (`FICLONE`) | 61,437,044 | +17,465,344 for 8 (2.2 MB a root) | 617 to 628 | not run |
| the installed product's payload (685.8 MB: the embedding model 596,392,315 bytes, ONNX Runtime 22,065,056, the launcher, the tokenizer, the addon), built by `bun run inputs:fetch` and `scripts/build-host-payload.ts --release` | tip: copies | 685,767,411 | +682,680,320 for 1 | 2,428 to 2,500 with the payload's pages in memory; 4,221 the first time, with the payload read from the volume | 320 |
| the installed product's payload | prototype: clones | 685,776,121 | +8,781,824 for 4 (2.2 MB a root) | 4,551 to 5,015 | 320 |

Read with care: the `df` figures of runs that stood beside a compile of mine are left out (they counted the compile's files); the four rows above are of quiet minutes. The clone takes 96 % (the launcher alone) and 99.7 % (the installed product's payload) of what the rule costs each organization on disk, and it makes the first start slower on this host: the staged file shares no page of the system's cache with its source, so the launcher's reads of it come from the volume. `strace -f -T` of one first start counted 2,288 reads, 299 MB, on descriptors of files named `eidnara-host` in both builds (the launcher reads the 59.65 MB of the build five times over), 0.039 s inside `read` on the tip against 0.250 s with the clone. A hint to read ahead (`posix_fadvise`, tried and taken out again) changed nothing (619 ms). The prototype is the commit 6d75272feebac8f8de52db7a6cd50356838f2c0a, 20 lines added and 9 taken out in `copy_source_into` (`crates/host-runtime/src/generation.rs`); I leave it on the branch as a measured trade and no recommendation: it serves a host with many organizations and a slow or small volume, and it costs a first start.

### The sentences I held the runs against

No sentence of the documents was contradicted by a run. Held and met:

- README, the isolation paragraph: "What keeps two organizations apart is a data root each, served by a daemon that runs as a user of that organization alone" and "a project that both work on is then two memories, one under each root": met at N = 2 to 64 (table 1), with one user for all daemons.
- README: "Within one data root ... two hosts that bind one workspace id and map no project, or that map one project, which is the path of its root, reach one memory ... So the names that two organizations choose must differ there": met (the second put refused with `operation_key_reused`; 1 result for the other's mark); with ids that differ (`org<i>-ws`) the workspaces of one root were apart in all 2,048 Finds and 2,048 Reads at N = 32.
- Contract, Keys and revisions: "Within one store, no two records share a key": met, and across stores equal names gave equal pairs (part 1).
- Contract, Deployment: "one daemon serves a data root" and "That daemon holds none of the memory stored under another data root": met.
- Contract, What the default branch's build serves: "Sixteen connections for the daemon's clients ... binds at most fifteen gateways at a time": fifteen gateways were bound at once on one daemon in the runs of one root (N = 16 and 32); a sixteenth I did not try.
- README, the pinned build: "`XDG_DATA_HOME` names it as an absolute path of at most 84 bytes": my roots held 42 to 56 bytes.

What the documents do not say and a host that follows the rule meets: the README names what the installed product's payload weighs once ("about 600 MB", in the build steps) and no sentence says that every data root holds a copy of it, so that a host of N organizations holds N copies (683 MB each, measured) and N daemons of 132 MB each before a record is written.

### What the runs leave open

- Every daemon ran as one user, on one machine and one file system. The rule's own words ("a user of that organization alone") I could not run; the census shows what two such users' processes would name, and none of it is written.
- The roads: the gateway's lines and the seeding mode. No plugin of Pi or OpenCode, no capture, no model, no search projection (`search lifecycle admission closed: runtime-manifest.json is absent` in each daemon's log), so the embedding model was never loaded and its memory is not in any figure.
- The tip's `write`, `reach` and `end` were not sent; the bet's "write ids" stand untested, since the tip serves no `write`.
- Memory is of daemons that held three records, or 2,000 in the comparison of the two builds; times are of this host (same build against itself: 4 to 11 % between six runs with one caller at a time and 37 % between nine with eight callers at once, in the request `OUTSIDE-explore-daemon-huge-pages` and its part `-3`).
- N up to 64 with a root each and up to 32 in one root on the tip; N = 2 and 8 alone on the pinned build.
- The isolation target of the repository ran with both prototypes in the tree, not at the bare tip: `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --success-output final`, `34 tests run: 34 passed` on the fixture daemon (4.7 s) and with `PORTABLE_ISOLATION_DAEMON=build` (25.8 s), each with `isolation-counts unauthorized_disclosure=0 prohibited_retention=0 duplicate_effect=0 none=0`.

### Further avenues, one line each

- The secret scanner's rules are built at every daemon's start: 118 ms of a 433 ms start and 22.9 MB held (table 3); building a rule's automaton at its first use would take both from an idle organization's daemon (`crates/secret-scanner/src/rules.rs`, `RuleSet::from_embedded`).
- A first start reads the build five times (299 MB of reads for a 59.65 MB launcher; 2.4 s for the installed product's 685.8 MB payload with its pages in memory): one pass that the later checks trust would shorten every organization's first start (`crates/host-runtime/src/generation.rs`, `stage_into_temp` and `validate`).
- Writes slow with the store: 2,000 records took 12.5 s at eight statements at a time, and of 20,000 the first 13,070 took 6.5 minutes, 52 of them answered `seeding outcome unknown (unavailable: store_busy)`, the first at statement 8,804; the `context` directory then held 375 MB (h156 measured the curves; this is one more point).
