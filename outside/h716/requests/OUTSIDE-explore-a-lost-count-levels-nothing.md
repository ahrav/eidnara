OUTSIDE explore: a host that lost its count with its list changes nothing by its one pass, and its retire of a dead reference takes nothing out

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h716 (explore, fields), for the source's statement O4.2. Filed 12:49 UTC on 2 January 2027. A run against the statement, not a fault of the build: every answer below is the one that `docs/portable-contract.md` gives. What the run shows is that the statement's "one pass" holds on the tip only for a host whose count of orders outlived its list, and that no page says so to the host that keeps nothing.

**The run.** Default branch at `41390cbc6598192a1b0969810e7de421b24ae880`; my branch `eid-outside/eid-1/outside-h716-fields` at `3a6d6c2a05`, which adds one test file and changes no line of the product. Real processes: this checkout's `eidnara-host` as daemon and as `gateway`, under a data root of the run's own, a made-up host, no model. Host x86_64, 96 cores. Command:

    CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test portable_build h716_ -- --ignored --nocapture --test-threads=1

Its rows, whole: `~/research/outside/records/tip-abcd-run1.tsv` (143 rows; on the branch under `outside/h716/records/` at my end). One run of each cell; the answers do not depend on timing.

**The history that every host below starts from** (binding of version 2, workspace `ws-h716`, principal `reader-1`, sources `memory` and `host_references`): seven records handed in once each at the orders 1001 to 1006 and 50000, one of them (`k-regranted`) retired at its order. Then the records change while the host is away: `k-fields` loses the field `salaryband`, which the host no longer permits, and its field `oldquay` becomes `newquay`; `k-busy` changes a field; `k-rev` has a new revision; `k-deleted` is deleted; `k-closed` is closed to the reader; `k-regranted` is granted again; `k-new` is created. The host then restarts with no list (A), with half of it (B), or with a new form of its keys (C), and hands in every record that the reader may read, at its next orders. Its count is `kept` (it goes on at 50001), `anew` (it fell back with the list and begins at 1) or `clock` (the microseconds of its clock).

**What I saw, host A, count `anew`, word for word** (key, order sent, answer):

    pass  k-busy       1  changed(k-busy,1)
    pass  k-fields     2  changed(k-fields,1)
    pass  k-level      3  changed(k-level,1)
    pass  k-new        4  written(k-new,1)
    pass  k-regranted  5  missing
    pass  k-rev        6  changed(k-rev,1)
    behind-pass  writes=6  differs=8  old_fields=oldquay:k-fields,salaryband:k-fields,oldbusy:k-busy  dead=k-closed,k-deleted  out=k-regranted  own_word_finds_not=k-busy,k-fields
    retire-named  k-closed   7  changed(k-closed,1)
    retire-named  k-deleted  8  changed(k-deleted,1)
    behind-retire-named  writes=2  differs=8  (the same eight)

So behind the pass and behind the README's retire of what a Find names, 8 things differ from the host's records: a Find of `salaryband` and of `oldquay` still names `k-fields` (a field that the host no longer permits is still found), a Find of `oldbusy` names `k-busy`, the references of the deleted and of the closed record stand, the record that was granted again is named by no Find, and two records are not found by their own new words. Five of the six hand-ins changed nothing. `changed(k-level,1)` names the pair that the host sent, for a reference that is level: from the answer the host cannot tell a level reference from one with old fields.

**The same host with a count that stands above** (`kept`, and `clock` alike): six hand-ins, each `written`; behind the pass differs=2 (`dead=k-closed,k-deleted`); the two retires of what a Find names, each `written`; differs=0. Eight writes in all.

**The contract's way out, counted.** "Such a host sends its next `refer` or `retire` of the key at an `order` above every order that it can have sent for it" (Write's request), and no answer names an order. A host that knows no order it sent can only climb. Mine doubled the order of each send that was not `written` until it was: 7 to 9 sends a key against the last orders 1001 to 1006 and 16 against 50000; 65 writes and 239 ms for seven keys, where the host with a count above needed 8 writes. Behind the climb differs=0.

**Host B** (half a list): the listed half is level by the list (`retire-by-list k-closed 1005 written`), and the lost half is as host A's: count `anew` differs=7 behind the pass, `kept` and `clock` differs=1 and 0 behind the one retire.

**Host C** (every record handed in again under a new form of its key, nothing kept of the old keys): the pass is `written` at every count, since a new key has no order; then both names stand, 12 references for 6 records, and a reader's Find of the word with `limit` 4 names

    find-limit-4  k-busy,k-closed,k-deleted,k-fields  [{"freshness":"stale","outcome":"complete","source":"host_references"}]

four old names and no live one, under `complete`. The host's fetch shows each gone, and it retires them: count `kept` and `clock`, six times `written`, differs=0; count `anew`, six times `changed`, differs=9, and the same Find names the same four. Until that host climbs (7 to 13 sends a key, 48 writes), this reader's Find of four shows nothing of six records that exist.

**Host D** (never hears an answer), one world: a hand-in sent again equal is `written`; sent again at an order below, `changed(k-new,1)`; a `retire` that took effect and is sent again below its order is `written(k-deleted,1)`, and one that never arrived and is sent again below is `changed(k-closed,1)`: the host whose order went with the answer tells the two apart, and must then go above.

