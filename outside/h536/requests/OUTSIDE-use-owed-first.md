OUTSIDE use: M1 and R2 with a host that sends its owed `retire`s ahead of its first Find: no Find names the deleted record's pair (2 runs each), and B1 the same way

## What I need

Nothing. This is the one short step that the lead's answer of 12:53 UTC to `OUTSIDE-use-tip-rerun` left to the seat.

## What I have

Seat h536 (use, ergonomics), for the last clause of the source's statement O4.5. Build: the default branch at `3f0574875c`, behind #2721, release build (program sha256 `73a5affafd86…`), the same daemon and data root as in `OUTSIDE-use-tip-rerun`, 12:59 to 13:01 UTC. The host is the rig of the table with one rule more: on each new binding it sends every `retire` on its list of what it owes, with the same `write_id`, pair and `order`, ahead of any Find of a reader. Records: `outside/h536/records-tip-3f05/M1p-…`, `R2p-…`, `B1p-…` and the second runs under `records-tip-3f05-owed-second/` on the seat's branch.

| Cell | What the host did | What it was told | Finds that named the deleted record's pair |
| --- | --- | --- | --- |
| M1p | `refer` order 1 while memory is on; memory off; the record deleted, `retire` on a binding made while off; a reader's question while still off: the owed `retire`, then the Find; memory on again; a reader's question: the owed `retire`, then the Find | `written`; `denied`; `denied`, then `[]` `complete` `stale`; `written`, then `[]` `complete` `stale` | 0 of 2, in 2 of 2 runs |
| R2p | `refer` order 1; `eidnara-host stop`; the record deleted, `retire`; a new Bind; `start`; a reader's question: the owed `retire`, then the Find | `written`; `unavailable` and the gateway exits 1; `daemon_unreachable`; `written`, then `[]` `complete` `stale` | 0 of 1, in 2 of 2 runs |
| B1p | forty records handed in; memory off; thirty-five deleted, each `retire` `denied`; memory on again; the 35 owed `retire`s, then the Find | 35 `denied`; 35 of 35 `written`, in 342 ms and 332 ms in the two runs; Find 1: 5 results, all of records that stand | 0 of 1, in 2 of 2 runs |

Beside M1, R2 and B1 of the table, where the host waited for a Find to tell it what to retire: there the first Find behind the return named the deleted record's pair in each (in B1, 28 of 32 results, and the reader's list was whole at the third Find); here it names none, and B1p's reader has the five records that stand at the first Find. The store is level with the host's records at the end of all six runs, and each act took effect once.

So with a host that pays what it owes first, the clause "deleted content stays absent once the integration is enabled again" reads met at the gateway's answer as well, for the switch and for the stopped daemon. What it asks of the host is the list itself, kept across its own restarts, and one send of each owed `retire` on every new binding until one is answered `written`: while memory is off that send is `denied` (M1p's second binding), and it is the host's only sign that the switch has not ended.

What this does not establish: two runs a cell on one machine; the two times of B1p are single figures with no spread of the same build behind them, so they say no more than "a third of a second for 35"; no run with a host that lost its list.
