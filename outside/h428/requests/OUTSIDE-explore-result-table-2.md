OUTSIDE explore: the result table of seat h428, part 2: the gateway's candidates, the cost, the checks, and the cases

## What I need

Nothing. This is an outside seat's result table for the lead; part 1 (`OUTSIDE-explore-result-table.md`) holds the daemon's memory in Pi and OpenCode.

## What I have

Seat h428 (explore, system), for the source's statement O3.3. Host x86_64, default branch at `0826bd0a30`, branch `eid-outside/eid-1/outside-h428-system`. The numbers are copies of one made-up word in one process's memory, as in part 1.

### 6. The portable contract's gateway: a host's own record as a Find's candidate (3 cells a build)

`eidnara-host gateway` over the fixture daemon, bound under version 2 (Bind's answer lists `host_records` with `"candidates":true,"retention":"transient"`). `hc` stands in the candidate's field (some 1,300 bytes), `hk` in its key, `hq` in the Find's query, `mq` in the query of a later Find of `memory`. `allocator alone`: the gateway of the prototype's first state, in which the allocator clears what it frees and the gateway's buffers are as on the default branch.

| instant | gateway `hc`: default branch → allocator alone → prototype | gateway `hk` | gateway `hq` | gateway `mq` | daemon `hc`, `hk`, `hq` | daemon `mq` |
|---|---|---|---|---|---|---|
| bound | 0 → 0 → 0 | 0 → 0 → 0 | 0 → 0 → 0 | 0 → 0 → 0 | 0 → 0 → 0 | 0 → 0 → 0 |
| behind the answer to the Find with candidates | 8 → 2 → 0 | 4..5 → 2 → 0 | 3 → 2 → 0 | 0 → 0 → 0 | 0 → 0 → 0 | 0 → 0 → 0 |
| three Finds of `memory` later | 8 → 2 → 0 | 3..4 → 2 → 0 | 1 → 0 → 0 | 3..4 → 0 → 0 | 0 → 0 → 0 | 1 → 0 → 0 |
| 15 s idle | 8 → 2 → 0 | 3..4 → 2 → 0 | 1 → 0 → 0 | 3..4 → 0 → 0 | 0 → 0 → 0 | 1 → 0 → 0 |
| thirty Finds with other candidates later | 0 → 0 → 0 | 0 → 0 → 0 | 0 → 0 → 0 | 1..2 → 0 → 0 | 0 → 0 → 0 | 1 → 0 → 0 |
| the gateway ended | | | | | 0 → 0 → 0 | 1 → 0 → 0 |
| a second gateway's thirty Finds | | | | | 0 → 0 → 0 | 1 → 0 → 0 |

Every copy stood in private anonymous memory that a core record would hold. No file below the daemon's data root held a word (0 of 63 looks over the three builds), and no line of the 18 gateways' standard error.

### 7. The cost of the clearing (6 runs a build in each set, one after another, alternating)

One typed line in Pi behind which the model calls a tool 120 times; each call is a request and a pass; the window grows by some 16,000 characters a step and the last request holds 1,980,676 bytes. The daemon's CPU time is user and system time over the 120 steps in ticks of 10 ms; the time is from the provider's first request of the line to its last.

| set | build | daemon's CPU time: median (least..most) | time over the steps, ms | peak resident set, kB |
|---|---|---|---|---|
| 1 | default branch | 208.5 (206..212) | 4,874 (4,822..4,919) | 146,734 (144,536..156,000) |
| 1 | switch off | 207.5 (205..211) | 4,876 (4,832..4,919) | 148,622 (144,720..159,752) |
| 1 | switch on | 220 (211..225) | 4,967.5 (4,864..4,992) | 145,436 (134,500..180,440) |
| 2 | default branch | 207 (197..212) | 4,907 (4,830..4,956) | 143,100 (132,104..151,316) |
| 2 | prototype | 225.5 (216..227) | 5,032.5 (4,957..5,052) | 149,726 (143,464..153,104) |
| 3 | default branch | 209 (202..212) | 4,970.5 (4,900..4,981) | 141,724 (139,792..150,816) |
| 3 | prototype | 226.5 (202..229) | 5,059.5 (4,844..5,082) | 146,610 (141,856..161,448) |
| 3 | probe: frees cleared, reallocations handed on to mimalloc | 224 (220..228) | 5,038.5 (5,005..5,114) | 150,374 (141,684..164,560) |

The clearing against the default branch within a set: 5.5 (6.0 against the same build with its switch off), 8.9 and 8.4 percent more CPU time; 1.9, 2.6 and 1.8 percent more time, 0.7 to 1.0 ms a step of some 41 ms. The same build against itself: the default branch's three medians are 208.5, 207 and 209 ticks and 4,874, 4,907 and 4,970.5 ms (2 percent apart at most); a set's own range is 3 to 12 percent of its median in ticks and 2 to 5 percent in time. The probe says where the cost is: a build that clears frees and hands reallocations on reads as the prototype does, so the cleared frees cost it and the moved reallocations do not. The probe is no candidate, since a block that mimalloc moves leaves its old bytes behind.

The gateway's own figure, from its log's `duration_us` of the 90 Finds with candidates in each build's 3 cells (`gateway-G-*-1.log`, request ids `r-1` to `r-30`): median 11 µs on the default branch (9..95, 90th percentile 16), 11 µs with the allocator alone (10..86, 17), 12 µs with the prototype (10..83, 18).

### 8. The alternative: the daemon marked as not dumpable (1 cell)

The prototype's fixture with one call at its start (`outside/h428/records/not-dumpable.patch`). The Pi session ran to its end, with its fold and with another session's 33 turns. The scanner, a process of the same user, was refused at 12 of 12 instants: `REFUSED	/proc/60624/smaps	Permission denied (os error 13)`. Not run: a core of such a process, which prctl(2) says the kernel does not make. In the tree, `crates/daemon/examples/eval_runner/qualification.rs:376` reads the fixture's `/proc/<pid>/io`, which the kernel refuses to the same user for such a process.

### 9. The checks of the prototype's tree (`4d4dcb59c7`)

| check | what it said |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | "Finished `dev` profile", exit 0 |
| `cargo nextest run --profile ci -p daemon -p portable-gateway --locked` | "8303 tests run: 8303 passed (20 slow), 111 skipped", 1,246 s |
| the allocator's test on a build that hands a reallocation on as it came | "left: [(64, false), (4096, false), (16, true)] right: [(64, true), (4096, true), (16, true)]" |
| the reader's test on a build whose `consume` clears nothing | "left: [102, 105, 114, 115, 116, 32, …] right: [0, 0, 0, 0, 0, 0, …]" |
| GitHub's checks on `264737ea21`, read once at 11:17 UTC | 0 check runs |

Not run: the workspace's other packages under nextest (`kernel`, `memory-store`, `storage` and the rest, which the prototype does not touch), the TypeScript packages' own suites (untouched; their built `dist` served every cell), the docs' citation checks (24 citations under `docs/properties/` name lines of `crates/daemon/src/bin/eidnara-host.rs`, which the prototype moves down by two).

### 10. The cases in which the statement was not met, on the default branch

1. Pi, a listed tool's result behind the turn that carried it: 18..20 copies in the daemon (7 of 7 cells), 3 of them held.
2. Pi, behind Eidnara's fold, with the result in no request any more: 5..12 copies (7 of 7), none held.
3. Pi, behind the session's end: 5..12 (7 of 7); after 120 s idle: 6 (1 of 1).
4. Pi, behind 33 turns of another project's session: 1..2 (2 of 2); with a result of 64,000 bytes 5..12 (2 of 2).
5. Pi, the model's first answer to the request that carried the result, and the argument of its call: 3..10 and 2..5 copies behind the session's end (7 of 7).
6. OpenCode, the same: 15..17 behind the turn, 5..9 behind the fold, 2..5 behind 30 turns of another session (2 of 2).
7. The gateway, a candidate of `host_records`: 8 copies of its field behind the Find's answer and through 15 s idle (3 of 3).
8. The daemon, the query of a Find of `memory`: 1 copy behind the gateway's end (3 of 3); not transient content, and listed because "Read-only" says that the contract "retains nothing a caller sends beyond the binding's life".

With the prototype: none of 2 to 8 in what I ran; of case 1, the 3 held copies stay while the window holds the result.

### 11. The documents' sentences

No sentence that I read is contradicted by a run, if "keeps", "writes" and "retains" are read of files, as their contexts name them ("a log, a file or a store"; "into the session's stored history, a summary, a captured source, a memory, a log or a temporary file"). Three sentences speak of more than files, and a run of mine shows what is left beside each: "the provider ... keeps nothing" (`docs/portable-contract.md`, Records the host owns): 8 copies in the gateway's memory behind the answer; "the contract retains nothing a caller sends beyond the binding's life" (Read-only): 1 copy of a query in the daemon's memory behind the binding's end; "Until then the daemon holds it in memory alone ... The hold ends when its route ends" (`docs/host-wire-protocol.md`, Section 7.9): the first answer's text in 3..10 copies behind the route's end. `docs/DECISIONS.md` holds no line with `mimalloc`, `allocator`, `dumpable`, "core dump" or "core record" in it (`grep -n -i`, 0 lines).

### 12. Added 11:53 UTC: a session that ends while the listed result still stands in its window (Pi, 2 cells a build)

No fold: the listed turn, then Pi's end, then the idle waits and another project's session. `prototype` is the branch's head with both steps of the allocator.

| instant | `lr`: default branch → prototype | `la` | `lg` |
|---|---|---|---|
| behind the listed turn | 15..18 → 3 | 11 → 4 | 6 → 3 |
| behind Pi's end | 14..16 → 0 | 9 → 0 | 3 → 0 |
| 15 s idle | 13..14 → 0 | 9 → 0 | 3 → 0 |
| behind 3 turns of another project's session | 7..10 → 0 | 3..5 → 0 | 0..1 → 0 |
| behind 33 turns of it | 1 → 0 | 1..2 → 0 | 0 → 0 |

This is a ninth case for section 10, and the commonest one: a session that ends without a fold leaves 14..16 copies of its listed result in the default branch's daemon. It also shows by a run what part 1 took from reading: the 3 held copies are the session's, and they go at its route's end (3 → 0 with the clearing).

### 13. Added 11:58 UTC: where the clearing's cost stands, and the prototype's second step

Two probes (4 runs each; no candidates, since each leaves bytes behind) and the two steps of the allocator side by side (6 runs each), at two windows of the workload of section 7:

| last request | build | daemon's CPU time, ticks of 10 ms: median (least..most) | time over the 120 steps, ms | peak resident set, kB |
|---|---|---|---|---|
| 169,156 bytes | default branch | 147.5 (143..152) | 3,072.5 (3,037..3,099) | 105,306 (104,004..107,884) |
| 169,156 bytes | probe: blocks under 64 KiB cleared alone | 154.5 (154..159) | 3,103.5 (3,091..3,125) | 109,058 (108,180..114,840) |
| 169,156 bytes | first step (every block written over) | 152.5 (148..157) | 3,108 (3,050..3,129) | 123,598 (120,412..124,060) |
| 1,980,676 bytes | default branch | 205.5 (203..208) | 4,895.5 (4,882..4,907) | 145,662 (141,120..151,736) |
| 1,980,676 bytes | probe: blocks under 64 KiB cleared alone | 222.5 (220..223) | 5,005 (4,942..5,010) | 139,906 (137,620..142,636) |
| 1,980,676 bytes | first step | 224.5 (224..225) | 5,036.5 (5,005..5,046) | 152,746 (143,796..153,792) |
| 169,156 bytes | default branch | 150 (148..151) | 3,074 (3,061..3,104) | 106,538 (105,364..107,508) |
| 169,156 bytes | first step | 156 (146..158) | 3,120.5 (3,047..3,139) | 120,108 (116,668..127,428) |
| 169,156 bytes | both steps (a block of 64 KiB or more gives its whole pages back) | 155.5 (153..158) | 3,105 (3,079..3,126) | 97,682 (96,764..98,300) |
| 1,980,676 bytes | default branch | 208 (196..212) | 4,926.5 (4,858..4,946) | 144,918 (137,708..166,552) |
| 1,980,676 bytes | first step | 225 (216..228) | 5,037 (4,963..5,077) | 149,118 (136,228..160,720) |
| 1,980,676 bytes | both steps | 228.5 (224..232) | 5,070 (5,047..5,080) | 129,860 (125,604..137,268) |

The CPU cost stands in the blocks under 64 KiB and the memory cost in the larger ones. With both steps: 3.7 and 9.9 percent more CPU time than the default branch, 1.0 and 2.9 percent more time, and a peak resident set 8.3 and 10.4 percent below the default branch's. The copies with both steps (Pi with results of 2,500, 64,000 and 400,000 bytes, 3 cells; OpenCode, 1 cell; the gateway, 1 cell; the session that ends unfolded, 2 cells): 3 while the window holds the result (4 behind the turn of the two long results), 0 from the fold on, 0 behind the session's end, 0 in the gateway. On the default branch a result of 400,000 bytes reads 20 behind its turn, 7 behind the fold and 6 behind 33 turns of another session (1 cell).
