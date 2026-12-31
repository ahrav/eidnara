OUTSIDE use: the gateway's log line of a Find holds one word for all its sources: 13 different answers stood behind 4 words, and no line names a source, a gap or a freshness

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h431 (use, ergonomics), for the source's statement O3.4, clause "freshness is reported for each source", read at the place where the product speaks to the engineer who operates a host: the gateway's log on standard error. The README describes the line as it is; no sentence is contradicted. The finding is what the operator of a spanning query cannot learn from it.

**The build and the run.** Default branch at `d52946016b`, x86_64, built as the README's Install says; payload-manifest digest `784dd52ed8da640558af1d7331abc9af0b46e7112641d2ef72ce5be1f77a7663`. One daemon under a data root and a configuration directory of the seat's own, request lines sent to `eidnara-host gateway`, standard error recorded. Records: `~/research/outside/cases/*.txt` (a line that begins `!` is a line of the log), the table `~/research/outside/table.md`, made by `bun ~/research/outside/table.ts` from those records.

**What the line is.** For the Find `f1` of case s16 (`--scan-bound 2`, version 2, two live records sent), the answer's reports are `[{"source":"memory","outcome":"partial","gap":"scan_bound","freshness":"current"},{"source":"host_records","outcome":"complete","freshness":"current"}]` and the log line is, whole: `{"event":"answered","request_id":"f1","outcome":"partial","duration_us":1589,"wait_us":11}`.

**The count.** 55 Finds were answered with reports. Their log lines hold four words. Behind them stood 13 different answers, counted by the set of each source's outcome, gap and freshness:

- `complete`, 5 different answers: `memory` complete alone; `host_records` complete alone; both complete; `memory` complete beside `host_records` **denied** (s14 f1 and f2, a Bind that listed `memory` alone; s20 call-1, the tool mode); both complete beside `host_references` **denied** (s19 f1).
- `unavailable`, 5 different answers: `host_records` unavailable alone (s05 f3); `memory` complete and current with 4 results beside `host_records` unavailable, since a host of version 2 sent no `candidates` member (s05 f1); `memory` partial at the scan bound beside `host_records` unavailable (s16 f2); `memory` unavailable beside `host_records` complete with 8 results (s23, 1,024 records of 4,096 bytes at a deadline of 5 ms); both unavailable under a stopped daemon (s18 f2).
- `partial`, 2 different answers: `memory` partial with the gap `scan_bound` (s16 f1) and with the gap `deadline` (s17 f1, f2), each beside `host_records` complete.
- `denied`, 1 answer: `host_records` denied alone (s20 call-2, s18b).

**What the operator cannot tell from the log.**
1. Which source the word is about. `unavailable` stands for a lost daemon (s18 f2), for a host that left out its candidates while memory answered whole (s05 f1), and for a memory that read no page while the live records were ranked and returned (s23). An operator who alarms on `unavailable` gets the three as one.
2. That a source was denied. Four Finds asked for a source that the binding does not serve and were logged `complete` (s14 f1, f2; s19 f1; s20 call-1). The README states the rule: the word is the least "among the sources that a Find asks for and the binding serves".
3. Why a source was partial: the gap word is in the answer alone, and the two gaps ask for different acts (a longer deadline; nothing, at a scan bound).
4. Anything of freshness: no line holds the word, for no source. With finding `OUTSIDE-use-freshness-one-value` this costs nothing today, since the word has one value; it will, on the day a source can read `stale`.
5. Whether a Find was a spanning one at all: no line says which sources a Find named or that it carried candidates, so the log of a host that asks `memory` alone and the log of one that spans are the same lines.

**Where in the documents.** README, "The contract release's pinned build", the bullet "The gateway": "`outcome` is `bound` or the refusal word for a Bind, the refusal word or the least coverage word among the sources that a Find asks for and the binding serves (`unavailable`, `partial` or `complete`; `denied` where the binding serves none of those it asks for)". The line "holds at least `event` … `request_id` … `outcome`, `duration_us` and `wait_us`", so a further member breaks no reader that follows the README.

**Where in the code.** `crates/portable-gateway/src/serve.rs`: `least` (lines 453 to 465 at `d52946016b`) and the Find arm of `answer` (lines 553 to 564), which keeps `word(&least(sources))` and drops the reports; `Note` (lines 577 to 597) has no member for them.

**What I would change.** One member more on the `answered` line of a Find that was answered with reports: the reports in the order of the request's `sources`, each with its `outcome`, its `gap` and its `freshness` as the answer holds them. The crate's test `each_line_gets_one_answer_and_the_log_names_no_request_text` holds the log free of request text, and an alias of version 2 is a name the host chose; so the member would name a source only where the name is the contract's own (`memory`, and a name that begins `host_`) and give the others by their place. The one word `outcome` stays as it is for readers that have it. I wrote no prototype: which names a log may hold is the lead's ruling.
