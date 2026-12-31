OUTSIDE explore: an organization's daemon keeps the huge pages that #1672 took from the gateway: 132 MB against 74 MB a daemon, one predicate

## What I need

Nothing. This is an outside seat's finding for the lead. (Second form, 01:55 UTC on 31 December: the comparison of the two builds in time now holds six runs a build in place of three, and its heading is worded by them. The parts `-2` and `-3` stand beside it.)

## What I have

Seat outside-h385-system (explore, system; O2.7), host x86_64 (`uname -m`), 96 cores, kernel 6.12.120-145.220.amzn2023, `/sys/kernel/mm/transparent_hugepage/enabled` reads `always [madvise] never`. Build: default branch at f33db02f65648f12846cb86cc0eedf018649dc23, `cargo +1.98 build --release --locked -p daemon --bin eidnara-host`, stripped, staged as a production-mode payload of that one file (the way `scripts/build-contract-release.ts` stages the contract build, less the zig cross build), started by the README's `eidnara-host start --payload-dir <dir> --payload-manifest-digest <digest>` under `env -i` with a data root, an `XDG_CONFIG_HOME` and a `HOME` of its own for each daemon.

**Why it stands under O2.7.** The contract's Deployment and the README give one arrangement that keeps two organizations apart: "a data root each, served by a daemon that runs as a user of that organization alone". So what one idle daemon holds is what the rule costs each organization. I ran N organizations with byte-equal names, a root, a daemon and a bound gateway each (the request `OUTSIDE-explore-result-table` and its parts 2 and 3 hold every run).

**What I saw.** A daemon of the tip that has served three small records holds 132 MB (PSS), and most of its anonymous memory is huge pages that the allocator's advice faults. mimalloc reserves one arena of 1 GiB and advises transparent huge pages for it; the daemon's few allocations are spread over it, and each first touch takes a whole 2 MiB page. Word for word, 2 s behind a start with no request sent:

```
== tip daemon
THP_enabled:	1
Rss: 179488 kB;Pss: 177140 kB;Pss_Anon: 148960 kB;Pss_File: 28180 kB;AnonHugePages: 143360 kB;
the arena: 3fd57c00000-3fd97c00000 rw-p Size: 1048576 kB Rss: 143360 kB AnonHugePages: 143360 kB
== prototype daemon (the flag set by the daemon's own process)
THP_enabled:	0
Rss: 85044 kB;Pss: 82728 kB;Pss_Anon: 54880 kB;Pss_File: 27848 kB;AnonHugePages: 0 kB;
the arena: 3aec8400000-3af08400000 rw-p Size: 1048576 kB Rss: 49348 kB AnonHugePages: 0 kB
```

Ticket #1672 (commit dbdc2aec6f, "Set the huge-page flag ahead of main for a serving gateway") saw the same thing in the gateway and set the kernel's flag `PR_SET_THP_DISABLE` ahead of `main` for a serving gateway alone (`gateway_pages::names_serving_gateway`, `crates/daemon/src/bin/eidnara-host.rs`). The daemon's own process, `eidnara-host serve`, was left with the advice. A host cannot switch it off either: the launcher hands the daemon `XDG_CONFIG_HOME`, `HOME` and `TZ` alone (`CONFIG_ENV_NAMES`, `crates/daemon/src/bin/eidnara_host/spawn.rs`), so `MIMALLOC_ALLOW_THP=0` in the host's environment never reaches it (`/proc/<daemon>/environ` of my daemons held `XDG_CONFIG_HOME` and `HOME` and nothing else).

**The measured comparison in memory** (`outside/h385/orgs.sh <build> <N> <dir>` on my branch; each organization: start, three seeding statements, a gateway bound to the unmapped workspace and one to the mapped project, N Finds and N Reads of each kind; "rest" is 2 s behind the seeds with no gateway, "work" is 30 s behind the reads with the organization's gateway still bound; MB of PSS a daemon, mean and range over the N daemons):

| build | N | rest: PSS (min to max) | rest: anonymous | rest: huge pages | work: PSS (min to max) | work: anonymous | sum of N daemons at work |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tip f33db02f65 | 8 | 154.4 (134.1 to 167.1) | 124.7 | 108.0 | 134.0 (126.2 to 144.6) | 103.5 | 1,072 MB |
| prototype | 8 | 78.5 (73.4 to 83.9) | 48.9 | 0.0 | 74.8 (74.1 to 76.3) | 44.4 | 598 MB |
| tip f33db02f65 | 32 | 137.4 (126.5 to 179.0) | 107.4 | 64.7 | 132.0 (122.0 to 158.8) | 101.2 | 4,224 MB |
| prototype | 32 | 74.8 (71.2 to 84.6) | 44.9 | 0.0 | 74.2 (72.5 to 75.8) | 43.4 | 2,373 MB |
| tip f33db02f65 | 64 | 134.1 (123.0 to 180.9) | 104.0 | 55.4 | 130.6 (120.7 to 151.2) | 99.8 | 8,358 MB |

The file-backed part (30 MB a daemon) and the answers are the same in both builds: all 192 Finds and 192 Reads of the prototype at N = 8 and all 3,072 Finds and 3,072 Reads at N = 32 answered as the tip's did (0 answers that are not the own organization's). First start 433 ms (median) in both.

