OUTSIDE explore: the result table of seat h428, part 1: a listed tool's result in the daemon's memory, Pi and OpenCode

## What I need

Nothing. This is an outside seat's result table for the lead; part 2 holds the gateway, the cost, the checks and the cases.

## What I have

Seat h428 (explore, system), for the source's statement O3.3, its first part ("transient-only content stays with the host"). Host x86_64 (`uname -m`), 96 cores; default branch at `0826bd0a30`; branch `eid-outside/eid-1/outside-h428-system` (`033f1f73c9` the rig and the first records, `4d4dcb59c7` the prototype, `264737ea21` the later rigs, records and tables). Every number below is a count of copies of one made-up word that my scanner found in one process's memory at one instant (`outside/h428/rig/memscan.rs`: `/proc/<pid>/mem` by mapping, the present and swapped pages alone, and each memfd through its file). `a..b` is the least and the most over the set's cells. Each cell is a fresh daemon on a data root of its own.

**The builds.** `default branch`: the direct-host fixture in release profile from `0826bd0a30`. `switch off` and `switch on`: that tree with an allocator that clears what it frees behind a switch in the fixture's environment (`outside/h428/records/instrument.patch`). `prototype`: the fixture of `4d4dcb59c7`, which clears always.

**The words.** `lr` stands in the result of the listed tool `probe` alone, `ld` in its `details` (Pi), `la` in the model's first answer to the request that carried the result, `lg` in the argument of a call that this answer makes; `ur`, `ud`, `ua` are the same of a tool that is not listed, `ty` stands in a typed line, `nv` is never sent. A result holds some 2,500 bytes.

### 1. Pi 1.10.0: the daemon's memory, default branch (7 cells; 1 cell for the two rows of 30 s and 120 s, 2 for the last row)

| instant | lr | ld | la | lg | ur | ud | ua | ty | nv |
|---|---|---|---|---|---|---|---|---|---|
| before the first turn | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| behind the listed turn | 18..20 | 5 | 12..13 | 5..8 | 0 | 0 | 0 | 0 | 0 |
| behind the unlisted turn | 15..29 | 3..6 | 19..27 | 9..13 | 17..26 | 3..5 | 34..44 | 0 | 0 |
| behind a typed turn | 19..29 | 4..5 | 21..29 | 9..13 | 21..28 | 4..5 | 33..43 | 21..26 | 0 |
| four turns later | 22..31 | 5..8 | 24..31 | 11..15 | 25..39 | 6..8 | 47..65 | 36..50 | 0 |
| behind Eidnara's fold | 5..12 | 1..5 | 5..13 | 3..5 | 7..14 | 2..6 | 77..95 | 94..117 | 0 |
| three turns behind the fold | 5..12 | 1..5 | 3..10 | 2..5 | 7..12 | 2..6 | 64..82 | 83..107 | 0 |
| behind Pi's end | 5..12 | 1..5 | 3..10 | 2..5 | 7..12 | 2..6 | 64..82 | 82..107 | 0 |
| 15 s idle | 5..12 | 1..3 | 3..10 | 2..3 | 6..11 | 1..2 | 52..67 | 70..92 | 0 |
| 30 s idle | 6 | 5 | 8 | 5 | 10 | 5 | 63 | 78 | 0 |
| 120 s idle | 6 | 5 | 8 | 5 | 10 | 5 | 63 | 78 | 0 |
| behind 3 turns of another project's session | 4..11 | 1..5 | 3..8 | 2..5 | 6..10 | 1..5 | 47..59 | 64..76 | 0 |
| behind 30 turns more of it | 1..2 | 1 | 1..4 | 1..2 | 3 | 1 | 34..44 | 40..43 | 0 |

In the same cells: every copy of `lr`, `ld`, `la` and `lg` stood in a mapping that a core record of the daemon would hold (`coredump_filter` `0x33`): private anonymous memory, and while the window holds the result 1 copy in the transport's ring (`/memfd:shm-transport`). The model's last request held `lr` once at each instant up to the fold and 0 times behind it. Files below the daemon's data root that held the word: `lr`, `ld`, `la`, `lg` 0 at every instant; `ur` and `ua` 2 to 3; `ty` 2 to 3.

### 2. Pi: the same day on the other builds

