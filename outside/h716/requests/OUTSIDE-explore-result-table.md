OUTSIDE explore: result table, part 1 of 3 (the runs and their rows)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h716 (explore, fields), for the source's statement O4.2. Part 1 holds the runs; part 2 (`OUTSIDE-explore-result-table-2.md`) holds what stands for and against the statement, the sentences, the bet's expectations, the limits and the checks; part 3 (`OUTSIDE-explore-result-table-3.md`), filed later, holds the prototype's third form. Whole rows: `~/research/outside/records/*.tsv`, and on the branch `eid-outside/eid-1/outside-h716-fields` under `outside/h716/records/`.

**Setting of every run.** Default branch at `41390cbc6598192a1b0969810e7de421b24ae880` (its tip at 12:22 UTC on 2 January 2027). Host x86_64 by `uname -m`, 96 cores, 369 GiB, xfs over NVMe. Real processes: `eidnara-host` as daemon and as `gateway`, a data root of each run's own, the suite's development payload, a made-up host in `crates/daemon/tests/portable_build/h716_fields.rs`, no model. Two host programs kept aside, both the release profile with debug assertions (a plain release build refuses the development payload): `tip` = the tip's build, sha256 `470c5607…576f4`; `proto` = the prototype at `e0d2b3a4e2` (`82606252…1613`) and `proto2` = its final form at `46cbfaa6d7` (`8c829cd6…0677`). Binding: version 2, workspace `ws-h716`, principal `reader-1`, sources `memory` and `host_references`. The command of a run:

    H716_ARM=<arm> H716_HOST_BIN=<program> CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test portable_build <run> -- --ignored --nocapture --test-threads=1

**The history of the hosts A to D, P, S and X.** Seven records handed in once each at the orders 1001 to 1006 and 50000; `k-regranted` retired at 1006. Then, with the host away: `k-fields` loses the field `salaryband` and changes `oldquay` to `newquay`; `k-busy` changes `oldbusy` to `newbusy`; `k-rev` is at revision 2; `k-deleted` is deleted; `k-closed` is closed to the reader; `k-regranted` is granted again; `k-new` is new. `differs` counts: old fields that a Find still finds, keys that stand though their record is gone or closed, open records that no Find names, and standing records that their own new word does not find.

### A. One pass of a host that kept no list (run `h716_a_`), tip; equal on `proto`

    numbering  the pass (key order: busy, fields, level, new, regranted, rev)                            differs  then
    kept       written x6 (orders 50001 to 50006)                                                        2        retire of what one Find names: written(k-closed,1), written(k-deleted,1); differs=0; 8 writes
    anew       changed(k-busy,1) changed(k-fields,1) changed(k-level,1) written(k-new,1) missing changed(k-rev,1)   8        retires at 7 and 8: changed(k-closed,1), changed(k-deleted,1); differs=8; climb by doubling: 16, 9, 9, 8, 8 sends (refer), 8, 7 (retire) = 65 writes; differs=0
    clock      written x6 (orders about 1.8e15)                                                          2        as kept; differs=0; 8 writes

The eight of `anew`: `old_fields=oldquay:k-fields,salaryband:k-fields,oldbusy:k-busy dead=k-closed,k-deleted out=k-regranted own_word_finds_not=k-busy,k-fields`. Every Find's report of the source: `[{"freshness":"stale","outcome":"complete","source":"host_references"}]`.

### B. Half a list (`h716_b_`), tip; equal on `proto`

The kept half names `k-busy`, `k-closed`, `k-fields`. `retire-by-list k-closed 1005 written(k-closed,1)` at every numbering. Then the pass as in A. Behind it: kept differs=1 (`dead=k-deleted`), one retire `written`, 0; anew differs=7, the retire at 7 `changed(k-deleted,1)`, climb 58 writes, 0; clock differs=1, one retire `written`, 0.

### C. Two names (`h716_c_`), tip; equal on `proto`

The host hands every open record in under `v2/<key>` and keeps nothing of the old keys. The pass is `written` x6 at every numbering (a new key has no order). Behind it differs=9 at every numbering: six old names stand beside six new ones, and three old fields are found. A Find of the common word with `limit` 4: `k-busy,k-closed,k-deleted,k-fields`, `complete`, `stale`: four old names, no live one. The retire of what a Find names: kept and clock `written` x6, differs=0 (12 writes); anew `changed` x6, differs=9, climb 13, 7, 7, 7, 7, 7 sends = 48 writes, 0.

