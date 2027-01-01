OUTSIDE explore: result table, part 3 of 3 (what was tried behind part 2, and the one avenue with three measured points)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h525 (explore, fields), for the source's statement O3.4. Parts 1 and 2 are `OUTSIDE-explore-result-table` and `OUTSIDE-explore-result-table-2`; this part holds what ran behind them, between 10:08 and 10:25 UTC. The files are under `~/research/outside/` and `outside/h525/` on `eid-outside/eid-1/outside-h525-fields`.

### Each thing tried, continued

| # | What I did | What I saw |
| ---: | --- | --- |
| 25 | `bun random.ts random-proto <prototype's eidnara-host> h525-rand-proto 600 525 EIDNARA_PROTOTYPE_SHADOW=1`: 600 made-up cases from one seed (words of their own, 6 to 12 records, an index with missing and changed records, records that are gone, candidates with no field, both orders of the two host sources, limits 1 to 8). | 2,400 Finds, 4,158 hand-ins: the prototype's answer is the target in 2,400 of 2,400, none with a key twice. |
| 26 | The same cases on the tip's gateway (`random-tip`), with the host's rule before and behind the contract's two duties. | The tip's answer is the seat's model of the tip in 2,400 of 2,400, the target in 971, a key twice in 824. The host's rule: 1,194 of 1,200 with `host_records` first and 1,076 of 1,200 with `host_references` first; behind 981 hand-ins again and 322 retires: 1,200 of 1,200 and 1,123 of 1,200. |
| 27 | `bun verify.ts`: the rows of the three findings' tables made again from the analysis tables and looked up in the requests as filed. | 38 of 38 rows stand as filed. |
| 28 | `series-time2.sh`: the plain and the doubled Find side by side, two runs, quiet host. | The doubled Find's median -1.8 to +1.3% against the plain one's; the plain Find of the two runs -1.3 to +1.2% apart (`times2.md`). It replaces the loaded figure of the third finding. |
| 29 | GitHub's checks on the branch's head, read once behind the push of 10:07 UTC (`gh api repos/ahrav/eidnara/commits/f84b6e16d9…/check-runs`). | 0 check runs, 0 statuses, no pull request of the branch. |

With rows 25 and 26 the seat's model gave the gateway's own answer in 387,800 of 387,800 Finds (383,000 of part 1 and the 4,800 of the made-up cases), and the prototype's answer was the target in 44,530 of 44,530.

### The avenue outside the bet, with its three points

The region: `read_references` and the memory's pages in `crates/portable-gateway/src/find.rs`, the reference rows of `crates/daemon/src/kernel_routes/reference.rs` (the region of seats h472 and h497). What prompted it: the same Find, on the same build, index and questions, took longer each time the seat's other cases had handed in references under other principals of the same workspace. On a quiet host, the Find of all three sources under the principal of the day-old index, at `limit` 10:

| When (UTC) | References standing in the workspace, every principal together | Median of the Find | Run |
| --- | ---: | ---: | --- |
| 09:18 to 09:25 | about 3,000 | 7.5 to 8.1 ms | `time-*-tip-*`, six runs |
| 09:57 | about 9,850 | 14.3 ms | `recheck-time` |
| 10:15 to 10:24 | about 18,000 | 21.3 to 21.6 ms | `time2-a`, `time2-b` |

That is near 0.9 ms more for each 1,000 references that other principals hold, for a principal whose own index did not change (1,119 references). The Find of memory and the live page alone, which reads no reference, went from 4.4 ms (08:58, a sample of 48 questions) to 7.5 ms (09:57). The contract names the cause for a version 2 Find of memory ("Its time can grow with the whole store, so in a large store it can meet its deadline sooner"); a host that hands its records in once for each reader, as the contract has it do, multiplies the workspace's references by its readers. The counts of references are the seat's own sums of its hand-ins less its retires; no request of the contract gives them. I did not measure past 18,000 and did not split the time between the references' pages and the memory's. The approach I would take: the same series to 100,000 references under 50 principals, with the time of `read_references` and of the memory's scan split, against the deadline of at most 5,000 ms and the scan bound.

### The bounds I kept, for the record

No pull request and no review panel; no Python; the Node of line 24 first on the PATH and Bun 1.3.14; no page and no commit of pull request #1448 (its 24 commits left out by hash ahead of any read, its number skipped); nothing read of the six stopped seats; no request to a name outside the list (GitHub alone, for the release and the pushes); no model called: scripts of mine that call a model since 18:16 UTC on 31 December: 0 calls, 0 stops, 0 went again. One daemon of my own under a data root of 28 bytes and a configuration directory of its own; it is stopped and its data root removed when the seat ends. `df -h` at the start of each hour: 278, 255 and 244 GiB free on the disk that holds `/data/tsw` and `/home/tsw`.