| instant | lr: switch off (1 cell) | lr: switch on (4) and prototype (2) | la: switch off | la: switch on and prototype | ur: switch on and prototype | ty: switch on and prototype |
|---|---|---|---|---|---|---|
| behind the listed turn | 18 | 3 | 12 | 4 | 0 | 0 |
| four turns later | 25 | 3 | 35 | 3 | 4 | 7 |
| behind Eidnara's fold | 7 | 0 | 15 | 0 | 2 | 15..17 |
| behind Pi's end | 7 | 0 | 12 | 0 | 2 | 12..13 |
| 120 s idle (2 cells) | not run | 0 | not run | 0 | 2 | 12..13 |
| behind 33 turns of another session (4 cells) | not run | 0 | not run | 0 | 2 | 12 |

With the clearing `ld` reads 2 and `lg` 3 while the window holds the result, and both 0 from the fold on. The six cells with the clearing read the same number in every cell for `lr`, `ld`, `la` and `lg` at every instant. Where the 3 copies of `lr` stand while the window holds it (`scan-L-aac001-daemon-4-four-turns-later.tsv`): 1 in the ring's file at offset `0x42a86`, 2 in private anonymous memory.

The control with no tool listed (arm U): default branch (2 cells) `lr` 26..29 behind its turn, 28..41 four turns later, 8 behind the fold and behind Pi's end, and in 2 to 3 files; `la` 31..33, then 87..98 behind the fold, since the answer is kept. With the clearing (2 cells) `lr` 4..5, then 2 from the fold on; `la` 8, then 12.

### 3. Pi: other sizes of the result, default branch against prototype

| instant | 700 bytes, default branch (1 cell) | 64,000 bytes, default branch (2 cells) | 64,000 bytes, prototype (1 cell) |
|---|---|---|---|
| behind the listed turn | 28 | 18 | 4 |
| four turns later | 44 | 28..31 | 3 |
| behind Eidnara's fold | 16 | 8..16 | 0 |
| behind Pi's end | 15 | 7..13 | 0 |
| 15 s idle | 14 | 7..12 | 0 |
| behind 33 turns of another session | 11 | 5..12 | 0 |

(The count is of the result's second line, which holds the word; of a long result a later write can have taken the rest.)

### 4. OpenCode 1.19.6: the daemon's memory (2 cells a build)

| instant | lr: default branch → prototype | la | lg | ur | ua | ty |
|---|---|---|---|---|---|---|
| before the first turn | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |
| behind the listed turn | 15..17 → 3 | 14 → 4 | 8 → 3 | 0 → 0 | 0 → 0 | 0 → 0 |
| four turns later | 29..30 → 3 | 29..35 → 3 | 12..13 → 3 | 27..36 → 4 | 46..49 → 10 | 34..37 → 7 |
| behind Eidnara's fold | 5..9 → 0 | 4..17 → 0 | 4..6 → 0 | 8..12 → 2 | 177..220 → 20..22 | 130..143 → 16..17 |
| three turns behind the fold | 5..9 → 0 | 3..15 → 0 | 4..6 → 0 | 8..12 → 2 | 163..189 → 22..24 | 115..123 → 14 |
| 15 s idle | 5..8 → 0 | 3..14 → 0 | 4..5 → 0 | 8..11 → 2 | 147..167 → 22..24 | 105..112 → 14 |
| behind 30 turns of another session | 2..5 → 0 | 3..5 → 0 | 3..5 → 0 | 5..8 → 2 | 78..82 → 20..22 | 48..51 → 12..13 |

Below the daemon's own directory of the data root `lr`, `la` and `lg` stood in 0 files at every instant, `ur` in 2 to 3. OpenCode's server was not ended in these cells, so no row of the route's end stands here.

### 5. The host's side, for scale (Pi's own process, default branch, 7 cells)

`lr` 31..35 behind the listed turn, 38..46 four turns later, 10..18 behind the fold, 7..13 three turns behind it. This is the harness, where the statement says the content stays.

**What a pass leaves unestablished.** The fixture daemon, not `eidnara-host` from a payload. A scripted model. One listed result a cell. No core was made: this host pipes cores to `systemd-coredump` and holds every process to a core limit of 1 byte, so "would hold" is the scan's reading of `coredump_filter` and of each mapping's flags after core(5). The counts of freed copies depend on what the allocator reuses; the ranges are over 1 to 7 cells and are no bound.
