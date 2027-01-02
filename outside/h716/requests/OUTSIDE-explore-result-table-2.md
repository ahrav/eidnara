OUTSIDE explore: result table, part 2 of 2 (the store's own loss, for and against the statement, the sentences, the bet, the limits, the checks)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h716 (explore, fields), for the source's statement O4.2. Part 1 is `OUTSIDE-explore-result-table.md`; its setting holds here.

### S. The store's own loss: the operator deletes the workspace's memory under a running daemon (`h716_s_`), tip and `proto2`, equal but for the floor

The host is level first (differs=0, with its list and a count that goes on at 50001). Then `eidnara-host workspace delete-memory --workspace ws-h716 --operator o-1`: exit 0, `{"joined":[],"state":"done"}`. The host is not told. Behind it differs=6 (`out=k-busy,k-fields,k-level,k-new,k-regranted,k-rev`), and the report reads `complete`, `stale` as before. Then every record again:

    at the orders of the host's list (50001 to 50006)   missing x6          differs=6
    at a count begun anew (2 to 7)                       missing x6          differs=6
    at the clock's orders                                written x6          differs=0   (on proto2 with the floor behind them: written(eidnara.floor,0), 1 send, differs=0)

### F. For and against O4.2

First clause, "a host that kept no list of its references brings them level with the store in one pass".

For, on the tip: a host whose count stands above every order it sent (kept apart from the list, or taken from its clock) brings every record that still exists level in one pass (A, B, C, S at `kept` and `clock`: every hand-in `written`).

Against, on the tip, each a case in which the statement was not met:

1. A host whose count fell back with its list (A `anew`): 5 of 6 hand-ins change nothing, differs=8 behind the pass; a field that the host no longer permits is still found.
2. The same host's retire of a dead reference that a Find names (A, B, C `anew`): `changed`, nothing taken out; in C a reader's Find of four names four dead names and no live record for as long as that lasts.
3. The same host behind the operator's delete (S `anew`), and the host that kept its list and hands each record in again at its listed orders (S `listed`): `missing` x6, differs=6.
4. Every host, also with a count above: the references of records that were deleted or closed stand behind the pass (A: 2; C: 6; M: 200 of 200 at 2,000, 200 of 200 sampled at 20,000). What ends them on the tip is a Find that names them: by the keys' byte order that is 32 a Find with the dead keys ahead (104 of 200 stand behind three Finds) and none ever with the dead keys behind.
5. A late send of the earlier incarnation (P, tip): a hand-in of a record that is gone is `written` and stands; no pass names it.
6. A host at the top of the range (X): one hand-in at 2^53-1 and the key takes no later field and, once retired, no hand-in for the store's life.

For, on the prototype (`proto2`): A, B, C and S level behind one pass with its floor, 0 dead at 2,000, 20,000 and 25,000, the late sends refused, also behind a restart of the daemon.

Second clause, "capture keeps what a host handed in".

For, on the tip: parts handed in again under the same session name (all, half, behind a restart of the daemon, behind a lost answer) make no work and leave one record a statement at revision 1; under new ids or a new session name they make work again and still leave one record; a piece lost with its host is given to the next host of that name within 10 s and kept once (K, L).

Against, on the tip: a host that lost its session's name with 1,024 parts waiting is answered `unavailable` to every `offer` of its next session, also behind a restart; `cancelled` and `refused` give no room; at 8,192 a reader of another workspace is refused (Q, R). By the daemon's document that lasts seven days where the queue is asked for work and thirty where it is not.

### G. The sentences

No sentence of the documents is contradicted word for word by a run. Five lean on something that the host must keep when it keeps nothing else, or stop short of the case:

1. README, "A host that kept no list of those retires each one that a Find names and whose record its own fetch shows to be deleted or out of the principal's reach; until then it stands." For a host whose count fell back that retire is `changed` (A, B, C `anew`); and "until then" has no end where no Find names the reference (M, keys behind).
2. README, "the host hands each record in again and retires again what it retired since." Behind the operator's delete a hand-in at the listed order is `missing` (S); the sentence does not say "at a higher order", and the README says elsewhere that the delete keeps each reference's order.
3. Contract, "Such a host sends its next `refer` or `retire` of the key at an `order` above every order that it can have sent for it, answered or not, and leaves room below 2^53-1." A host that lost its list has no record of what it sent, and no answer names an order; the one number surely above is the top (X).
4. Contract, "the fields of a later hand-in take the place of the earlier ones." At a higher order alone; `salaryband` stood behind the pass of A `anew`.
5. Contract, the action for `unavailable`, "where parts of this host session wait, ask for `work` and hand back its results ahead of sending the `offer` again." It has no word for the session none of whose parts wait (Q).

### H. Against the bet's four expectations

1. Found. The count of sends: 7 to 9 a key by doubling against the last orders 1001 to 1006, 13 to 16 against 50000; 65, 58 and 48 writes of climbing for A, B and C, behind a pass and retires that changed nothing or little; a host with a count above needs 8, 8 and 12 writes in all.
2. Found: A, B, C and S level at `clock` for every record that exists, the dead standing. Its price, an overwrite a record at each restart, 11.9 to 12.6 ms, is measured (M).
3. Found for the four hosts, the restart of the daemon inside, the late sends and a second loss; the spread of the same build is stated. Not run: a restart of the host inside the pass as a case of its own (the second pass stands for it), the daemon killed inside a floor.
4. Found in part, and my expectation was wrong in one point: under a lost session name the store does not keep a statement a second time; the host pays its model a second time and the store keeps once. What I did not expect stands in Q and R.

### I. Limits

One host, one device; every time is of the release profile with debug assertions and the development payload, not of a production build; I built no payload, so the eight locked inputs came by neither road. One principal but in Q; references of two or three fields of under 30 bytes; parts of about 60 bytes. One run of each cell of A to D, P and S (their answers do not depend on timing; K, Q, R, X twice, equal); M as listed. The store's bytes that the rows carry hold the write-ahead log's growth and are no measure of a commit; I cite none. While the series of 13:23 UTC ran I compiled a test once beside it. Other fields' practices are named from what I know; I read nothing of the open web. Not run: Pi and OpenCode at a full queue; seven and thirty days; two gateways inside one pass; more than one principal under a floor; a Find while a floor commits; the tool mode (it serves neither `host_references` nor `capture`).

### J. Avenues, one line each

- The answers `changed` and `missing` of `host_references` name the order that stands: the daemon's answer holds it, the gateway drops it (`crates/portable-gateway/src/write.rs`, `hand_in`); the climb of 7 to 16 sends becomes one.
- An equal hand-in at a higher order as a move of the order alone: the pass's 12 ms a record would fall toward h568's 0.3 ms read; the registry's `source_revision` is fixed for a row's life, so it needs a place of its own for the order.
- A floor that names its set (a key prefix or the host's name), so that two hosts under one principal do not end each other's references.
- Admission at a full capture queue that gives up the oldest waiting part of a session that no binding holds; a share of the daemon's 8,192 for each workspace.
- Ties among references go by the key's byte order (`candidates`, `crates/portable-gateway/src/find.rs`), so a dead reference with a low key outranks every live one of equal count at every Find; a tie by the order of the hand-in would put the newest first.

### K. The checks, at the branch's head `33c8f65d38` (`~/research/outside/records/gates.log`, each with exit 0)

`cargo fmt --all -- --check`; `scripts/forbid-comment-markers.sh`; `scripts/forbid-tool-literals.sh`; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`; the whole target `portable_build` in the release profile with debug assertions (88 passed, 0 failed, 13 ignored, of which 12 are my runs); `--test portable_gateway host_references` (23 passed); `--test workspace_lifecycle` (274 passed); `--lib kernel_routes`. The kernel's own tests and `cargo doc` under `-D warnings` were at work when this part was filed; the result names their end.
**Added 13:47 UTC.** The kernel's tests ended with 1,559 passed, 0 failed, 9 ignored, `--lib kernel_routes` with 204 passed, and `cargo doc --workspace --no-deps --all-features --locked` under `-D warnings` with exit 0, all at `33c8f65d38`. One run more of P on both programs, with the suite's own scan of the data root behind the pass and the floor (places of each word): `proto2` A, B, C `deadword=0,closedword=0,salaryband=0,oldquay=0,oldbusy=0,levelword=2`; `tip` A `deadword=2,closedword=2,salaryband=0,oldquay=0,oldbusy=0,levelword=3`, B `deadword=2,closedword=0,...`, C `deadword=3,closedword=3,salaryband=3,oldquay=3,oldbusy=3,levelword=3`. The branch's head is `235d75d39d` (the run S, the scan's row, and `outside/h716/` with the records and the scripts); GitHub shows 0 check runs and 0 statuses on it, read once at 13:47 UTC.
**Added 14:02 UTC, the run F and a landed test that failed once.** F (`h716_f_`, `proto2`, 100 live records and 12,000 deleted ones, the deleted sampled at every 100th): the pass through two gateways of the host, `written=100/100`; the floor's first send `changed(eidnara.floor,1)`, behind which 20 of 120 sampled dead stand and a Find of a live record's word names it; then a restart of the daemon, and the floor again `written(eidnara.floor,0)` in one send, 0 of 120 sampled dead stand, a late hand-in of a dead key at order 5 is `missing`, and the live record is named. So a floor goes on across a restart of the daemon between its parts, and a pass may go through several gateways; both stood under "not run" in section I. The whole target `portable_build` ran five times at my branch's heads up to then (a sixth run at the final tree passed at 14:12 UTC): four runs passed (88 passed, 0 failed), and one, at `235d75d39d`, failed in a landed test that no commit of mine touches, `shared_cases::a_pause_signals_the_holder_of_the_lifetime_lock_and_no_process_that_a_record_names` ("the daemon stops at the signal: ProviderError(\"no process holds the data root's lifetime lock\")", at its first pause behind `open`); run alone it passed 6 of 6. I did not look for its cause; it reads as a race of that test at this host's load and is a row for the list of tests that fail now and then. The branch's head is `556cc03613`.
**Added 14:08 UTC, the run G** (`h716_g_`, tip, once): a host whose gateway ends while its model reads a piece hands the `result` back on a new gateway of the same session name: `taken`; the same `result` again: `expired`; the statement is kept once (`harbor=1[c17689@1]`), and 12 s later `work` answers `idle`. Beside L, where the first gateway was ended by force and no `result` came, and the next host of that name was given the piece again at 10 s though the lease said 180,000 ms: the lease outlives a gateway that ended in order, and a host that comes back with its result is not made to read the piece twice.
**Added 14:08 UTC, the run H** (`h716_h_`, tip, once): the same host, with its gateway ended by force and its model still reading, asks for `work` on a new gateway of the same session name, as the action for a `work` has it ("ask again"). It is given the piece again after 1.0 s, with the same prompt, though the first lease said `lease_ms=180000`; the first reading handed back under the first lease is `expired`, and under the second lease `taken`; the statement is kept once. So on this build a host that asks again behind its own gateway's end holds a new lease within a second, and its first reading counts only under the new `work_id`; the contract's "`work` may answer `idle` until that lease ends" is the longer bound, which the build did not need here.
**Added 14:22 UTC, the run N and a third series of M.** N (`h716_n_`, tip twice and `proto2` once, equal): a host that takes each order from the record's own stamp. First pass: `written(k-busy,1)` 60001, `written(k-fields,1)` 60002, `written(k-level,1)` 1001 (equal to what stands, no overwrite), `written(k-new,1)` 60004, `written(k-regranted,1)` 60005, `changed(k-rev,1)` 1003; differs=2 (`dead=k-closed,k-deleted`); retires at the clock's order `written` twice; differs=0; second pass the same six answers, differs=0. M again at 2,000 live and 200 deleted, with a pass at the records' own orders (each live record again at the order of its first hand-in) ahead of the pass at the clock's orders (`~/research/outside/series-m3.sh`):

    arm     first hand-ins  pass at the records' own orders (all written)  store's files  pass at the clock's orders  store's files  the floor
    tip     10.11 s         4.54 s                                         +3.13 MB       24.00 s                     +9.27 MB       (a plain key)
    proto2  10.25           4.58                                           +3.17          23.97                       +9.17          written, 1 send, 49.0 ms
    tip     10.13           4.68                                           +3.16          24.22                       +9.21
    proto2  10.12           4.54                                           +3.19          24.05                       +9.26          written, 1 send, 40.8 ms

The store's files are the sum of the Kernel store's directory, its write-ahead log among them, so the megabytes are near and not exact: about 1.6 KB a record for an equal send and 4.6 KB for an overwrite here (6.4 to 7.0 KB in the earlier series, where no equal pass stood ahead, and 5.9 KB at 20,000).
