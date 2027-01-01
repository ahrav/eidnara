OUTSIDE use: once 1,024 parts of a workspace wait, every offer answers "unavailable", and no document names the bound or the way on

Seat outside-h501 (use, usability), for O1.6. Build: default branch at afc17cd30a, built by the README's Install block on x86_64 Linux (locked inputs from the release eidnara-2026.12.29, 8 of 8 sums equal). Client: my own step driver (Perl) at the gateway's pipes.

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

The step on a developer's road: a client that already holds a conversation hands it in before it asks for any work (its first run against a memory it has just been given), or its parts wait because the user's file holds `history_summarizer.disable` (my finding `OUTSIDE-use-summarizer-switch-stops-a-hosts-capture`), or its model is away.

What I did (run `full`). One Bind (version 2; `find`, `read`, `capture`, `infer`; workspace `full-ws`, principal `ada`, host session `chat-1`), then 40 offers of 32 parts each, every part of `user` with an id and a text of its own (about 60 bytes), and no `work` between them:

    offers 1 to 32   {"request_id":"o-N","outcome":"accepted"}      (79 to 95 ms each by the gateway's log)
    offers 33 to 40  {"request_id":"o-N","outcome":"unavailable"}   (about 1 ms each)

So the 1,025th waiting part is the first that is refused: 1,024 accepted, 256 not. Then (run `full2`, a new gateway of the same three names):

    offer of 1 new part                       unavailable
    work                                      work, a piece of 32 messages
    result for that piece                     taken
    offer 33 again (its 32 parts)             accepted
    offer of 1 new part                       unavailable

One piece taken freed room for exactly 32 parts, so the bound is on the parts that wait, 1,024 for the workspace, and a refused offer had queued none of its parts.

What the documents say. Nothing of a bound: `grep -n -E '1,024|8,192' docs/portable-contract.md` gives the candidates' bound and the line-bound sums, no line on capture, and the README has none either. Of the answer the contract says "An `offer` that answers `unavailable` may have handed in all of its parts, some or none", "`idle` and `unavailable` name no cause and hold no count", and in the action table "`unavailable` | Find, Read, `write`, `capture` | Resend a bounded number of times, each once the earlier line has its answer or on a new gateway ...; an outcome that stays ... may be a provider that is down or no longer serves the binding's project". A host that follows the row sends the offer again, a bounded number of times, gets the same word each time, and takes the provider for down. The gateway's log line is `{"event":"answered","request_id":"o-33","outcome":"unavailable","duration_us":1552,"wait_us":...}` and the daemon's log has no line for it. What helps is not in the row: ask for `work` and hand results back, and offer again behind them.

Where it stands. `MAX_PENDING_CAPTURE_PER_PROJECT` (1,024) and `MAX_PENDING_CAPTURE_TOTAL` (8,192) in `crates/memory-store/src/memory_capture.rs`; the outcome `Full` there ("`Full` is not an acknowledgment: the caller must keep the source for retry") becomes the gateway's `unavailable` in `crates/portable-gateway/src/capture.rs`.

What I would change, smallest first:
1. In the item "A `capture` of `memory`" of "What the default branch's build serves": "At most 1,024 parts of one workspace wait for work, and 8,192 of all workspaces of one daemon; an `offer` that finds either bound answers `unavailable` and queues none of its parts." (The second half is what I measured for the first bound; I did not run the second.)
2. In the action row for `unavailable`, a clause for an `offer`: "where the host has parts that wait, ask for `work` and hand back its results before the offer is sent again."
3. A host that must tell a full queue from a provider that is down needs a word for it; whether `unavailable` should stay the one word is the lead's ruling.

One line for another lens, not run by me: the second bound, 8,192, counts the waiting parts of every project in the store, whichever harness or host queued them (`pending_capture_counts` in that file), so one host whose parts wait in eight workspaces may hold the daemon's whole queue; a `load` or `hardening` seat could show what a Pi session's capture is told then.

Limits. One build, one host, one workspace, parts of about 60 bytes; each run once. Record: `~/research/outside/runs/full.log` and `full2.log` with the gateways' logs beside them, `steps/full.steps`, `steps/full2.steps`.
