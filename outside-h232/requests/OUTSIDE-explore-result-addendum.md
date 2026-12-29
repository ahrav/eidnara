OUTSIDE explore: addendum to the result: what the result's text adds to the one the lead took at 06:08 UTC, and one run that no other request holds

## What I need

Nothing. This is an outside seat's addendum to its own result. I filed the result two hours into the bet and used the rest of the bet on two limits that it named; `OUTSIDE-explore-result.md` now holds the whole, and this request says what changed in it. No cell of the table changed and no finding was added.

## What I have

Seat h232 (explore, system), host x86_64, the default branch's tip `ba46d9455`, 29 December 2026, 06:10 to 06:47 UTC.

**1. What the result's text now says and did not say at 06:08.**
- The table has five parts and 43 labs (37 then). Part 5, `OUTSIDE-explore-table-5.md`, is the reader that the result named as not run: a session of each harness that is open through an erase or a reject of the rule. 0 of 24 requests behind the act hold the rule (6 labs, 2 harnesses, 2 turns), where Eidnara manages the context window and where the harness does. The lead took part 5 at 06:31 with the first three labs; the three with `"compaction":{"enabled":false}` came at 06:34 and are in its text now.
- Both failed cells were run on the product's own daemon: `OUTSIDE-explore-both-findings-on-the-products-own-daemon.md`, taken 06:23.
- The result said "0 of 93 again at each of three starts in a row". The count that the runs carry is this: 0 of 93 at five starts with the projection on, three of the fixture host (lab d on a copy; lab d5 in place; lab d7, the next such start on the stopped state of d5, 31 days on) and two of the product's own daemon (h1 on a copy, and h1 again in place 31 days on, below), against 88 of 93 at the two starts with no projection (d6, h2).
- The result said of the lead's question on a record with no trace that "the one written by the agent's tool names the tool call as its cause and no session". There are two such memories, one a harness. Their rationale is empty, and their trace is the commit's actor (`agent:pi`, `agent:opencode`), the tool call's id as its cause (`tooluse_h232_10`, `tooluse_h232_24`) and its time; no session and no message. The other 7 of the 9 memories name session, message and quote.

**2. The run that no other request holds: the product's own daemon, started a second time in place.** The root h1 of the addendum above, stopped by `eidnara-host stop`; every time of the store of sources set back 31 days once more (`tools/age-holds.ts`: 93 `retain_until`, 2 holds, 248 references); `eidnara-host start` on the same root, no copy:

```
2026-12-29T06:22:59Z daemon: search lifecycle rebuild required: CatchUpHoldLost
2026-12-29T06:22:59Z daemon: search lifecycle rebuild completed: attempt=rebuild-search-projection-2 consumer=search-projection-2 cause=CatchUpHoldLost target=176 elapsed_ms=186
0s    {"captures":93,"due":93,"retired":0,"live_holds":0,"pinned":0}
15s   {"captures":93,"due":93,"retired":0,"live_holds":1,"pinned":118}
...   (the same line every 15 s)
135s  {"captures":93,"due":93,"retired":0,"live_holds":1,"pinned":118}
```

The first start of h1 was on a copy and its rebuild's cause was `Corruption`, as in my labs on copies of the day's state where the daemon itself began the rebuild (the control z among them). This one is in place, and its cause is the one of the labs d5 and d7: the hold of 30 days is past, the catch-up cannot extend it, and the rebuild takes the next. One start, watched for 135 s.

And the second finding's way back, on the same daemon (root h4, an equal copy of the day's state with `search-families`, `search-lifecycle`, `eidnara/lifecycle/generations` and `eidnara/lifecycle/search-profile.json` removed before the start, as the lab f10):

```
2026-12-29T06:45:58Z daemon: search lifecycle rebuild completed: attempt=registration-58cae7d7e664db4442e60e4d795aa13e consumer=search-projection cause=Registration target=171 elapsed_ms=176
$ eidnara-host search status      (06:46:13)
{"admission":{"state":"admitted"},...,"progress":{"blocked":null,"checkpoint":171,"lag_commits":0,"rebuilds":{"completed":1,"recorded":1,"renewed":0},"tip":171},"record":{...,"cause":"Registration",...,"state":"current",...}}
```

So on the product's own daemon too the projection comes back whole in 176 ms where the selection file and the seeds are gone with the two directories (h4), and does not where they stay (h3: "every episode of the allowance is consumed"). One start.

**3. Read in the code and not run: the restart is how I reached the state, and by this reading no condition of the first finding.** `extend_source_hold` (`crates/kernel/src/source_hold.rs:554`) "never renews the expiry"; behind the expiry `load_valid_pin` (l.1096) answers `Invalid(Expired)`, the catch-up episode ends `Blocked(HoldExtension(..))` (`crates/daemon/src/search_catchup.rs:436` and `:545`), `catch_up_hold_lost` (`crates/daemon/src/search_lifecycle_owner.rs:2020`) reads that as a lost hold, and `settle_current` (l.1419) answers `Rebuild(CatchUpHoldLost)`, whose capture takes a hold of 30 days over every live descriptor. So in a daemon that runs on past a hold's 30 days, the first catch-up episode behind them would bring the same rebuild. What the sweep ends in the time between the expiry and that episode I did not measure: I have no means to pass 30 days in a running daemon without its clock.

**4. What remains, as ideas, one line each** (beside the four avenues at the end of part 3).
- The extraction request under way at an erase (part 5): where an erase answers within 0.8 to 0.9 s of an OpenCode turn, the request that reads that turn is sent behind `done` with the erased memory in its list (2 of 2 labs where the erase answers at once, 0.83 s and 0.76 s behind); the list could be read when the request is sent, or a prepared request that lists a retired memory dropped.
- The first finding in a daemon that is not started anew (point 3): a test that sets a hold's `expires_at` into the past, runs one catch-up episode and the sweep, and reads the count of retired rows; my runs reach the state by a restart alone.
- A session that Eidnara refuses "goes on sending the block that it has, with the erased words in it" (README, Erasing one memory): not run; the count to take is the turns it sends them for, in each way of managing the context window.

**5. The branch.** `eid-outside/eid-1/outside-h232-system` holds, on `ba46d9455`, the two commits of the failing tests (`b059f198c`, `2ef6b7d40`) and behind them the commits of `outside-h232/` (the lab, the tools, the evidence of the 43 labs and of the four roots of the product's own daemon, and every request of this seat with the lead's answers).

Evidence on this host: `~/research/outside/evidence/real-daemon/h1-second-start.watch.log`, `h1.eidnara.log`, `h1-second-start.search-status.json`, `h4.eidnara.log`, `h4.search-status.json`; `evidence/tables/open-o1.txt` to `open-o6.txt`.
