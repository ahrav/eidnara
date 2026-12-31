OUTSIDE explore: result table, part 3 (what came behind parts 1 and 2)

## What I need

Nothing. This is an outside seat's result table for the lead. Parts 1 and 2 (`OUTSIDE-explore-result-table.md`, `OUTSIDE-explore-result-table-2.md`) were taken at 06:50 UTC as they stood; this part holds the one run that came behind them, so that those two stay as taken.

## What I have

Seat h409 (explore, fields; O3.2). Build and branch as in part 1. The finding that goes with this part: `OUTSIDE-explore-what-the-order-counts.md`.

### D2. A host of two processes, where the late line of a stalled process takes its order at the send (`h409_two_processes`, `H409_FRESH=1`)

As table D of part 1 (two processes with a gateway each, one count for both, one fault, one process may stop for good, every schedule of up to five changes; 223,236 schedules a row), with one thing changed: the line of the process that stopped takes a new order from the host's count when it reaches the store, as a process does that stalled ahead of its send where the order is a count of sends. Wrong ends that the host holds as settled (dead, stale, lost):

| Rule | The late line keeps the order of its change (table D) | It takes its order at the send | Binds a schedule |
| --- | --- | --- | --- |
| landed | 592, 0, 800 | 1,952, 2,732, 800 | 3.03 |
| order named, `retire` with order | 0, 0, 0 | 1,952, 2,028, 240 | 3.03 |
| fence at a write | 40, 0, 20 | 264, 492, 20 | 4.34 |
| fence at a write, and the process that takes over binds anew | 0, 0, 0 | 0, 153, 0 | 4.46 |
| the same, count anew | 0, 0, 0 | 0, 0, 0 | 4.46 |
| fence at the Bind | 0, 0, 0 | 0, 0, 0 | 5.10 |
| fence at the Bind, count anew | 0, 0, 0 | 0, 0, 0 | 5.10 |

Each column was run twice with equal counts (`~/research/outside/two-processes.log` and `.run2.log`, `two-processes-fresh.log` and `.run2.log`).

### B2. One process: every schedule of up to six changes (`h409_schedules`, `H409_EVENTS=6`, `H409_FAULTS=2`)

Table B of part 1 one change deeper, run once (`~/research/outside/schedules-e6.log`; the longest row took 866 s). Wrong ends that the host holds as settled (dead, stale, lost):

| Rule | Keeps count and lines | Keeps count | Keeps neither |
| --- | --- | --- | --- |
| landed | 0, 0, 12,130 of 2,383,633 | 14,841, 0, 12,032 of 2,277,959 | 99,745, 165,300, 5,155 of 5,758,176 |
| order named | 0, 0, 0 of 2,383,655 | 0, 0, 0 of 2,277,565 | 22,539, 23,355, 0 of 3,030,893 |
| fence at a write | 0, 0, 0 of 2,383,655 | 0, 0, 0 of 2,274,347 | 0, 74,020, 0 of 5,638,143 |
| fence at a write, count anew | 0, 0, 0 of 2,383,655 | 0, 0, 0 of 2,274,347 | 0, 0, 0 of 2,274,347 |
| fence at the Bind | 0, 0, 0 of 2,384,686 | 0, 0, 0 of 2,274,773 | 0, 70,526, 0 of 5,572,025 |
| fence at the Bind, count anew | 0, 0, 0 of 2,384,686 | 0, 0, 0 of 2,274,773 | 0, 0, 0 of 2,274,773 |

The host's bounds do not make the table: with two resends and three decisions in the place of one and two (`H409_RESENDS=2 H409_DECIDES=3`, one fault, five changes; `schedules-e5-f1-r2d3.log`) every row of a host that keeps its count has the counts of table B, and the rows of a host that keeps nothing keep their kinds (landed 470, 1,134, 28 of 21,108; each fence 0 dead and 0 lost).

### H, continued. What I tried behind row 16

| # | What I did | What I saw | The count |
| --- | --- | --- | --- |
| 17 | Let the stalled process's late line take its order when it is sent | the first prototype no longer fences it; the fence from the Bind on still does | table D2 |

### J, continued. Against the statement

6. **Where the order is a count of sends, an order cannot keep a stalled process's stale line out.** The first prototype then leaves 1,952 dead and 2,028 stale ends of 223,236, and the landed rule 1,952 and 2,732 where it had 592 and 0. `OUTSIDE-explore-what-the-order-counts.md`.

### K, continued. One more sentence of the documents

| Sentence | Where | What the run says |
| --- | --- | --- |
| "`order` is the host's own count of its hand-ins of the key for that workspace identity and principal, and rises with each new hand-in, also where the revision stays." | `docs/portable-contract.md`, lines 1004 to 1005 | Misleads a host into taking the order at its send. Taken there, the order of a stalled process's line is the highest the host has drawn and its content the oldest (table D2, the right column). An order that is the change's own place keeps that line out |

### What the three parts say together, in one table

| The wrong end | What it needs at the landed rule | What takes it to 0 |
| --- | --- | --- |
| dead (the store names a closed or deleted record) | a hand-in that reaches the store late, and a host that no longer knows the line (it ended, or a second process went on) | a fence from the Bind on; a fence at a write where the process that takes over binds anew; an order on the `retire` where the order is the change's place |
| lost (the store names nothing of an open record) | a `retire` that reaches the store late | the same three |
| stale (the store names earlier fields or an earlier revision) | a count that fell back, or a late line with an order taken at its send | the count anew behind a fence; the order named in the answers where the host keeps its count; an order that is the change's place for the late line |
| a pointer that cannot be handed in (the host knows) | a count that fell back | the count anew behind a fence (1 Bind, 1 send); the order named (2 sends); at the landed rule a new key (2 sends) or `gap + 1` sends |
