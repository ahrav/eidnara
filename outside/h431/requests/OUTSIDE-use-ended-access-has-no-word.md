OUTSIDE use: where a reader's access to the live source ends during a binding, no Find on that binding can say `denied` for it: the three forms left to the host read `unavailable`, `complete` and nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h431 (use, ergonomics), for the source's statement O3.4, clause "the host combines local candidates with authorized live results". The contract states each answer that the run shows; no sentence is contradicted. The finding is that the answer's report of the external source has no true word for the commonest change of an authorization, so each host must make that word itself.

**The build and the run.** Default branch at `d52946016b`, x86_64, built as the README's Install says; payload-manifest digest `784dd52ed8da640558af1d7331abc9af0b46e7112641d2ef72ce5be1f77a7663`. Record: `~/research/outside/cases/s33.txt`; on the branch `eid-outside/eid-1/outside-h431-ergonomics` it is `outside/h431/cases/s33.txt`.

**The case (s33).** One gateway, bound at version 2 for the principal `dana` with `"sources":["memory","host_records"]` and `"operations":["find","read","end"]`. While she may read the tracker, the host's Find carries `ticket/41` at revision 7, and the answer holds it beside four memories, both sources `complete`, `current`. Then the tracker takes her access away. The host must not send her its records any more, and the binding goes on, since her memory is hers. What the host can send, and what each says of the external source:

1. End the source: `{"end":{"request_id":"e1-end-the-live-source","handle":"…","source":"host_records"}}` answers `{"request_id":"e1-end-the-live-source","refusal":"malformed_request"}`; the log: `"fault":{"what":"out_of_range","member":"source"}`.
2. Name the source and send no `candidates` member: `{"source":"host_records","outcome":"unavailable"}`, log word `unavailable`. It reads as an outage, and the caller's action for `unavailable` is to resend.
3. Name it with `"candidates":[]`: `{"source":"host_records","outcome":"complete","freshness":"current"}`, log word `complete`. It reads as a source that was searched whole and holds nothing for the question.
4. Do not name it: the answer holds one report, `{"source":"memory","outcome":"complete","freshness":"current"}`, and no word on the external source at all.
5. End the binding (`{"end":{…}}` with no `source`, answered `ended`): every later Find reads `{"source":"memory","outcome":"denied"},{"source":"host_records","outcome":"denied"}`, her memory too.

The word that is true of her standing, `denied`, is answered for `host_records` only on a binding whose Bind did not list it (case s14: `{"source":"host_records","outcome":"denied"}`), so only behind a new gateway and a new Bind.

**Where the documents say it.** `docs/portable-contract.md`, the section on `end`: "No `end` ends `host_records` alone: a host that is to stop serving it forwards no Find that names it, or ends the binding." The table of `end`: "`source` | string | a source name; neither `memory` nor `host_records`". The caller's action for `denied`: "bind a new gateway if the binding should allow the request".

**What it means for the statement.** "Authorized" is the host's word alone, and the provider's report cannot carry a change of it: on the standing binding the reader of the reports is told of an outage, of an empty source, or of nothing. The example of ticket #2602 (in work) writes `denied` into its own output in the gateway's place. That is the third word of one report that a host of this contract has to make itself, beside `partial` for a fetch that was cut and the time of the fetch (finding `OUTSIDE-use-freshness-one-value`).

**What I would change, smallest first.**
1. A sentence beside "No `end` ends `host_records` alone": which of the three forms a host takes for a reader who may no longer read its system (not naming the source), and that it tells the reader so itself, since no report says it.
2. Under version 2, which no release has published yet: let an `end` name `host_records`, with the meaning it has for an alias, so that a Find on the standing binding reports the source `denied`. The gateway holds what it needs: `end` already ends a source for a binding's life.