### D. Answers that were not heard (`h716_d_`), tip; equal on `proto`

    refer-unheard            k-new      50001  written(k-new,1)
    refer-again-equal        k-new      50001  written(k-new,1)
    refer-again-below        k-new      1      changed(k-new,1)
    refer-again-above        k-new      clock  written(k-new,1)
    retire-unheard           k-deleted  1004   written(k-deleted,1)
    retire-again-equal       k-deleted  1004   written(k-deleted,1)
    retire-again-below       k-deleted  1      written(k-deleted,1)
    retire-lost-again-below  k-closed   1      changed(k-closed,1)      (the first send never arrived)
    retire-lost-again-equal  k-closed   1005   written(k-closed,1)
    refer-daemon-away        k-fields   50002  unavailable
    refer-daemon-back-below  k-fields   2      changed(k-fields,1)
    refer-daemon-back-equal  k-fields   50002  written(k-fields,1)

### X and E. The top of the range, and two clocks (`h716_x_`, `h716_e_`), tip; two runs each, equal

    refer-at-the-top         k-busy    9007199254740991  written(k-busy,1)
    refer-again-equal        k-busy    9007199254740991  written(k-busy,1)
    refer-later-fields       k-busy    9007199254740991  changed(k-busy,1)
    refer-above-the-top      k-busy    9007199254740992  malformed_request
    retire-at-the-top        k-busy    9007199254740991  written(k-busy,1)
    refer-behind-the-retire  k-busy    9007199254740991  missing
    refer-under-a-new-key    k-busy-2  1                 written(k-busy-2,1)
    retire-at-the-top        k-level   9007199254740991  written(k-level,1)
    refer-behind-it          k-level   1002              written(k-level,1)
    retire-at-the-top-again  k-level   9007199254740991  written(k-level,1)      (a Find of the later field then names nothing)
    first-program                       now              written(k-fields,1)
    second-program, clock 2 s behind, 10 ms later        changed(k-fields,1)
    second-program, 1,015 ms later                       changed(k-fields,1)
    second-program, 2,119 ms later                       written(k-fields,1)

### P. The prototype's pass with its floor (`h716_p_`), `proto2`, beside the same run on `tip`, where `eidnara.floor` is a key as any other

    host  behind the pass (clock orders)  the floor at the pass's first order   behind the floor   writes
    A     differs=2                       written(eidnara.floor,0), 1 send      differs=0          6+1
    B     differs=1                       written(eidnara.floor,0), 1 send      differs=0          1+6+1
    C     differs=9                       written(eidnara.floor,0), 1 send      differs=0          6+1
    tip A differs=2                       written(eidnara.floor,0)              differs=2
    tip C differs=9                       written(eidnara.floor,0)              differs=9

    late-refer k-deleted 1010   proto2 missing              tip written(k-deleted,1)
    late-refer k-never   1011   proto2 missing              tip written(k-never,1)      (tip: dead=k-closed,k-deleted,k-never)
    late-refer k-level   1012   proto2 A, B changed(k-level,1); C missing (its old name was ended)   tip A changed(k-level,1)
    floor-again  (the same order)       proto2 written(eidnara.floor,0)
    floor-below  (one below)            proto2 changed(eidnara.floor,0)
    late-refer k-deleted 1013 behind a restart of the daemon   proto2 missing; differs=0
    second pass of a host that lost everything again, one more record deleted: written 5/5, floor written, 1 send, differs=0 (A, B, C)

The first form of the prototype (`proto`, `e0d2b3a4e2`) answered `missing` to the late hand-in of `k-level` though its reference stood; `proto2` judges a hand-in below the floor behind the key's own row. The rule is held by `a_floor_ends_what_a_pass_did_not_hand_in_and_refuses_the_earlier_incarnation`, which runs with the suite.

### M. A pass over many records by a host that kept nothing (`h716_m_`; `~/research/outside/series-m.sh`, `series-m2.sh`)

