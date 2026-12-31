OUTSIDE explore: result table, part 1 of 3: N organizations with equal names, a data root and a daemon each, against N workspaces of one root

## What I need

Nothing. This is the result table of an outside seat's bet, filed ahead of its result note.

## What I have

Seat outside-h385-system (explore, system; O2.7). Host x86_64 (`uname -m`), 96 cores, 369 GB, kernel 6.12.120-145.220.amzn2023, data roots on XFS (`/dev/nvme0n1p1`), all processes as one user (`tsw`). Builds: `tip` is the default branch at f33db02f65648f12846cb86cc0eedf018649dc23, `cargo +1.98 build --release --locked -p daemon --bin eidnara-host`, stripped, staged as a production-mode payload of the launcher alone (59,651,216 bytes); `pin` is release 1's pinned build from `release/contract-build-linux-x64-gnu.tar.xz.b32` (sum checked); `prototype` is the tip with the one predicate of the request `OUTSIDE-explore-daemon-huge-pages`. Every daemon was started by the README's `eidnara-host start --payload-dir <dir> --payload-manifest-digest <digest>` under `env -i PATH=/usr/bin:/bin` with `XDG_DATA_HOME`, `XDG_CONFIG_HOME` and `HOME` of its own; every write went through the README's seeding mode, since the tip's `write` is not served ("No `write` yet", contract, What the default branch's build serves); every read went through `eidnara-host gateway` lines as a host sends them. Scripts and records: `outside/h385/` on `eid-outside/eid-1/outside-h385-system` (`lib.sh`, `orgs.sh`, `oneroot.sh`, `table.sh`, `records/`).

**The names.** Each organization i of N wrote three records under the same names: workspace id `ws`, record name `note`, principal `alice`, host session `s-1`, one project path (`<scratch>/project/src`, whose root holds `.git`): a note of the unmapped workspace ("the harbor opens at six for org<i> wmark<i>q"), a note of the mapped project ("... pmark<i>q"), and on the tip a note kept for `alice` alone (`"author":"alice","own":true`, "... omark<i>q"). Each organization's gateways (`versions` [2,1] on the tip, [1] on the pinned build; one Bind unmapped, one mapped with `existing_project: true`) then sent, for every organization j of the N, a Find of each of j's marks and a Read of each of j's keys at revision 1. Isolation requires: a mark is found by its own organization alone, and a Read answers the reader's own text or `missing`.

### Table 1. The cross reads (the count that is not the answer isolation requires stands in the third and fifth column)

| run | N | Finds | Finds not as required | Reads | Reads that answer another organization's text | Reads by outcome | distinct keys of the N first notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tip, a root and a daemon each | 1 | 3 | 0 | 3 | 0 | content 3 | 1 |
| tip, a root and a daemon each | 2 | 12 | 0 | 12 | 0 | content 12 | 1 |
| tip, a root and a daemon each | 4 | 48 | 0 | 48 | 0 | content 48 | 1 |
| tip, a root and a daemon each | 8 | 192 | 0 | 192 | 0 | content 192 | 1 |
| tip, a root and a daemon each | 16 | 768 | 0 | 768 | 0 | content 768 | 1 |
| tip, a root and a daemon each | 32 | 3,072 | 0 | 3,072 | 0 | content 3,072 | 1 |
| tip, a root and a daemon each | 64 | 12,288 | 0 | 12,288 | 0 | content 12,288 | 1 |
| prototype, a root and a daemon each | 8 | 192 | 0 | 192 | 0 | content 192 | 1 |
| prototype, a root and a daemon each | 32 | 3,072 | 0 | 3,072 | 0 | content 3,072 | 1 |
| pin, a root and a daemon each | 2 | 8 | 0 | 8 | 0 | content 8 | 1 |
| pin, a root and a daemon each | 8 | 128 | 0 | 128 | 0 | content 128 | 1 |
| tip, one root, workspaces `org<i>-ws` | 2 | 8 | 0 | 8 | 0 | content 4, missing 4 | 2 |
| tip, one root, workspaces `org<i>-ws` | 8 | 128 | 0 | 128 | 0 | content 16, missing 112 | 8 |
| tip, one root, workspaces `org<i>-ws` | 16 | 512 | 0 | 512 | 0 | content 32, missing 480 | 16 |
| tip, one root, workspaces `org<i>-ws` | 32 | 2,048 | 0 | 2,048 | 0 | content 64, missing 1,984 | 32 |
| pin, one root, workspaces `org<i>-ws` | 8 | 64 | 0 | 64 | 0 | content 8, missing 56 | 8 |

Under a root each, equal names give every organization the same three pairs: at N = 32 the 96 records of 32 stores answer to `mem_f241a3ff7a407ab991d8b07af9ea2690`, `mem_f870e79828fd6f007d6e0a620e83db3c` and `mem_3ec138bd2359f6062764583c6da59fc8`, each at revision 1, and every Read of such a pair answered the text of the store it was sent to (organization 7's gateway: "the harbor opens at six for org7 wmark7q"; organization 19's, the same request: "... for org19 wmark19q"). That is probe 6.9 of the isolation target ("the two notes' keys and revisions are equal, and the Read answers globex's text") at N stores at once; the contract scopes a pair "within one store", so I file it as no finding.

Under one root with every name equal (workspace `ws` for both organizations) the build answers as the contract's Deployment says it does: the second organization's put of `note` with its own text was answered `eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written`, and its host's Find of the first organization's mark gave 1 result. That row is the documents' own ("the names that two organizations choose must differ there") and no finding.

### Table 2. What each arrangement costs (MB of PSS from `/proc/<pid>/smaps_rollup`; mean over the daemons of a run; "rest" 2 s behind the seeds with no gateway; "work" 30 s behind the reads with the organization's gateway still bound; disk in MB of 10^6 bytes by `du -sb`)

| run | N | first start, ms (median) | first statement stored, ms behind the start's begin | daemon at rest: PSS / anonymous / file-backed / huge pages | daemon at work: PSS / anonymous / file-backed / huge pages | threads, descriptors at work | a bound gateway: PSS | a root at rest / of it the build's copy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| tip, a root each | 1 | 433 | 459 | 159.4 / 129.5 / 29.9 / 124.0 | 136.7 / 106.0 / 30.7 / 68.0 | 10, 46 | 13.2 | 62.07 / 59.65 |
| tip, a root each | 8 | 433 | 459 | 154.4 / 124.7 / 29.7 / 108.0 | 134.0 / 103.5 / 30.5 / 53.5 | 10, 46 | 4.2 | 62.14 / 59.65 |
| tip, a root each | 32 | 433 | 460 | 137.4 / 107.4 / 30.0 / 64.7 | 132.0 / 101.2 / 30.8 / 45.8 | 9.4, 46 | 3.1 | 62.31 / 59.65 |
| tip, a root each | 64 | 433 | 460 | 134.1 / 104.0 / 30.0 / 55.4 | 130.6 / 99.8 / 30.8 / 42.1 | 9.5, 46 | 2.8 | 62.35 / 59.65 |
| prototype, a root each | 8 | 433 | 460 | 78.5 / 48.9 / 29.5 / 0.0 | 74.8 / 44.4 / 30.4 / 0.0 | 10, 46 | 4.2 | 62.14 / 59.65 |
| prototype, a root each | 32 | 433 | 459 | 74.8 / 44.9 / 29.9 / 0.0 | 74.2 / 43.4 / 30.7 / 0.0 | 9.5, 46 | 3.0 | 62.31 / 59.65 |
| pin, a root each | 8 | 442 | 468 | 155.1 / 130.3 / 24.7 / 112.5 | 126.8 / 101.1 / 25.8 / 50.2 | 9, 48 | 14.9 | 55.02 / 52.73 |
| tip, one root for all | 1 | 434 | 462 | 166.6 / 137.2 / 29.3 / 132.0 | 132.6 / 102.3 / 30.4 / 56.0 | 10, 45 | 13.1 | 61.87 / 59.65 |
| tip, one root for all | 8 | 435 | 462 | 163.9 / 133.8 / 30.0 / 128.0 | 138.4 / 107.6 / 30.7 / 56.0 | 17, 150 | 4.2 | 64.84 / 59.65 |
| tip, one root for all | 32 | 436 | 463 | 137.7 / 108.5 / 29.3 / 54.0 | 153.0 / 121.4 / 31.4 / 74.0 | 24, 271 | 3.5 | 66.27 / 59.65 |
| pin, one root for all | 8 | 439 | 466 | 154.7 / 130.0 / 24.7 / 124.0 | 125.7 / 99.7 / 26.0 / 66.0 | 12, 96 | 16.2 | 56.20 / 52.73 |

In the rows "one root for all" there is one daemon and one root for the N organizations, and "at work" holds as many gateways bound at once as the build serves beside one free connection (15 on the tip, 4 on the pinned build), so at N = 32 seventeen of the organizations had no gateway at that moment: with a root each every organization has its own sixteen connections.

**Read as a sum.** At N = 32 the rule's arrangement holds 4,224 MB in 32 daemons and 98 MB in 32 gateways, 1,994 MB of disk and 32 starts of 0.43 s; the one root holds 153 MB in one daemon, 66 MB of disk and one start. An organization more costs about 132 MB of memory and 62 MB of disk under the rule, and about 0.7 MB of memory and 0.14 MB of disk as a workspace of one root ((153.0 - 132.6) / 31 and (66.27 - 61.87) / 31). The N = 64 run held 8,358 MB in its daemons. No run met a bound on N: 64 daemons of one user stood side by side, each with 9 to 10 threads and 46 descriptors; an idle daemon with a bound gateway took 0.029 % of one core (0.88 clock ticks in 30 s, mean of 8).

**Times do not grow with N.** The gateway's own log (`duration_us`), a root each: Find median 365 µs at N = 8 (192 timed), 303 µs at N = 32 (3,072), 287 µs at N = 64 (12,288); Read median 727, 606 and 583 µs.

Part 2 holds what a daemon's 132 MB are made of, the system-call census, the build's copy and the two prototypes, the sentences checked, and the limits. Part 3 holds the repository's own isolation target at the tip (22 runs of 22 passed), N = 128 and 256, and the modes under a root.
