OUTSIDE use: a `retire` that a stopped gateway takes up late takes out a later hand-in of a record that stands, with no word to the host; the repository's own client avoids it by a kill that the contract's document does not state

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h536 (use, ergonomics), for the source's statement O4.5 ("a late reply ... leave an explicit gap and no duplicate effect"). Build: the default branch at `309d646ecdf9702a415cdeee5d98edc3dca507e3`, release build of `eidnara-host` (sha256 `1798a6a1d26bee4653b4f2982aae72793c5185bbf629d673a8cd9e3a5ec20557`), payload by the README's Install block with the eight locked inputs taken from the release `eidnara-2026.12.29` (8 of 8 by `sha256sum -c`; no `inputs:fetch`), host x86_64, a data root, a home and a configuration directory of the seat's own, no model. The host is a program of mine in TypeScript under Bun 1.3.14 that writes JSON lines to `eidnara-host gateway` and does what `docs/portable-contract.md` says; every line sent and answered is kept word for word.

**What I saw.** One record of the host, `docs/plan-7` at revision 7, fields `["harbor plan","team north"]`, one principal, one workspace, source `host_references` (served by the gateway since #2673).

1. Gateway A: `refer` order 1 -> `written`.
2. The principal's access ends. The host writes the `retire` (deadline_ms 1000) to A while A's process does not run (SIGSTOP, my stand-in for a frozen container or a stopped process). At 1,250 ms the client answers `unavailable` itself, as the client rules give.
3. The access is granted again at the same revision. The host follows the row `unavailable` ("each once the earlier line has its answer or on a new gateway" and "hold the `refer` back until that `retire` answers `written`, `changed` or `missing`"): it binds gateway B, sends the same `retire` -> `written`, then `refer` order 2 -> `written`. A Find on B names `docs/plan-7@7`.
4. A runs again (SIGCONT). It takes the waiting line up and works it in full.

The bytes of run 1 (`records/L2-retire-late-access-granted-again.jsonl`, times in ms from the cell's start):

```
1262 B > {"bind":{...,"workspace":"l2--1798802167202","principal":"p-1",...,"sources":["host_references"],"operations":["find","write"]}}
1277 B < {"request_id":"w-12","outcome":"written","key":"docs/plan-7","revision":7}            (the retire, sent again)
1285 B < {"request_id":"w-13","outcome":"written","key":"docs/plan-7","revision":7}            (refer order 2)
1286 B < {"request_id":"f-14","results":[{"source":"host_references","key":"docs/plan-7","revision":7}],"sources":[{"source":"host_references","outcome":"complete","freshness":"stale"}]}
1286 A act SIGCONT
1294 A < {"request_id":"w-10","outcome":"written","key":"docs/plan-7","revision":7}            (the first retire, 1,283 ms after it was written; not pending, so the client rule drops it)
1294 A log {"event":"answered","request_id":"w-10","outcome":"written","form":"retire","duration_us":7860,"wait_us":27}
2789 B < {"request_id":"f-15","results":[],"sources":[{"source":"host_references","outcome":"complete","freshness":"stale"}]}
```

The host's record stands and its reference is gone. The one `retire` took effect twice, the second time on the later hand-in. Gateway B said `written`, `written`, and its Find says `complete` and `stale` with no result, which is what it says of a store that never held the record. A's log line shows `wait_us` 27 for a line that waited 1.28 s, since the wait in the pipe of a process that does not run counts toward no wait. `refer` order 3 brings the reference back, as the row `written` says; nothing tells the host to send it.

**Counts, ten runs of each cell (`records/late-retire-ten-runs.out`, `records/late-retire-another-revision-ten-runs.out`).**

| Cell | What the host does behind its own `unavailable` | Reference stands at the end, of 10 |
| --- | --- | --- |
| L2 | binds a new gateway and leaves A as it is | 0 |
| L2b | closes A's input first (client rules, "It may end its gateway by closing the gateway's input"), then binds B without waiting | 0 |
| L2c | kills A's process, then binds B | 10 |
| L2d | closes A's input and waits for A's exit (A runs again 300 ms later and works the line), then binds B | 10 |
| L2e | as L2, but hands the record in again under another revision (8) | 10 (A's late answer: `{"outcome":"changed","key":"docs/plan-7","revision":8}`) |
| L3 | as L2, but the line waits inside a running gateway A, behind a Find that waits 3 s on a daemon that makes no progress | 1 of 1 (A: `"outcome":"unavailable","form":"retire","duration_us":28,"wait_us":3002774`: shed) |

The mirror case holds: a `refer` taken up late behind a `retire` of the deleted record answers `missing` and brings nothing back (L1, 1 of 1), since the order fences a hand-in. A `retire` carries no order, so nothing fences it but the revision.

**Where it stands.**

- `crates/portable-gateway/src/serve.rs` lines 122 to 133 and 232 to 239: a line is stamped when the ingress thread reads it, and is shed where it waited longer than its deadline and the grace from that stamp; "a suspension counts toward no line's wait and errs toward working the line". For a Find or a Read working a late line harms nothing. For a `retire` of `host_references` it is L2.
- `crates/portable-gateway/src/write.rs` line 69: a write of `host_references` gets a new operation key at each send (`new_handle()`), so no receipt tells a `retire` sent again from a new one; the contract says so at line 1124, "For this source a `write_id` is correlation alone, so a `retire` sent again behind a later `refer` of the same revision takes effect again".
- `crates/daemon/src/kernel_routes/reference.rs` line 50: `Retire { key, revision }`.
- `crates/portable-contract/src/client.rs` lines 649 to 659 and 672 to 683: the repository's own client ends a gateway by `stop(child)`, which is `child.kill()`, at a drop and in `close` once its wait is over. So a host on `Client::spawn` does L2c without knowing it.
- `docs/portable-contract.md`, line 1322 (row `unavailable`, one table cell of 3,867 characters): "That answer settles that send alone: an earlier `retire` that had no answer can still take out a later hand-in of the same revision, and the row `written` says what brings it back." Line 1319 (row `written`): "for a `refer` the caller has nothing to do, unless a `retire` of that pair that it sent earlier has an unknown outcome or is sent again: that `retire` can still take the reference out, and a further `refer` at a higher `order` brings it back". Lines 1400 and 1433 to 1435: "a client that cannot wait ends the gateway and binds a new one", "It may end its gateway by closing the gateway's input", "Under version 2 the gateway answers every line written ahead of the close".

So the document names the hazard twice and gives the host no act that closes it, though two exist in the wire as it is: L2c and L2d (see the earlier gateway's process gone before the `refer`), and L2e (a revision that the open `retire` does not name). A client written from the document alone, as mine and as every second team's, ends a gateway by closing its input and is the L2b row; the crate's client kills and is the L2c row.