First hand-ins at the orders 1 to n+dead; then the pass of the n live records at the clock's orders, every one `written`; then the floor at the pass's first order; then three Finds of the word that every record holds (`limit` 32), with a `retire` of each dead reference that they name. "Dead" is the count of deleted records that a Find of the record's own word still names (of every tenth at 20,000, of every 250th at 25,000). Keys of the deleted records: `d-…`, ahead of the live `r-…` in byte order, or `z-…`, behind them.

    n, dead, keys    arm     first hand-ins  the pass   dead behind pass  the floor                          dead behind floor  three Finds: dead named   dead at the end
    2,000 200 d      tip     10.69 s         24.02 s    200               (a plain key)                      200                32, 32, 32 (96 retires)   104
    2,000 200 d      tip     9.95            24.19      200                                                  200                32, 32, 32                104
    2,000 200 d      tip     9.63            24.16      200                                                  200                32, 32, 32                104
    2,000 200 d      tip     10.01           24.09      200                                                  200                32, 32, 32                104     (13:23 UTC)
    2,000 200 d      tip     10.20           24.12      200                                                  200                32, 32, 32                104     (13:23 UTC)
    2,000 200 d      proto   10.07           24.09      200               written, 1 send, 34.7 ms           0                  0, 0, 0                   0
    2,000 200 d      proto   10.16           24.30      200               written, 1 send, 49.5 ms           0                  0, 0, 0                   0
    2,000 200 d      proto   9.91            24.36      200               written, 1 send, 49.9 ms           0                  0, 0, 0                   0
    2,000 200 d      proto2  10.08           24.24      200               written, 1 send, 51.1 ms           0                  0, 0, 0                   0       (13:23 UTC)
    2,000 200 d      proto2  9.95            23.88      200               written, 1 send, 49.3 ms           0                  0, 0, 0                   0       (13:23 UTC)
    2,000 200 d      proto2  10.21           24.13      200               written, 1 send, 51.8 ms           0                  0, 0, 0                   0       (13:23 UTC)
    2,000 200 z      tip     10.10           24.30      200                                                  200                0, 0, 0 (32 live each)    200
    2,000 200 z      proto   10.01           23.85      200               written, 1 send, 50.7 ms           0                  0, 0, 0                   0
    20,000 2,000 d   tip     109.99          242.47     200 of 200                                           200 of 200         32, 32, 32 (96 retires)   190 of 200
    20,000 2,000 d   proto   111.62          243.08     200 of 200        written, 1 send, 377.7 ms          0 of 200           0, 0, 0                   0 of 200
    500 25,000 d     proto   129.79          6.28       100 of 100        written, 3 sends, 2,422.5 ms       0 of 100           0, 0, 0                   0 of 100

The same build against itself, the pass of 2,000: tip 24.02 to 24.30 s over six runs (1.2 percent), the prototype's two forms 23.85 to 24.36 s over seven (2.1 percent). A first hand-in is 4.4 to 5.1 ms, a hand-in of the pass 11.9 to 12.6 ms. The floor: 0.17 to 0.26 ms a dead reference at 200, 0.19 at 2,000, 0.10 at 25,000 (three commits, two answered `changed(eidnara.floor,1)`). A `retire` of one key: about 9.5 ms (by the rows of C and A with six and with two retires, 60.8 and 22.9 ms). The runs of 20,000 and of 25,000 end with the suite's own check of the gateway's log ("standard error passed 1048576 bytes") behind their last row; the rows are whole.

### K, L, Q, R. Capture (`h716_k_`, `h716_l_`, `h716_q_`, `h716_r_`), tip; K, Q and R twice, equal

    first-offer                    offer=accepted  pieces=1 messages=3  results=taken,expired  kept=harbor=1[c17689@1],ledger=1[9358f6@1]
    all-again-same-session         offer=accepted  pieces=0                                    kept the same
    half-again-same-session        offer=accepted  pieces=0                                    kept the same
    all-again-behind-a-restart     offer=accepted  pieces=0                                    kept the same
    same-text-new-ids              offer=accepted  pieces=1 messages=2  results=taken,expired  kept the same
    all-again-new-session          offer=accepted  pieces=1 messages=3  results=taken,expired  kept the same
    a-new-part                     offer=accepted  pieces=1 messages=1  results=taken,expired  kept +lantern=1[ae6883@1]
    L first-host                   offer=accepted  work  lease_ms=180000      (the host ends with the piece)
    L second-host, same name       offer=accepted; work at 0 s idle, at 10 s work; cancelled: taken; then pieces=1 results=taken,expired kept=harbor=1[c17689@1]
    Q lost-session-fills           accepted_parts=1024  then=unavailable
    Q next-session-same-reader     offer=unavailable  work=idle
    Q another-reader-same-workspace  offer=accepted  pieces=1
    Q another-lost-session         reader-3 to reader-9: accepted_parts=1024 each, then=unavailable; all=8192
    Q a-reader-of-another-workspace  offer=unavailable  pieces=0  kept=harbor=0[]
    R next-session-behind-a-restart  offer=unavailable
    R explicit-write-meanwhile     written
    R lost-name-cancels-a-piece    work, taken; offer-next=unavailable
    R lost-name-refuses-a-piece    work, taken; offer-next=unavailable
    R lost-name-reads-a-piece      work messages=1, taken; offer-next=accepted