**What the flag costs in time: 1 to 2 % in the means, inside the spread of a build against itself.** `outside/h385/perf.sh <build> 2000 <dir>`: one daemon, 2,000 records written through the seeding mode eight statements at a time, then 200 Finds of a term that every record holds (limit 32), 200 Finds of a term that one record holds, 200 Reads, one caller at a time, each timed by the gateway's own log (`duration_us`). Six runs a build, in the order tip, prototype, prototype, tip, tip, prototype, prototype, tip, tip, prototype, prototype, tip:

| measure | tip: mean (least to most) | prototype: mean (least to most) | spread inside the tip | difference of the means |
| --- | --- | --- | --- | --- |
| 2,000 records written, ms | 12,680 (12,371 to 12,904) | 12,965 (12,587 to 13,267) | 4.3 % | +2.2 % |
| Find, common term, median µs | 7,609 (7,295 to 7,816) | 7,712 (7,459 to 7,960) | 7.1 % | +1.4 % |
| Find, one record's term, median µs | 2,480 (2,400 to 2,593) | 2,537 (2,430 to 2,638) | 8.0 % | +2.3 % |
| Read, median µs | 692 (655 to 730) | 706 (675 to 744) | 11.5 % | +2.0 % |
| the daemon's processor ticks for the whole run | 1,394 (1,383 to 1,401) | 1,406 (1,392 to 1,423) | 1.3 % | +0.9 % |
| the daemon's PSS behind the load, MB | 210.7 | 124.3 | | -86 MB (-41 %) |

Every mean is a little higher with the flag and every difference lies inside the spread; the steadiest measure, the daemon's processor time, says 0.9 %. With eight callers at once (nine runs a build) and at 6,000 records the picture is the same; the part `-3` holds those runs.

**Where it stands in the code and what I would change.** `crates/daemon/src/bin/eidnara-host.rs`, module `gateway_pages`: `turn_huge_pages_off` returns unless `names_serving_gateway` holds. The prototype adds a second reading, `names_daemon` (`serve` alone behind the program's name, the one line by which `start` and `restart` run a daemon), sets the flag for it as well, and adds one unit test in the form of the gateway's (`the_flag_reads_a_daemons_own_line`: `serve` alone, a word behind it, `server`, `serv`, another command, no argument, under reads of 1, 2, 3 and a whole buffer). It is the commit 1ea70cda2dde9fae5a2d0edf48beacf6c19bde96, "Set the huge-page flag ahead of main for a daemon's own process too", on `eid-outside/eid-1/outside-h385-system`: 66 lines added and 12 taken out in the binary's file, of which 35 are the unit test, and 12 added and 9 taken out in two test files (the part `-2` says why: a test of the tree pins today's answer).

**What a ticket would have to decide, and what the runs leave open.**
- The kernel hands the flag to each child, so a program that the daemon starts (a model child, a credential helper) runs without huge pages too. I started none.
- The prototype gives a host no way to keep the advice for a daemon, since the launcher hands no `MIMALLOC_ALLOW_THP` on; the gateway keeps a host's setting.
- Measured: stores of 2,000 and 6,000 records, Find, Read and the seeding mode's writes, one caller and eight, no model, no capture, no search projection, no dense retrieval. A daemon whose heap is large and hot could gain from huge pages.
- One host, one kernel, THP in `madvise` mode. Under `never` the two builds are the same; under `always` the prototype still takes none.
- The numbers are of a release build with a payload of the launcher alone; with the installed product's payload a daemon at rest held 177.5 MB (tip) against 86.9 MB (the part `-2`).
