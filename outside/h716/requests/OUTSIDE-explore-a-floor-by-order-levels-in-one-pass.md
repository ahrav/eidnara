OUTSIDE explore: a count from the clock and a floor by order: a host that kept nothing is level in one pass (prototype, measured beside the tip)

## What I need

Nothing. This is an outside seat's finding for the lead: an idea of the lens with its prototype and its measurement.

## What I have

Seat h716 (explore, fields), for the first clause of the source's statement O4.2, "a host that kept no list of its references brings them level with the store in one pass". Filed 13:27 UTC on 2 January 2027. The finding `OUTSIDE-explore-a-lost-count-levels-nothing.md` holds what the tip gives such a host; this one holds the idea and what it costs.

**The idea, and where it comes from.** A host that lost its list is a new incarnation of a peer that forgot, and other fields let a new incarnation take the old one's place in two moves that need no memory on the peer's side.

1. The numbering comes from a clock. TCP takes a connection's first sequence number from a clock so that a host that restarted stands above every segment of its earlier life. Here: the host's `order` is the microseconds of its clock, never below the last it sent.
2. The other side keeps one number for the peer, below which everything is of a life that is gone. A log calls it the low-water mark; NFSv4's server drops a client's state at the client's new boot verifier; Kafka's broker fences a writer's earlier epoch. Here: a floor by `order` for one principal of one workspace. The host hands in every record that the reader may read, at orders from a number X on, and then hands in the floor at X. The store ends each reference of that principal that was handed in below X, and from then on a hand-in below X that would take effect is answered as for a key that stands retired.

So the pass needs no list, no journal, no Find and no key of a record that is gone. Nearest earlier work: h568's pass with its end, by marks kept in the daemon's memory for a host that kept its orders (an end answers `missing` where the daemon restarted inside the pass); h568 named "one operation that ends every reference of a principal below an order" and did not build it. The floor holds nothing in memory: its criterion is the order that each reference's row already stores, and the floor itself is a row.

**The prototype.** Branch `eid-outside/eid-1/outside-h716-fields`, head of the product's change `46cbfaa6d7` (cut at the tip `41390cbc65`): 67 added lines in `crates/daemon/src/kernel_routes/reference.rs` and 24 in `crates/kernel/src/envelope.rs` (one read through the scope's index with `source_revision < ?`). No line of the gateway and no crate of the contract changes: the prototype carries the floor as a `refer` of the reserved key `eidnara.floor` with no field, whose row's order is the floor. Its answers through the gateway as it stands: `written(eidnara.floor,0)`, the floor stands as sent, also sent again; `changed(eidnara.floor,1)`, more than 10,000 references were below it and this commit ended 10,000, send it again; `changed(eidnara.floor,0)`, a higher floor stands; a `retire` of the key takes the floor back. A change for landing would give it a form and a word of its own. The rule is held by a test on real processes that runs with the suite (`a_floor_ends_what_a_pass_did_not_hand_in_and_refuses_the_earlier_incarnation`, whose expected words are the contract's, worked by hand), and the runs below are ignored tests that print.

**The runs.** Real processes (`eidnara-host` as daemon and as `gateway`, a data root each, a made-up host, no model); host x86_64, 96 cores, xfs over NVMe. Two host programs kept aside, both release profile with debug assertions: the tip's (sha256 `470c5607…576f4`) and the prototype's (`8c829cd6…0677` at `46cbfaa6d7`; the series of 13:01 UTC used its first form at `e0d2b3a4e2`, `82606252…1613`, which differs in where a hand-in below the floor is judged). One test program drives both (`H716_HOST_BIN`). Commands: `~/research/outside/series-m.sh`, `series-m2.sh`, and

    H716_ARM=<arm> H716_HOST_BIN=<program> CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test portable_build h716_ -- --ignored --nocapture --test-threads=1

**A. The four hosts of the other finding, behind one pass** (seven records of history; differs = old fields still found + dead references + open records not named + records not found by their own word):

    host                 numbering      writes  differs behind the pass   what it still takes to differs=0
    A no list            tip, anew        6       8                        2 retires `changed`; then 65 more writes by climbing
    A no list            tip, kept        6       2 (two dead)             a Find that names both dead, 2 retires
    A no list            tip, clock       6       2 (two dead)             the same
    A no list            proto, clock     6+1     0                        nothing
    B half a list        tip, anew        7       7                        1 retire `changed`; 58 more writes
    B half a list        tip, clock       7       1 (one dead)             a Find that names it, 1 retire
    B half a list        proto, clock     7+1     0                        nothing
    C two names          tip, anew        6       9                        6 retires `changed`; 48 more writes
    C two names          tip, clock       6       9 (six old names, three old fields)  a Find that names all six, 6 retires
    C two names          proto, clock     6+1     0                        nothing

