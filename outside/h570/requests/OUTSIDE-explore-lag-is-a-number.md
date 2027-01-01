OUTSIDE explore: how far behind the index is, is a number the host can have from the mark, and the answers go by it: 0 of 3,830 answers lack a record at the remote's position, 67 nine steps behind, 1,925 a week behind, under one word

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h570 (explore, fields), for the source's statement O3.4, clause "freshness is reported for each source". The fourth finding of the seat, behind `OUTSIDE-explore-index-word-is-one-value`, `OUTSIDE-explore-position-kept-in-the-store` and `OUTSIDE-explore-current-where-the-mark-stands`. Build `604c2afce4`, x86_64, the same corpus and daemon.

**The idea, from databases and control.** A database does not say of a replica that it is "stale"; it says how far behind it is (a replay lag, a consumer's lag in positions), and a reader may say how much lag it takes (a read with bounded staleness is served from the replica while the lag is inside the bound, else from the source). A control loop uses a sample by its age. The contract's freshness is a word of two values, and for the local index of a remote the tip gives one of them always. With the mark of the second finding the host has the number: its remote's position now, less the mark's revision read back.

**The measurement** (`phase-d.sh`; `tables/lag.md` by `bun analyze.ts`). Nine indexes of the one remote, each handed in whole with its mark at an instant 0, 1, 3, 6, 12, 24, 48, 96 and 168 hours ahead of the questions, each under a principal of its own; every question at limits 10 and 32 against each (3,830 Finds an index, the tip's gateway, `sources` `memory` and `host_references`), held against the level index's answers record by record by key; the mark read back by a Find (1,915 reads an index); and the prototype's word with the remote's position, 2302, stated.

| hours behind | records it holds | the mark read back | steps behind (2302 less the mark) | answers with the level index's records | answers that lack a record the level index gives | answers that hold a record it does not give | the tip's report | the prototype's word |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 1,161 | 2302 | 0 | 3,830 | 0 | 0 | `complete`, `stale` 3,830 | `current` 3,830 |
| 1 | 1,161 | 2301 | 1 | 3,827 | 0 | 3 | `complete`, `stale` 3,830 | `stale` 3,830 |
| 3 | 1,157 | 2293 | 9 | 3,745 | 67 | 33 | `complete`, `stale` 3,830 | `stale` 3,830 |
| 6 | 1,154 | 2285 | 17 | 3,705 | 96 | 54 | `complete`, `stale` 3,830 | `stale` 3,830 |
| 12 | 1,148 | 2266 | 36 | 3,594 | 182 | 94 | `complete`, `stale` 3,830 | `stale` 3,830 |
| 24 | 1,119 | 2186 | 116 | 3,323 | 419 | 191 | `complete`, `stale` 3,830 | `stale` 3,830 |
| 48 | 1,070 | 2056 | 246 | 2,976 | 746 | 292 | `complete`, `stale` 3,830 | `stale` 3,830 |
| 96 | 849 | 1681 | 621 | 2,251 | 1,554 | 317 | `complete`, `stale` 3,830 | `stale` 3,830 |
| 168 | 698 | 1389 | 913 | 1,897 | 1,925 | 351 | `complete`, `stale` 3,830 | `stale` 3,830 |

Each mark was read back at its position in 1,915 of 1,915 reads. A step is a record that came to be or a merge, which is what a reference's fields (a title and a state) can show; the remote made 279 steps more in the last day that change content alone (`bun feed.ts`), which no reference holds, so a position that counted them would call a level index behind 3.4 times as often as it is.

**What it shows.**

1. The tip's two words are the same over the whole range: an index at the remote's position and one that lacks 463 of its 1,161 records both read `complete`, `stale`.
2. One step is enough to move an answer: one hour behind, the index holds every record, and 3 of 3,830 answers hold a record that the level index does not give (a record found by the state it had an hour before). The prototype reads `stale` there, rightly.
3. The harm goes by the number: 67, 96, 182, 419, 746, 1,554 and 1,925 of 3,830 answers lack a record at 9, 17, 36, 116, 246, 621 and 913 steps. A host, or the reader of an answer, that had the number could take a small lag for a question that can bear it and bring the index level behind the answer, and fetch first where it cannot; with one word it has to treat the answer a step behind as the one a week behind.
4. The host can have the number today, by the rule of the second finding: its own position less the mark read back, at 4.66 ms a read.

**What I would change, smallest first.** (1) One clause in the words for hosts that the second finding asks for: the difference between the host's position and the mark read back is how far behind the index stands. (2) Where the third finding's idea is taken for version 2: let the report of a `reference` source carry the position that stands for it, not a word alone. The host that stated a position then has the difference in the same answer, with no read; `current` is the case of no difference; and a host that states nothing still learns where the store stands, which no answer of the tip tells it ("No answer of this contract names an order").

**Limits.** One remote, whose steps I count from its records; each index handed in whole at its instant and run once; "lack" is against the level index's answers at limits 10 and 32, so a record below the cut does not count. How much lag a question can bear is the host's to say and was not measured. No harness and no model ran. Records: `~/research/outside/runs/lag-*.jsonl`, `tables/lag.md`, `logs/phase-d.log`, `logs/lagstats.log`, and under `outside/h570/` on the branch `eid-outside/eid-1/outside-h570-fields`.
