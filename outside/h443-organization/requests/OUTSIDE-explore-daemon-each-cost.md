OUTSIDE explore: a daemon and a data root for each organization, measured on a release build: 131 MB of memory, 674 MiB of disk, 2.5 s of start, 10 threads and 32 descriptors for each organization; one daemon under launches for eight organizations holds what it holds under one

Seat h443 (outside-explore-fields), host x86_64 (96 cores, 369 GB of memory, NVMe, xfs), for the source's statement
O2.3. This is the measured comparison behind the finding `OUTSIDE-explore-organization-namespace`: what the documents
prescribe today for two organizations with equal names (a data root and a daemon each) against the prototype of that
finding (one daemon, a launch for each organization).

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

### What was run

- Build: the default branch at `0ca1ba89e843eaf375752d5d9e30bfd69906c79c`,
  `cargo +1.98 build --release -p daemon --bin eidnara-host --locked` (sha256 of the binary `4358caab7bf4...`), under
  its production payload: `bun scripts/build-host-payload.ts --release --out <dir> --launcher <that binary> --addon
  target/release/libshm_native.so`, which answered "built production payload ... (payload-manifest digest
  049a2bfb178d17cd296706d1d6ebb472edca775a5d93e0a89b371a953b74a432 ...)". The inputs stood verified in
  `target/host-inputs`; nothing was fetched.
- Each daemon is started as the README's walk of the contract's build starts one:
  `env -i XDG_DATA_HOME=<root> XDG_CONFIG_HOME=<its own> HOME=<its own> <payload>/payload/bin/eidnara-host start
  --payload-dir <payload dir> --payload-manifest-digest <digest> < /dev/null`.
- Every organization sends the same lines: one write of the note `launch` in the workspace `main` (`gateway --seed`),
  one gateway bound with `{"bind":{"request_id":"b-1","versions":[1,2],"workspace":"main","principal":"admin",
  "host_session":"s-1","sources":["memory"],"operations":["find","read"]}}` and kept bound, one Find of `release`,
  which every organization answered with its own one note (`found` equals the count of organizations in every row).
- Arrangement `each`: K data roots and K daemons, the tip's gateway. Arrangement `one`: one data root, one daemon of
  the tip, K gateways of the prototype's release build (`ad50851976`, sha256 `76ee10616a9e...`; it has the tip's wire
  digest, so the tip's daemon serves it), each with `EIDNARA_ORGANIZATION=org<i>`, all bound at once. Arrangement
  `seq`: as `one`, the gateways one after the other.
- A daemon's memory is its `Pss` in `/proc/<pid>/smaps_rollup`, read once the youngest daemon is 40 s old: a daemon's
  Pss stands near 165 MB for its first 15 s and falls to about 140 MB at 16 s (`cost/trace-one-daemon.txt`, one
  daemon read every 2 s for 70 s: 164,796 kB to 14 s, 137,396 at 16 s, 144,396 at 70 s).
- Three repetitions of every row, interleaved; a figure is the middle one, with the least and the greatest in
  brackets, which is the spread of one build against itself. Scripts and rows: `~/research/outside/h443/cost/`
  (`cost.sh`, `run-cost.sh`, `agg.awk`, `cost-all.tsv`, `cost-bound.tsv`).

### The table

| organizations | arrangement | daemons | start, all daemons (ms) | Pss of the daemons at 40 s (kB) | threads, descriptors of the daemons with every gateway bound | bytes under the data roots | all bound at once |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | each | 1 | 2,525 [2,521..2,533] | 139,285 [134,665..141,258] | 11, 46 | 706,988,095 | 1 of 1 |
| 2 | each | 2 | 5,051 [5,045..5,065] | 274,472 [270,851..279,518] | 22, 92 | 1,413,976,195 | 2 of 2 |
| 4 | each | 4 | 10,117 [10,100..11,467] | 530,165 [525,216..553,060] | 44, 184 | 2,827,952,392 | 4 of 4 |
| 8 | each | 8 | 20,269 [20,210..23,151] | 1,059,863 [1,059,398..1,072,119] | 9 to 11 each, 368 | 5,655,904,796 | 8 of 8 |
| 1 | one | 1 | 2,537 [2,530..2,557] | 139,741 [132,833..143,324] | 11, 46 | 706,988,096 | 1 of 1 |
| 2 | one | 1 | 2,532 [2,530..2,563] | 136,872 [134,053..139,740] | 12, 60 | 707,206,455 | 2 of 2 |
| 4 | one | 1 | 2,530 [2,517..2,532] | 138,867 [136,418..140,110] | 14, 88 | 707,622,573 | 4 of 4 |
| 8 | one | 1 | 2,531 [2,531..2,540] | 140,997 [136,645..145,069] | 18, 144 | 708,454,813 | 8 of 8 |
| 8 | seq | 1 | 2,530 [2,529..2,542] | (not read) | (one gateway at a time) | 708,454,816 | 8 of 8, in turn |
| 16 | one (one run) | 1 | 2,407 | 165,494 | 26, 256 | 710,148,146 | 16 of 16 |
| 20 | one (one run) | 1 | 2,532 | 155,220 | 26, 275 | 710,926,061 | 16 of 20; 4 answered `daemon_busy` |