The +1 is the floor, one send, `written(eidnara.floor,0)`. Where no floor was handed in, the prototype answers as the tip: the 143 rows of the hosts A to D are equal on both programs, times and clock orders aside.

**B. Late sends of the incarnation that is gone** (behind the pass and the floor; on the tip behind the pass):

    late-refer k-deleted 1010 (above its last order)   tip written(k-deleted,1)   proto missing
    late-refer k-never   1011 (a key that never stood)  tip written(k-never,1)     proto missing
    late-refer k-level   1012 (its reference stands)    tip changed(k-level,1)     proto changed(k-level,1)
    the same behind a restart of the daemon             -                          proto missing

On the tip the late hand-in of a record that is gone stands as a dead reference that no pass of the host names (`dead=k-closed,k-deleted,k-never`). On the prototype differs stays 0, also behind the restart. A second pass of a host that lost everything again, with one more record deleted meanwhile: 5 of 5 `written`, the floor `written` in one send, differs=0.

**C. A pass over many records**, clock orders, the deleted records' keys ahead of the others in byte order (`d-`) unless said:

    size (live, dead)   program   first hand-ins      the pass (all `written`)        dead behind the pass   the end
    2,000   200   tip     9.6 to 10.7 s (3 runs)  24.02, 24.19, 24.16 s           200   three Finds of a reader's word, 96 retires: 104 dead stand
    2,000   200   proto   9.9 to 10.2 s (3 runs)  24.09, 24.30, 24.36 s           200   the floor, 1 send, 35 to 50 ms: 0 dead stand
    2,000   200   tip, keys behind (`z-`)         24.30 s                         200   three Finds name 32 live each and no dead one: 200 dead stand
    2,000   200   proto, keys behind              23.85 s                         200   the floor, 1 send, 51 ms: 0
    20,000  2,000 tip     110.0 s                 242.5 s (12.1 ms a record)      200 of 200 sampled   three Finds, 96 retires: 190 of 200 sampled stand
    20,000  2,000 proto   111.6 s                 243.1 s                         200 of 200 sampled   the floor, 1 send, 378 ms: 0 of 200 sampled
    500     25,000 proto  129.8 s                 6.3 s                           100 of 100 sampled   the floor, 3 sends (two `changed(eidnara.floor,1)`), 2.42 s: 0 of 100 sampled

The same build against itself: the tip's pass of 2,000 moved between 24.02 and 24.30 s over four runs (1.2 percent) and the prototype's between 23.85 and 24.36 s (2.1 percent), so the floor's one look at each hand-in is not visible in the pass. The prototype's final program (`46cbfaa6d7`) was measured again beside the tip at 13:23 UTC; those rows stand in the result table. The floor ends a dead reference in 0.1 to 0.25 ms (35 to 50 ms for 200, 378 ms for 2,000, 2.42 s for 25,000), against about 9.5 ms for one `retire` of one key (by the difference of the rows with six and with two retires, 60.8 and 22.9 ms, each with the same Finds of the run around them), and it needs no key.

What the tip's own way does at this size: a Find of a word that every reference holds names 32 results in the keys' byte order, so with the dead keys ahead each Find of that word shows the reader 32 results of which the host's fetch passes none, seven Finds long; and with the dead keys behind, no Find of it ever names a dead reference, and the README's "until then it stands" has no end.

**What the idea costs, and its limits.**

- The pass is an overwrite a record: 11.9 to 12.6 ms each on this host, 24 s at 2,000 and 243 s at 20,000, at every restart of a host that keeps nothing. A first hand-in is 4.4 to 5.1 ms. The registry's order is the row's `source_revision`, which the store never changes in place, so a hand-in equal in revision and fields at a higher order is a new stored revision. A host that keeps its list pays none of this; the floor is for the host that does not.
- A floor speaks for one principal of one workspace, not for one host. Two hosts that keep their keys apart under one principal would end each other's references; a form for landing has to name the set that the floor speaks for (a key prefix, or a name of the host).
- A host whose clock is behind the floor is answered `missing` at every hand-in until its clock has passed it. It is told, and nothing is changed; it is TCP's quiet time.
- The rows of the ended references stay in the store, as behind any `retire` (h568's finding on the copy's history holds here too).
- Not run: the daemon killed inside a floor's commit; two gateways inside one pass; a Find while a floor commits; a floor under a binding that reaches no memory; more than one principal.

