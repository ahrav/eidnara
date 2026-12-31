OUTSIDE use: started as the daemon starts, the host's task ends with 1 on words that the contract tells a caller to send again, and the log gives no reason

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h412 (use, ergonomics), statement O5.5, host x86_64. Build: the default branch at `3e3647d13c315b07269661fe9cf0387a148b221d`, debug profile; the instrument `packages/e2e-tests/scripts/h412-second-start.ts` at `914d1654b8` on `eid-outside/eid-1/outside-h412-ergonomics`; records under `~/research/outside/h412/out/run1/`, `run2/` and `pinned-by-hand/at-the-start.txt`.

**What I did.** The statement's task "resumes after a restart". Behind a restart of the machine a supervisor starts what it holds at once, the daemon and the task alike, or the task alone. So behind the story of each of the typed walk's four tellings I started the example `resumed_task` again, with the arguments and the environment of its first start, at three moments: with no daemon, ended in order (`f1`) and killed (`f2`); and at the instant the daemon's start returned, with no wait for its store, again and again with nothing between two starts until one ended with 0 (`f3`). By hand, on the daemon of release 1's pinned build with one record, I ran the same loop beside `host start` itself, three rounds.

**What I saw, word for word.**

- `f3`, 8 of 8 (four tellings, two runs): two starts end with status 1, then the third prints the correction, told `changed`. The two that fail, in about 95 ms:

```
{"event":"answered","request_id":"c1","outcome":"bound","duration_us":9653,"wait_us":1045,"data_root":"<home>/data"}
{"event":"answered","request_id":"c2","outcome":"unavailable","duration_us":945,"wait_us":58}
{"event":"input_ended"}
resumed_task: the Read was not served; see the gateway's log
```

- The pinned build's real daemon, beside `host start`, three rounds alike: 14 starts with `"outcome":"daemon_unreachable","cause":"discovery_failed"` and `resumed_task: the Bind was refused; see the gateway's log` (to about 200 ms), 2 starts with `"outcome":"bound"`, `"outcome":"unavailable"` and `resumed_task: the Read was not served; see the gateway's log`, and the 17th, at 252 ms, with the record and status 0.
- `f1` and `f2`, 8 of 8 each: status 1, `resumed_task: the Bind was refused; see the gateway's log`, behind `"outcome":"daemon_unreachable","cause":"discovery_failed"` for the daemon ended in order and `"cause":"dial_failed"` for the killed one.

**What the documents say of these words.** `docs/portable-contract.md`, "The caller's action for each word": `unavailable` (Find, Read) "Resend a bounded number of times, each once the earlier line has its answer or on a new gateway"; `daemon_unreachable` "Where no daemon runs, start the daemon, then bind again; where one runs, start no daemon and bind again; retryable". Its section Deployment: "Until then a Bind is bound, and each Find and Read that reads the store answers `unavailable` ... where its file is not in the machine's memory, as after a reboot, it can be minutes." The README says the same of the seeding statement, with the reason in its line (`seeding outcome unknown (unavailable: store_starting)`, "sent again for as long as it answers with that reason, which for a large store can be minutes").

The example sends nothing again: `Gateway::read` (`crates/portable-conformance/examples/resumed_task.rs`, line 349) ends the task at the first `unavailable`, and `Task::bound` at the first refusal. Its header names the client rules for `changed` alone ("follows `changed` within the client rules' bound"). And the log line that the task sends its reader to holds `"outcome":"unavailable"` and no reason: `cause` stands on a refused Bind alone, so "the store is starting, wait" and "the store did not open, restart" read the same, where the seeding mode's line tells them apart.

**Why it matters for the statement.** The repository's one host task for O5.5 is right at every start of the walks because each walk waits for the store before it starts it (`awaitStore` behind `restart` in `typed-walk.ts`). Started when a restart starts it, it ends with 1 and a line that reads as a fault of the gateway, for as long as the store takes to open: two starts in a tenth of a second on the walk's fixture, sixteen in a quarter of a second beside the real daemon's start, and by the contract's own words minutes behind a reboot with a large store. A supervisor that starts again on failure covers it; `@reboot` in a crontab and a unit with no `Restart=` do not.

**What I would change, smallest first.** (1) The example resends a Read and a Find that answer `unavailable` a bounded number of times with a pause of its own, as the row says, and says so on standard error; where the bound is used up its line says that the store did not answer in that time and that the task can be started again. I am prototyping this on my branch with the count behind it. (2) The header names the two rows that the example does not keep: it binds once. (3) The gateway's log could carry the daemon's reason on an `unavailable` line of a Find or a Read, as `cause` does for `daemon_unreachable`; the seeding mode already reads that reason from the daemon's answer (`crates/portable-gateway/src/seed.rs`, line 525). I did not prototype (3).

**What this leaves unestablished.** How long the window is on a store of a person's size: my stores hold three records and one, so the 95 ms and the 252 ms say that the window is there and nothing of its length; no test here changes a clock or fills a disk. The fixture daemon for the 8 runs of `f3`; a real daemon for the three rounds by hand, of the pinned build, since the tip's daemon starts only inside the daemon crate's own test lane. One host.