Read by the organization:

- A daemon and a data root each: every further organization costs (1,059,863 - 139,285) / 7 = 131,511 kB of daemon
  memory, 706,988,100 bytes of disk, 2.5 s until its daemon answers, about 10 threads and 32 descriptors idle (11 and
  46 with its gateway bound), and 0.24 s to stop. The disk is one whole copy of the payload for each data root: under
  each root, `eidnara/lifecycle/generations/<digest>/payload/` holds the launcher (80,645,304 bytes) and
  `model/gte-modernbert-base-f32/model.onnx` (596,392,315 bytes), each a file of its own (1 link, an inode of its
  own), also where the launch never loads the model, as here (the log of each daemon: "search lifecycle admission
  closed: runtime-manifest.json is absent").
- One daemon, a launch each: the eighth organization's daemon memory is not told from the first's (140,997 against
  139,741 kB, inside the spread of 132,833 to 145,069). Every further organization costs one thread, 14 descriptors
  and 32 kB of resident shared memory of the daemon while its gateway is bound, 209,531 bytes of disk for its one
  note, and no start. With sixteen bound the one run read 165,494 kB, 26 MB over one organization's.
- A gateway's own process costs the same in both: `gw_pss` 13.5 MB for one, 34.2 MB for eight together. A Bind takes
  17 ms from the gateway's launch to its bound answer in every row (16.3 to 16.8 ms as means of 3 to 24 gateways).
- Idle, neither arrangement uses the processor: 0 to 2 clock ticks of all daemons together in 10 s, in every row.
- The one bound that the launch for an organization meets is the daemon's sixteen connections
  (`docs/portable-contract.md`, "Sixteen connections for the daemon's clients, in place of the five of the section
  above"): the run of twenty organizations bound sixteen and answered `daemon_busy` to four, each after about one
  second (the Binds of that row took 4,335 ms together against 268 ms for sixteen). A daemon each has no such bound
  and pays the row above for it. `seq` shows the same eight served in turn on one connection's worth.

### Limits of the table

- One host, one login. The contract's whole rule ("served by a daemon that runs as a user of that organization
  alone") adds an operating-system user for each organization, which was not measured.
- The daemons are idle but for the lines named: no plugin, no model call, no embedding lane, one note each. A daemon
  that a plugin started, with the embedding lane loaded, holds more, so 131 MB is the least a further daemon costs here.
- Pss counts the daemon's own pages. The page cache that each root's copy of the payload takes while it is read is
  not in it.
- Two start figures are outliers that fell together with compiles of my own on the same host (11,467 ms for four
  daemons and 23,151 ms for eight, both in the second repetition); the other repetitions agree within 0.4 percent.
- Sixteen and twenty organizations were run once each.

### What one daemon does not give: a neighbour's volume shows in an organization's answer times

A run against the one-daemon arrangement, so that the table above is not read alone. Organization A holds one note and
sends 60 Finds that match it (`release`) and 60 that match nothing, through one bound gateway; the figure is the
gateway's own `duration_us` of its log line for each answer, the first ten of each kind left out (n = 50). Between the
readings a neighbour writes 2,000 and then 10,000 notes that hold A's query word, eight writers at a time: once as an
organization on A's daemon (`neighbor.sh`), once on a data root and a daemon of its own (`neighbor-control.sh`). Three
repetitions each, the middle of fifty in microseconds for repetitions 1, 2 and 3:

| the neighbour's notes | A's Find that matches, neighbour on A's daemon | the same, neighbour on a daemon of its own | A's Find that matches nothing, neighbour on A's daemon | the same, neighbour on a daemon of its own |
| --- | --- | --- | --- | --- |
| 0 | 535, 550, 476 | 515, 518, 541 | 137, 145, 140 | 142, 137, 143 |
| 2,000 | 619, 616, 623 | 535, 535, 546 | 156, 155, 155 | 143, 143, 140 |
| 10,000 | 664, 628, 632 | 475, 503, 505 | 166, 158, 158 | 132, 136, 135 |

Every answer was `complete`, each matching Find named A's one note and no other (60 of 60), and each of the others
named none (0 of 60). With the neighbour on A's own daemon A's matching Find takes about 0.10 ms more at 2,000 notes
and 0.11 to 0.14 ms more at 10,000 (the six readings with no neighbour lie between 476 and 550); with the neighbour
on a daemon of its own it does not rise. The rise is far from linear in the neighbour's notes, and it is small, but
it is there on every repetition and beyond the spread: on one daemon an organization can read from its own answer
times that a neighbour grew, and a data root each closes that. This holds between two workspaces of one data root
today as well, with or without the prototype; the earlier seats h01 and h88 took that pair. Rows:
`cost/neighbor.tsv`, `cost/neighbor-control.tsv`.

The rise does not come from the neighbour's notes that hold A's word. The same run with a neighbour whose notes do
not hold it ("orgb note <n> on the pier of harbor <n>", `neighbor-other-word.sh`, three repetitions) reads, for A's
matching Find, 519, 525, 537 with no neighbour, 608, 636, 625 at 2,000 notes and 629, 661, 647 at 10,000, and for
the Find that matches nothing 131, 143, 143, then 153, 160, 160, then 153, 162, 163 (`cost/neighbor-other-word.tsv`).
So it goes with the size or the state of the one store behind the neighbour's writes, whatever they hold. Where in
the store it arises was not looked for.

And while the neighbour writes. `neighbor-during.sh`: A sends one matching Find every 50 ms through one bound gateway
from the start to the end of the neighbour's 10,000 writes (eight writers, about 70 s), once with the neighbour as an
organization on A's daemon (`same`) and once with the neighbour on a data root and a daemon of its own on the same
host (`own`); three repetitions each, the gateway's `duration_us` in microseconds:

| the neighbour writes on | A's Finds | middle | 95 of 100 | 99 of 100 | most | A's answers |
| --- | --- | --- | --- | --- | --- | --- |
| A's daemon | 1,432, 1,385, 1,390 | 1,494, 1,522, 1,513 | 2,469, 2,481, 2,420 | 2,870, 2,899, 2,908 | 3,583, 3,483, 3,350 | 4,207 of 4,207 `complete`, `current`, A's one note |
| a daemon of its own | 1,347, 1,433, 1,348 | 999, 1,004, 986 | 1,182, 1,253, 1,200 | 1,331, 1,406, 1,334 | 3,285, 3,296, 3,066 | 4,128 of 4,128 the same |

No answer of A's changes in either. On one daemon A's Find takes half as long again at the middle (1.5 ms against
1.0 ms) and twice as long at 95 and 99 of a hundred while the neighbour writes; the 1.0 ms of the second row, against
0.5 ms on a quiet host, is the load of the writers' processes on the same machine, which both rows carry. So one
daemon for two organizations gives the same answers and not the same times, in a burst more than at rest. Rows:
`cost/neighbor-during.tsv`.

### What I would change

Nothing in the tree by this finding alone. It gives the ticket of `OUTSIDE-explore-organization-namespace` its
figures: the documents' rule costs 131 MB, 674 MiB of disk and a 2.5 s start for each organization on this host, and
the launch for an organization costs one thread and 14 descriptors of a daemon that already runs, up to sixteen
organizations bound at once, at the price of one store, one bound of connections and the timing above. One sentence of
the documents would gain from the disk figure whatever is decided: the contract's Deployment section says that "a host
that serves two organizations gives each a data root of its own" and nowhere that each data root takes a whole copy of
the payload (706,988,095 bytes here before the first memory). A second idea falls out of the same figure and is not
mine to take: the generations under `eidnara/lifecycle/generations/` of two data roots of one build are byte-equal
files, and a link in place of the copy (or one generation store beside the roots) would take the 674 MiB for each
further organization to nothing; that is a change of the launcher's staging, with its own questions (a data root
that must stand alone, the rule on links under a data root). Two figures for it, from one run each
(`cost/generation-trial.txt`): an operator cannot get it by hand today, since a generation placed under a fresh data
root ahead of the start, as hard links, as a reflink copy or as a plain copy, is replaced by a copy (each start
`exit=0`, the model file a new inode with 1 link, `disk used grew by 707170304 bytes`); and the copy is most of a
first start: a second start of a root that was started before takes 345 to 349 ms (six starts) against 2,530 to
2,560 ms for a first.