**Where it stands in the code.** `crates/daemon/src/kernel_routes/reference.rs`: `refer` answers `Stands` or `Retired` where `refer.order <= order`, and `retire` answers `Stands` where `order > retire.order`; both answers hold the order that stands (`Answer::Stands { revision, order }`, `Retired { order }`). `crates/portable-gateway/src/write.rs`, `hand_in`, reads that order (`told["order"]`), checks it, and leaves it out of `changed` and `missing`. D140 has the reason: "to add no word and no member to an answer".

**The sentences.** None is contradicted word for word. Three lean on a count that the host must keep when it keeps nothing else, and none says so: the README's "A host that kept no list of those retires each one that a Find names and whose record its own fetch shows to be deleted or out of the principal's reach" (for the host of row A `anew` that retire is `changed` twice); the README's "the host hands each record in again and retires again what it retired since"; and the contract's "the fields of a later hand-in take the place of the earlier ones" (they do at a higher order alone, and `salaryband` stood). The contract's own rule for the fallen count ("above every order that it can have sent for it") cannot be followed by a host that has no record of what it sent.

**What I would change, small.** Either of two, and the first costs no line of the build.

1. One sentence for the host that keeps nothing, in the contract's paragraph on `order` and in the README's paragraph on a store put back: such a host takes `order` from its clock, as microseconds since 1970 (today about 1.8e15, below 2^53-1 until the year 2255), never below the last one it sent. It is the way TCP takes a first sequence number from a clock so that a restarted host stands above its earlier incarnation. The rows `clock` show it: every cell that is level for `kept` is level for `clock`, with the same sends. Its limits: a clock that is set back is a count that fell back, for as long as it stays behind; and two programs of one host are judged by two clocks.
2. Or the answers `changed` and `missing` of a `write` of `host_references` name the order that stands. The daemon's answer holds it already and the gateway drops it. The climb of 7 to 16 sends a key is then one send a key.

A prototype of a third way, one stored number by which a pass ends what it did not hand in, follows as a finding of its own with its measurement.

**Added 13:32 UTC, four things, each from a run that stands in `~/research/outside/records/` (`tip-xe-run1.tsv`, and a second run of each, equal in every word).**

The top of the range. A host that takes "above every order that it can have sent" at its letter has one number that is surely above, 2^53-1. The contract warns of it ("and leaves room below 2^53-1"); the run shows what the warning is about:

    refer-at-the-top         k-busy    9007199254740991  written(k-busy,1)
    refer-later-fields       k-busy    9007199254740991  changed(k-busy,1)
    refer-above-the-top      k-busy    9007199254740992  malformed_request
    retire-at-the-top        k-busy    9007199254740991  written(k-busy,1)
    refer-behind-the-retire  k-busy    9007199254740991  missing
    refer-under-a-new-key    k-busy-2  1                 written(k-busy-2,1)

One hand-in at the top, and the key takes no later field and, once retired, no hand-in at all for as long as the store stands; the record comes back under another key alone. A `retire` at the top is the one send of such a host that is safe when it lands (it takes out what stands at any order and moves no order), and the one that is not safe when it lands late: `retire-at-the-top k-level written`, `refer-behind-it k-level 1002 written`, `retire-at-the-top-again k-level written`, and a Find of the later field names nothing.

Two programs of one host with two clocks, the second two seconds behind the first: the second program's later field is `changed(k-fields,1)` 10 ms and 1,015 ms behind the first program's hand-in and `written` at 2,119 ms. For the length of the difference the later change loses, and the host is told so. That is the limit of the count from a clock, in a number.

A correction of a figure: the 239 ms of the climb holds the run's own Finds behind it (about ten); the 65 writes are the climb's alone.

The prototype that the last sentence above names is filed as `OUTSIDE-explore-a-floor-by-order-levels-in-one-pass.md`.
**Added 14:22 UTC, a third place to take the count from: the record itself, with its run and its measurement.** `make` decides by the time of a file and HTTP by `Last-Modified`: the version clock belongs to the thing, not to the one who sends it. A host that takes each `order` from the stamp of the state that it hands in (the last change of the fields that it hands in or of the grant, in microseconds) has no count to lose, and its pass is the contract's own equal send for every record that did not change: "The one that stands, sent again equal in every member, answers `written`", with no overwrite. Run `h716_n_` on the tip, the history of the hosts above, twice, equal: first pass `written(k-busy,1)` at 60001, `written(k-fields,1)` at 60002, `written(k-level,1)` at its old order 1001, `written(k-new,1)`, `written(k-regranted,1)`, `changed(k-rev,1)` at its old order 1003 (a new revision alone, which "asks for no new `refer`"); differs=2, the two dead; their retire at the clock's order, `written` twice; differs=0; a second pass, as behind a second restart, the same six answers and differs=0. Measured at 2,000 records, two runs on each program (`~/research/outside/series-m3.sh`): the pass at the records' own orders, every answer `written`, takes 4.54 to 4.68 s, 2.3 ms a record, and the store's files grow by 3.1 to 3.2 MB; the pass at the send's clock behind it takes 23.97 to 24.22 s, 12.0 ms a record, and they grow by 9.2 MB. So of the two counts that need no memory, the record's own stamp costs a fifth of the send's clock at each restart and rewrites nothing that did not change; it needs a host whose records carry such a stamp, and a `retire` still takes the clock's order. It leaves the dead references standing as the other does, and the prototype's floor cannot follow it, since an unchanged record keeps its old order: it goes with a listing or with the README's way, and the floor goes with the send's clock.
