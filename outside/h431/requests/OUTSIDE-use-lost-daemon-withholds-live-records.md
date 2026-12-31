OUTSIDE use: where the daemon is lost, the spanning Find returns none of the live records the host sent and calls the host's own source `unavailable`; at a deadline the same build returns them

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h431 (use, ergonomics), for the source's statement O3.4, clause "one query spans local memory and a changing external source". The contract states the rule that the run shows; no sentence is contradicted. It is filed as a state in which the statement is not met and in which the product's words leave the host's engineer to find the way on alone. The lead may well leave the rule as it is.

**The build and the run.** Default branch at `d52946016b`, x86_64, built as the README's Install says; payload-manifest digest `784dd52ed8da640558af1d7331abc9af0b46e7112641d2ef72ce5be1f77a7663`. Records: `~/research/outside/cases/s18.txt`, `s18b.txt`, `s17.txt`, `s23.txt`.

**The case (s18).** One gateway, bound at version 2 with `"sources":["memory","host_records"]`. The host sends two live records with each Find: `ticket/41` at revision 7 and `ticket/52` at revision 1, each holding the term `quillfeather`.

1. Daemon up, Find over both: 4 results of `memory`, 2 of `host_records`, both `complete`, `current`.
2. The seat stops its daemon: `eidnara-host stop` answers `"ok":true,"state":"stopped"`.
3. Find of `host_records` alone on the same gateway: `{"request_id":"f1-records-alone","results":[{"source":"host_records","key":"ticket/41","revision":7},{"source":"host_records","key":"ticket/52","revision":1}],"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}`. The gateway ranks the live records with no daemon behind it.
4. Find over both, the same two records in it: `{"request_id":"f2-both","results":[],"sources":[{"source":"memory","outcome":"unavailable"},{"source":"host_records","outcome":"unavailable"}]}`. The log: `{"event":"answered","request_id":"f2-both","outcome":"unavailable",…}` then `{"event":"daemon_lost"}`; the gateway's output ends and its exit status is 1.
5. A new gateway under the same data root (s18b): the Bind answers `{"request_id":"b1","refusal":"daemon_unreachable"}` (log: `"cause":"discovery_failed"`), and a Find of `host_records` alone on it answers `{"source":"host_records","outcome":"denied"}`.

So from step 4 on, the host gets no ranking of its live records from the product until a daemon runs again, and the word beside its own records, which stood in the request, is `unavailable`, "the source could not be searched; no cause is given".

**The same build at a deadline returns them (s17, s23).** A Find over both whose deadline of 1 ms ends during memory's scan answers the two live records beside `{"source":"memory","outcome":"partial","gap":"deadline","freshness":"current"}` and `{"source":"host_records","outcome":"complete","freshness":"current"}` (s17 f1, f2). A Find whose deadline of 5 ms ends before memory read a page, with 1,024 live records of 4,096 bytes, answers 8 results of `host_records` beside `{"source":"memory","outcome":"unavailable"}` and `{"source":"host_records","outcome":"complete","freshness":"current"}` (s23, `1024x4096-deadline-5`). So the answer "memory unavailable, the live records ranked" is one that this build gives; a lost store alone withholds them.

**Where the documents say it.** `docs/portable-contract.md`, the coverage rule: "A provider that sees its store lost at any point of a Find, before it makes the answer, answers no results, the candidates' among them, and `unavailable` for each source that was searched, a source that takes candidates and a source that needs no page included … The rule holds where the provider sees the loss: a source that needs no page owes no probe of the store to learn of one." And under the default branch's build: "A Find of `host_records` alone sends the daemon nothing." The caller's action for `unavailable` says to resend, and behind the output's end to start a new gateway and bind again; it has no word for the host that still holds the records it sent.

**Where in the code.** `crates/portable-gateway/src/find.rs`: `memories` returns `Err(Lost::Daemon)` for the daemon's loss (lines 1010 and 1024 at `d52946016b`), and `search` then returns `unavailable()` (lines 893 and 906): every searched source `unavailable` and no result, the candidates' among them.

**What it means for the statement.** In this state the one query spans nothing, though the changing source had answered the host and its records were in the request. Whether the reader sees the live records then depends on the host's own code: it must know that `unavailable` beside `host_records` does not speak of its system, keep the records it sent, and order them by a rule of its own, which will not be the provider's.

**What I would change, smallest first.**
1. One sentence in the caller's action for `unavailable`: where the Find carried candidates and every source reads `unavailable`, the provider ranked nothing; the host still holds the records it sent and may show them in its own order, marked as unranked, while it starts a new gateway.
2. Or let a lost store end `memory` alone, as a spent deadline does: return the candidates' results beside `memory: unavailable`. The gateway already does so at a deadline (s23) and already ranks candidates with no daemon (step 3). This changes the coverage rule's sentence, so it is the lead's ruling and not a repair.

A second run of the case, an hour later (record `r-s18.txt`), gave the same answers line for line: the live records alone ranked with the daemon stopped, then both sources `unavailable`, `daemon_lost` and exit status 1.