**What a ticket would add.** A form of `write` for `host_references` that carries the order alone and names its set; its capability in Bind; the word for "in part"; case files for the four hosts; the sentence for the host that keeps nothing (the count from the clock), which needs no change of the build and stands in the other finding. Candidate sentence for the contract's paragraph on a `reference` source: "A host that kept no list hands in each record that the principal may read, at orders from one that it takes from its clock, and then ends the pass at that order: the provider then holds no reference of that principal that the pass did not hand in."

**For and against O4.2, first clause.** For, on the prototype: every cell above is level behind one pass. Against, on the tip: each row of table A that is not 0, and the rows of table C in which dead references stand behind the pass and behind three Finds.
**Added 13:47 UTC, three runs more and the checks.** (1) What the floor leaves of the text that it ends, by the suite's own scan of the data root (`data_files::scan`), behind the pass and the floor: `proto2` A, B and C alike, `deadword=0,closedword=0,salaryband=0,oldquay=0,oldbusy=0,levelword=2` (places of each word; `levelword` is of a reference that stands, and shows that the scan sees); the tip at the same point, where the floor's key is a key as any other, A `deadword=2,closedword=2,...,levelword=3` and C `deadword=3,closedword=3,salaryband=3,oldquay=3,oldbusy=3`. So the floor takes the words of what it ends out of the store as a `retire` does, and on the tip the field that host C no longer permits stands in three places behind its pass. (2) The store's own loss (`h716_s_`): the operator deletes the workspace's memory under a running daemon; every record again at the orders of the host's list is `missing` six times, at a count begun anew `missing` six times, and at the clock's orders `written` six times, with the floor behind them differs=0. (3) Host B on `proto2`: `retire-by-list k-closed 1005 written`, the pass, the floor in one send, differs=0 in 8 writes. The checks at `33c8f65d38`, each with exit 0: format, the two `forbid` scripts, clippy over the workspace, the whole target `portable_build` (88 passed, 13 ignored), `portable_gateway host_references` (23 passed), `workspace_lifecycle` (274 passed), `--lib kernel_routes` (204 passed), the kernel's tests (1,559 passed, 9 ignored) and `cargo doc` under `-D warnings`. The branch's head is `235d75d39d`; its later commits change the test file and add `outside/h716/` alone.
**Added 14:02 UTC, two cells that stood under "not run".** Run `h716_f_` on `proto2`, 100 live records and 12,000 deleted ones: the pass through two gateways, 100 of 100 `written`; the floor's first send ends 10,000 and answers `changed(eidnara.floor,1)`, with 20 of 120 sampled dead standing and the live records found; the daemon is stopped and started; the floor again is `written(eidnara.floor,0)` in one send, 0 of 120 sampled dead stand, and a late hand-in of a dead key at order 5 is `missing`. Still not run: the daemon killed inside a floor's commit; a Find while a floor commits; more than one principal.
**Added 14:24 UTC, one line on the price.** The other finding's addition of 14:22 UTC measures a second count that needs no memory, the record's own stamp: its pass is the contract's equal send, 2.3 ms a record and no overwrite, against the 12.0 ms of the pass at the send's clock in the same runs. A floor by order cannot follow that count, since an unchanged record keeps its old order; so the floor's pass is the dearer of the two, and what it buys is that the dead references end in the pass itself and that a late send of the earlier incarnation is refused.
**Added 14:55 UTC, the pass at under half its price, by a third form of the prototype** (`be757b6413`; its table is `OUTSIDE-explore-result-table-3.md`). The tip cuts the store's log behind every hand-in that takes another's place, so that no earlier text stays there. The pass of a host that kept nothing hands in the fields that stand, so it pays that cut 2,000 times for text that the new row holds again. PostgreSQL leaves its indexes alone at an update that changes no indexed column; the same thought here, in eight lines of `refer`: a hand-in whose fields are those that stand owes no truncation of the log, and a hand-in that changes a field, and every `retire`, owe it as before. Measured at 2,000 records, four runs of this form beside one of the tip and one of the second form in the same series: the pass at the clock's orders takes 10.84 to 11.12 s, 5.4 to 5.6 ms a record, against 24.09 s and 24.14 s; the answers of every run of the rule are equal to the second form's; the suite's scan finds no word of an ended or a changed hand-in behind the pass and the floor. While the pass runs the store's files grow by 21.4 to 21.6 MB against 9.3 to 9.4 MB, until the floor's commit cuts the log. A test that runs with the suite holds where the words leave, and a build in which no `refer` owes the cut fails it. The landed suites that touch references pass on this form (part 3 lists them). So the floor's pass stands at about 2.4 times the pass at the records' own stamps (4.4 to 4.6 s) and no longer at five times.
